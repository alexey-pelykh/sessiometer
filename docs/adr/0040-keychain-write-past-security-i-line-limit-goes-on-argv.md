---
type: architecture-decision-record
number: 40
title: "A keychain write past one `security -i` read goes on argv as `-X <hex>`"
date: 2026-11-12
status: accepted
decision_makers: [Stefano Benatti (contributor, #1696), Oleksii PELYKH (maintainer)]
---

# ADR-0040: A keychain write past one `security -i` read goes on argv as `-X <hex>`

## Status

**Accepted** — 2026-11-12, on **#1695**, with the change that implements it (PR #1696), so it is in
force from that merge. This **amends ADR-0002**: its rule "the secret is fed to `security -i` on
**stdin**, never argv" keeps one bounded exception, stated in § Decision. ADR-0002's zero-FFI
decision and its `apple-tool:` reasoning are unchanged. The measurements are recorded in
`build/version-compat.md` § Issue #1695.

**Amended 2026-12-31 (#747) — § Retirement trigger ties a moved bound to the pipe buffer.**
A change that moves the `-i` line bound must keep it below the pipe buffer. Otherwise it must
land the concurrent drain that #747 declined. The decision is unchanged. The pipe-buffer
measurement this amendment rests on is recorded in the decision on #747, not in
`build/version-compat.md`.

## Context

sessiometer writes three kinds of keychain item through `/usr/bin/security`: the canonical
`Claude Code-credentials` item, the isolated-refresh seed (ADR-0002, issue #102), and each
account's stash, which is two items, its credential half and its `oauthAccount` half. Since issue
#39 every write went to `security -i` as one command line on stdin, so the secret never appeared
in a process's argv.

**`security -i` reads each command with one `fgets` into a 4096-byte buffer**, one byte of it the
terminating NUL. A line longer than 4095 bytes, its trailing `\n` included, is split: the first
4095 bytes run as one command and the rest as a second. Nobody measured that limit when #39 moved
the writes to stdin. Measured against `/usr/bin/security`:

| line length, `\n` included | macOS 26 (Darwin 25.6), issue #1695 | macOS 27.0.1 (Darwin 27.0.0), the council on #1696 |
|---|---|---|
| ≤ 4095 | stored whole, exit 0 | one read; the command's own exit status (a failing read exited 44 or 50) |
| 4096–4097 | stored whole, exit 0 | split; exit 0 from the empty second fragment, masking the first fragment's 44 or 50 |
| ≥ 4098 | prefix stored, exit 1 | split, exit 1 (`unknown command`); at 4098 bytes the whole secret was stored in the default keychain, the pinned path cut by its last byte; a prefix where the cut falls inside the secret |

**The split does not fail cleanly.** When it falls inside the quoted `-w` value, the tokenizer
accepts the unterminated quote, so the first fragment **stores a truncated secret**, and it
stores it in the **default** keychain, because the pinned keychain path comes after the secret
and was cut off. A cut that falls after the secret, inside the keychain path, can leave the
pinned keychain too. Measured on macOS 27.0.1 under a sandboxed `HOME` whose default keychain
was a throwaway: a 4098-byte line exited 1 with `security: unknown command "b""`, stored nothing
in the pinned keychain, and stored the whole 3941-byte secret in the default one. Its leftover
fragment `b"` is the keychain path's last byte (the `b` of `.keychain-db`) and the closing
quote, so the first fragment carried the whole `-w` value and a keychain path one byte short.
That path named no existing keychain, and this one measured write landed in the default
keychain. The exit status is the leftover fragment's alone: non-zero when the leftover is a
command, as at 4098 bytes, and 0 at 4096 and 4097 bytes, where it is empty (below). An interior
`\n` in a field splits the line the same way, and a NUL ends the C string early. Before this
change only a `debug_assert!` guarded an embedded newline, and `Cargo.toml` has no `[profile]`
section, so release builds skipped it.

**Exit masking is why the bound is 4095, not 4097.** `security -i` exits with the status of the
last command it ran. At 4096 and 4097 bytes the second fragment is empty and exits 0, so a
first fragment that failed reads as a success. Measured with one failing command,
`show-keychain-info`: exit 50 at 4095 bytes, exit 0 at 4096 and at 4097.

**Real credentials now cross the limit.** Claude Code stores MCP OAuth tokens in the same item,
as `mcpOAuth` beside `claudeAiOauth`. With 8 MCP servers authorised the blob is 3945 bytes of JSON
before the `"` → `\"` escaping, so every write of it overflowed. #1695 observed `capture` failing
with ``keychain stash write via `security` failed (exit status 1)`` after three of four stashes
had stored exactly 3729 bytes of invalid JSON. A swap onto such a stash would write invalid JSON
into the live credential (tracked as #1711).

**Claude Code already writes the same item on argv.** Claude Code 2.1.318 switches to argv once
its own `-i` line, which carries the secret hex-encoded, passes `z=4032` bytes, roughly 2 KB of
JSON. Decoded from the 2.1.318 binary, with `,z=4032` nearby:

```js
if(s.length<=z)u=await $_("security",["-i"],…);else t(`Keychain payload (${n.length}B JSON) exceeds security -i stdin limit; using argv`,…),u=await $_("security",["add-generic-password","-U","-a",o,"-s",a,"-X",i],…)
```

Its threshold is lower than sessiometer's, so every over-length credential that Claude Code itself
saved on this host, which this change then sends to argv here, has already been on argv on this host
through Claude Code's own saves. One write has no such precedent: `sessiometer import` restores
credentials from a migration artifact into this host's stash, and Claude Code has never saved those
credentials on this host. Their earlier argv exposure, if any, was on the source host, and the
actors weighed below are per host. The parity also covers length only: Claude Code's test is
length-only, so a short credential that carries a newline or a NUL stays on its stdin, while
sessiometer sends such a line to argv. No credential Claude Code writes today carries either byte.

**No zero-FFI route keeps such a value off argv.** `add-generic-password` takes a value only from
`-w`, `-p`, `-X` or the `getpass` prompt. None of `security`'s subcommands reads a
generic-password value from a file or from stdin, and `security` reads none from the
environment. `security -i` has no line continuation: backslash-newline gives `unknown command`.

## Decision

**A keychain write goes to `security -i` on stdin when its composed command line is one
well-formed read, and otherwise to argv as `/usr/bin/security add-generic-password -U -s <service>
-a <acct> -X <hex> <keychain>`.** One well-formed read is a line of at most 4095 bytes, its
trailing `\n` included, with no other `\n` and no NUL. A line is never split.

- **One decision, one module.** `src/security_write.rs` holds the only write entry,
  `write_generic_password`, and the pure planner `plan_write`, which composes the `-i` line and
  picks the channel from it before any `security` process starts. The canonical write, the
  isolated-refresh seed and the stash write all call it.
- **Size and shape only.** The channel is chosen from the composed line, which depends on the
  service, the `acct` and the keychain path as well as the payload. Argv is never a retry after an
  `-i` failure.
- **The argv form.** The absolute `/usr/bin/security`, the keychain path as its own trailing argv
  element, stdin null. `-X` stores the decoded bytes, so the item holds exactly what the `-w` form
  would have stored. An in-place `-U` switch between the channels stays one item.
- **`-w` and `-p` never appear on argv.** Each takes a value, and a value-taking flag whose value
  is missing takes the next argument instead. Measured: `add-generic-password -a … -s … -w
  <keychain>` exited 0, stored the item in the **default** keychain, and used the keychain path as
  its password. `-X` is the only value flag on argv, and it always carries its hex.
- **The keychain path is absolute and non-empty**, checked before any process starts. A missing
  path sends the write to the default keychain. A relative one is not resolved against the working
  directory: a keychain created there and named by its bare file name was not found
  (`show-keychain-info`, exit 50, macOS 27). `security` looks such a name up elsewhere, so a bare
  `login.keychain-db` can name the user's own login keychain (inferred, not probed against it).
  The check does not ask whether an absolute path names an existing keychain. The one measured
  write whose path named no existing keychain landed in the default keychain (§ Context), but
  that was an `-i` line split before its keychain path's last byte, which the routing now prevents.
  What either channel does with a whole, absolute path that names no keychain is not measured.
- **A locked keychain stays typed.** A write to a locked keychain exited 152 (`-60008`, "Unable to
  obtain authorization for this operation") on both channels, measured on macOS 27 against a
  password-protected throwaway keychain. It exited at once where no unlock prompt was raised; the
  kind of session that measurement ran in is not recorded. At an unlocked console `security` may
  raise the prompt and wait instead: a later locked write there blocked for its full 6-second
  bound (macOS 27, the point release and the Darwin version not recorded; verify run 6 of
  PR #1696, with a user at the console, 2026-12-30). Exit 152 maps to `KeychainLocked` beside the
  36 that was already mapped.

The same `/usr/bin/security` binary does the write on either channel, so ADR-0002's `apple-tool:`
reasoning is unchanged. On a scratch keychain an `-i` write followed by an argv `-X -U`
overwrite of 5096 bytes left the ACL entries identical and read back byte-exact.

## Alternatives considered

- **Refuse an over-limit write with a typed error.** It keeps sessiometer's own processes off
  argv. Rejected: `capture`, swap and the seed stay unusable for every account that carries MCP
  tokens, and the host exposure stays, because Claude Code writes the same blob on argv anyway. Kept
  only where argv itself fails: past `ARG_MAX` (1048576 here) the spawn fails with `E2BIG` before
  anything is written, and the write returns the typed `Error::KeychainWriteTooLong`. Any other
  failure to start `security` is `Error::KeychainWriteSpawn`.
- **Split the stash into chunks across several items, with argv only for the canonical write and
  the seed.** Rejected: a new stash format and a migration, and a multi-item stash loses the
  single-item `-U` atomicity ADR-0003's no-torn-swap invariant rests on. It removes exposure windows,
  never a secret, because the canonical write and the seed would still need argv.
- **Security.framework via FFI.** It would keep the value off argv. Rejected for ADR-0002's
  load-bearing reason: a write under sessiometer's own code identity re-stamps the partition list
  and evicts `apple-tool:`, so Claude Code's silent read breaks.
- **osascript / JXA through the ObjC bridge, with the secret on stdin.** FFI by proxy. Rejected: the
  writer identity changes, so a partition re-stamp is likely and cannot be checked on a scratch
  keychain, and it adds a trust surface.
- **The `-w` prompt form** (`-w` as the last option, read through `getpass`). Dead: `getpass` keeps
  `_PASSWORD_LEN` (128) bytes and silently drops the rest, and the form cannot target a named
  keychain.
- **Shrink the line** (escape-free quoting, a shorter keychain path). Rejected: it delays the
  failure, and each MCP server Claude Code adds grows the blob again.
- **A config opt-in, refusing by default.** Rejected: broken by default, it pushes onto users a
  call they cannot judge, and the host exposure is unchanged because of Claude Code.
- **Ask Claude Code upstream to store the item differently.** Not a fix sessiometer controls, and
  Claude Code itself already uses argv for the same item.

## Consequences

### Positive

- A credential of any size is stored whole on the item it addresses, or the write fails loudly,
  while `security -i` reads a 4095-byte line whole, as measured on macOS 26 and macOS 27.0.1. On
  those hosts a split write can no longer land in the default keychain, whole or as a truncated
  prefix. The bound is a compile-time constant and nothing checks it on the user's host before a
  write, so a `security` with a shorter read would reopen it; `build/version-compat.md`
  § Issue #1695 (§ Mitigations considered) records the trigger to re-measure on a macOS
  major-version bump.
- Writes whose line is one read stay off argv exactly as before. That is every write today except
  an over-length credential on the canonical item, on the isolated-refresh seed or in a stash,
  and any line that carries an interior newline or a NUL. The planner applies the same test to a
  stash's `oauthAccount` half, so that half too would go on argv if its line ever passed one read;
  at today's sizes it does not.
- The newline and NUL cases, which a release build used to split silently, now go to argv too.

### Negative / trade-offs

- **The rule is no longer absolute.** A write past one `-i` read puts the hex-encoded secret in the
  argv of a `security` process that lives tens to a few hundred milliseconds (measured 20.6–371.6
  ms, mean 77 ms, over 20 writes). That reading holds only while `security` exits without
  waiting. A `security` that waits, as on an unlock prompt in a desktop session, keeps the argv
  live until it exits. Nothing in the write bounds that wait, because a person may be typing the
  keychain password. A write that is cancelled, by a caller's timeout or a dropped task, ends its
  `security` (`kill_on_drop`), so the exposure ends with the write. The kill ends the write too,
  on either channel, so a write still running when it is cancelled may not land. For an isolated
  refresh's step-7 re-stash cut by the refresh tick's whole-cycle timeout, a write that does not
  land loses the freshly rotated token, because the cancelled cycle also deletes the isolated item
  that held the other copy (`src/refresh.rs`). Who that exposes:

  | Actor | Reads the hex on argv? | Already has the secret another way? | Added exposure |
  |---|---|---|---|
  | A same-uid process | Yes | Yes: the `apple-tool:` partition lets any same-uid process run `/usr/bin/security find-generic-password -w` silently | None |
  | Another local non-root user, through setuid-root `/bin/ps` | The kernel denies `KERN_PROCARGS2` across uids (`EINVAL`), but setuid-root `/bin/ps` shows full command lines with no width cap. One naive poller caught 1 of 20 writes | No | **Real**: #39's shared-host threat |
  | Root or an admin | Yes | Yes. While the keychain is unlocked it can read the item itself. A write that waits on an unlock prompt holds the hex on argv while the keychain is locked, but root, or an admin through `sudo`, can replace sessiometer's own binary, which SIP does not protect, and take every credential sessiometer handles that way, with no argv window needed (reasoned, not probed) | Negligible |
  | Endpoint Security or EDR exec telemetry (`es_exec_arg`, `eslogger`) | Yes: every exec argument | No. The token can land in third-party telemetry, retained off the machine | **Real** on managed Macs |
  | BSD process accounting | No: `ac_comm` only | — | None |
  | The unified log | No marker in 21 writes, read as non-root (weak evidence) | — | None observed |

  For an over-length credential that Claude Code saved on this host, Claude Code puts the same
  secret on argv here on its own saves, so this adds exposure windows, not a new class of exposure.
  An over-length credential that `sessiometer import` writes into the stash has no such precedent
  on the importing host, so that write is its first argv exposure there. A short credential
  carrying a newline or a NUL would be a new exposure, because Claude Code keeps such a line on
  stdin; none is written today. An over-length `oauthAccount` stash half would be a new exposure
  too, with no Claude Code parity: Claude Code never puts that half on argv, and it carries the
  account's email. Its size makes it unexpected today, though nothing enforces that. `SECURITY.md`
  tells users to re-authenticate if exec logs that may hold such a write are exposed.
- **`Command`'s argv copies cannot be zeroized.** The hex string sessiometer builds is
  `Zeroizing`, but the copies `tokio::process::Command` and the kernel make of it are not.
- **A named test pins the rule.** `security_write::formulate_tests` pins the routing at 4095 and
  4096 bytes and on an interior `\n` or a NUL, the argv form, and the absence of `-w` and `-p`.
  `the_blob_never_appears_in_the_process_argv_at_a_4095_byte_line` and its stash and seed siblings
  pin that a 4095-byte line keeps the secret out of the live argv. The 4095 constant belongs to
  Apple's binary. Every live 4095-byte `-i` test this change added (those argv checks, the seed and
  stash round trips,
  `the_canonical_write_starts_its_planned_runner_on_both_sides_of_the_interactive_line_limit`, and
  `write_generic_password_runs_the_runner_its_channel_decision_names`) first runs
  `test_support::assert_the_host_reads_a_4095_byte_interactive_line_whole`, so it fails on any
  shrink of the read bound before it writes. The contributor's canonical round trip,
  `write_round_trips_a_blob_on_both_sides_of_the_interactive_line_limit`, runs no such check, and
  catches only a shrink of three bytes or more. A shrink of one or two bytes splits a 4095-byte
  line with an empty second fragment, which stores the write whole and exits 0, so that round trip
  passes over it. `a_failing_command_on_a_4095_byte_interactive_line_keeps_its_own_exit` catches
  that case too: a read-only `show-keychain-info` that fails on a 4095-byte line must keep its
  non-zero exit.

## Retirement trigger

Two events change the exception, and they reach different parts of it.

- **The first event is a `security` with a larger line buffer.** It retires the length half
  only. On a confirmed longer `-i` line, re-measure the bound and move it, so the lines that now
  fit one read go back to stdin. A line past the new bound stays on argv. So does a line with an
  interior `\n` or a NUL, whatever the buffer's size, because a longer read does not make such a
  line one well-formed command.
  **Amended 2026-12-31 (#747), see § Status:** a moved bound must stay below the pipe buffer, or
  the same change must land the concurrent drain that #747 declined. The reason is that
  `run_interactive_write` writes the whole line before it drains stderr. The pipe buffer measured
  is the 64 KiB a fresh pipe takes with no reader on macOS 27 (Darwin 27.2.0). Only a fresh pipe
  was measured: the smallest buffer the kernel gives a pipe under memory pressure was not. The
  measurement is recorded in the decision on #747, not in `build/version-compat.md`. If the drain
  is ever done, only the `tokio::join!` form over the borrowed line is acceptable. A spawned
  writer task would need its own copy of the secret.
- **The second event is an option that reads a generic-password value from stdin or from a
  file.** It retires the argv exception wholly. Only that event sends every write back off argv.

The first event has a detector in the default `cargo test` run on macOS:
`a_failing_command_on_a_4095_byte_interactive_line_keeps_its_own_exit` asserts that a failing
4096-byte `show-keychain-info` line exits 0, masked by its empty second fragment. A `security` that
reads a 4096-byte line whole keeps that command's own non-zero exit, so the test fails there. That
failure is the signal to re-measure the bound and move it. The same change moves the detector and
every pin sized from the literal 4095 or 4096 to the new bound, in `security_write`'s tests and in
the caller formulate modules alike (`build/version-compat.md` § Issue #1695 names them). A raised
bound fails the pin on its value and every pin that expects a 4096-byte line on argv, and the
formulate modules' docs allow the edit, because the rule they pin changes. The newline and NUL
routing stays as it is. Nothing detects the second event; it needs a reading of
`security`'s own options.

The falsifier of the accepted exposure is Claude Code dropping its own argv fallback. While Claude
Code puts the same secret on argv, sessiometer's writes add windows only, an import's first write
on a new host aside. If it stops, sessiometer's writes become the only argv exposure for these
items, and the stash-splitting alternative above gains weight for the stash, though the canonical
write and the seed would still have no other channel.
