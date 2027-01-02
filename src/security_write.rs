// Copyright (c) 2026 Oleksii PELYKH
// SPDX-License-Identifier: MIT

//! The one place a secret is written into the keychain through `/usr/bin/security`, and
//! the one decision of which channel carries it (issue #1695, ADR-0040).
//!
//! [`crate::keychain`] (the canonical write and the isolated-refresh seed) and
//! [`crate::stash`] (both halves of a captured account) each call
//! [`write_generic_password`] and map its exit status themselves. Nothing else here writes
//! a secret, so the argv exception lives in exactly one function. Production reaches two
//! other items, neither of which writes: [`SECURITY`], the pinned binary both modules also
//! spawn for their reads and deletes (and [`crate::keychain`] for its resolve), and
//! [`is_locked_keychain_exit`], which their exit-status mappers share. (Tests also reach
//! [`interactive_command`], which carries no secret, to watch a process started from the
//! base of the command the `-i` arm spawns.)
//!
//! # The two channels
//!
//! - **`security -i` on stdin** (issue #39). The command, secret included, is one line fed
//!   to `security -i`, whose argv is only `-i`, so the secret never reaches this process's
//!   command line.
//! - **argv `-X <hex>`** (ADR-0040). `add-generic-password -U -s <service> -a <acct> -X
//!   <hex> <keychain>`, with stdin null. `-X` stores the decoded bytes, so the item holds
//!   exactly what the `-w` form would have stored. This is the form Claude Code itself uses
//!   for the same item past its own limit. It runs the same binary, so ADR-0002's
//!   `apple-tool:` partition is unchanged.
//!
//! [`plan_write`] composes the `-i` line and picks the channel from it before any
//! `security` process starts. The line goes to `-i` only when [`is_one_interactive_read`]
//! holds: at most [`INTERACTIVE_LINE_MAX`] (4095) bytes, its trailing `\n` included, no
//! other `\n`, and no NUL. Every other write goes to argv. The choice rests on the line's
//! size and shape alone. An `-i` write that fails is reported as failed, and never retried
//! on argv.
//!
//! # Why the bound is 4095 bytes
//!
//! `security -i` reads each command with one `fgets` into a 4096-byte buffer, one byte of
//! it the terminating NUL. A longer line is split: the first 4095 bytes run as a command
//! of their own, and the rest runs as a second one. The split is not a clean failure.
//! When it falls inside the quoted secret, the tokenizer accepts the unterminated quote,
//! so the first fragment stores a **truncated secret**. It stores it in the **default**
//! keychain, because the pinned keychain path comes after the secret and was cut off. A
//! cut after the secret, inside the keychain path, can send the write to the default
//! keychain too (the 4098-byte row below). An interior `\n` splits the line the same way,
//! and a NUL ends the C string early. Those are why the routing checks shape as well as
//! length.
//!
//! The split is also why the bound is 4095 and not 4097. `security -i` exits with the
//! status of the last command it ran. At 4096 and 4097 bytes the second fragment is empty
//! and exits 0, so it masks the first fragment's status: a write that failed would read
//! as a success. Measured with the same failing command, `show-keychain-info`: exit 50 at
//! 4095 bytes, exit 0 at 4096 and at 4097.
//!
//! Measured against `/usr/bin/security`:
//!
//! | line length, `\n` included | macOS 26 (Darwin 25.6), issue #1695 | macOS 27.0.1 (Darwin 27.0.0) |
//! |---|---|---|
//! | ≤ 4095 | stored whole, exit 0 | one read; the command's own status |
//! | 4096–4097 | stored whole, exit 0 | split; exit 0 from the empty second fragment, masking the first |
//! | ≥ 4098 | prefix stored, exit 1 | split, exit 1; at 4098 bytes the whole secret went to the default keychain, the pinned path cut by its last byte; a prefix where the cut falls inside the secret |
//!
//! Every `-i` line is therefore at most 4095 bytes. That is far below the 64 KiB (65536
//! bytes) a fresh pipe takes with no reader, measured on macOS 27 (Darwin 27.2.0). There,
//! one 4095-byte write onto an empty pipe lands whole. [`run_interactive_write`] writes
//! the whole line before it drains stderr, so it rests on one precondition: the line
//! fits the pipe buffer. The 4095-byte bound secures that precondition. The precondition
//! is accepted; a concurrent drain, which would remove it, was declined (issue #747).
//! Only a fresh pipe was measured: the smallest buffer the kernel gives a pipe under
//! memory pressure was not.
//!
//! # Why argv, and what never goes there
//!
//! A real Claude Code credential crosses the bound once it carries `mcpOAuth` tokens beside
//! `claudeAiOauth`: 3945 bytes of JSON with 8 MCP servers, before the `\"` escaping.
//! `security` has no other off-argv channel for a value that size. `add-generic-password`
//! takes a value only from `-w`, `-p`, `-X` or the `getpass` prompt. The prompt keeps 128
//! bytes and cannot target a named keychain. No subcommand reads the value from a file, from
//! stdin or from the environment.
//!
//! `-w` and `-p` never appear on argv. Each takes a value, and a value-taking flag whose
//! value is missing takes the next argument instead. Measured: `add-generic-password -a … -s
//! … -w <keychain>` exited 0, stored the item in the **default** keychain, and used the
//! keychain path as its password. A write that lands somewhere else and still reports
//! success is the failure this module exists to remove. `-X` is the only value flag on
//! argv, and it always carries its hex value, followed by the keychain as its own element.
//!
//! The cost of the argv channel is issue #39's exposure, for that write only. The hex secret
//! is in the `security` process's argv, where another local user can read it through
//! setuid-root `/bin/ps` and Endpoint Security clients see every exec argument. That process
//! is short-lived only while it exits without waiting. One that waits on an unlock prompt
//! keeps its argv live until it exits, and nothing here bounds that wait, because a person
//! may be answering the prompt. A write that is dropped, by a caller's timeout or a
//! cancelled task, ends its `security` (`kill_on_drop`), so the exposure ends with the
//! write. The kill ends the write too, on either channel: a write still running when it is
//! dropped may not land. For an isolated refresh's step-7 re-stash, cut by the refresh
//! tick's whole-cycle timeout, a write that does not land loses the freshly rotated token,
//! because the isolated item that held the other copy is deleted by `IsolatedSession`'s
//! `Drop` (see `crate::refresh`).
//! The copies [`Command`] makes of the argument cannot be zeroized. ADR-0040
//! records the actors and why the exposure is accepted. Past `ARG_MAX` the spawn fails with
//! `E2BIG` before anything is written, so an absurdly large secret fails closed, as
//! [`Error::KeychainWriteTooLong`]. Any other failure to start `security`, on either
//! channel (an `E2BIG` on the `-i` channel included, whose argv carries no secret), is
//! [`Error::KeychainWriteSpawn`], and a failure after it started, feeding the
//! `-i` line or collecting the exit status, is [`Error::KeychainWriteIo`].
//!
//! # The keychain path
//!
//! [`plan_write`] refuses an empty or relative keychain path before any process starts.
//! The path is the last argument on either channel. A missing one would send the write to
//! the default keychain. A relative one is not resolved against the working directory:
//! measured on macOS 27, a keychain created in the working directory and named by its bare
//! file name was not found (`show-keychain-info`, exit 50). `security` looks such a name up
//! elsewhere, so a bare `login.keychain-db` can name the user's own login keychain
//! (inferred, not probed against that keychain). Either way the write would not land in the
//! keychain the caller meant.
//!
//! The guard does not check that an absolute path names an existing keychain. The one
//! measured write whose keychain path named no existing keychain landed in the default
//! keychain (ADR-0040 § Context), but that was an `-i` line split before its keychain path's
//! last byte, a split the routing above now prevents. What either channel does with a whole,
//! absolute path that names no keychain is not measured. In production the path is the login
//! keychain under the home directory (`crate::paths::login_keychain`).

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Output, Stdio};

use tokio::process::Command;
use zeroize::Zeroizing;

use crate::error::{Error, Result};

/// Absolute path to the system `security` tool. Absolute (not bare `security` resolved
/// through `$PATH`) so a hijacked `PATH` cannot substitute a different binary for this
/// security-sensitive call.
pub(crate) const SECURITY: &str = "/usr/bin/security";

/// The longest `security -i` command line, trailing newline included, that one read
/// takes whole: its `fgets` buffer is 4096 bytes, one of them the terminating NUL.
pub(crate) const INTERACTIVE_LINE_MAX: usize = 4095;

/// Whether a `security` exit `code` means the keychain is locked, the one place the set is
/// written. `security` exits with the low byte of the failing `OSStatus`. `36` is
/// `errSecInteractionNotAllowed`. `152` is the low byte of `-60008`: a write to a locked
/// keychain exited 152, printing "Unable to obtain authorization for this operation", on
/// both the `-i` and the argv `-X` channel (measured 2026-11-12, macOS 27 / Darwin 27.0.0,
/// password-protected throwaway keychain). It exited at once where no unlock prompt was
/// raised. At an unlocked console `security` may raise the prompt and wait instead, and then
/// no exit code arrives until the prompt is answered. `crate::keychain`'s `keychain_error`
/// and `crate::stash`'s `stash_error` both map it to [`Error::KeychainLocked`].
pub(crate) fn is_locked_keychain_exit(code: i32) -> bool {
    matches!(code, 36 | 152)
}

/// The whole argv, after the program name, of the `security -i` spawn (issue #39).
const INTERACTIVE_ARG: &str = "-i";

/// Whether `line` is short enough for one `security -i` read: at most
/// [`INTERACTIVE_LINE_MAX`] bytes, its trailing newline included. Length only; the
/// routing test is [`is_one_interactive_read`], which also checks the line's shape.
pub(crate) fn fits_interactive_read(line: &[u8]) -> bool {
    line.len() <= INTERACTIVE_LINE_MAX
}

/// Whether `line` reaches `security -i` as exactly one command, so the routing test of
/// [`plan_write`]. It must fit one read ([`fits_interactive_read`]), end in its one `\n`,
/// carry no other `\n`, and carry no NUL. Any other line would be split or cut short, and
/// the first fragment would store a truncated secret (see the module docs).
pub(crate) fn is_one_interactive_read(line: &[u8]) -> bool {
    match line.split_last() {
        Some((&b'\n', body)) => {
            fits_interactive_read(line) && !body.contains(&b'\n') && !line.contains(&0)
        }
        _ => false,
    }
}

/// The channel one write takes, chosen by [`plan_write`] before any process starts. Each
/// variant carries exactly what its runner spawns with: the `-i` line for stdin, or the
/// fields of the argv write. Tests read the same through `argv` and `stdin_line`.
pub(crate) enum WritePlan {
    /// `security -i`, with `line`, the whole command and the secret in it, on stdin.
    /// `line` is the only heap copy of the escaped secret, so it is `Zeroizing`.
    /// [`interactive_line`] allocates it once at its exact length, so no reallocation left
    /// an earlier copy behind.
    Interactive { line: Zeroizing<Vec<u8>> },
    /// argv `add-generic-password -U -s <service> -a <acct> -X <hex> <keychain>`, with
    /// stdin null.
    ArgvHex {
        service: OsString,
        acct: OsString,
        hex: Zeroizing<String>,
        keychain: PathBuf,
    },
}

impl WritePlan {
    /// The argv the spawn of [`SECURITY`] receives, after the program name: only `-i`
    /// for [`Interactive`](Self::Interactive). Built from the same [`INTERACTIVE_ARG`] and
    /// [`hex_write_args`] the two runners spawn with. Test-only: production code matches
    /// on the variant and hands each runner its own variant's data.
    #[cfg(test)]
    pub(crate) fn argv(&self) -> Vec<&OsStr> {
        match self {
            Self::Interactive { .. } => vec![OsStr::new(INTERACTIVE_ARG)],
            Self::ArgvHex {
                service,
                acct,
                hex,
                keychain,
            } => hex_write_args(service, acct, hex, keychain).to_vec(),
        }
    }

    /// The line the spawn receives on stdin, or `None` when stdin is null. Test-only, as
    /// [`argv`](Self::argv) is.
    #[cfg(test)]
    pub(crate) fn stdin_line(&self) -> Option<&[u8]> {
        match self {
            Self::Interactive { line } => Some(line),
            Self::ArgvHex { .. } => None,
        }
    }
}

/// Plan one write of `payload` as the secret of `(service, acct)` in `keychain`. Pure: it
/// starts no process.
///
/// It refuses an empty or relative `keychain`, and a field this target cannot encode as
/// bytes without loss. Otherwise it composes the `security -i` line and returns
/// [`WritePlan::Interactive`] when [`is_one_interactive_read`] holds for it, and
/// [`WritePlan::ArgvHex`] for every other line.
pub(crate) fn plan_write(
    service: &OsStr,
    acct: &OsStr,
    keychain: &Path,
    payload: &[u8],
) -> Result<WritePlan> {
    let line = interactive_line(service, acct, keychain, payload)?;
    if is_one_interactive_read(&line) {
        Ok(WritePlan::Interactive { line })
    } else {
        // `line` is wiped as it drops here: the secret goes on argv as hex instead.
        plan_argv(service, acct, keychain, payload)
    }
}

/// The argv plan for `payload`, whatever its line would be. [`plan_write`] calls it for
/// every line that is not one interactive read.
fn plan_argv(service: &OsStr, acct: &OsStr, keychain: &Path, payload: &[u8]) -> Result<WritePlan> {
    check_keychain_path(keychain)?;
    Ok(WritePlan::ArgvHex {
        service: service.to_owned(),
        acct: acct.to_owned(),
        hex: Zeroizing::new(crate::hex::encode(payload)),
        keychain: keychain.to_owned(),
    })
}

/// Write `payload` as the secret of `(service, acct)` in `keychain`, on the channel
/// [`plan_write`] picks, and return `security`'s exit status for the caller to map. An
/// empty or relative `keychain` is an error before any process starts.
pub(crate) async fn write_generic_password(
    service: &OsStr,
    acct: &OsStr,
    keychain: &Path,
    payload: &[u8],
) -> Result<ExitStatus> {
    let plan = plan_write(service, acct, keychain, payload)?;
    // The one channel decision, on the plan's variant: each runner takes only its own
    // variant's data, so an interactive plan cannot reach `run_argv_write`.
    let output = match &plan {
        WritePlan::Interactive { line } => run_interactive_write(line).await?,
        WritePlan::ArgvHex {
            service,
            acct,
            hex,
            keychain,
        } => run_argv_write(service, acct, hex, keychain).await?,
    };
    Ok(output.status)
}

/// Refuse a keychain path that is empty or relative, as [`Error::KeychainPathNotAbsolute`].
/// Either one would let the write land somewhere other than the keychain the caller named
/// (see the module docs).
fn check_keychain_path(keychain: &Path) -> Result<()> {
    if keychain.as_os_str().is_empty() || !keychain.is_absolute() {
        return Err(Error::KeychainPathNotAbsolute(keychain.to_owned()));
    }
    Ok(())
}

/// Append `token` to `out` double-quoted and backslash-escaped for the `security -i`
/// tokenizer: escape `\` → `\\` and `"` → `\"`, then wrap in `"…"`. The tokenizer is
/// **not** a shell: `$`, backticks, `;`, `|` and whitespace are all literal inside the
/// quotes. So this carries a byte string with no `\n` and no NUL as exactly one argument.
/// Validated byte-exact across adversarial payloads (issue #39; `build/version-compat.md`).
fn push_quoted(out: &mut Vec<u8>, token: &[u8]) {
    out.push(b'"');
    for &b in token {
        if b == b'\\' || b == b'"' {
            out.push(b'\\');
        }
        out.push(b);
    }
    out.push(b'"');
}

/// The `security -i` line for one write: an in-place (`-U`) `add-generic-password` of
/// `(service, acct)` with `payload` as `-w`, pinning `keychain`, every field
/// double-quoted, and one trailing `\n`. It may be too long or carry an interior `\n` or
/// a NUL; [`plan_write`] decides whether it is sent. The buffer holds the secret, so it is
/// `Zeroizing`, and it is allocated once at its exact length, so no reallocation leaves an
/// unwiped copy of the escaped secret behind.
pub(crate) fn interactive_line(
    service: &OsStr,
    acct: &OsStr,
    keychain: &Path,
    payload: &[u8],
) -> Result<Zeroizing<Vec<u8>>> {
    // Every fallible step runs BEFORE `line` exists, and the ordering is load-bearing:
    // `line` is a bare `Vec` until the `Zeroizing::new` below, so an early `?` taken after
    // the payload had been pushed would drop the escaped secret without wiping it.
    check_keychain_path(keychain)?;
    let service = os_bytes(service)?;
    let acct = os_bytes(acct)?;
    let keychain = os_bytes(keychain.as_os_str())?;
    const PREFIX: &[u8] = b"add-generic-password -U -s ";
    // Sized to the exact line before the first byte goes in, so the buffer never
    // reallocates while it holds a prefix of the escaped secret: a reallocation would leave
    // a copy behind that the `Zeroizing` wrapper cannot wipe.
    let len = PREFIX.len()
        + quoted_len(service)
        + b" -a ".len()
        + quoted_len(acct)
        + b" -w ".len()
        + quoted_len(payload)
        + 1
        + quoted_len(keychain)
        + 1;
    let mut line = Vec::with_capacity(len);
    line.extend_from_slice(PREFIX);
    push_quoted(&mut line, service);
    line.extend_from_slice(b" -a ");
    push_quoted(&mut line, acct);
    line.extend_from_slice(b" -w ");
    push_quoted(&mut line, payload);
    line.push(b' ');
    push_quoted(&mut line, keychain);
    line.push(b'\n');
    debug_assert_eq!(line.len(), len, "the pre-sized length is the line's length");
    Ok(Zeroizing::new(line))
}

/// The number of bytes [`push_quoted`] appends for `token`: its two quotes, its bytes, and
/// one escape for each `\` or `"`.
fn quoted_len(token: &[u8]) -> usize {
    2 + token.len() + token.iter().filter(|&&b| b == b'\\' || b == b'"').count()
}

/// A command-line field's bytes, per target, because the platforms disagree about what an
/// `OsStr`'s bytes are.
///
/// On Unix `OsStrExt::as_bytes` is the byte-exact view and the only correct source: the
/// command line is a byte stream, and a `to_string_lossy` would rewrite a non-UTF-8 path
/// into replacement characters and pin a keychain that does not exist. That is a silent
/// wrong answer where this one is loud.
#[cfg(unix)]
fn os_bytes(s: &OsStr) -> Result<&[u8]> {
    use std::os::unix::ffi::OsStrExt;
    Ok(s.as_bytes())
}

/// The lossless-or-refuse arm (issue #973). Windows `OsStr` is UTF-16 and has no byte view;
/// `to_str` is its lossless-or-nothing counterpart, so a field it cannot represent is
/// REFUSED rather than mangled, and never falls back to argv.
///
/// Unreachable and unmeasured: [`SECURITY`] is `/usr/bin/security`, which that target does
/// not have. The arm exists so this module compiles there, which is all #973 claims for it.
#[cfg(windows)]
fn os_bytes(s: &OsStr) -> Result<&[u8]> {
    s.to_str().map(str::as_bytes).ok_or_else(|| {
        Error::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "a keychain write field is not valid UTF-8 and cannot be encoded for a \
             `security` command line without loss",
        ))
    })
}

/// argv (after the program name) for the argv write: an in-place (`-U`)
/// `add-generic-password` of `(service, acct)` with the secret as `-X` hex, pinning
/// `keychain` as the trailing element, the same item the `-i` line addresses.
fn hex_write_args<'a>(
    service: &'a OsStr,
    acct: &'a OsStr,
    hex: &'a str,
    keychain: &'a Path,
) -> [&'a OsStr; 9] {
    [
        OsStr::new("add-generic-password"),
        OsStr::new("-U"),
        OsStr::new("-s"),
        service,
        OsStr::new("-a"),
        acct,
        OsStr::new("-X"),
        OsStr::new(hex),
        keychain.as_os_str(),
    ]
}

/// The base of the command the `-i` arm spawns: [`SECURITY`] with only `-i` on its argv
/// (issue #39), stdin piped for the line, stdout null, stderr piped.
/// [`interactive_write_command`] adds `kill_on_drop` to it for [`run_interactive_write`].
/// The live argv tests (`test_support`'s helper and `crate::keychain`'s
/// `the_blob_never_appears_in_the_process_argv`) spawn this base and watch that process
/// with `ps`, not the process [`run_interactive_write`] starts. It takes no input, so no
/// line, payload or planner can change what they see. The runner's own command is pinned
/// without a spawn by
/// `the_interactive_runner_spawns_security_with_only_dash_i_and_its_line_on_stdin`, and
/// which arm [`write_generic_password`] takes for a line by
/// `write_generic_password_runs_the_runner_its_channel_decision_names`, through the
/// test-only `take_last_write_channel`. It carries no secret: the line goes on stdin.
pub(crate) fn interactive_command() -> std::process::Command {
    let mut command = std::process::Command::new(SECURITY);
    command
        .arg(INTERACTIVE_ARG)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    command
}

/// The tokio command [`run_interactive_write`] spawns: [`interactive_command`] with
/// `kill_on_drop` set. Built apart from the spawn so a test can read it without starting
/// a process.
fn interactive_write_command() -> Command {
    let mut command = Command::from(interactive_command());
    // A write whose future is dropped, by a caller's timeout or a cancelled task, ends its
    // `security` rather than leaving it waiting on an unlock prompt. That also ends a write
    // still in progress, which may then not land (see the module docs).
    command.kill_on_drop(true);
    command
}

/// Spawn [`interactive_write_command`], feed `line`, then close stdin so the CLI hits EOF
/// and exits, and collect the result. `line` holds the secret and stays owned, and
/// `Zeroizing`, by the caller. `line` must be one `security -i` read
/// ([`is_one_interactive_read`]), as [`plan_write`] guarantees; a debug build asserts it.
async fn run_interactive_write(line: &[u8]) -> Result<Output> {
    use tokio::io::AsyncWriteExt;
    // The message formats the length only, never a byte of `line`, which holds the secret.
    debug_assert!(
        is_one_interactive_read(line),
        "run_interactive_write takes only a line plan_write routes to `-i`, got {} bytes",
        line.len()
    );
    #[cfg(test)]
    record_write_channel(WriteChannel::Interactive);
    #[cfg(all(test, target_os = "macos"))]
    if let Some(output) = injected_exit() {
        return Ok(output);
    }
    let mut child = spawn_write(interactive_write_command()).map_err(interactive_spawn_error)?;
    // The whole write lands before `wait_with_output` drains stderr, so it rests on
    // `line` fitting the pipe buffer. That precondition is accepted, and it holds by
    // construction through `plan_write`. `plan_write` sends no line longer than
    // `INTERACTIVE_LINE_MAX` (4095 bytes) here, whatever the credential's size or the
    // `$USER`-derived `acct` (issue #711). The bound is below the 64 KiB measured on a
    // fresh pipe. Only a fresh pipe was measured (module doc). The `debug_assert!` above
    // checks the line itself. A debug build panics when a caller skips `plan_write` and
    // passes a line past that bound.
    // A concurrent drain was considered and declined in issue #747, the decision on this
    // precondition.
    // Dropping the handle at the end of the statement closes the pipe → EOF.
    child
        .stdin
        .take()
        .expect("stdin was piped")
        .write_all(line)
        .await
        .map_err(|e| post_spawn_error(FEED_LINE, e))?;
    child
        .wait_with_output()
        .await
        .map_err(|e| post_spawn_error(COLLECT_EXIT, e))
}

/// The tokio command [`run_argv_write`] spawns: [`SECURITY`] with the argv plan's
/// arguments ([`hex_write_args`]), stdin null, stdout null, stderr piped, and
/// `kill_on_drop` set. Built apart from the spawn so a test can read it without starting
/// a process.
fn argv_write_command(service: &OsStr, acct: &OsStr, hex: &str, keychain: &Path) -> Command {
    let mut command = Command::new(SECURITY);
    command
        .args(hex_write_args(service, acct, hex, keychain))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        // As on the `-i` channel: a dropped write ends its `security`. Here that also
        // ends the process whose argv holds the hex secret (ADR-0040).
        .kill_on_drop(true);
    command
}

/// Spawn [`argv_write_command`]. It takes the fields of [`WritePlan::ArgvHex`], never a
/// [`WritePlan`], so only the argv plan can reach it. Its only production caller is the
/// argv arm of [`write_generic_password`].
async fn run_argv_write(
    service: &OsStr,
    acct: &OsStr,
    hex: &str,
    keychain: &Path,
) -> Result<Output> {
    #[cfg(test)]
    record_write_channel(WriteChannel::ArgvHex);
    #[cfg(all(test, target_os = "macos"))]
    if let Some(output) = injected_exit() {
        return Ok(output);
    }
    let child =
        spawn_write(argv_write_command(service, acct, hex, keychain)).map_err(argv_spawn_error)?;
    child
        .wait_with_output()
        .await
        .map_err(|e| post_spawn_error(COLLECT_EXIT, e))
}

/// Start a write's `command`, for both runners, each of which then types a failure with its
/// own mapper. In a release build this is `command.spawn()` and nothing else. In a test
/// build an armed `InjectedWriteFault::Spawn` (test-only) fails the spawn instead, before
/// any process starts, so a test can see which mapper each runner applies.
fn spawn_write(mut command: Command) -> std::io::Result<tokio::process::Child> {
    #[cfg(all(test, target_os = "macos"))]
    if let Some(InjectedWriteFault::Spawn(errno)) = injected_write_fault() {
        return Err(std::io::Error::from_raw_os_error(errno));
    }
    command.spawn()
}

/// The typed error for an argv `security` write process that could not be started.
/// `E2BIG` (`ArgumentListTooLong`) is the argv channel's fail-closed path past `ARG_MAX`,
/// so it is [`Error::KeychainWriteTooLong`], which names that size cause. Any other spawn
/// failure is [`Error::KeychainWriteSpawn`], which names the write. Either way no process
/// started, so nothing was written.
fn argv_spawn_error(err: std::io::Error) -> Error {
    if err.kind() == std::io::ErrorKind::ArgumentListTooLong {
        Error::KeychainWriteTooLong
    } else {
        Error::KeychainWriteSpawn(err)
    }
}

/// The typed error for a `security -i` write process that could not be started. Its argv
/// is `["-i"]` and the secret rides stdin, so no failure here is about the secret's size:
/// even an `E2BIG` is [`Error::KeychainWriteSpawn`], never
/// [`Error::KeychainWriteTooLong`]. No process started, so nothing was written.
fn interactive_spawn_error(err: std::io::Error) -> Error {
    Error::KeychainWriteSpawn(err)
}

/// The step [`Error::KeychainWriteIo`] names when feeding `security -i` its line fails.
const FEED_LINE: &str = "feed `security -i` its command line";
/// The step [`Error::KeychainWriteIo`] names when collecting the exit status fails.
const COLLECT_EXIT: &str = "collect the `security` exit status";

/// The typed error for a `security` write process that started and then failed at `op`,
/// feeding its line or collecting its exit status. The process may have run the write, so
/// [`Error::KeychainWriteIo`] claims nothing about the item.
fn post_spawn_error(op: &'static str, source: std::io::Error) -> Error {
    Error::KeychainWriteIo { op, source }
}

/// The runner a write started, as tests observe it. [`run_argv_write`] records
/// [`ArgvHex`](Self::ArgvHex) on entry. [`run_interactive_write`] records
/// [`Interactive`](Self::Interactive) once its debug-build [`is_one_interactive_read`]
/// assert passes. Each records before it spawns. Test-only.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WriteChannel {
    /// [`run_interactive_write`] ran: `security -i`, the line on stdin.
    Interactive,
    /// [`run_argv_write`] ran: argv `-X <hex>`, stdin null.
    ArgvHex,
}

#[cfg(test)]
thread_local! {
    /// Every runner started on this thread since the record was last taken, in the order
    /// they started. Per thread, so tests running in parallel never read each other's
    /// writes; a `#[tokio::test]` runs its future on its own thread, where the runner
    /// records.
    static WRITE_CHANNELS: std::cell::RefCell<Vec<WriteChannel>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
fn record_write_channel(channel: WriteChannel) {
    WRITE_CHANNELS.with(|c| c.borrow_mut().push(channel));
}

/// The runner the last write on this thread started, clearing the whole record. Test-only:
/// it lets a test see which arm [`write_generic_password`] took, which no planner test and
/// no read-back can show, because each channel stores the payload whole. macOS-only, like
/// every caller: each one is a real-CLI test.
#[cfg(all(test, target_os = "macos"))]
pub(crate) fn take_last_write_channel() -> Option<WriteChannel> {
    WRITE_CHANNELS.with(|c| c.take().last().copied())
}

/// Every runner started on this thread since the record was last taken, in order, clearing
/// the record. Test-only: it lets a test see each runner one caller's write started, such
/// as the stash write's two halves. macOS-only, like every caller: each one is a real-CLI
/// test or drives the write-fault seam, which is macOS-only too.
#[cfg(all(test, target_os = "macos"))]
pub(crate) fn take_write_channels() -> Vec<WriteChannel> {
    WRITE_CHANNELS.with(std::cell::RefCell::take)
}

/// A failure a test arms in place of a `security` process, through
/// [`inject_write_fault`]. While it is armed, each runner records its channel and then
/// meets the fault, and neither runner starts a process. [`run_interactive_write`] does both
/// only after its debug-build [`is_one_interactive_read`] assert passes, so a line that
/// assert refuses panics first. Test-only and macOS-only, like the write-channel record its
/// tests read.
#[cfg(all(test, target_os = "macos"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InjectedWriteFault {
    /// The spawn fails with OS error `errno`, as `Command::spawn` returns it, and the
    /// runner's own spawn-error mapper types it ([`spawn_write`]).
    Spawn(i32),
    /// The write returns an exit status of `code`, as `security` exiting non-zero would.
    Exit(i32),
}

#[cfg(all(test, target_os = "macos"))]
thread_local! {
    /// The fault armed on this thread, if any. Per thread, as [`WRITE_CHANNELS`] is.
    static INJECTED_WRITE_FAULT: std::cell::Cell<Option<InjectedWriteFault>> =
        const { std::cell::Cell::new(None) };
}

/// Disarms the fault [`inject_write_fault`] armed when it drops, on every exit of the test
/// that holds it.
#[cfg(all(test, target_os = "macos"))]
pub(crate) struct InjectedWriteFaultGuard(());

#[cfg(all(test, target_os = "macos"))]
impl Drop for InjectedWriteFaultGuard {
    fn drop(&mut self) {
        INJECTED_WRITE_FAULT.with(|f| f.set(None));
    }
}

/// Arm `fault` for every write runner this thread starts until the returned guard drops.
/// Test-only.
#[cfg(all(test, target_os = "macos"))]
pub(crate) fn inject_write_fault(fault: InjectedWriteFault) -> InjectedWriteFaultGuard {
    INJECTED_WRITE_FAULT.with(|f| f.set(Some(fault)));
    InjectedWriteFaultGuard(())
}

#[cfg(all(test, target_os = "macos"))]
fn injected_write_fault() -> Option<InjectedWriteFault> {
    INJECTED_WRITE_FAULT.with(std::cell::Cell::get)
}

/// The output an armed [`InjectedWriteFault::Exit`] returns in place of the process.
#[cfg(all(test, target_os = "macos"))]
fn injected_exit() -> Option<Output> {
    use std::os::unix::process::ExitStatusExt;
    match injected_write_fault()? {
        InjectedWriteFault::Exit(code) => Some(Output {
            // A raw wait status carries the exit code in its second byte.
            status: ExitStatus::from_raw(code << 8),
            stdout: Vec::new(),
            stderr: Vec::new(),
        }),
        InjectedWriteFault::Spawn(_) => None,
    }
}

/// The argv write for `payload`, whatever its line would be: the seam the argv round-trip
/// test drives. Production code reaches the argv channel only through
/// [`write_generic_password`]. macOS-only, like the real-CLI test that drives it.
#[cfg(all(test, target_os = "macos"))]
pub(crate) async fn run_argv_hex_write(
    service: &OsStr,
    acct: &OsStr,
    keychain: &Path,
    payload: &[u8],
) -> Result<Output> {
    let WritePlan::ArgvHex {
        service,
        acct,
        hex,
        keychain,
    } = plan_argv(service, acct, keychain, payload)?
    else {
        unreachable!("plan_argv builds only the argv plan");
    };
    run_argv_write(&service, &acct, &hex, &keychain).await
}

#[cfg(test)]
#[path = "security_write_test_support.rs"]
pub(crate) mod test_support;

#[cfg(test)]
#[path = "security_write_formulate_tests.rs"]
mod formulate_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// A failure after `security` started is typed and names its step, on both channels'
    /// shared steps: feeding the `-i` line and collecting the exit status. Pure: provoking
    /// either failure live would need a `security` that misbehaves on purpose.
    #[test]
    fn a_write_that_fails_after_security_started_is_a_typed_keychain_write_error() {
        for op in [FEED_LINE, COLLECT_EXIT] {
            let err = post_spawn_error(op, std::io::Error::from(std::io::ErrorKind::BrokenPipe));
            assert!(
                matches!(
                    &err,
                    Error::KeychainWriteIo { op: named, source }
                        if *named == op && source.kind() == std::io::ErrorKind::BrokenPipe
                ),
                "got {err:?}"
            );
            assert!(
                err.to_string().contains(op),
                "the message names the step: {err}"
            );
        }
    }

    /// Both write runners end their `security` when the write's future is dropped, by a
    /// caller's timeout or a cancelled task, so the argv exposure of the `-X` channel ends
    /// with the write (ADR-0040). Pure: it reads the commands the runners spawn, and starts
    /// none of them.
    #[test]
    fn both_write_runners_end_their_security_when_the_write_is_dropped() {
        assert!(
            interactive_write_command().get_kill_on_drop(),
            "the `-i` runner's command must set kill_on_drop"
        );
        let hex = crate::hex::encode(b"not-a-secret");
        assert!(
            argv_write_command(
                OsStr::new("sessiometer-builder-test"),
                OsStr::new("acct"),
                &hex,
                Path::new("/tmp/builder-test.keychain-db"),
            )
            .get_kill_on_drop(),
            "the argv runner's command must set kill_on_drop"
        );
    }

    /// `std`'s alternate `Debug` rendering of `command` with every whitespace character
    /// removed. `std::process::Command` has no getter for its stdio, and on Unix that
    /// rendering names each one (`stdin:Some(MakePipe,)`, `stdin:Some(Null,)`). It is not a
    /// stable format, so a `std` that changes it fails the tests that read it, loudly.
    #[cfg(unix)]
    fn compact_debug(command: &std::process::Command) -> String {
        format!("{command:#?}")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect()
    }

    /// The command the `-i` runner itself spawns, not only [`interactive_command`]:
    /// [`SECURITY`] with an argv of exactly `["-i"]` and stdin piped, so the secret can only
    /// reach it on stdin (issue #39). The live `ps` pins watch a process started from
    /// [`interactive_command`], which takes no input, so no line or payload could change
    /// what they see; this pin reads the runner's own command. The argv runner's command is
    /// read the same way: its arguments are [`hex_write_args`] and its stdin is null. Pure:
    /// it spawns nothing.
    #[cfg(unix)]
    #[test]
    fn the_interactive_runner_spawns_security_with_only_dash_i_and_its_line_on_stdin() {
        let interactive = interactive_write_command();
        let std_command = interactive.as_std();
        assert_eq!(std_command.get_program(), OsStr::new(SECURITY));
        assert_eq!(
            std_command.get_args().collect::<Vec<_>>(),
            [OsStr::new("-i")],
            "the `-i` runner's argv must be exactly `-i`"
        );
        let rendered = compact_debug(std_command);
        assert!(
            rendered.contains("stdin:Some(MakePipe,"),
            "the `-i` runner must pipe its stdin: {rendered}"
        );

        let (service, acct, keychain) = (
            OsStr::new("sessiometer-builder-test"),
            OsStr::new("acct"),
            Path::new("/tmp/builder-test.keychain-db"),
        );
        let hex = crate::hex::encode(b"not-a-secret");
        let argv = argv_write_command(service, acct, &hex, keychain);
        let std_command = argv.as_std();
        assert_eq!(std_command.get_program(), OsStr::new(SECURITY));
        assert_eq!(
            std_command.get_args().collect::<Vec<_>>(),
            hex_write_args(service, acct, &hex, keychain),
        );
        let rendered = compact_debug(std_command);
        assert!(
            rendered.contains("stdin:Some(Null,"),
            "the argv runner's stdin must be null: {rendered}"
        );
    }

    #[test]
    fn a_line_fits_one_interactive_read_up_to_4095_bytes_newline_included() {
        assert!(fits_interactive_read(b""));
        assert!(fits_interactive_read(&[b'a'; INTERACTIVE_LINE_MAX]));
        assert!(!fits_interactive_read(&[b'a'; INTERACTIVE_LINE_MAX + 1]));
        assert!(!fits_interactive_read(&[b'a'; 3 * INTERACTIVE_LINE_MAX]));
    }

    #[test]
    fn hex_write_args_update_in_place_and_pin_the_keychain_last() {
        let kc = Path::new("/tmp/login.keychain-db");
        let hex = crate::hex::encode(br#"{"t":"a \"b\" \\c"}"#);
        let args = hex_write_args(
            OsStr::new("Sessiometer/11111111-1111-1111-1111-111111111111"),
            OsStr::new("credential"),
            &hex,
            kc,
        );
        assert_eq!(
            args,
            [
                "add-generic-password",
                "-U",
                "-s",
                "Sessiometer/11111111-1111-1111-1111-111111111111",
                "-a",
                "credential",
                "-X",
                "7b2274223a2261205c22625c22205c5c63227d",
                "/tmp/login.keychain-db",
            ]
            .map(OsStr::new)
        );
        // No `-w`: the secret is carried only by `-X`, as lowercase hex.
        assert!(!args.contains(&OsStr::new("-w")));
    }

    #[test]
    fn push_quoted_wraps_and_escapes_only_backslash_and_quote() {
        let mut out = Vec::new();
        push_quoted(&mut out, b"plain");
        assert_eq!(out, b"\"plain\"");

        // `"` → `\"` and `\` → `\\`, wrapped in quotes.
        let mut out = Vec::new();
        push_quoted(&mut out, br#"a"b\c"#);
        assert_eq!(out, br#""a\"b\\c""#);

        // Whitespace and shell metacharacters are literal — the interactive
        // tokenizer is not a shell, so nothing else needs escaping.
        let mut out = Vec::new();
        push_quoted(&mut out, b"a b$c`d;e|f&g");
        assert_eq!(out, b"\"a b$c`d;e|f&g\"");
    }

    /// The Windows arm of [`os_bytes`] is lossless-or-refuses (issue #973).
    ///
    /// Committed and `#[cfg(windows)]`, so it runs once that target builds — the same posture
    /// as `crate::paths`' Windows tests, and for the same reason: the arm is type-checked
    /// today and executed by nothing. The REFUSAL half is the half worth testing. A
    /// `to_string_lossy` substitution passes any UTF-8-only assertion while silently pinning
    /// a keychain that does not exist, and this is what fails against it.
    #[cfg(windows)]
    #[test]
    fn the_windows_keychain_path_seam_is_lossless_or_refuses() {
        use std::os::windows::ffi::OsStringExt;

        let ok = Path::new(r"C:\Users\x\login.keychain-db");
        assert_eq!(
            os_bytes(ok.as_os_str()).unwrap(),
            br"C:\Users\x\login.keychain-db",
            "a representable path passes through byte-for-byte"
        );

        // A lone high surrogate: representable in an `OsString`, not in a `String`.
        let unrepresentable = PathBuf::from(OsString::from_wide(
            &r"C:\Users\x\"
                .encode_utf16()
                .chain(std::iter::once(0xD800))
                .collect::<Vec<u16>>(),
        ));
        assert!(
            os_bytes(unrepresentable.as_os_str()).is_err(),
            "a path this target cannot encode without loss must be REFUSED, never rewritten \
             into replacement characters that name a different keychain"
        );
    }

    /// Drives the real `security` CLI against a throwaway keychain (created, used and
    /// deleted here) — never the login keychain. macOS-only: `/usr/bin/security` is the
    /// system under test.
    #[cfg(target_os = "macos")]
    mod real_cli {
        use super::*;
        use std::path::PathBuf;
        use std::process::Command as StdCommand;

        fn fresh_keychain() -> (tempfile::TempDir, PathBuf) {
            let dir = tempfile::tempdir().unwrap();
            let kc = dir.path().join("test.keychain-db");
            for args in [["create-keychain", "-p", ""], ["unlock-keychain", "-p", ""]] {
                assert!(StdCommand::new(SECURITY)
                    .args(args)
                    .arg(&kc)
                    .status()
                    .expect("spawn security")
                    .success());
            }
            (dir, kc)
        }

        fn read_back(kc: &Path, service: &str, acct: &str) -> Vec<u8> {
            let out = StdCommand::new(SECURITY)
                .args(["find-generic-password", "-w", "-s", service, "-a", acct])
                .arg(kc)
                .output()
                .expect("spawn find-generic-password");
            assert!(out.status.success(), "item should be readable");
            let mut bytes = out.stdout;
            assert_eq!(bytes.pop(), Some(b'\n'), "-w appends one newline");
            bytes
        }

        fn delete(kc: &Path) {
            let _ = StdCommand::new(SECURITY)
                .arg("delete-keychain")
                .arg(kc)
                .status();
        }

        #[tokio::test]
        async fn an_over_limit_payload_round_trips_byte_exact_and_updates_in_place() {
            let (_dir, kc) = fresh_keychain();
            let (service, acct) = ("sessiometer-hex-test", "acct");
            let first = format!(r#"{{"t":"{}","q":"a \"b\" \\c $x `y`"}}"#, "x".repeat(6000));
            let second = format!(r#"{{"t":"{}"}}"#, "y".repeat(9000));

            for payload in [&first, &second] {
                let out = run_argv_hex_write(
                    OsStr::new(service),
                    OsStr::new(acct),
                    &kc,
                    payload.as_bytes(),
                )
                .await
                .expect("spawn security");
                assert!(out.status.success(), "write failed: {out:?}");
                // Read back the whole payload, not a 4095-byte prefix of it; the second
                // write proves `-U` replaced the first item instead of failing on it.
                assert_eq!(read_back(&kc, service, acct), payload.as_bytes());
            }
            delete(&kc);
        }

        /// [`write_generic_password`] runs the runner its one channel decision names: a
        /// line of exactly 4095 bytes (the literal, trailing `\n` included) starts
        /// [`run_interactive_write`], and one of 4096 bytes starts [`run_argv_write`]. This
        /// is the one test that calls `write_generic_password` directly. The caller round
        /// trips in `crate::keychain`'s and `crate::stash`'s formulate tests ask the same
        /// through the canonical write, the isolated-refresh seed and the stash write. The
        /// planner tests stop at `plan_write`, and a read-back alone cannot tell the arms
        /// apart, because each stores the payload whole. The item is also read back whole
        /// after each write. Lengths are literals, never read off [`INTERACTIVE_LINE_MAX`].
        /// It is the one over-limit live write this change added with no planner check
        /// (`test_support::assert_planned_channel`) before it. That is benign at its literal
        /// 4096 bytes. If `plan_write` routed that line to `-i`, a debug build panics at
        /// `run_interactive_write`'s `debug_assert!` (issue #747). No `security` starts for
        /// the write. A moved bound passes that assert, and so do a fault in
        /// `is_one_interactive_read` and a release build. Then `security -i` splits the line
        /// with an empty second fragment. The split still stores the write whole in this
        /// keychain and exits 0 (issue #1695's measured table, macOS 26). So the channel
        /// assert fails, and nothing reaches the default keychain.
        #[tokio::test]
        async fn write_generic_password_runs_the_runner_its_channel_decision_names() {
            let guard = test_support::ThrowawayKeychain::create("channel", "");
            let kc = guard.path().to_path_buf();
            let (service, acct) = (OsStr::new("sessiometer-channel-test"), OsStr::new("acct"));

            // Before the 4095-byte write rides `security -i`: a host that splits such a
            // line fails here, not in the default keychain.
            test_support::assert_the_host_reads_a_4095_byte_interactive_line_whole();
            for (line_len, channel) in [
                (4095, WriteChannel::Interactive),
                (4096, WriteChannel::ArgvHex),
            ] {
                let payload = test_support::sized_payload(service, acct, &kc, line_len);
                let _ = take_last_write_channel();
                let status = write_generic_password(service, acct, &kc, &payload)
                    .await
                    .unwrap_or_else(|e| panic!("write a {line_len}-byte line: {e}"));
                assert!(
                    status.success(),
                    "the {line_len}-byte write failed: {status:?}"
                );
                assert_eq!(
                    take_last_write_channel(),
                    Some(channel),
                    "a {line_len}-byte line must start the {channel:?} runner"
                );
                assert_eq!(
                    read_back(&kc, service.to_str().unwrap(), acct.to_str().unwrap()),
                    payload,
                    "the {line_len}-byte write stored the payload whole"
                );
            }
        }
    }
}
