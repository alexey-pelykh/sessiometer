// Copyright (c) 2026 Oleksii PELYKH
// SPDX-License-Identifier: MIT

//! Test-only helpers for the one write-channel decision (issue #1695, PR #1696).
//!
//! A child of [`crate::security_write`], so it reaches the private planner. The
//! canonical-write, isolated-refresh-seed and stash tests call these helpers with the exact
//! `(service, acct)` pair their caller writes under. Four kinds of helper live here:
//!
//! - **Boundary sizing and routing.** [`sized_payload`] pads a [`SENTINEL`] payload so the
//!   composed `security -i` line, trailing `\n` included, is exactly the length its caller
//!   asks for. [`assert_routes_at_the_interactive_line_limit`] plans a 4095-byte and a
//!   4096-byte line and asserts each route and what reaches argv.
//!   [`assert_a_4095_byte_line_write_keeps_the_secret_off_the_live_argv`] writes a 4095-byte
//!   line live and watches the process argv.
//! - **The planned-channel check.** [`assert_planned_channel`] asserts which channel the
//!   planner picks for a payload before a live write runs. It sizes nothing.
//! - **The host-read probe.** [`assert_the_host_reads_a_4095_byte_interactive_line_whole`]
//!   runs a read-only `show-keychain-info` line at 2048 and at 4095 bytes, to check that this
//!   host reads a 4095-byte `-i` line as one command. It sizes no sentinel payload.
//! - **The throwaway-keychain guard.** [`ThrowawayKeychain`] creates, locks, unlocks and
//!   deletes a keychain of its own under a temporary directory.
//!
//! The boundary lengths are literals, never derived from [`INTERACTIVE_LINE_MAX`]: the
//! helpers here size 4095 and 4096 bytes, and their callers pass [`sized_payload`] 4094,
//! 4095, 4096, 4097 and 12285 (three times 4095). 4095 is the measured `security -i` read
//! bound (issue #1695), and a length read off the constant moves with it: a constant lowered
//! to 4094 or raised to 4096 or 4097 would then pass every caller's pin. Sized from the
//! literals, each pin built on [`assert_routes_at_the_interactive_line_limit`], which checks
//! both 4095 and 4096, fails whenever the constant is any value other than 4095.
//! [`assert_a_4095_byte_line_write_keeps_the_secret_off_the_live_argv`] writes only a
//! 4095-byte line and asserts only that it routes to `security -i`, so its callers fail on a
//! lowered constant and stay green with the constant raised to 4096 or 4097. Each of those
//! callers' `(service, acct)` pairs also has a planner pin built on the first helper, which
//! fails on the raised constant.

use std::ffi::OsStr;
use std::path::Path;

use super::*;

/// A throwaway keychain under its own temporary directory, created and unlocked with
/// `password`, and deleted with `security delete-keychain` when it drops. The drop runs on
/// every exit of the test that holds it, a failed assertion, an `expect` and a timeout's
/// panic included, so no exit leaves the keychain on the process's dynamic search list.
/// The shape of `src/refresh.rs`'s `ThrowawayKeychain`.
#[cfg(target_os = "macos")]
pub(crate) struct ThrowawayKeychain {
    /// Owns the containing temp dir for the keychain's lifetime; removed after the
    /// `delete-keychain` in [`Drop`].
    _dir: tempfile::TempDir,
    path: std::path::PathBuf,
}

#[cfg(target_os = "macos")]
impl ThrowawayKeychain {
    /// Create `{name}.keychain-db` in a fresh temporary directory, protected by `password`
    /// (empty for an open test keychain), and unlock it.
    ///
    /// The guard exists as soon as `create-keychain` succeeds, before the unlock, so a
    /// failed unlock panics with the guard in scope and its [`Drop`] still deletes the
    /// keychain.
    pub(crate) fn create(name: &str, password: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(format!("{name}.keychain-db"));
        assert!(
            std::process::Command::new(SECURITY)
                .args(["create-keychain", "-p", password])
                .arg(&path)
                .status()
                .expect("spawn security")
                .success(),
            "`security create-keychain` must succeed"
        );
        let guard = Self { _dir: dir, path };
        guard.unlock(password);
        guard
    }

    /// The keychain file's absolute path.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Lock the keychain, as the locked-keychain write tests need it.
    pub(crate) fn lock(&self) {
        self.run(&["lock-keychain"]);
    }

    /// Unlock the keychain with `password`.
    pub(crate) fn unlock(&self, password: &str) {
        self.run(&["unlock-keychain", "-p", password]);
    }

    fn run(&self, args: &[&str]) {
        assert!(
            std::process::Command::new(SECURITY)
                .args(args)
                .arg(&self.path)
                .status()
                .expect("spawn security")
                .success(),
            "`security {}` must succeed",
            args[0]
        );
    }
}

#[cfg(target_os = "macos")]
impl Drop for ThrowawayKeychain {
    fn drop(&mut self) {
        // Best-effort: the temp dir goes either way, but `delete-keychain` also drops the
        // keychain from the process's dynamic search list.
        let _ = std::process::Command::new(SECURITY)
            .arg("delete-keychain")
            .arg(&self.path)
            .status();
    }
}

/// `security -i`'s exit status and stderr for one read-only `show-keychain-info` line of
/// exactly `line_len` bytes, trailing `\n` included, naming a keychain inside `dir` that
/// does not exist. The command fails on its own, and the padding sits inside the quoted
/// path, so a read bound shorter than `line_len` splits the line inside that path.
#[cfg(target_os = "macos")]
fn failing_interactive_read(dir: &Path, line_len: usize) -> (Option<i32>, Vec<u8>) {
    use std::io::Write as _;

    let prefix = b"show-keychain-info \"";
    let base = format!("{}/missing-", dir.display());
    let suffix = b".keychain-db\"\n";
    let fixed = prefix.len() + base.len() + suffix.len();
    assert!(
        fixed <= line_len,
        "the probe's fixed part ({fixed} bytes) exceeds the {line_len}-byte target"
    );
    let mut line = prefix.to_vec();
    line.extend_from_slice(base.as_bytes());
    line.extend(std::iter::repeat_n(b'z', line_len - fixed));
    line.extend_from_slice(suffix);
    assert_eq!(line.len(), line_len);

    let mut child = interactive_command().spawn().expect("spawn security -i");
    child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(&line)
        .expect("feed the probe line");
    let out = child.wait_with_output().expect("reap security");
    (out.status.code(), out.stderr)
}

/// Fail the calling test, before it writes anything, unless this host's `security -i`
/// reads a 4095-byte line (the literal, trailing `\n` included) as one command.
///
/// The planner's 4095 bound is sessiometer's own constant, so a planner check alone cannot
/// see a host whose read bound is shorter. On such a host a live 4095-byte write splits;
/// the pinned keychain path is the line's last field, so a shrink of three bytes or more can
/// send the write out of the pinned keychain. On the unfixed path, a 4098-byte line whose
/// split cut only the path's last byte landed the write in the default keychain (measured
/// once, macOS 27.0.1). Every live 4095-byte `-i` write this change added calls this
/// first, so that host fails the test instead.
///
/// The probe is read-only: one failing `show-keychain-info` line, at 2048 bytes and at
/// 4095 bytes. A non-zero exit alone is not enough, because a large shrink of the bound
/// leaves a leftover fragment that exits non-zero as `unknown command`. Read whole, the
/// 4095-byte line exits with the same status as the 2048-byte one, its own, and its stderr
/// holds no `unknown command`. Both lengths put the keychain path past `PATH_MAX`, so both
/// fail the same way (measured on macOS 27: exit 223, `File name too long`); a path short
/// of it fails with a different status (50), so the baseline is not a short line.
#[cfg(target_os = "macos")]
pub(crate) fn assert_the_host_reads_a_4095_byte_interactive_line_whole() {
    let dir = tempfile::tempdir().unwrap();
    let (own, baseline_stderr) = failing_interactive_read(dir.path(), 2048);
    assert!(
        matches!(own, Some(code) if code != 0)
            && !String::from_utf8_lossy(&baseline_stderr).contains("unknown command"),
        "sanity: the probe command must fail on its own at 2048 bytes, got {own:?}"
    );
    let (at_bound, stderr) = failing_interactive_read(dir.path(), 4095);
    let stderr = String::from_utf8_lossy(&stderr);
    let split: Vec<&str> = stderr
        .lines()
        .filter(|l| l.contains("unknown command"))
        .collect();
    assert!(
        split.is_empty(),
        "this host's `security -i` split a 4095-byte line ({split:?}); \
         refusing the live 4095-byte write, whose first fragment could reach the default keychain"
    );
    assert_eq!(
        at_bound, own,
        "this host's `security -i` did not read a 4095-byte line as one command \
         (exit {at_bound:?}, its own {own:?}); refusing the live 4095-byte write"
    );
}

/// A marker no real credential contains; its presence in an argv element is a leak.
pub(crate) const SENTINEL: &str = "SENTINEL-1695-secret-must-not-reach-argv";

/// The composed `security -i` line's length for `payload`, as the planner composes it.
/// Panics when the planner does not route `payload` to `-i`: the caller sizes from a short
/// payload, which must always fit.
fn interactive_line_len(service: &OsStr, acct: &OsStr, keychain: &Path, payload: &[u8]) -> usize {
    let plan = plan_write(service, acct, keychain, payload).expect("plan a short write");
    assert!(
        matches!(plan, WritePlan::Interactive { .. }),
        "a short single-line payload must route to `security -i`"
    );
    plan.stdin_line()
        .expect("an interactive plan carries its stdin line")
        .len()
}

/// A payload of [`SENTINEL`] padded with `z` so the composed `-i` line for
/// `(service, acct, keychain)` is exactly `line_len` bytes, trailing `\n` included.
/// `z` needs no escaping, so each pad byte adds exactly one byte to the line.
pub(crate) fn sized_payload(
    service: &OsStr,
    acct: &OsStr,
    keychain: &Path,
    line_len: usize,
) -> Vec<u8> {
    let base = interactive_line_len(service, acct, keychain, SENTINEL.as_bytes());
    assert!(
        base <= line_len,
        "the identifiers alone ({base} bytes) exceed the {line_len}-byte target"
    );
    let mut payload = SENTINEL.as_bytes().to_vec();
    payload.extend(std::iter::repeat_n(b'z', line_len - base));
    payload
}

/// Assert, before a live write, which channel the planner picks for `payload` under
/// `(service, acct, keychain)`: argv `-X` when `argv` is true, `security -i` otherwise. A
/// live over-limit write checks this first, so a planner that regressed to sending a long
/// line to `-i` fails here, before any `security` process could store a truncated prefix
/// in the default keychain. macOS-only, like every caller: each one precedes a live write.
#[cfg(target_os = "macos")]
pub(crate) fn assert_planned_channel(
    service: &OsStr,
    acct: &OsStr,
    keychain: &Path,
    payload: &[u8],
    argv: bool,
) {
    let plan = plan_write(service, acct, keychain, payload).expect("plan the live write");
    if argv {
        assert!(
            matches!(plan, WritePlan::ArgvHex { .. }),
            "this live write must be planned on argv `-X` before it runs"
        );
    } else {
        assert!(
            matches!(plan, WritePlan::Interactive { .. }),
            "this live write must be planned on `security -i` before it runs"
        );
    }
}

/// Whether any argv element contains `needle` (byte-wise, so a non-UTF-8 element is still
/// searched).
fn argv_contains(argv: &[&OsStr], needle: &[u8]) -> bool {
    use std::os::unix::ffi::OsStrExt;
    argv.iter()
        .any(|a| a.as_bytes().windows(needle.len()).any(|w| w == needle))
}

/// The boundary check for one caller's `(service, acct)` pair:
///
/// - a payload whose composed line is exactly 4095 bytes (the literal) routes to
///   `security -i`, argv is exactly `["-i"]`, the line rides stdin byte-for-byte at 4095
///   bytes, and neither the secret nor its hex appears in argv;
/// - one byte more routes to argv `-X`: argv is the in-place `add-generic-password` with
///   the keychain as its own trailing element, stdin carries nothing, the raw secret is
///   absent, the hex is the `-X` value, and neither `-w` nor `-p` appears.
pub(crate) fn assert_routes_at_the_interactive_line_limit(
    service: &OsStr,
    acct: &OsStr,
    keychain: &Path,
) {
    let fits = sized_payload(service, acct, keychain, 4095);
    let plan = plan_write(service, acct, keychain, &fits).expect("plan the 4095-byte write");
    assert!(
        matches!(plan, WritePlan::Interactive { .. }),
        "a 4095-byte line (trailing newline included) must route to `security -i`"
    );
    let argv = plan.argv();
    assert_eq!(argv, [OsStr::new("-i")], "the -i spawn's argv is only `-i`");
    let line = plan
        .stdin_line()
        .expect("the -i plan feeds its line on stdin");
    assert_eq!(line.len(), 4095);
    assert_eq!(line.last(), Some(&b'\n'));
    assert!(!argv_contains(&argv, SENTINEL.as_bytes()));
    assert!(!argv_contains(&argv, crate::hex::encode(&fits).as_bytes()));
    assert!(!argv_contains(
        &argv,
        crate::hex::encode(SENTINEL.as_bytes()).as_bytes()
    ));

    let over = sized_payload(service, acct, keychain, 4096);
    let plan = plan_write(service, acct, keychain, &over).expect("plan the 4096-byte write");
    assert!(
        matches!(plan, WritePlan::ArgvHex { .. }),
        "a 4096-byte line must route to argv `-X`"
    );
    assert!(
        plan.stdin_line().is_none(),
        "the argv write feeds nothing on stdin"
    );
    let argv = plan.argv();
    let hex = crate::hex::encode(&over);
    assert_eq!(
        argv,
        [
            OsStr::new("add-generic-password"),
            OsStr::new("-U"),
            OsStr::new("-s"),
            service,
            OsStr::new("-a"),
            acct,
            OsStr::new("-X"),
            OsStr::new(hex.as_str()),
            keychain.as_os_str(),
        ]
    );
    assert!(!argv_contains(&argv, SENTINEL.as_bytes()));
    assert!(!argv.contains(&OsStr::new("-w")));
    assert!(!argv.contains(&OsStr::new("-p")));
}

/// Live half of the boundary check, for one caller's `(service, acct)` pair: plan a write
/// whose line is exactly 4095 bytes, spawn [`interactive_command`] (the base that
/// `run_interactive_write`'s command adds `kill_on_drop` to), feed the plan's stdin line
/// and hold stdin open so the process stays alive, snapshot its argv with `ps`, then close
/// stdin and read the item back from `keychain`. The `ps` snapshot is of this helper's own
/// process, not of the one `run_interactive_write` starts. [`interactive_command`] takes no
/// input, so the snapshot shows that the secret on stdin never reaches argv; it cannot show
/// what the runner's own command carries, which
/// `the_interactive_runner_spawns_security_with_only_dash_i_and_its_line_on_stdin` pins
/// without a spawn. This helper does not call [`write_generic_password`], so it cannot show
/// which arm that function takes;
/// `write_generic_password_runs_the_runner_its_channel_decision_names` pins that.
///
/// This covers the stdin (`security -i`) branch only. The argv branch puts the hex secret
/// on argv by design, so nothing here can assert it absent there.
///
/// Before the write it runs [`assert_the_host_reads_a_4095_byte_interactive_line_whole`],
/// so a host that would split the line fails here instead of writing.
///
/// `keychain` must be a throwaway keychain the caller created and deletes.
#[cfg(target_os = "macos")]
pub(crate) fn assert_a_4095_byte_line_write_keeps_the_secret_off_the_live_argv(
    service: &OsStr,
    acct: &OsStr,
    keychain: &Path,
) {
    use std::io::Write as _;
    use std::process::{Command as StdCommand, Stdio as StdStdio};
    use std::time::Duration;

    assert_the_host_reads_a_4095_byte_interactive_line_whole();
    let payload = sized_payload(service, acct, keychain, 4095);
    let plan = plan_write(service, acct, keychain, &payload).expect("plan the 4095-byte write");
    assert!(matches!(plan, WritePlan::Interactive { .. }));
    let line = plan
        .stdin_line()
        .expect("the -i plan feeds its line on stdin");
    assert_eq!(line.len(), 4095);

    let mut child = interactive_command().spawn().expect("spawn security");
    let mut stdin = child.stdin.take().expect("piped stdin");
    stdin.write_all(line).expect("feed the write command");
    stdin.flush().expect("flush stdin");
    std::thread::sleep(Duration::from_millis(300));

    let pid = child.id().to_string();
    let ps = StdCommand::new("/bin/ps")
        .args(["-o", "command=", "-p", pid.as_str()])
        .output()
        .expect("spawn ps");
    let argv = String::from_utf8_lossy(&ps.stdout).into_owned();

    drop(stdin);
    let status = child.wait().expect("reap security");

    assert!(
        argv.contains("security") && argv.contains("-i"),
        "sanity: ps should show the live `security -i` (got {argv:?})"
    );
    assert!(
        !argv.contains(SENTINEL),
        "the secret leaked into the process argv: {argv:?}"
    );
    assert!(
        !argv.contains(&crate::hex::encode(SENTINEL.as_bytes())),
        "the secret's hex leaked into the process argv: {argv:?}"
    );
    assert!(
        status.success(),
        "the 4095-byte -i write failed: {status:?}"
    );

    let check = StdCommand::new(SECURITY)
        .arg("find-generic-password")
        .arg("-w")
        .arg("-s")
        .arg(service)
        .arg("-a")
        .arg(acct)
        .arg(keychain)
        .stdin(StdStdio::null())
        .output()
        .expect("spawn find-generic-password");
    assert!(check.status.success(), "the item should have been written");
    let mut stored = check.stdout;
    assert_eq!(stored.pop(), Some(b'\n'), "-w appends one newline");
    assert_eq!(
        stored, payload,
        "the 4095-byte line stored the payload whole"
    );
}
