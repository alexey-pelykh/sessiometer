// Copyright (c) 2026 Oleksii PELYKH
// SPDX-License-Identifier: MIT

//! Boundary tests for the stash write (issue #1695, PR #1696, ADR-0040).
//! They were written by a separate author before the change they grade was built, so
//! edit one only when the rule it pins changes (ADR-0040), never to make a build pass.
//!
//! A child of [`crate::stash`], so it reaches both stash accounts and the pinned-keychain
//! constructor. Every real-CLI test creates, uses and deletes its own throwaway keychain
//! under a temporary directory; none touches the login or the default keychain. Each one
//! that writes a 4095-byte `security -i` line first checks that this host reads such a
//! line whole ([`test_support::assert_the_host_reads_a_4095_byte_interactive_line_whole`]),
//! so a host with a shorter read bound fails the test before a fragment could run with no
//! keychain argument.

use std::ffi::OsStr;
use std::path::Path;

use super::*;
use crate::security_write::test_support;

const SERVICE: &str = "Sessiometer/11111111-1111-1111-1111-111111111111";

// --- the 4095/4096-byte routing boundary: planner half --------------------------------

#[test]
fn the_stash_credential_write_routes_at_the_line_limit() {
    test_support::assert_routes_at_the_interactive_line_limit(
        OsStr::new(SERVICE),
        OsStr::new(ACCT_CREDENTIAL),
        Path::new("/Users/someone/Library/Keychains/login.keychain-db"),
    );
}

#[test]
fn the_stash_oauth_account_write_routes_at_the_line_limit() {
    test_support::assert_routes_at_the_interactive_line_limit(
        OsStr::new(SERVICE),
        OsStr::new(ACCT_OAUTH),
        Path::new("/Users/someone/Library/Keychains/login.keychain-db"),
    );
}

// --- a locked keychain's write exit maps to KeychainLocked: pure half ----------------

/// A locked-keychain write was observed to exit 152 on both channels (measured
/// 2026-11-12, macOS 27 / Darwin 27.0.0, password-protected throwaway keychain); 36 is
/// the code the mapping already carried.
#[test]
fn a_locked_keychain_stash_write_exit_maps_to_keychain_locked() {
    for code in [36, 152] {
        assert!(
            matches!(
                stash_error("stash write", code),
                Error::KeychainLocked { op: "stash write" }
            ),
            "exit {code} must map to KeychainLocked"
        );
    }
}

#[cfg(target_os = "macos")]
mod real_cli {
    use super::*;
    use crate::security_write::{take_last_write_channel, take_write_channels, WriteChannel};
    use std::time::Duration;

    /// An open throwaway keychain, deleted when the guard drops on any exit of the test.
    fn fresh_keychain() -> test_support::ThrowawayKeychain {
        test_support::ThrowawayKeychain::create("test", "")
    }

    fn account(credential: Vec<u8>) -> StashedAccount {
        StashedAccount {
            credential: Credential::new(credential),
            oauth_account: OauthAccount::from_object_bytes(
                br#"{"accountUuid":"11111111-1111-1111-1111-111111111111"}"#,
            )
            .unwrap(),
        }
    }

    // --- the live argv check at a 4095-byte line -------------------------------------

    /// The stash credential write at the line limit: a 4095-byte
    /// `security -i` line keeps the secret and its hex out of the live process argv.
    ///
    /// Covers the stdin branch only: a line past 4095 bytes goes on argv as `-X` hex by
    /// design (ADR-0040), so this test asserts nothing about that branch.
    #[test]
    fn the_stash_credential_never_appears_in_the_process_argv_at_a_4095_byte_line() {
        let guard = fresh_keychain();
        let kc = guard.path().to_path_buf();
        test_support::assert_a_4095_byte_line_write_keeps_the_secret_off_the_live_argv(
            OsStr::new(SERVICE),
            OsStr::new(ACCT_CREDENTIAL),
            &kc,
        );
    }

    /// As above, for the `oauthAccount` half. Covers the stdin branch only.
    #[test]
    fn the_stash_oauth_account_never_appears_in_the_process_argv_at_a_4095_byte_line() {
        let guard = fresh_keychain();
        let kc = guard.path().to_path_buf();
        test_support::assert_a_4095_byte_line_write_keeps_the_secret_off_the_live_argv(
            OsStr::new(SERVICE),
            OsStr::new(ACCT_OAUTH),
            &kc,
        );
    }

    /// A credential whose stash line is exactly 4095 bytes (the `-i` channel), then 4096
    /// and far past it (the argv channel), is stashed whole through [`RealAccountStash`]
    /// and read back byte-exact, and each later write updates the item in place. A
    /// 4096-byte line alone cannot fail on the unfixed all-`-i` path, which stores it whole
    /// and exits 0 (issue #1695's measured table); 12285 bytes is past 4098 bytes, the
    /// length at which that path was measured to store nothing in the pinned keychain and
    /// exit 1, the write landing in the default keychain.
    ///
    /// Each leg also asserts the runners the stash write itself started, through the
    /// test-only write-channel record. The planner check before the leg asks `plan_write`
    /// about the test's own strings, so only this record shows what the stash ran.
    #[tokio::test]
    async fn a_credential_on_both_sides_of_the_interactive_line_limit_is_stashed_whole() {
        let guard = fresh_keychain();
        let kc = guard.path().to_path_buf();
        let stash = RealAccountStash::for_keychain(kc.clone());

        // Before the 4095-byte leg writes on `security -i`: a host that splits such a
        // line fails here, not in the default keychain.
        test_support::assert_the_host_reads_a_4095_byte_interactive_line_whole();
        // Literal lengths, never read off `INTERACTIVE_LINE_MAX`: the round trip must hold
        // at the measured bound whatever value the constant carries.
        for line_len in [4095, 4096, 12285] {
            let blob = test_support::sized_payload(
                OsStr::new(SERVICE),
                OsStr::new(ACCT_CREDENTIAL),
                &kc,
                line_len,
            );
            test_support::assert_planned_channel(
                OsStr::new(SERVICE),
                OsStr::new(ACCT_CREDENTIAL),
                &kc,
                &blob,
                line_len > 4095,
            );
            let planned = if line_len > 4095 {
                WriteChannel::ArgvHex
            } else {
                WriteChannel::Interactive
            };
            let _ = take_write_channels();
            stash
                .write(SERVICE, &account(blob.clone()))
                .await
                .unwrap_or_else(|e| panic!("stash a {line_len}-byte line: {e}"));
            // The runners the stash write itself started, in order: the credential half on
            // its planned channel, then the short hex `oauthAccount` half on `security -i`.
            assert_eq!(
                take_write_channels(),
                [planned, WriteChannel::Interactive],
                "stashing a {line_len}-byte credential line must start the {planned:?} runner, \
                 then the `-i` runner for the `oauthAccount` half"
            );
            let got = stash.read(SERVICE).await.expect("read the stash back");
            assert_eq!(got.credential.expose(), &blob[..], "{line_len}-byte line");
        }
    }

    // --- a locked keychain's write exit maps to KeychainLocked: live half -------------

    /// An over-limit stash write (the argv channel) to a LOCKED throwaway keychain
    /// surfaces [`Error::KeychainLocked`] and writes nothing.
    ///
    /// The keychain carries a real password, because an empty-password keychain
    /// auto-unlocks on first use. The timeout fails the test rather than wedging the suite
    /// if `security` ever raises a GUI prompt instead of exiting. When it fires it drops
    /// the write, whose `kill_on_drop` spawn ends the waiting `security`, and the
    /// [`test_support::ThrowawayKeychain`] guard deletes the keychain on that exit as on
    /// every other.
    ///
    /// Ignored by default: its outcome depends on the session, not on the code. From a
    /// session that cannot raise an unlock prompt `security` exits 36 or 152 at once and the
    /// test passes. Which sessions those are is unmeasured: the locked writes that exited at
    /// once, one per channel, did not record their session (`build/version-compat.md`
    /// § Issue #1695), and a locked console, an SSH login and a headless runner are each
    /// expected to be one, none of them probed. At an unlocked console `security` waits on
    /// the prompt instead, so the test would fail after its timeout having pinned nothing.
    /// Run it from the first kind of session with
    /// `cargo test -- --ignored _to_a_locked_keychain_is_keychain_locked`.
    #[ignore = "needs a session that cannot raise a keychain unlock prompt; see the doc"]
    #[tokio::test]
    async fn an_over_limit_stash_write_to_a_locked_keychain_is_keychain_locked() {
        const PASSWORD: &str = "sessiometer-1695-locked";
        let guard = test_support::ThrowawayKeychain::create("locked", PASSWORD);
        let kc = guard.path().to_path_buf();
        guard.lock();

        let stash = RealAccountStash::for_keychain(kc.clone());
        let blob = test_support::sized_payload(
            OsStr::new(SERVICE),
            OsStr::new(ACCT_CREDENTIAL),
            &kc,
            12285,
        );
        test_support::assert_planned_channel(
            OsStr::new(SERVICE),
            OsStr::new(ACCT_CREDENTIAL),
            &kc,
            &blob,
            true,
        );
        let _ = take_last_write_channel();
        let result = tokio::time::timeout(
            Duration::from_secs(30),
            stash.write(SERVICE, &account(blob)),
        )
        .await
        .expect("the locked write returned without waiting on a prompt");
        assert!(
            matches!(result, Err(Error::KeychainLocked { .. })),
            "a locked keychain must surface KeychainLocked, got {result:?}"
        );
        // The credential half failed: its argv write was the last one started. Had it
        // succeeded, the `oauthAccount` half would have run after it on `security -i` and
        // left that record instead; the `?` after the credential half stops before it.
        assert_eq!(
            take_last_write_channel(),
            Some(WriteChannel::ArgvHex),
            "the lock must have been met by the credential half's argv write"
        );

        // Unlocked again, nothing was stashed: the failed write left no item.
        guard.unlock(PASSWORD);
        assert!(
            matches!(
                stash.find_item(SERVICE, ACCT_CREDENTIAL, &kc).await,
                Err(Error::StashIncomplete { .. })
            ),
            "the credential half must be absent after the locked write"
        );
        assert!(matches!(
            stash.read(SERVICE).await,
            Err(Error::StashIncomplete { .. })
        ));
    }
}
