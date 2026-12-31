// Copyright (c) 2026 Oleksii PELYKH
// SPDX-License-Identifier: MIT

//! Boundary tests for the canonical write and the isolated-refresh seed (issue #1695,
//! PR #1696, ADR-0040).
//! They were written by a separate author before the change they grade was built, so
//! edit one only when the rule it pins changes (ADR-0040), never to make a build pass.
//!
//! A child of [`crate::keychain`], so it reaches the pinned-keychain constructors and the
//! service derivations. Every real-CLI test creates, uses and deletes its own throwaway
//! keychain under a temporary directory; none touches the login or the default keychain.
//! Each one that writes a 4095-byte `security -i` line first checks that this host reads
//! such a line whole ([`test_support::assert_the_host_reads_a_4095_byte_interactive_line_whole`]),
//! so a host with a shorter read bound fails the test before a fragment could run with no
//! keychain argument.

use std::ffi::OsStr;
use std::path::Path;

use super::*;
use crate::security_write::test_support;

/// An arbitrary isolated `CLAUDE_CONFIG_DIR`, for the config-dir-suffixed service form.
const ISOLATED_CONFIG_DIR: &str = "/tmp/sessiometer-1695-isolated";
const CANONICAL_ACCT: &str = "sessiometer-1695-acct";
const ISOLATED_ACCT: &str = "sessiometer-1695-iso-acct";

fn suffixed_service() -> String {
    service_for_config_dir(OsStr::new(ISOLATED_CONFIG_DIR)).expect("derive the suffixed service")
}

// --- the 4095/4096-byte routing boundary: planner half -------------------------------

#[test]
fn the_canonical_write_routes_at_the_line_limit_under_the_bare_service() {
    test_support::assert_routes_at_the_interactive_line_limit(
        OsStr::new(SERVICE_BASE),
        OsStr::new(CANONICAL_ACCT),
        Path::new("/Users/someone/Library/Keychains/login.keychain-db"),
    );
}

#[test]
fn the_canonical_write_routes_at_the_line_limit_under_the_config_dir_suffixed_service() {
    let service = suffixed_service();
    assert_ne!(service, SERVICE_BASE);
    test_support::assert_routes_at_the_interactive_line_limit(
        OsStr::new(&service),
        OsStr::new(CANONICAL_ACCT),
        Path::new("/Users/someone/Library/Keychains/login.keychain-db"),
    );
}

#[test]
fn the_isolated_refresh_seed_routes_at_the_line_limit() {
    let service = suffixed_service();
    test_support::assert_routes_at_the_interactive_line_limit(
        OsStr::new(&service),
        OsStr::new(ISOLATED_ACCT),
        Path::new("/Users/someone/Library/Keychains/login.keychain-db"),
    );
}

// --- a locked keychain's write exit maps to KeychainLocked: pure half ----------------

/// `security` exits with the low byte of the failing `OSStatus`. A write to a locked
/// keychain was observed to exit 152 (`-60008`, "Unable to obtain authorization for this
/// operation") on both the argv `-X` and the `-i` channel, measured 2026-11-12 on macOS
/// 27 (Darwin 27.0.0) against a password-protected throwaway keychain; 36
/// (`errSecInteractionNotAllowed`) is the code the mapping already carried.
#[test]
fn a_locked_keychain_write_exit_maps_to_keychain_locked() {
    for code in [36, 152] {
        assert!(
            matches!(
                keychain_error("write", code),
                Error::KeychainLocked { op: "write" }
            ),
            "exit {code} must map to KeychainLocked"
        );
    }
}

#[cfg(target_os = "macos")]
mod real_cli {
    use super::*;
    use crate::security_write::{take_last_write_channel, take_write_channels, WriteChannel};
    use std::ffi::OsString;
    use std::process::Command as StdCommand;
    use std::time::Duration;

    /// An open throwaway keychain, deleted when the guard drops on any exit of the test.
    fn fresh_keychain() -> test_support::ThrowawayKeychain {
        test_support::ThrowawayKeychain::create("test", "")
    }

    /// The runner a write of a `line_len`-byte `security -i` line must start: `-i` up to
    /// the literal 4095 bytes, argv `-X` past it.
    fn planned_channel(line_len: usize) -> WriteChannel {
        if line_len > 4095 {
            WriteChannel::ArgvHex
        } else {
            WriteChannel::Interactive
        }
    }

    // --- the live argv check at a 4095-byte line -------------------------------------

    /// Issue #39's acceptance at the line limit: a canonical write
    /// whose `security -i` line is exactly 4095 bytes keeps the secret and its hex out of
    /// the live process argv, under the bare service.
    ///
    /// Covers the stdin branch only: a line past 4095 bytes goes on argv as `-X` hex by
    /// design (ADR-0040), so this test asserts nothing about that branch.
    #[test]
    fn the_blob_never_appears_in_the_process_argv_at_a_4095_byte_line() {
        let guard = fresh_keychain();
        let kc = guard.path().to_path_buf();
        test_support::assert_a_4095_byte_line_write_keeps_the_secret_off_the_live_argv(
            OsStr::new(SERVICE_BASE),
            OsStr::new(CANONICAL_ACCT),
            &kc,
        );
    }

    /// As [`the_blob_never_appears_in_the_process_argv_at_a_4095_byte_line`], under the
    /// config-dir-suffixed canonical service. Covers the stdin branch only.
    #[test]
    fn the_blob_never_appears_in_the_process_argv_at_a_4095_byte_line_under_the_suffixed_service() {
        let guard = fresh_keychain();
        let kc = guard.path().to_path_buf();
        test_support::assert_a_4095_byte_line_write_keeps_the_secret_off_the_live_argv(
            OsStr::new(&suffixed_service()),
            OsStr::new(CANONICAL_ACCT),
            &kc,
        );
    }

    /// The isolated-refresh seed's identity: a 4095-byte line keeps
    /// the secret and its hex out of the live process argv. Covers the stdin branch only.
    #[test]
    fn the_seed_blob_never_appears_in_the_process_argv_at_a_4095_byte_line() {
        let guard = fresh_keychain();
        let kc = guard.path().to_path_buf();
        test_support::assert_a_4095_byte_line_write_keeps_the_secret_off_the_live_argv(
            OsStr::new(&suffixed_service()),
            OsStr::new(ISOLATED_ACCT),
            &kc,
        );
    }

    // --- the seed's own over-limit round trip ----------------------------------------

    /// The isolated-refresh seed had no over-limit test of its own. Seed a blob whose line
    /// is exactly 4095 bytes (the `-i` channel), then 4096 and far past it (the argv
    /// channel), through [`IsolatedKeychainItem::seed`], and read each back byte-exact.
    /// Each leg also asserts the runner the seed itself started, through the test-only
    /// write-channel record: exactly one, on the planned channel. The planner check before
    /// the leg asks `plan_write` about the test's own strings, so only this record shows
    /// what the seed ran.
    #[tokio::test]
    async fn the_seed_round_trips_a_blob_on_both_sides_of_the_interactive_line_limit() {
        let guard = fresh_keychain();
        let kc = guard.path().to_path_buf();
        let config_dir = OsStr::new(ISOLATED_CONFIG_DIR);
        let item = IsolatedKeychainItem::for_keychain(
            config_dir,
            OsString::from(ISOLATED_ACCT),
            kc.clone(),
        )
        .unwrap();
        let service = suffixed_service();

        // Before the 4095-byte leg writes on `security -i`: a host that splits such a
        // line fails here, not in the default keychain.
        test_support::assert_the_host_reads_a_4095_byte_interactive_line_whole();
        // Literal lengths, never read off `INTERACTIVE_LINE_MAX`: the round trip must hold
        // at the measured bound whatever value the constant carries.
        for line_len in [4095, 4096, 12285] {
            let blob = test_support::sized_payload(
                OsStr::new(&service),
                OsStr::new(ISOLATED_ACCT),
                &kc,
                line_len,
            );
            test_support::assert_planned_channel(
                OsStr::new(&service),
                OsStr::new(ISOLATED_ACCT),
                &kc,
                &blob,
                line_len > 4095,
            );
            let planned = planned_channel(line_len);
            let _ = take_write_channels();
            item.seed(&blob)
                .await
                .unwrap_or_else(|e| panic!("seed a {line_len}-byte line: {e}"));
            assert_eq!(
                take_write_channels(),
                [planned],
                "seeding a {line_len}-byte line must start exactly the {planned:?} runner"
            );
            let got = item.read_back().await.expect("read the seeded item back");
            assert_eq!(got.expose(), &blob[..], "{line_len}-byte line");
        }
        item.delete().await.expect("delete the isolated item");
    }

    // --- the canonical write's over-limit round trip, with its runner -----------------

    /// The canonical write through [`RealCredentialStore::write`] at lines of exactly 4095
    /// bytes (the `-i` channel), 4096 and far past it (the argv channel). Each leg asserts
    /// the runner the write itself started, exactly one on the planned channel, through the
    /// test-only write-channel record, and reads the item back byte-exact. The contributor's
    /// `write_round_trips_a_blob_on_both_sides_of_the_interactive_line_limit` reads back
    /// only, and a read-back alone cannot tell the two channels apart.
    #[tokio::test]
    async fn the_canonical_write_starts_its_planned_runner_on_both_sides_of_the_interactive_line_limit(
    ) {
        let guard = fresh_keychain();
        let kc = guard.path().to_path_buf();
        // The store resolves its `acct` from the one item under its service, so seed one.
        assert!(StdCommand::new(SECURITY)
            .args([
                "add-generic-password",
                "-U",
                "-s",
                SERVICE_BASE,
                "-a",
                CANONICAL_ACCT,
                "-w",
                "seed-token",
            ])
            .arg(&kc)
            .status()
            .expect("spawn add-generic-password")
            .success());
        let store = RealCredentialStore::for_keychain(kc.clone());

        // Before the 4095-byte leg writes on `security -i`: a host that splits such a
        // line fails here, not in the default keychain.
        test_support::assert_the_host_reads_a_4095_byte_interactive_line_whole();
        // Literal lengths, never read off `INTERACTIVE_LINE_MAX`.
        for line_len in [4095, 4096, 12285] {
            let blob = test_support::sized_payload(
                OsStr::new(SERVICE_BASE),
                OsStr::new(CANONICAL_ACCT),
                &kc,
                line_len,
            );
            test_support::assert_planned_channel(
                OsStr::new(SERVICE_BASE),
                OsStr::new(CANONICAL_ACCT),
                &kc,
                &blob,
                line_len > 4095,
            );
            let planned = planned_channel(line_len);
            let _ = take_write_channels();
            store
                .write(&Credential::new(blob.clone()))
                .await
                .unwrap_or_else(|e| panic!("write a {line_len}-byte line: {e}"));
            assert_eq!(
                take_write_channels(),
                [planned],
                "a {line_len}-byte canonical write must start exactly the {planned:?} runner"
            );
            // A successful resolve also proves the write stayed in place (`-U`).
            let got = store.read().await.expect("read the item back");
            assert_eq!(got.expose(), &blob[..], "{line_len}-byte line");
        }
    }

    // --- a locked keychain's write exit maps to KeychainLocked: live half -------------

    /// An over-limit canonical write (the argv channel) to a LOCKED throwaway keychain
    /// surfaces [`Error::KeychainLocked`], and leaves the item as it was.
    ///
    /// The keychain carries a real password: an empty-password keychain auto-unlocks on
    /// first use, so `lock-keychain` would exit 0 and the write would succeed. The timeout
    /// fails the test rather than wedging the suite if `security` ever raises a GUI
    /// prompt instead of exiting. When it fires it drops the write, whose `kill_on_drop`
    /// spawn ends the waiting `security`, and the [`test_support::ThrowawayKeychain`]
    /// guard deletes the keychain on that exit as on every other.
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
    async fn an_over_limit_canonical_write_to_a_locked_keychain_is_keychain_locked() {
        const PASSWORD: &str = "sessiometer-1695-locked";
        let guard = test_support::ThrowawayKeychain::create("locked", PASSWORD);
        let kc = guard.path().to_path_buf();
        assert!(StdCommand::new(SECURITY)
            .args([
                "add-generic-password",
                "-U",
                "-s",
                SERVICE_BASE,
                "-a",
                CANONICAL_ACCT,
                "-w",
                "seed-token",
            ])
            .arg(&kc)
            .status()
            .expect("spawn add-generic-password")
            .success());
        guard.lock();

        let store = RealCredentialStore::for_keychain(kc.clone());
        let blob = test_support::sized_payload(
            OsStr::new(SERVICE_BASE),
            OsStr::new(CANONICAL_ACCT),
            &kc,
            12285,
        );
        test_support::assert_planned_channel(
            OsStr::new(SERVICE_BASE),
            OsStr::new(CANONICAL_ACCT),
            &kc,
            &blob,
            true,
        );
        let _ = take_last_write_channel();
        let result =
            tokio::time::timeout(Duration::from_secs(30), store.write(&Credential::new(blob)))
                .await
                .expect("the locked write returned without waiting on a prompt");
        assert!(
            matches!(result, Err(Error::KeychainLocked { op: "write" })),
            "a locked keychain must surface KeychainLocked from the write, got {result:?}"
        );
        // The lock was met by the argv write itself, not before it: the record exists only
        // when `run_argv_write` started.
        assert_eq!(
            take_last_write_channel(),
            Some(WriteChannel::ArgvHex),
            "the locked write must have run on the argv channel"
        );

        // Unlocked again, the item still holds the seed: the failed write changed nothing.
        guard.unlock(PASSWORD);
        let got = store.read().await.expect("read the item back");
        assert_eq!(got.expose(), b"seed-token");
    }
}
