// Copyright (c) 2026 Oleksii PELYKH
// SPDX-License-Identifier: MIT

//! Per-account credential stash in the login keychain.
//!
//! Each captured account's restorable state lives under the keychain service
//! named by its roster `stash` field (`Sessiometer/<account_uuid>`), as two
//! generic-password items distinguished by their `acct` attribute:
//!   - `acct = "credential"` — the raw `Claude Code-credentials` blob, stored
//!     byte-identical (it mirrors the canonical item, which issue #16/H1 verified
//!     a namespaced stash survives a subsequent `claude /login` byte-for-byte).
//!     The blob is printable UTF-8 JSON, so it round-trips through the CLI as
//!     text — the same property [`crate::keychain`] relies on for the canonical
//!     item.
//!   - `acct = "oauthAccount"` — the account's `~/.claude.json` identity block,
//!     **hex-encoded** before storage (see [`crate::claude_state`] for the source
//!     bytes). Encoding is required, not cosmetic: `find-generic-password -w`
//!     renders a secret containing any byte ≥ `0x80` as hex rather than text, and
//!     this block can hold non-ASCII names/organizations — hex-encoding keeps the
//!     stored value pure-ASCII so the read-back is byte-exact regardless of
//!     content and independent of the CLI's text-vs-hex heuristic.
//!
//! Both halves are needed to restore an account, so [`capture`](crate::capture)
//! writes both and [`AccountStash::read`] requires both. This is the clean,
//! reusable primitive the out-of-band swap (#6) drives — it reads the target's
//! stash and re-stashes the outgoing account through this same `write` — which is
//! why it is a standalone module rather than inline in the `capture` command.
//!
//! Like [`crate::keychain`], all access is through the `/usr/bin/security` CLI at
//! its absolute path — never the Security.framework SDK (a CI guard,
//! `scripts/check-no-security-framework.sh`, enforces this). Unlike the canonical
//! item, the `acct` here is chosen by us, so there is no resolve/uniqueness step;
//! and because these items are read only by sessiometer (never by Claude Code),
//! their ACL identity is irrelevant — the `apple-tool:` preservation that matters
//! for the canonical item does not apply here.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Stdio;

#[cfg(test)]
use std::cell::RefCell;
#[cfg(test)]
use std::collections::HashMap;

use tokio::process::Command;
use zeroize::Zeroize;

use crate::claude_state::OauthAccount;
use crate::error::{Error, Result};
use crate::keychain::Credential;
use crate::paths;
use crate::security_write;

// The absolute path to the system `security` tool, shared with every write: the stash's
// writes go through `security_write::write_generic_password`, and its reads and deletes
// spawn the same pinned binary.
use crate::security_write::SECURITY;

/// The `acct` attribute under which the raw credential blob is stored.
const ACCT_CREDENTIAL: &str = "credential";
/// The `acct` attribute under which the `oauthAccount` JSON is stored.
const ACCT_OAUTH: &str = "oauthAccount";

/// Both halves of a captured account, as stashed under one `Sessiometer/<account_uuid>`
/// service. `Clone` so the in-memory test fake can hand back copies.
#[derive(Clone)]
pub(crate) struct StashedAccount {
    /// The raw `Claude Code-credentials` blob (the bearer token).
    pub(crate) credential: Credential,
    /// The account's `~/.claude.json` `oauthAccount` identity block.
    pub(crate) oauth_account: OauthAccount,
}

/// Reads/writes a per-account stash. The real impl drives the macOS `security`
/// CLI; the test impl is an in-memory map.
///
/// `read` is consumed by the swap engine (#6) and the round-trip test, not yet by
/// any live `capture`-only path — hence `dead_code` is allowed at the trait
/// level, mirroring [`crate::keychain::CredentialStore`].
#[allow(dead_code)]
pub(crate) trait AccountStash {
    /// Stash both halves of `account` under `service` (idempotent: `-U` updates
    /// an existing item in place, so re-capture refreshes the stash).
    async fn write(&self, service: &str, account: &StashedAccount) -> Result<()>;
    /// Read both halves back, or [`Error::StashIncomplete`] if either is absent.
    async fn read(&self, service: &str) -> Result<StashedAccount>;
    /// Delete both halves of the stash under `service` — account removal (issue
    /// #13). Idempotent: an already-absent half is treated as success (the
    /// post-condition "the stash is gone" holds), so a partially-written stash and
    /// a re-run both delete cleanly. Surfaces [`Error::KeychainLocked`] if the
    /// keychain is locked.
    async fn delete(&self, service: &str) -> Result<()>;
}

/// Real keychain-backed stash, driving `/usr/bin/security`.
pub(crate) struct RealAccountStash {
    /// Keychain to operate on. `None` is production (the login keychain via
    /// [`paths::login_keychain`]); `Some` pins a specific keychain file for the
    /// round-trip test, which drives the real CLI against a throwaway keychain.
    keychain: Option<PathBuf>,
}

impl RealAccountStash {
    /// Production stash, operating on the login keychain.
    pub(crate) fn new() -> Self {
        Self { keychain: None }
    }

    /// Stash pinned to a specific keychain file (round-trip test only).
    #[cfg(all(test, target_os = "macos"))]
    pub(crate) fn for_keychain(path: PathBuf) -> Self {
        Self {
            keychain: Some(path),
        }
    }

    /// The keychain path to pin on every call.
    fn keychain_path(&self) -> Result<PathBuf> {
        match &self.keychain {
            Some(kc) => Ok(kc.clone()),
            None => paths::login_keychain(),
        }
    }

    /// `add-generic-password -U` one item, storing `payload` as the secret, through
    /// [`security_write::write_generic_password`]'s one channel decision. A payload
    /// whose line is one well-formed `security -i` read rides stdin, so it never
    /// reaches this process's argv (issue #39). This matters most for the
    /// `oauthAccount` half, whose hex carries the account's email: the previously
    /// accepted argv exposure (wider than #2's opaque-token case) is closed for it
    /// while that half's line stays one read, which its size makes the expected case
    /// though nothing enforces it. The exception is any payload whose line is not one
    /// well-formed read — a credential carrying `mcpOAuth` tokens, or a line with an
    /// interior newline or a NUL — which goes on argv as `-X` hex rather than being
    /// stored truncated (ADR-0040).
    async fn add_item(
        &self,
        service: &str,
        acct: &str,
        keychain: &Path,
        payload: &[u8],
    ) -> Result<()> {
        let status = security_write::write_generic_password(
            OsStr::new(service),
            OsStr::new(acct),
            keychain,
            payload,
        )
        .await?;
        if status.success() {
            Ok(())
        } else {
            Err(stash_error("stash write", status.code().unwrap_or(-1)))
        }
    }

    /// `find-generic-password -w` one item, returning its stored value bytes (the
    /// single trailing newline `-w` appends stripped). Callers that hex-encoded on
    /// write must hex-decode this; the credential half is stored raw and used
    /// as-is. On failure the (possibly secret-bearing) stdout is zeroized before a
    /// typed error is returned, mirroring [`crate::keychain`]'s read hygiene.
    async fn find_item(&self, service: &str, acct: &str, keychain: &Path) -> Result<Vec<u8>> {
        let output = Command::new(SECURITY)
            .args(read_item_args(service, acct, keychain))
            .stdin(Stdio::null())
            .output()
            .await?;
        if output.status.success() {
            Ok(strip_one_trailing_newline(output.stdout))
        } else {
            let mut stdout = output.stdout;
            stdout.zeroize();
            let code = output.status.code().unwrap_or(-1);
            // 44 == errSecItemNotFound: this half of the stash is absent, so the
            // stash is incomplete (or was never written).
            if code == 44 {
                Err(Error::StashIncomplete {
                    service: service.to_owned(),
                })
            } else {
                Err(stash_error("stash read", code))
            }
        }
    }

    /// `delete-generic-password` one item, tolerating an absent one. Unlike
    /// `add_item` there is no secret payload (service + acct are non-secret config
    /// values), so this is a plain argv call — no `security -i` / #39 concern. A
    /// `44` (`errSecItemNotFound`) is mapped to `Ok`: the post-condition "the item
    /// is gone" already holds, so deletes are idempotent. A locked-keychain code
    /// ([`security_write::is_locked_keychain_exit`]: `36` or `152`) maps to
    /// [`Error::KeychainLocked`] via [`stash_error`].
    async fn delete_item(&self, service: &str, acct: &str, keychain: &Path) -> Result<()> {
        let output = Command::new(SECURITY)
            .args(delete_item_args(service, acct, keychain))
            .stdin(Stdio::null())
            .output()
            .await?;
        if output.status.success() {
            return Ok(());
        }
        let code = output.status.code().unwrap_or(-1);
        if code == 44 {
            Ok(()) // already absent → idempotent success
        } else {
            Err(stash_error("stash delete", code))
        }
    }
}

impl AccountStash for RealAccountStash {
    async fn write(&self, service: &str, account: &StashedAccount) -> Result<()> {
        let keychain = self.keychain_path()?;
        // Credential first, then identity. The roster entry is written by
        // `capture` only after this returns, so a crash mid-write never leaves a
        // roster pointing at a half-stash for a *new* account; a refresh is
        // simply re-runnable.
        //
        // The credential blob is printable ASCII (Claude OAuth JSON) so it is
        // stored raw — byte-identical to the canonical item. The oauthAccount can
        // be non-ASCII, so it is hex-encoded to keep the stored secret pure-ASCII
        // (see the module doc on `security -w`'s text-vs-hex rendering).
        self.add_item(
            service,
            ACCT_CREDENTIAL,
            &keychain,
            account.credential.expose(),
        )
        .await?;
        self.add_item(
            service,
            ACCT_OAUTH,
            &keychain,
            crate::hex::encode(account.oauth_account.raw_json()).as_bytes(),
        )
        .await?;
        Ok(())
    }

    async fn read(&self, service: &str) -> Result<StashedAccount> {
        let keychain = self.keychain_path()?;
        let credential =
            Credential::new(self.find_item(service, ACCT_CREDENTIAL, &keychain).await?);
        let oauth_hex = self.find_item(service, ACCT_OAUTH, &keychain).await?;
        // We always write valid hex, so a decode failure means the stored item was
        // truncated or tampered with — treat that as an unusable stash.
        let oauth_bytes = crate::hex::decode(&oauth_hex).ok_or_else(|| Error::StashIncomplete {
            service: service.to_owned(),
        })?;
        let oauth_account = OauthAccount::from_object_bytes(&oauth_bytes)?;
        Ok(StashedAccount {
            credential,
            oauth_account,
        })
    }

    async fn delete(&self, service: &str) -> Result<()> {
        let keychain = self.keychain_path()?;
        // Delete both halves. A missing half is tolerated (`delete_item` maps
        // not-found to Ok), so a partially-written stash still deletes cleanly and
        // the operation is safe to re-run.
        self.delete_item(service, ACCT_CREDENTIAL, &keychain)
            .await?;
        self.delete_item(service, ACCT_OAUTH, &keychain).await?;
        Ok(())
    }
}

/// `find-generic-password` arguments (after the program name): read the secret of
/// `(service, acct)`, pinning the keychain path.
fn read_item_args(service: &str, acct: &str, keychain: &Path) -> Vec<OsString> {
    vec![
        "find-generic-password".into(),
        "-w".into(),
        "-s".into(),
        service.into(),
        "-a".into(),
        acct.into(),
        keychain.as_os_str().to_owned(),
    ]
}

/// `delete-generic-password` arguments (after the program name): delete the item
/// `(service, acct)`, pinning the keychain path. No `-w` / payload — delete needs
/// only the non-secret identifiers (issue #13 account removal).
fn delete_item_args(service: &str, acct: &str, keychain: &Path) -> Vec<OsString> {
    vec![
        "delete-generic-password".into(),
        "-s".into(),
        service.into(),
        "-a".into(),
        acct.into(),
        keychain.as_os_str().to_owned(),
    ]
}

/// Strip the single trailing newline `find-generic-password -w` appends, so a
/// write→read round-trip returns the stored bytes exactly. Only one is removed:
/// a newline that is genuinely part of the stored payload is preserved.
fn strip_one_trailing_newline(mut bytes: Vec<u8>) -> Vec<u8> {
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    bytes
}

/// Map a non-zero `security` exit `code` to a typed error. A locked-keychain code
/// ([`security_write::is_locked_keychain_exit`], which records the set and its
/// measurement) is [`Error::KeychainLocked`]. Other codes are surfaced generically.
/// (`44`/not-found is handled at the call site, where the stash service name is in scope
/// for [`Error::StashIncomplete`].)
fn stash_error(op: &'static str, code: i32) -> Error {
    match code {
        c if security_write::is_locked_keychain_exit(c) => Error::KeychainLocked { op },
        _ => Error::Keychain { op, code },
    }
}

/// Where a [`FakeAccountStash`] write meets a locked keychain, if anywhere. The real
/// stash writes two items in order, the credential half then the `oauthAccount` half
/// ([`RealAccountStash`]'s `write`), and a lock can land at either.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FakeStashWriteLock {
    /// No lock: every write succeeds.
    Open,
    /// The credential half's write meets the lock, so nothing is written.
    AtCredentialHalf,
    /// The credential half is written, and the `oauthAccount` half's write meets the lock.
    AtOauthAccountHalf,
}

/// In-memory stash for hermetic tests of `capture`'s wiring.
#[cfg(test)]
pub(crate) struct FakeAccountStash {
    items: RefCell<HashMap<String, StashedAccount>>,
    /// Services holding a credential half with no `oauthAccount` half: what a lock at
    /// [`FakeStashWriteLock::AtOauthAccountHalf`] leaves for a service never stashed
    /// before. [`read`](AccountStash::read) reports them as [`Error::StashIncomplete`], as
    /// the real stash does when one half is absent.
    credential_only: RefCell<HashMap<String, Credential>>,
    write_lock: std::cell::Cell<FakeStashWriteLock>,
}

#[cfg(test)]
impl FakeAccountStash {
    pub(crate) fn empty() -> Self {
        Self {
            items: RefCell::new(HashMap::new()),
            credential_only: RefCell::new(HashMap::new()),
            write_lock: std::cell::Cell::new(FakeStashWriteLock::Open),
        }
    }

    /// Simulate a write meeting a locked keychain at `lock`, for every later write until
    /// it is set back to [`FakeStashWriteLock::Open`]. Reads and deletes are unaffected.
    pub(crate) fn set_write_lock(&self, lock: FakeStashWriteLock) {
        self.write_lock.set(lock);
    }

    /// Whether `service` holds a credential half, with or without its `oauthAccount` half.
    pub(crate) fn holds_credential_half(&self, service: &str) -> bool {
        self.items.borrow().contains_key(service)
            || self.credential_only.borrow().contains_key(service)
    }

    /// How many distinct stash services have been written.
    pub(crate) fn len(&self) -> usize {
        self.items.borrow().len()
    }

    /// Whether `service` has been stashed.
    pub(crate) fn contains(&self, service: &str) -> bool {
        self.items.borrow().contains_key(service)
    }
}

#[cfg(test)]
impl AccountStash for FakeAccountStash {
    async fn write(&self, service: &str, account: &StashedAccount) -> Result<()> {
        let locked = Error::KeychainLocked { op: "stash write" };
        match self.write_lock.get() {
            FakeStashWriteLock::Open => {}
            FakeStashWriteLock::AtCredentialHalf => return Err(locked),
            FakeStashWriteLock::AtOauthAccountHalf => {
                // The credential half lands in place (`-U`); an existing `oauthAccount`
                // half stays as it was, and a new service is left with no such half.
                let mut items = self.items.borrow_mut();
                match items.get_mut(service) {
                    Some(existing) => existing.credential = account.credential.clone(),
                    None => {
                        self.credential_only
                            .borrow_mut()
                            .insert(service.to_owned(), account.credential.clone());
                    }
                }
                return Err(locked);
            }
        }
        self.credential_only.borrow_mut().remove(service);
        self.items
            .borrow_mut()
            .insert(service.to_owned(), account.clone());
        Ok(())
    }

    async fn read(&self, service: &str) -> Result<StashedAccount> {
        self.items
            .borrow()
            .get(service)
            .cloned()
            .ok_or(Error::StashIncomplete {
                service: service.to_owned(),
            })
    }

    async fn delete(&self, service: &str) -> Result<()> {
        // Idempotent: removing an absent service is a no-op success.
        self.items.borrow_mut().remove(service);
        self.credential_only.borrow_mut().remove(service);
        Ok(())
    }
}

#[cfg(test)]
#[path = "stash_formulate_tests.rs"]
mod formulate_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_args_pin_service_acct_and_keychain() {
        let kc = Path::new("/tmp/login.keychain-db");
        assert_eq!(
            read_item_args(
                "Sessiometer/22222222-2222-2222-2222-222222222222",
                ACCT_OAUTH,
                kc
            ),
            vec![
                OsString::from("find-generic-password"),
                OsString::from("-w"),
                OsString::from("-s"),
                OsString::from("Sessiometer/22222222-2222-2222-2222-222222222222"),
                OsString::from("-a"),
                OsString::from("oauthAccount"),
                kc.as_os_str().to_owned(),
            ]
        );
    }

    #[test]
    fn delete_args_pin_service_acct_and_keychain_without_payload() {
        let kc = Path::new("/tmp/login.keychain-db");
        // No `-w` and no payload — delete needs only the non-secret identifiers,
        // so (unlike write) there is nothing to keep off argv.
        assert_eq!(
            delete_item_args(
                "Sessiometer/33333333-3333-3333-3333-333333333333",
                ACCT_CREDENTIAL,
                kc
            ),
            vec![
                OsString::from("delete-generic-password"),
                OsString::from("-s"),
                OsString::from("Sessiometer/33333333-3333-3333-3333-333333333333"),
                OsString::from("-a"),
                OsString::from("credential"),
                kc.as_os_str().to_owned(),
            ]
        );
    }

    #[test]
    fn strip_one_trailing_newline_removes_exactly_one() {
        assert_eq!(strip_one_trailing_newline(b"abc\n".to_vec()), b"abc");
        assert_eq!(strip_one_trailing_newline(b"abc".to_vec()), b"abc");
        assert_eq!(strip_one_trailing_newline(b"abc\n\n".to_vec()), b"abc\n");
    }

    #[test]
    fn stash_error_classifies_lock_and_other() {
        assert!(matches!(
            stash_error("stash write", 36),
            Error::KeychainLocked { op: "stash write" }
        ));
        assert!(matches!(
            stash_error("stash read", 1),
            Error::Keychain {
                op: "stash read",
                code: 1
            }
        ));
    }

    #[tokio::test]
    async fn fake_stash_round_trips_and_reports_absent() {
        let stash = FakeAccountStash::empty();
        let account = StashedAccount {
            credential: Credential::new(b"raw-token".to_vec()),
            oauth_account: OauthAccount::from_object_bytes(br#"{"accountUuid":"u-1"}"#).unwrap(),
        };
        stash
            .write("Sessiometer/11111111-1111-1111-1111-111111111111", &account)
            .await
            .unwrap();
        assert!(stash.contains("Sessiometer/11111111-1111-1111-1111-111111111111"));

        let got = stash
            .read("Sessiometer/11111111-1111-1111-1111-111111111111")
            .await
            .unwrap();
        assert_eq!(got.credential.expose(), b"raw-token");
        assert_eq!(got.oauth_account.account_uuid(), "u-1");

        assert!(matches!(
            stash
                .read("Sessiometer/99999999-9999-9999-9999-999999999999")
                .await,
            Err(Error::StashIncomplete { .. })
        ));
    }

    #[tokio::test]
    async fn fake_delete_removes_and_is_idempotent() {
        let stash = FakeAccountStash::empty();
        let service = "Sessiometer/11111111-1111-1111-1111-111111111111";
        let account = StashedAccount {
            credential: Credential::new(b"raw-token".to_vec()),
            oauth_account: OauthAccount::from_object_bytes(br#"{"accountUuid":"u-1"}"#).unwrap(),
        };
        stash.write(service, &account).await.unwrap();
        assert!(stash.contains(service));

        // Delete removes the stash, and reads now report it absent.
        stash.delete(service).await.unwrap();
        assert!(!stash.contains(service));
        assert!(matches!(
            stash.read(service).await,
            Err(Error::StashIncomplete { .. })
        ));

        // Deleting an already-absent service is a no-op success (idempotent).
        stash.delete(service).await.unwrap();
    }

    /// Drives the real `security` CLI end-to-end against a throwaway keychain
    /// (created, used, and deleted here) — never the login keychain. macOS-only:
    /// `/usr/bin/security` is the system under test.
    ///
    /// One residual: issue #1695's frozen contributor test
    /// `a_credential_too_long_for_one_interactive_read_is_stashed_whole` writes a credential of
    /// over 5000 bytes with no planner check before the write
    /// (`security_write::test_support::assert_planned_channel`, which the boundary tests in
    /// `src/stash_formulate_tests.rs` run first). A planner that regressed to sending long
    /// lines to `-i` would send that credential's line there, where the split stores a
    /// truncated prefix of the secret in the default keychain (the `≥ 4098` row of ADR-0040
    /// § Context). A raised `INTERACTIVE_LINE_MAX` would do the same only once the constant
    /// reaches that line's own length. So a tree whose planner or bound has moved runs this
    /// module only under a sandboxed `HOME` whose default keychain is a throwaway, never under
    /// the user's own.
    #[cfg(target_os = "macos")]
    mod real_cli {
        use super::*;
        use std::process::Command as StdCommand;

        fn fresh_keychain() -> (tempfile::TempDir, PathBuf) {
            let dir = tempfile::tempdir().unwrap();
            let kc = dir.path().join("test.keychain-db");
            assert!(StdCommand::new(SECURITY)
                .args(["create-keychain", "-p", ""])
                .arg(&kc)
                .status()
                .expect("spawn create-keychain")
                .success());
            assert!(StdCommand::new(SECURITY)
                .args(["unlock-keychain", "-p", ""])
                .arg(&kc)
                .status()
                .expect("spawn unlock-keychain")
                .success());
            (dir, kc)
        }

        fn delete(kc: &Path) {
            let _ = StdCommand::new(SECURITY)
                .arg("delete-keychain")
                .arg(kc)
                .status();
        }

        #[tokio::test]
        async fn write_then_read_round_trips_both_halves_and_refresh_is_idempotent() {
            let (_dir, kc) = fresh_keychain();
            let stash = RealAccountStash::for_keychain(kc.clone());
            let service = "Sessiometer/11111111-1111-1111-1111-111111111111";

            // Credential: printable JSON, stored raw (like the real canonical
            // blob #2 reads). oauthAccount: deliberately NON-ASCII (accented +
            // Cyrillic displayName) — the case where `find-generic-password -w`
            // renders a raw secret as hex and breaks a naive round-trip; the
            // hex-encoding of the oauth half must make it byte-exact regardless.
            let blob = br#"{"claudeAiOauth":{"accessToken":"sk-ant-oat-EXAMPLE","refreshToken":"sk-ant-ort-EXAMPLE"}}"#;
            let oauth_json = "{\"accountUuid\":\"11111111-1111-1111-1111-111111111111\",\
                 \"displayName\":\"Cafe\u{301} \u{41e}\u{43b}\u{435}\u{43a}\u{441}i\u{439}\"}";
            let account = StashedAccount {
                credential: Credential::new(blob.to_vec()),
                oauth_account: OauthAccount::from_object_bytes(oauth_json.as_bytes()).unwrap(),
            };
            let oauth_raw = account.oauth_account.raw_json().to_vec();
            stash.write(service, &account).await.expect("write stash");

            let got = stash.read(service).await.expect("read stash");
            assert_eq!(got.credential.expose(), blob);
            assert_eq!(
                got.oauth_account.account_uuid(),
                "11111111-1111-1111-1111-111111111111"
            );
            // The non-ASCII identity block survives byte-exact (what #6 restores).
            assert_eq!(got.oauth_account.raw_json(), oauth_raw.as_slice());

            // Re-stash a fresh credential under the same service: `-U` updates in
            // place (idempotent refresh), and a single read still resolves it —
            // proving no duplicate item was created.
            let refreshed = StashedAccount {
                credential: Credential::new(b"rotated-token".to_vec()),
                oauth_account: account.oauth_account.clone(),
            };
            stash
                .write(service, &refreshed)
                .await
                .expect("refresh stash");
            let reread = stash.read(service).await.expect("re-read stash");
            assert_eq!(reread.credential.expose(), b"rotated-token");

            delete(&kc);
        }

        #[tokio::test]
        async fn a_credential_too_long_for_one_interactive_read_is_stashed_whole() {
            // The shape that broke `capture`: a credential carrying `mcpOAuth` tokens
            // beside `claudeAiOauth`, too long for one `security -i` read. It was
            // stashed as a truncated, invalid-JSON prefix and the write exited 1.
            let (_dir, kc) = fresh_keychain();
            let stash = RealAccountStash::for_keychain(kc.clone());
            let service = "Sessiometer/11111111-1111-1111-1111-111111111111";
            let blob = format!(
                r#"{{"claudeAiOauth":{{"accessToken":"a\"b\\c"}},"mcpOAuth":{{"t":"{}"}}}}"#,
                "m".repeat(5000)
            )
            .into_bytes();
            let account = StashedAccount {
                credential: Credential::new(blob.clone()),
                oauth_account: OauthAccount::from_object_bytes(
                    br#"{"accountUuid":"11111111-1111-1111-1111-111111111111"}"#,
                )
                .unwrap(),
            };
            stash.write(service, &account).await.expect("write stash");

            let got = stash.read(service).await.expect("read stash");
            assert_eq!(got.credential.expose(), &blob[..]);
            assert_eq!(
                got.oauth_account.account_uuid(),
                "11111111-1111-1111-1111-111111111111"
            );
            delete(&kc);
        }

        #[tokio::test]
        async fn read_reports_incomplete_when_absent() {
            let (_dir, kc) = fresh_keychain();
            let stash = RealAccountStash::for_keychain(kc.clone());
            assert!(matches!(
                stash
                    .read("Sessiometer/00000000-0000-0000-0000-000000000000")
                    .await,
                Err(Error::StashIncomplete { .. })
            ));
            delete(&kc);
        }

        #[tokio::test]
        async fn delete_removes_both_halves_and_is_idempotent() {
            let (_dir, kc) = fresh_keychain();
            let stash = RealAccountStash::for_keychain(kc.clone());
            let service = "Sessiometer/33333333-3333-3333-3333-333333333333";
            let account = StashedAccount {
                credential: Credential::new(b"raw-token".to_vec()),
                oauth_account: OauthAccount::from_object_bytes(
                    br#"{"accountUuid":"33333333-3333-3333-3333-333333333333"}"#,
                )
                .unwrap(),
            };
            stash.write(service, &account).await.expect("write stash");
            stash.read(service).await.expect("stash present");

            // Delete drops both halves: a subsequent read reports the stash gone.
            stash.delete(service).await.expect("delete stash");
            assert!(matches!(
                stash.read(service).await,
                Err(Error::StashIncomplete { .. })
            ));

            // Re-deleting an already-absent stash succeeds (each half's not-found
            // maps to Ok) — removal is safe to re-run.
            stash.delete(service).await.expect("idempotent re-delete");
            delete(&kc);
        }

        #[tokio::test]
        async fn write_round_trips_a_credential_with_shell_metacharacters() {
            // This short credential's line is one `security -i` read, so it goes raw on stdin,
            // off argv; prove the escaping carries spaces, double quotes, backslashes, and
            // `$`/backticks/`;`/`|`/`&` byte-exact (issue #39). A credential whose line is not
            // one read goes on argv as `-X` hex instead (ADR-0040). The oauthAccount half is
            // pure-ASCII hex, trivially tokenizer-safe.
            let (_dir, kc) = fresh_keychain();
            let stash = RealAccountStash::for_keychain(kc.clone());
            let service = "Sessiometer/22222222-2222-2222-2222-222222222222";
            let blob = br#"{"accessToken":"a b \" c \\ d","x":"$y `z` ;|&"}"#;
            let account = StashedAccount {
                credential: Credential::new(blob.to_vec()),
                oauth_account: OauthAccount::from_object_bytes(
                    br#"{"accountUuid":"22222222-2222-2222-2222-222222222222"}"#,
                )
                .unwrap(),
            };
            stash.write(service, &account).await.expect("write stash");
            let got = stash.read(service).await.expect("read stash");
            assert_eq!(got.credential.expose(), blob);
            delete(&kc);
        }
    }
}
