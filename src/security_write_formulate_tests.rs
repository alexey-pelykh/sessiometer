// Copyright (c) 2026 Oleksii PELYKH
// SPDX-License-Identifier: MIT

//! Tests for the one write-channel decision of [`crate::security_write`] (issue #1695,
//! PR #1696, ADR-0040).
//! They were written by a separate author before the change they grade was built, so
//! edit one only when the rule it pins changes (ADR-0040), never to make a build pass.
//!
//! The planner is pure: `plan_write` composes the `security -i` line and chooses the
//! channel from it before any `security` process starts. These tests drive it directly,
//! so none of them spawns a process, except the one read-only live pin under `real_cli`,
//! which writes nothing, and the fault-seam tests under `injected_faults`, added after the
//! build, which start `security` only to create and delete their throwaway keychain. The
//! path guard is pinned on the planner alone:
//! [`write_generic_password`] plans before it spawns, so a refused plan starts nothing, and
//! a live probe of a refused path would, on a regression, start a real write. `security`
//! does not resolve a relative keychain name against the working directory, so a bare
//! `login.keychain-db` could name the user's own login keychain (see the module docs of
//! [`crate::security_write`]).
//!
//! Every boundary length below is a literal (`4094`, `4095`, `4096`, `4097`, `12285`),
//! never derived from [`INTERACTIVE_LINE_MAX`], so the tests pin the bound's value and not
//! only its shape: they fail whenever the constant is any value other than 4095.

use std::ffi::OsStr;
use std::path::Path;

use super::*;

const SERVICE: &str = "Sessiometer/11111111-1111-1111-1111-111111111111";
const ACCT: &str = "credential";
const KC: &str = "/tmp/login.keychain-db";

fn plan(service: &str, acct: &str, keychain: &str, payload: &[u8]) -> WritePlan {
    plan_write(
        OsStr::new(service),
        OsStr::new(acct),
        Path::new(keychain),
        payload,
    )
    .expect("plan a write")
}

/// A `z`-padded payload whose composed line for `(SERVICE, ACCT, KC)` is `line_len` bytes.
fn payload_for_line(line_len: usize) -> Vec<u8> {
    test_support::sized_payload(
        OsStr::new(SERVICE),
        OsStr::new(ACCT),
        Path::new(KC),
        line_len,
    )
}

// --- routing: only one well-formed `-i` line rides stdin -----------------------------

/// The bound's value, pinned directly: 4095 bytes is the measured `security -i` read
/// bound (issue #1695). A line of 4096 or 4097 bytes is split, and `security -i` can still
/// exit 0 there, so a bound in that window would hide the split rather than avoid it.
#[test]
fn the_interactive_line_bound_is_the_measured_4095_bytes() {
    assert_eq!(INTERACTIVE_LINE_MAX, 4095);
}

#[test]
fn a_4095_byte_line_with_only_its_trailing_newline_routes_to_interactive() {
    let payload = payload_for_line(4095);
    let p = plan(SERVICE, ACCT, KC, &payload);
    assert!(matches!(p, WritePlan::Interactive { .. }));
    let line = p.stdin_line().expect("interactive plan carries its line");
    assert_eq!(line.len(), 4095);
    assert_eq!(line.last(), Some(&b'\n'));
    assert_eq!(
        line.iter().filter(|&&b| b == b'\n').count(),
        1,
        "only the trailing newline"
    );
    assert!(!line.contains(&0));
}

#[test]
fn lines_of_4096_4097_and_three_times_4095_bytes_route_to_argv_hex() {
    for line_len in [4096, 4097, 12285] {
        let payload = payload_for_line(line_len);
        let p = plan(SERVICE, ACCT, KC, &payload);
        assert!(
            matches!(p, WritePlan::ArgvHex { .. }),
            "a {line_len}-byte line must route to argv -X"
        );
        assert!(p.stdin_line().is_none());
    }
}

/// `payload_for_line(line_len)` with its last `z` replaced by `"`. The `"` is escaped to
/// `\"` on the line, so the composed line is one byte longer than `line_len`.
fn payload_with_one_quote(line_len: usize) -> Vec<u8> {
    let mut payload = payload_for_line(line_len);
    let last_pad = payload
        .iter()
        .rposition(|&b| b == b'z')
        .expect("the payload carries `z` padding");
    payload[last_pad] = b'"';
    payload
}

/// The route rests on the escaped line, never on the raw payload. A `"` costs two bytes
/// on the line, so a payload padded to a 4095-byte line with one `z` turned into `"`
/// composes a 4096-byte line and routes to argv, and the same at 4094 composes a 4095-byte
/// line and routes to `-i`. A planner that measured the payload's raw length would send
/// the first to `-i`, where a longer escape-heavy line would split. Lengths are literals.
#[test]
fn an_escape_that_carries_the_line_past_4095_bytes_routes_to_argv_hex() {
    let over = payload_with_one_quote(4095);
    let p = plan(SERVICE, ACCT, KC, &over);
    assert!(
        matches!(p, WritePlan::ArgvHex { .. }),
        "a line escaped from 4095 to 4096 bytes must route to argv -X"
    );

    let fits = payload_with_one_quote(4094);
    let p = plan(SERVICE, ACCT, KC, &fits);
    assert!(
        matches!(p, WritePlan::Interactive { .. }),
        "a line escaped from 4094 to 4095 bytes must route to `security -i`"
    );
    assert_eq!(
        p.stdin_line()
            .expect("interactive plan carries its line")
            .len(),
        4095
    );
}

#[test]
fn an_interior_newline_in_the_payload_routes_to_argv_hex() {
    let p = plan(SERVICE, ACCT, KC, b"{\"a\":\"x\ny\"}");
    assert!(matches!(p, WritePlan::ArgvHex { .. }));
}

#[test]
fn a_nul_in_the_payload_routes_to_argv_hex() {
    let p = plan(SERVICE, ACCT, KC, b"{\"a\":\"x\0y\"}");
    assert!(matches!(p, WritePlan::ArgvHex { .. }));
}

#[test]
fn an_interior_newline_in_the_account_routes_to_argv_hex() {
    let p = plan(SERVICE, "cred\nential", KC, b"short-secret");
    assert!(matches!(p, WritePlan::ArgvHex { .. }));
}

#[test]
fn a_nul_in_the_account_routes_to_argv_hex() {
    let p = plan(SERVICE, "cred\0ential", KC, b"short-secret");
    assert!(matches!(p, WritePlan::ArgvHex { .. }));
}

#[test]
fn an_interior_newline_in_the_keychain_path_routes_to_argv_hex() {
    let p = plan(
        SERVICE,
        ACCT,
        "/tmp/a\nb/login.keychain-db",
        b"short-secret",
    );
    assert!(matches!(p, WritePlan::ArgvHex { .. }));
}

#[test]
fn a_nul_in_the_keychain_path_routes_to_argv_hex() {
    let p = plan(
        SERVICE,
        ACCT,
        "/tmp/a\0b/login.keychain-db",
        b"short-secret",
    );
    assert!(matches!(p, WritePlan::ArgvHex { .. }));
}

#[test]
fn one_interactive_read_is_at_most_4095_bytes_with_only_a_trailing_newline_and_no_nul() {
    let mut fits = vec![b'a'; 4094];
    fits.push(b'\n');
    assert_eq!(fits.len(), 4095);
    assert!(is_one_interactive_read(&fits));

    let mut too_long = vec![b'a'; 4095];
    too_long.push(b'\n');
    assert_eq!(too_long.len(), 4096);
    assert!(!is_one_interactive_read(&too_long));

    let mut masked = vec![b'a'; 4096];
    masked.push(b'\n');
    assert_eq!(masked.len(), 4097);
    assert!(!is_one_interactive_read(&masked));

    let mut interior_newline = fits.clone();
    interior_newline[10] = b'\n';
    assert!(!is_one_interactive_read(&interior_newline));

    let mut nul = fits.clone();
    nul[10] = 0;
    assert!(!is_one_interactive_read(&nul));
}

// --- the argv form, with no `-w` or `-p` on argv -------------------------------------

#[test]
fn the_write_tool_is_the_absolute_system_security() {
    assert_eq!(SECURITY, "/usr/bin/security");
}

#[test]
fn the_argv_plan_updates_in_place_pins_the_keychain_last_and_feeds_no_stdin() {
    let payload = payload_for_line(12285);
    let p = plan(SERVICE, ACCT, KC, &payload);
    assert!(matches!(p, WritePlan::ArgvHex { .. }));
    assert!(p.stdin_line().is_none(), "stdin is null on the argv write");
    let hex = crate::hex::encode(&payload);
    assert_eq!(
        p.argv(),
        [
            "add-generic-password",
            "-U",
            "-s",
            SERVICE,
            "-a",
            ACCT,
            "-X",
            hex.as_str(),
            KC,
        ]
        .map(OsStr::new)
    );
}

#[test]
fn the_argv_plan_never_carries_w_or_p() {
    for payload in [payload_for_line(4096), b"x\ny".to_vec(), b"x\0y".to_vec()] {
        let p = plan(SERVICE, ACCT, KC, &payload);
        assert!(matches!(p, WritePlan::ArgvHex { .. }));
        let argv = p.argv();
        assert!(
            !argv.contains(&OsStr::new("-w")),
            "argv carries -w: {argv:?}"
        );
        assert!(
            !argv.contains(&OsStr::new("-p")),
            "argv carries -p: {argv:?}"
        );
    }
}

#[test]
fn the_boundary_holds_for_a_stash_identity() {
    test_support::assert_routes_at_the_interactive_line_limit(
        OsStr::new(SERVICE),
        OsStr::new(ACCT),
        Path::new(KC),
    );
}

// --- an empty or relative keychain path is refused before any spawn ------------------

#[test]
fn an_empty_keychain_path_is_refused_before_any_spawn() {
    assert!(matches!(
        plan_write(
            OsStr::new(SERVICE),
            OsStr::new(ACCT),
            Path::new(""),
            b"short-secret"
        ),
        Err(Error::KeychainPathNotAbsolute(path)) if path.as_os_str().is_empty()
    ));
}

#[test]
fn a_relative_keychain_path_is_refused_before_any_spawn() {
    for relative in ["login.keychain-db", "Library/Keychains/login.keychain-db"] {
        assert!(
            matches!(
                plan_write(
                    OsStr::new(SERVICE),
                    OsStr::new(ACCT),
                    Path::new(relative),
                    b"short-secret"
                ),
                Err(Error::KeychainPathNotAbsolute(path)) if path == Path::new(relative)
            ),
            "{relative:?} must be refused as KeychainPathNotAbsolute"
        );
    }
}

// --- the `-i` line is byte-identical to the pre-change builders ----------------------

/// Today's `-i` line, byte for byte, through the move into this module. The expected
/// bytes are literals captured from the pre-change builders (`stash.rs`
/// `write_item_command_line` and `keychain.rs` `write_command_line` at `0b99e94`).
#[test]
fn the_interactive_line_is_byte_identical_to_the_pre_change_builders() {
    let stash = plan(SERVICE, ACCT, KC, br#"blob "x" \y"#);
    assert_eq!(
        stash.stdin_line().expect("fits one read"),
        b"add-generic-password -U -s \"Sessiometer/11111111-1111-1111-1111-111111111111\" -a \"credential\" -w \"blob \\\"x\\\" \\\\y\" \"/tmp/login.keychain-db\"\n"
    );

    let canonical = plan(
        "Claude Code-credentials",
        "alexey",
        "/Users/alexey/Library/Keychains/login.keychain-db",
        br#"{"t":"a b \" c \\ d $x `y` ;z |w &q"}"#,
    );
    assert_eq!(
        canonical.stdin_line().expect("fits one read"),
        concat!(
            r#"add-generic-password -U -s "Claude Code-credentials" -a "alexey" -w "{\"t\":\"a b \\\" c \\\\ d $x `y` ;z |w &q\"}" "/Users/alexey/Library/Keychains/login.keychain-db""#,
            "\n"
        )
        .as_bytes()
    );
}

// --- a `security` that cannot start is a typed keychain-write error ------------------

/// `E2BIG` is the argv channel's fail-closed path past `ARG_MAX`, so it names its size
/// cause; any other spawn failure names the write. The `-i` channel's argv carries no
/// secret, so even an `E2BIG` there names the write, never the size. Pure: no process is
/// spawned, because a live probe past `ARG_MAX` would, on a host with a larger limit,
/// start a real write.
#[test]
fn a_security_that_cannot_start_is_a_typed_keychain_write_error() {
    assert!(matches!(
        argv_spawn_error(std::io::Error::from(
            std::io::ErrorKind::ArgumentListTooLong
        )),
        Error::KeychainWriteTooLong
    ));
    // The errno the spawn actually returns: `E2BIG` is 7 on macOS and on Linux.
    #[cfg(unix)]
    assert!(matches!(
        argv_spawn_error(std::io::Error::from_raw_os_error(7)),
        Error::KeychainWriteTooLong
    ));
    assert!(matches!(
        argv_spawn_error(std::io::Error::from(std::io::ErrorKind::NotFound)),
        Error::KeychainWriteSpawn(e) if e.kind() == std::io::ErrorKind::NotFound
    ));
    assert!(matches!(
        interactive_spawn_error(std::io::Error::from(
            std::io::ErrorKind::ArgumentListTooLong
        )),
        Error::KeychainWriteSpawn(e) if e.kind() == std::io::ErrorKind::ArgumentListTooLong
    ));
    assert!(matches!(
        interactive_spawn_error(std::io::Error::from(std::io::ErrorKind::NotFound)),
        Error::KeychainWriteSpawn(e) if e.kind() == std::io::ErrorKind::NotFound
    ));
}

// --- the `-i` line is allocated once, at its exact length ----------------------------

/// The escaped secret is built in one allocation: a buffer that grew while it held a prefix
/// of the secret would leave an unwiped copy behind that `Zeroizing` cannot reach. A
/// `Vec<u8>` allocated with `with_capacity(n)` reports capacity `n`, and any growth past it
/// at least doubles that, so capacity equal to length shows the buffer never grew.
#[test]
fn the_interactive_line_is_allocated_once_at_its_exact_length() {
    let escapes = br#"\"\\"""#.repeat(700);
    let long = vec![b'x'; 3945];
    for payload in [&b""[..], &b"short-secret"[..], &escapes[..], &long[..]] {
        let line = interactive_line(
            OsStr::new(SERVICE),
            OsStr::new(ACCT),
            Path::new(KC),
            payload,
        )
        .expect("compose the line");
        assert_eq!(
            line.capacity(),
            line.len(),
            "the line buffer grew past its first allocation"
        );
    }
}

// --- a failing command on a 4095-byte line keeps its own exit: live half -------------

/// Drives the real `security -i`, read-only: `show-keychain-info` on a keychain path that
/// does not exist writes nothing and fails. macOS-only: `/usr/bin/security` is the system
/// under test.
#[cfg(target_os = "macos")]
mod real_cli {
    use super::*;
    use std::io::Write as _;

    /// `security -i`'s exit for one failing `show-keychain-info` line of exactly `line_len`
    /// bytes, trailing `\n` included, on a path inside `dir` that does not exist.
    fn failing_read_exit(dir: &Path, line_len: usize) -> Option<i32> {
        let prefix = b"show-keychain-info \"";
        let base = format!("{}/missing-", dir.display());
        let suffix = b".keychain-db\"\n";
        let pad = line_len - prefix.len() - base.len() - suffix.len();
        let mut line = prefix.to_vec();
        line.extend_from_slice(base.as_bytes());
        line.extend(std::iter::repeat_n(b'z', pad));
        line.extend_from_slice(suffix);
        assert_eq!(line.len(), line_len);

        let mut child = interactive_command().spawn().expect("spawn security -i");
        child
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(&line)
            .expect("feed the line");
        child
            .wait_with_output()
            .expect("reap security")
            .status
            .code()
    }

    /// A 4095-byte line reaches `security -i` as one command, so a failing command on it
    /// exits non-zero. Apple's read bound one or two bytes shorter would split this line
    /// with an empty second fragment, which exits 0 and masks the failure; a 4095-byte
    /// write would then still store whole and exit 0. The live 4095-byte tests this change
    /// added each run `test_support::assert_the_host_reads_a_4095_byte_interactive_line_whole`
    /// first, so they fail on any shrink. The contributor's canonical round trip,
    /// `crate::keychain`'s `write_round_trips_a_blob_on_both_sides_of_the_interactive_line_limit`,
    /// runs no such check and catches only a shrink of three bytes or more; this pin catches
    /// the rest.
    /// The 4096-byte half shows the instrument sees the masking: one byte past the bound,
    /// the same failing command reads as exit 0. Lengths are literals, as above.
    #[test]
    fn a_failing_command_on_a_4095_byte_interactive_line_keeps_its_own_exit() {
        let dir = tempfile::tempdir().unwrap();
        let at_bound = failing_read_exit(dir.path(), 4095);
        assert!(
            matches!(at_bound, Some(code) if code != 0),
            "a failing command on a 4095-byte line must exit non-zero, got {at_bound:?}"
        );
        assert_eq!(
            failing_read_exit(dir.path(), 4096),
            Some(0),
            "one byte past the bound, the empty second fragment's exit 0 masks the failure"
        );
    }
}

// --- added during review polish, after the build, not by the separate author above ----

/// The write runners driven through their test-only fault seam ([`inject_write_fault`]):
/// while a fault is armed, no runner starts a `security` process. Each test still names a
/// throwaway keychain, so a seam that failed to hold would write there and nowhere else.
/// macOS-only, like the write-channel record these tests read.
#[cfg(target_os = "macos")]
mod injected_faults {
    use super::*;

    /// `ENOENT`, a spawn failure that is not about size (2 on macOS and on Linux).
    const ENOENT: i32 = 2;
    /// `E2BIG`, the spawn failure past `ARG_MAX` (7 on macOS and on Linux).
    const E2BIG: i32 = 7;

    /// Never a retry (ADR-0040 § Decision, "Size and shape only"): a `security -i` write
    /// that fails, by a non-zero exit or by a spawn that fails, ends the write through
    /// [`write_generic_password`], and no argv runner follows it. A retry would show as an
    /// `ArgvHex` entry after the `Interactive` one in the write-channel record.
    #[tokio::test]
    async fn an_interactive_write_that_fails_is_never_retried_on_argv() {
        let guard = test_support::ThrowawayKeychain::create("no-retry", "");
        let (service, acct) = (OsStr::new(SERVICE), OsStr::new(ACCT));
        let payload = b"short-secret";
        assert!(
            matches!(
                plan_write(service, acct, guard.path(), payload).expect("plan the write"),
                WritePlan::Interactive { .. }
            ),
            "the write under test must be planned on `security -i`"
        );

        for fault in [
            InjectedWriteFault::Exit(1),
            InjectedWriteFault::Exit(152),
            InjectedWriteFault::Spawn(ENOENT),
        ] {
            let _ = take_write_channels();
            let armed = inject_write_fault(fault);
            let result = write_generic_password(service, acct, guard.path(), payload).await;
            drop(armed);
            match fault {
                InjectedWriteFault::Exit(code) => {
                    let status = result.unwrap_or_else(|e| {
                        panic!("{fault:?}: the write must return the exit status, got {e}")
                    });
                    assert_eq!(status.code(), Some(code), "{fault:?}");
                }
                InjectedWriteFault::Spawn(_) => assert!(
                    matches!(result, Err(Error::KeychainWriteSpawn(_))),
                    "{fault:?}: got {result:?}"
                ),
            }
            assert_eq!(
                take_write_channels(),
                [WriteChannel::Interactive],
                "after an `-i` write that met {fault:?}, no argv runner may follow"
            );
        }
    }

    /// Each runner types a failed spawn with its own mapper: an `E2BIG` is
    /// [`Error::KeychainWriteTooLong`] from the argv runner, whose argv carries the secret,
    /// and [`Error::KeychainWriteSpawn`] from the `-i` runner, whose argv is only `-i`. The
    /// mappers' own pin, `a_security_that_cannot_start_is_a_typed_keychain_write_error`,
    /// calls them directly, so only this test fails when the two are swapped at the runners.
    #[tokio::test]
    async fn each_write_runner_types_a_failed_spawn_with_its_own_mapper() {
        let guard = test_support::ThrowawayKeychain::create("spawn-fault", "");
        let (service, acct) = (OsStr::new(SERVICE), OsStr::new(ACCT));
        let line = interactive_line(service, acct, guard.path(), b"short-secret")
            .expect("compose the line");
        let hex = crate::hex::encode(b"short-secret");

        let armed = inject_write_fault(InjectedWriteFault::Spawn(E2BIG));
        let interactive = run_interactive_write(&line).await;
        let argv = run_argv_write(service, acct, &hex, guard.path()).await;
        drop(armed);

        assert!(
            matches!(
                &interactive,
                Err(Error::KeychainWriteSpawn(e)) if e.raw_os_error() == Some(E2BIG)
            ),
            "the `-i` runner must type an E2BIG as KeychainWriteSpawn, got {interactive:?}"
        );
        assert!(
            matches!(argv, Err(Error::KeychainWriteTooLong)),
            "the argv runner must type an E2BIG as KeychainWriteTooLong, got {argv:?}"
        );
    }
}

// --- issue #747: the one-read bound is asserted at the `-i` runner itself -------------
//
// Written by a separate test author before the change it grades was built (issue #747,
// decision issuecomment-8255810284, item 3). Edit it only when that decision or the rule
// it pins changes (ADR-0040 § Retirement trigger), never to make a build pass.

/// [`run_interactive_write`] asserts, in a debug build, that its line is one
/// `security -i` read ([`is_one_interactive_read`]), before anything else it does. Its only
/// production caller routes through [`plan_write`], so the assert exists for a future
/// caller that skips the planner. The fault seam is armed throughout, so no case starts a
/// `security` process. macOS-only, like the seam, and debug-only, like the assert.
#[cfg(all(target_os = "macos", debug_assertions))]
mod interactive_runner_bound {
    use super::*;

    /// A marker inside every line that breaks the bound. The assert's message must format
    /// no part of `line`, which holds the secret. So the marker never reaches the panic in
    /// any rendering. That covers text, the `{:?}` list of decimal bytes, and hex.
    const MARKER: &[u8] = b"MARKER-747-NOT-IN-THE-PANIC";

    /// The one message the assert may raise for `line`: its length, and no byte of it.
    /// The test compares the whole panic text against it, rather than searching the text
    /// for the marker. That catches a message that formats the line in a rendering no
    /// search names.
    fn expected_message(line: &[u8]) -> String {
        format!(
            "run_interactive_write takes only a line plan_write routes to `-i`, got {} bytes",
            line.len()
        )
    }

    /// Every shape [`is_one_interactive_read`] refuses, one fixture each. The shapes are one
    /// byte past the 4095-byte read, an interior `\n`, a NUL, and no trailing `\n`. The
    /// length is a literal, so the test fails if the bound rises to 4096 bytes or more. In
    /// this module, the sibling test's 4095-byte fixture catches a lowered bound.
    fn lines_past_the_bound() -> [(&'static str, Vec<u8>); 4] {
        let mut too_long = MARKER.to_vec();
        too_long.resize(4095, b'z');
        too_long.push(b'\n');
        let mut interior_newline = MARKER.to_vec();
        interior_newline.extend_from_slice(b"\nzz\n");
        let mut nul = MARKER.to_vec();
        nul.extend_from_slice(b"\0zz\n");
        let mut no_trailing_newline = MARKER.to_vec();
        no_trailing_newline.extend_from_slice(b"zz");
        [
            ("a 4096-byte line", too_long),
            ("a line with an interior newline", interior_newline),
            ("a line with a NUL", nul),
            ("a line with no trailing newline", no_trailing_newline),
        ]
    }

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("build a current-thread runtime")
    }

    /// The panic's text. A `debug_assert!` with format arguments raises a `String`. Any
    /// other payload fails the test here, and the failure names the payload as the fault.
    fn panic_text(shape: &str, payload: Box<dyn std::any::Any + Send>) -> String {
        match payload.downcast::<String>() {
            Ok(text) => *text,
            Err(_) => panic!("{shape}: the panic payload must be the assert's formatted String"),
        }
    }

    /// A line past the bound panics the runner even with an exit injected, so the assert
    /// stands before the injected-exit return. It panics before the write-channel record,
    /// so the assert stands before that too. Its message carries no byte of the line.
    #[test]
    fn a_line_past_the_one_read_bound_panics_the_interactive_runner() {
        let rt = runtime();
        for (shape, line) in lines_past_the_bound() {
            assert!(
                !is_one_interactive_read(&line),
                "{shape}: the fixture must break the bound"
            );
            let _ = take_write_channels();
            let armed = inject_write_fault(InjectedWriteFault::Exit(0));
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                rt.block_on(run_interactive_write(&line))
            }));
            drop(armed);
            let payload = match outcome {
                Err(payload) => payload,
                Ok(returned) => panic!(
                    "{shape}: run_interactive_write must panic in a debug build, returned {:?}",
                    returned.map(|o| o.status)
                ),
            };
            let text = panic_text(shape, payload);
            assert_eq!(
                text,
                expected_message(&line),
                "{shape}: the assert's message must format the line's length and no part of it"
            );
            assert_eq!(
                take_write_channels(),
                Vec::<WriteChannel>::new(),
                "{shape}: the assert must run before the runner records its channel"
            );
        }
    }

    /// A line that is one read reaches the injected exit unchanged. The assert lets through
    /// every line [`plan_write`] would route to `-i`, the 4095-byte boundary included.
    #[test]
    fn a_line_inside_the_one_read_bound_returns_the_injected_exit() {
        let rt = runtime();
        let mut at_the_bound = vec![b'z'; 4094];
        at_the_bound.push(b'\n');
        for (shape, line) in [
            ("a 4095-byte line", at_the_bound),
            ("a short line", b"zz\n".to_vec()),
        ] {
            assert!(
                is_one_interactive_read(&line),
                "{shape}: the fixture must be one read"
            );
            let _ = take_write_channels();
            let armed = inject_write_fault(InjectedWriteFault::Exit(7));
            let output = rt
                .block_on(run_interactive_write(&line))
                .unwrap_or_else(|e| panic!("{shape}: the injected exit must return, got {e}"));
            drop(armed);
            assert_eq!(output.status.code(), Some(7), "{shape}");
            assert_eq!(
                take_write_channels(),
                [WriteChannel::Interactive],
                "{shape}: the runner must still record its channel"
            );
        }
    }
}
