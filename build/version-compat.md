# Pre-build empirical checks (H0–H3) — results ledger

## Supported Claude Code range

<!-- Machine-readable: the two `CC_SUPPORTED_*` lines below are parsed by
     scripts/check-cc-version.sh, by scripts/check-readme-cc-range.sh (issue #1279, with the
     same anchored grep), and by src/cc_version.rs's `the_baked_range_matches_the_ledger`
     test, which `include_str!`s this file — so a reformat can break them independently, and
     a new parser belongs in this list. All three key on the `-` list-item prefix, which is
     what excludes this comment; the two greps additionally anchor that `-` at column 0,
     which the Rust filter's `trim_start()` does not, and the Rust test additionally
     requires a bare `x.y.z` with no trailing remainder.
     Keep the `- CC_SUPPORTED_MIN: x.y.z` / `- CC_SUPPORTED_MAX: x.y.z` format stable. -->

- CC_SUPPORTED_MIN: 2.1.181
- CC_SUPPORTED_MAX: 2.1.217

This range is the **authoritative provenance record** of sessiometer's Claude Code verification —
it states which CC builds the findings were **last verified against**; it does not gate anything
(demoted from a release gate in #716). Every reverse-engineered assumption recorded in this
ledger — the keychain-service derivation (#100), the credential-refresh lifecycle (#101), the
`oauthAccount`/token orthogonality (H2) — was verified against Claude Code in `2.1.181`–`2.1.217`
on macOS `26.5.1`–`26.5.2` / Darwin `25.x`. A CC release outside this range may silently change
those internals, but "silently" no longer means "with no other signal": the most dangerous drift —
a changed keychain-service derivation, which would make `sessiometer` target the wrong item — is
caught at **runtime** by the #714 behavioral canary (the daemon re-verifies the derivation at boot
and before every credential-swap write — its own swaps and `use`, `--force` included — and refuses
the write on drift). Detection therefore lands where the risk lands — the user's machine — and this
range records what was verified rather than blocking a release. There is **no runtime version
advisory**: the installed `claude`'s version was never a control (a matching version number does not
prove the reverse-engineered internals are unchanged, nor a mismatched one prove they changed), so
the #715 startup/`status` advisory was removed in #716. The residual findings the canary does not
re-check (the refresh lifecycle, H2/H3 adoption semantics) are covered by this **provenance
record** — surfaced in `sessiometer --version`, this ledger, and ADR #717 — not by a runtime check.

The range is **spot-verified, not exhaustive**: the range-underwriting findings were established on
`2.1.181` and re-verified on `2.1.195` (#145), `2.1.197` (#130) and `2.1.217` (#552). Builds between
those points are covered by the range but were not individually walked. (The `2.1.207` work —
#470's scrub observation and #466's knob-absence spike — is deliberately **not** in that list:
per #470's own "Does NOT widen the supported range" section, it characterizes an auth
failure-mode and does not re-verify the findings the range records.)

Consumers of this range:

- The **README** states it for users (`## Prerequisites`) — the user-facing surface required
  because a released binary must declare which CC it was verified against. Pinned by
  [`scripts/check-readme-cc-range.sh`](../scripts/check-readme-cc-range.sh), which the `doc-gates`
  CI job runs on **every** PR: it rebuilds this section's claim from the two lines above and
  requires the README's `## Prerequisites` section — that section specifically, not the file at
  large — to state it verbatim as one contiguous unit, covering both the CC range and the host
  range (`on macOS … / Darwin …`), which has no machine-readable form anywhere — only this
  section's prose and the README's copy of it. Since #1317 it also requires that section to
  state **no other** claim in that shape: containment alone was satisfied by a section carrying
  the correct sentence beside a stale one, which is the shape a widening leaves behind, so
  widening the range means deleting the superseded sentence rather than adding a new one next
  to it. Distinct statements, so restating the same correct claim twice is not drift.
  Since #1354 that same exclusivity rule binds **this file** — whole-file, not one section, and
  exit 2 rather than 1 because an inconsistent authority means nothing can be compared. So a
  superseded range recorded here must be written as a bare `X`–`Y` pair, WITHOUT the
  `on macOS … / Darwin …` clause: with that clause it is a second claim in the canonical shape
  and `doc-gates` fails. That is already this file's convention (see #552's widening record); the
  rule makes it enforced rather than merely habitual.
  Until #1279 this copy was pinned by nothing and stayed correct only until someone widened the
  other two consumers.
- [`scripts/check-cc-version.sh`](../scripts/check-cc-version.sh) re-verifies the installed `claude`
  against the two lines above, and also asserts the README still states this range (so the
  user-facing copy can't silently drift past a release); the pre-release
  [`build/release-checklist.md`](release-checklist.md) runs it as an **advisory provenance
  check** — an out-of-range `claude` informs the release rather than blocking it (#716; the
  stale-README arm is the one exit-1 cause the checklist still says to fix before tagging,
  since that means the *published* provenance is wrong). It is **not** the CI backstop for the
  README, and cannot be: it is wired into no workflow, and its README verdict is computed before
  a `claude --version` probe but only reported after it, so where no `claude` exists it exits 2
  with the verdict unprinted. `check-readme-cc-range.sh` above is the arm that runs in CI (#1279).
- [`src/cc_version.rs`](../src/cc_version.rs) bakes the two values in as constants and surfaces them
  as a neutral provenance line in `sessiometer --version` (issue #716) — a record printed always,
  with no `claude` probe (the #715 runtime advisory was removed in #716). A shipped binary cannot
  read this ledger, so the range must be compiled in; its `the_baked_range_matches_the_ledger` test
  makes this file a compile-time input and fails if the constants drift from the two lines above.
  **Widening the range here therefore requires updating `CC_SUPPORTED_MIN` / `CC_SUPPORTED_MAX` in
  that module in the same change.**

When a CC bump moves the installed version **above** `CC_SUPPORTED_MAX`, re-verify the
version-sensitive findings below — at minimum **H3** (fresh-start adoption) and the **#100**
keychain-service derivation (`n1()`) — then widen the range here and update the two consumers
that copy it: the README's `## Prerequisites` range, and the `CC_SUPPORTED_MIN` /
`CC_SUPPORTED_MAX` constants in `src/cc_version.rs`. The `doc-gates` job's
`scripts/check-readme-cc-range.sh` catches a stale README on every PR; `cargo test` catches stale
constants; `scripts/check-cc-version.sh` re-checks the README at release time as well, but runs
only when a maintainer invokes it.

The acceptance record for issue [#16](https://github.com/alexey-pelykh/sessiometer/issues/16): a
one-time empirical verification of the macOS credential mechanism, run **before** the swap engine
(#6) is built. The verification was originally driven by a bash harness + runbook; now that the
read/write primitives are ported to Rust and test-covered
([#2](https://github.com/alexey-pelykh/sessiometer/issues/2), `src/keychain.rs`), that harness has
been **retired** — its findings are permanently captured here, and the automated re-verification
path is the `security`-CLI round-trip test in `src/keychain.rs`. Two accounts used below as **A**
(primary) and **B** (secondary).

## Environment

| Field | Value | How captured |
|---|---|---|
| Claude Code version | `2.1.181` | `claude --version` |
| macOS version | `26.5.1` | `sw_vers -productVersion` |
| macOS build | `25F80` (Darwin 25.x) | `sw_vers -buildVersion` |
| Run | 2026-06-25 → 2026-06-26 (R1) | — |

## Results at a glance

| Check | Result | Reshapes |
|---|---|---|
| **H3 — fresh-start adoption** | ✅ **PASS** — a fresh `claude` fully adopts a CLI-written (token + `oauthAccount`) pair | #6 swap is feasible (restart-based, proven) |
| **H3 — running-session (mid-swap)** | 🟡 **Very likely** (strong inference via `/login` equivalence; restart fallback proven) | #6/#12 hot-swap path |
| **H2 — keychain vs `oauthAccount`** | ✅ **RESOLVED** — orthogonal: **token = auth/quota**, **`oauthAccount` = display**; mismatch tolerated, no re-auth | #6 co-write is **best-effort** (display), not atomic-critical |
| **H1 — stash survives `/login`** | ✅ **PASS** — namespaced stash intact after a login as B | #4 capture |
| **H0 — locked-keychain read** | ⚠️ **TTY prompts, not exit 36** — interactive context artifact | #13 (daemon must read non-interactively) |

Legend: ✅ PASS · ⚠️ caveat · 🟡 strong-inference

---

## The model (what the run established)

**The keychain token and `~/.claude.json` `oauthAccount` govern different things — they are orthogonal.**

- **Keychain `Claude Code-credentials` token = the bearer credential.** It is the *only* token present, so
  in H2 test 3a (token=B, `oauthAccount`=A) the request that succeeded was authenticated as **B** while
  `/status` *displayed* A. ⇒ **the token is what reroutes auth/quota** — this is the functional swap.
- **`~/.claude.json` `oauthAccount` = identity/display only** (it contains account metadata —
  `emailAddress`/`accountUuid`/`organizationName` — **no bearer token**). It drives what `/status` shows,
  is re-read live, and a token/`oauthAccount` mismatch is **tolerated** (no re-auth, request still served).
- **`login.keychain-db` is the store** (run 1: A-vs-B blobs differ by sha256; `mdat` bumps per `/login`).
  The Data-Protection-Keychain worry is dead; `/usr/bin/security` reads/writes it. The item's `acct`
  attribute is the **macOS username**, never the Claude account.

This fully explains run 1's "the swap did nothing": swapping the token alone *did* reroute quota to B,
but the display stayed A (config untouched) and both accounts share `displayName` "Oleksii" → invisible.

## Per-check detail

**H3 — fresh-start adoption — ✅ PASS.** `set_state A` (co-write token+`oauthAccount`) → fresh `claude`
`/status` resolved to A (email + org); `set_state B` → resolved to B. A `security`-written consistent
pair is honored on launch. ⇒ #6 can perform a swap and a (re)started `claude` uses the new account.

**H3 — running-session (mid-swap) — 🟡 very likely hot-swappable (strong inference).** Not bench-isolated
here — `/status` re-reads config and masks whether a *running* session re-reads the *token*. But the owner
reports, from daily use, that running `claude /login` in one terminal makes **all** running `claude`
sessions adopt the new credentials with no restart. `/login` ends with the same two writes our swap makes
(keychain token + `~/.claude.json`); the cross-instance propagation is almost certainly driven by the
`~/.claude.json` change (a shared file every instance watches), which our `set_state` reproduces.
**Residual assumption:** the reload re-reads the keychain *token*, not only config — strongly implied by
"all claudes use new *credentials*." **Confirm** (optional, ~2 min): guide § "Optional: garbage-token
confirm." **Fallback:** restart-based swap is proven (above), so #6 is unblocked regardless.

**H2 — keychain vs `oauthAccount` — ✅ RESOLVED.** Both mismatches (token=B/cfg=A and token=A/cfg=B) ran a
request successfully, with **no re-auth**, and `/status` followed **config**, never reconciling. ⇒ the two
are orthogonal (see model). #6's `oauthAccount` co-write is **best-effort for display honesty (#9)**, not
atomic-critical for function.

**H1 — stash survives `/login` — ✅ PASS.** Stashed A under `Sessiometer/acct-A`, ran `claude /login` as B,
read the stash back: blob byte-matches A. ⇒ #4 can stash per-account credentials under a namespaced item
that survives logins.

**H0 — locked-keychain read — ⚠️ TTY-prompt artifact, not exit 36.** A locked-keychain read in an
interactive terminal produced a **UI unlock prompt** + `exit=0`, not `errSecInteractionNotAllowed` (36).
That is the *interactive* context (the CLI is allowed to prompt). A background daemon (no UI) is the
context that yields 36. ⇒ #13: the daemon must read with **interaction disabled** (so a locked keychain
fails deterministically with 36) and/or **pre-check lock state** — it must **never** trigger an
interactive prompt. This run validated the interactive path, not the daemon path.

## Downstream design impact (propagated to the issues)

- **#6 (swap engine):** swap = write the keychain token (functional reroute) **and** co-write
  `~/.claude.json` `oauthAccount` (display) — i.e. **replicate `/login`'s writes** to inherit its
  proven cross-session propagation. Co-write is best-effort, not atomic-critical. Restart-based swap is
  the proven fallback. If propagation ever fails, `/login` may emit an extra signal we must reproduce.
- **#12 (mid-turn swap):** the credential-cut core — a concurrent reader across a forced swap sees a
  clean A→B cut and never a torn blob — is now demonstrated in CI against the real `security` CLI
  (`src/swap.rs` `tests::mid_turn_live`), resting on the atomic `-U` write. The fully-live tail (a
  running session adopts B on its next request; the in-flight request absorbs ≤1 transparently-retried
  401) still needs a live Claude token: hot-swap (no restart) is very likely viable via the
  `/login`-style propagation above — confirm with the garbage-token test before relying on it;
  otherwise restart on swap (the proven fallback).
- **#4 (account capture):** capture must stash **both** the keychain token **and** the `oauthAccount`
  block per account (H1 confirms the stash survives `/login`).
- **#13 (edge cases):** read the keychain **non-interactively** (expect 36 on lock); pre-check lock state;
  never let the daemon raise an interactive unlock prompt.
- **#9 / #17 (status / roster):** key accounts by `emailAddress` / `accountUuid`, **never** `displayName`
  (two distinct accounts shared the display name "Oleksii").

## Provenance

- Checks defined by issue #16 (`phase:0-smoke`, milestone 0.1.0). R1 (corrected, de-confounded) is the run of record.
- Keychain mechanics (`/usr/bin/security` false-proxy, partition re-stamp on `kSecValueData` write, DPK-vs-legacy
  backing) from the `macos-keychain-internals` skill — empirically observed on Darwin 25.x, under-documented by
  Apple, version-dependent; re-verify on macOS major bumps.
- CC 2.1.181 · macOS 26.5.1 / 25F80.

---

# Issue #39 — off-argv credential write (the swap-write argv exposure)

The follow-up to the #2 residual risk: the swap write passed the credential blob as a
`security add-generic-password … -w <blob>` **argument**, briefly visible in the process table
(`ps`). On a multi-account / shared host that is a real exposure. This records the empirical
resolution, verified against `/usr/bin/security` on the same platform (macOS 26.5.1 / 25F80,
Darwin 25.x), 2026-06-29.

## Finding — `security -i` accepts the write off-argv ✅

`security -i` reads commands from **stdin** and dispatches them internally, so the spawned
process's argv is only `/usr/bin/security -i` — the blob never appears on argv. A full
`add-generic-password -U -s <svc> -a <acct> -w <blob> <keychain>` command (the keychain pinned
**inside** the stdin command) writes correctly and round-trips byte-exact. Adopted: both write
paths exercised during a swap — `keychain::RealCredentialStore::write` (the canonical token) and
`stash::…add_item` (the two stash halves) — feed the command on stdin. A swap performs three such
writes; all three are now off-argv.

Through 2026-11-12 "a full command writes correctly" and "all three are now off-argv" held only for
a line of at most 4095 bytes, which nobody measured here: a longer line is split and stores a
truncated secret. Since #1695 a write whose line is not one well-formed read goes on argv as
`-X <hex>` instead — see § Issue #1695 and ADR-0040.

## Escaping — double-quote, backslash-escape `\` and `"`

The interactive tokenizer is **not a shell**: inside `"…"`, whitespace and `$`, backticks, `;`,
`|`, `&`, `(` … are all literal. Wrapping each field in `"…"` and escaping `\` → `\\` and
`"` → `\"` carries an arbitrary single-line byte string as exactly one argument. Validated
byte-exact across 10 adversarial payloads (spaces, quotes, backslashes, shell metacharacters,
realistic OAuth JSON, leading-dash, hex) and re-asserted in CI by the `real_cli` metacharacter
round-trip tests in both modules.

## Exit-code contract — preserved

`security -i` propagates the inner command's exit status **unchanged** — the load-bearing property
here. (It reports the status of the **last** command it ran. For a line split at 4096–4097 bytes
that is an empty fragment's exit 0, which masks the real command's failure — § Issue #1695.)
Observed interactive-vs-direct, byte-for-byte: not-found `44 == 44`; a usage/parse error `2 == 2`; a
locked-keychain write surfaced the same raw exit either way (`152` in this probe context). The
specific locked-write code is immaterial to #39: `finish_write` / `keychain_error` / `stash_error`
are untouched, so whatever code `security` returns maps exactly as it did on the old argv path. (The
`36 → KeychainLocked` mapping and the broader daemon lock-handling remain #13's scope — see the H0
row above for why a lock can surface differently by context.) The move to stdin changes the input
channel, not the status. (Since #1695, `152` maps to `KeychainLocked` beside `36`: § Issue #1695
measured it as the locked-keychain write exit on both channels.)

## Identity / partition list — unchanged

Still `/usr/bin/security` (the `apple-tool:` code identity), so the partition-list and ACL
guarantees recorded for #16/#2 (and in the `macos-keychain-internals` skill) are untouched — `-i`
changes the **input channel**, not the writer's identity.

## Verification — the blob is absent from argv during a write

Holding the child's stdin open keeps `security -i` alive *after* it runs the write, so its argv
can be read deterministically (not racily): `ps -o command= -p <pid>` shows only
`/usr/bin/security -i`; a sentinel blob is absent, and the item is confirmed written. Encoded as
the CI test `keychain::tests::real_cli::the_blob_never_appears_in_the_process_argv`.

## Rejected alternative — `-w` as the last option (interactive prompt)

`add-generic-password … -w` with no value *does* prompt for the secret, but via `getpass` on
`/dev/tty` **with confirmation** (`password data for new item:` / `retype password for new item:`),
not stdin — unusable for a TTY-less daemon. It also cannot pin an explicit keychain alongside the
prompt (BSD getopt stops permuting at the first positional, so a trailing `-w` after the keychain
path is rejected). Not adopted.

## Residual

- **Embedded newline**: the interactive reader is line-based, so a payload containing `\n` would
  break the command. Real payloads never do (single-line OAuth JSON; the stash `oauthAccount` half
  is pure-ASCII hex), and the failure is **loud, not silent** — the command exits non-zero, so the
  write is reported failed rather than writing a truncated item. Guarded by a `debug_assert!`.

  Through 2026-11-12 this entry read as above. That was **wrong when written, not drift**: a split
  line is not a clean failure. The first fragment runs as a command of its own and, when the cut
  falls inside the quoted secret, stores a truncated secret, in the default keychain when the
  pinned path was cut off. For an embedded newline the leftover fragment then exits non-zero. A
  line over 4095 bytes is split the same way, but its exit depends on its length: from 4098 bytes
  on, the leftover fragment exits non-zero; at 4096 and 4097 bytes the leftover fragment is empty
  and exits 0, which masks the first fragment's status (§ Issue #1695). The `debug_assert!` is
  compiled out of a release build. Measured and corrected under issue #1695, which now routes any
  line that is not one well-formed read to argv `-X <hex>` (§ Issue #1695; ADR-0040).
- **Kernel pipe buffer**: the blob transits a pipe to the child. That is process-private (unlike
  world-readable argv) and inherent to any off-argv hand-off; the in-process heap copy of the
  escaped command is `Zeroizing` (wiped on drop). ("World-readable argv", qualified under #1695:
  the kernel denies `KERN_PROCARGS2` across uids, but setuid-root `/bin/ps` reads every user's
  full command line anyway, so another local user can read argv.)

CC 2.1.181 · macOS 26.5.1 / 25F80 · sessiometer #39.

---

# Issue #100 — keychain service name under a non-default `CLAUDE_CONFIG_DIR`

sessiometer hard-coded the bare service `Claude Code-credentials`. Claude Code suffixes that name
under a non-default `CLAUDE_CONFIG_DIR`, so a CC instance in an isolated config dir was invisible
to every keychain site (read/poll, swap-write, resolve). This records the **exact** derivation, read
from the CC 2.1.181 binary itself — `~/.local/share/claude/versions/2.1.181`, 2026-06-30 — because
the issue's prose described a different (wrong) normalization.

## Finding — the derivation is `sha256(raw env value)[..8]`, NOT an expanded path ✅

The service name is built by CC's `n1("-credentials")` (decoded from the binary):

```js
function n1(e=""){                                      // e = "-credentials" for the credential item
  let t=process.env.CLAUDE_SECURESTORAGE_CONFIG_DIR,
      n=t!==void 0?!t:!process.env.CLAUDE_CONFIG_DIR,    // suffix-ABSENT gate
      r=t!==void 0?t.normalize("NFC"):sr(),              // value HASHED
      o=n?"":`-${createHash("sha256").update(r).digest("hex").substring(0,8)}`;
  return `Claude Code${Is().OAUTH_FILE_SUFFIX}${e}${o}`  // Is() = OAuth config; "" on prod
}
sr = ()=>(process.env.CLAUDE_CONFIG_DIR ?? join(homedir(),".claude")).normalize("NFC")
```

So `service = "Claude Code-credentials" + suffix`, where:

- suffix = `""` when `CLAUDE_CONFIG_DIR` is **unset or empty** (and `CLAUDE_SECURESTORAGE_CONFIG_DIR`
  unset) — the default config dir, unchanged from prior usage (no regression).
- else suffix = `-` + lowercase-hex `sha256( NFC(value) )`, **first 8 chars**.
- The hashed `value` is the **raw env-var string**, NFC-normalized — **no path expansion of any
  kind**: no `~` expansion, no relative→absolute, no trailing-slash strip, no realpath/symlink. (The
  issue's "AC sketch" claimed all of those; the binary disproves it. The hash is over the literal
  `CLAUDE_CONFIG_DIR` bytes, NFC-normalized, nothing more.)
- `CLAUDE_SECURESTORAGE_CONFIG_DIR` takes **precedence** when defined: a non-empty value is the
  hashed value (and `CLAUDE_CONFIG_DIR` is not consulted); a **defined-empty** value forces the bare
  name. Replicated faithfully — a CC instance with it set would otherwise be mis-targeted.
- `OAUTH_FILE_SUFFIX` is read from `Is()`, CC's OAuth config resolver, and has exactly two
  selectors: the **build environment** and **`CLAUDE_CODE_CUSTOM_OAUTH_URL`**. The environment
  function is hardcoded `return"prod"` in a shipped binary, so the base value is `""` —
  `-local-oauth` is the local-build literal and is unreachable in a release, and the staging base
  is `void 0`, which falls back to prod's `""`. A `CLAUDE_CODE_CUSTOM_OAUTH_URL` on CC's
  approved-endpoint allow-list then overrides it to `-custom-oauth`; an off-list value throws
  rather than falling through. Both directions, because the converse is the one a reader needs:
  **an approved `CLAUDE_CODE_CUSTOM_OAUTH_URL` ⇒ `-custom-oauth`**, and **a non-empty suffix ⇒
  that variable or a non-prod build**. `CLAUDE_CODE_OAUTH_CLIENT_ID` does **not** select it — its
  read sits immediately after the custom-URL branch and assigns `CLIENT_ID` alone, so an inherited
  client id cannot move CC's keychain item to a service name this crate does not read.

  Through 2026-08-15 this entry read "non-empty (`-local-oauth` / `-custom-oauth`) **only** for a
  custom OAuth client id (`CLAUDE_CODE_OAUTH_CLIENT_ID`)". That was **wrong when written, not
  drift**: the 2.1.181 binary this section is pinned to already shows the selectors above,
  structurally identical to 2.1.217 and 2.1.232. It was consumed as authoritative once (#1009 /
  PR #1267), where it produced a false mechanism that an independent binary walk caught before
  merge — `73e0a3f`'s body records the retraction, so nothing permanent carries it. Corrected
  under issue #1268.

## Ground truth (CC's exact expression, via `node`)

`sha256(value.normalize("NFC")).digest("hex").slice(0,8)` — NFC is the identity for ASCII paths:

| `CLAUDE_CONFIG_DIR` | service name |
|---|---|
| unset / empty | `Claude Code-credentials` |
| `/abs/path` | `Claude Code-credentials-6d80187b` |
| `/opt/cc` | `Claude Code-credentials-34fd9c6e` |

Pinned as `keychain::tests` assertions, so the Rust derivation is proven byte-for-byte against CC,
not merely self-consistent.

## NFC — hash raw bytes, refuse non-ASCII (no Unicode-normalizer dependency)

CC hashes the **NFC** form. For an ASCII config-dir path NFC is the identity, so hashing the raw
bytes is byte-exact — and the crate hand-rolls its primitives (`sha256`, hex) to keep the dependency
graph minimal, so pulling a Unicode-normalizer crate for the rare non-ASCII tail is disproportionate.
A non-ASCII value could differ between its NFC form and its raw bytes, so rather than silently
address the **wrong** keychain item, resolution **refuses** with `Error::NonAsciiConfigDir`. The value
is read as bytes (`OsStrExt`), never `to_string_lossy` — a lossy decode would hash different bytes
than CC sees.

## Verification

`canonical_service_from` is pure (the env read lives in `canonical_service`), so every arm — default,
empty, suffixed (`/abs/path`, `/opt/cc`), `CLAUDE_SECURESTORAGE_CONFIG_DIR` precedence, defined-empty,
non-ASCII refusal — is unit-tested without mutating process env. The `security`-CLI round-trip test
(`keychain::tests::real_cli`) still passes against the bare base name (its `for_keychain` store pins
the base, hermetic against ambient `CLAUDE_CONFIG_DIR`).

CC 2.1.181 · macOS 26.5.1 / 25F80 · sessiometer #100.

---

# Issue #101 — isolated-`CLAUDE_CONFIG_DIR` credential-refresh lifecycle (spike)

The knowledge gate for the isolated-refresh **engine** ([#102](https://github.com/alexey-pelykh/sessiometer/issues/102)):
the engine seeds a managed account's credential into an isolated `CLAUDE_CONFIG_DIR`, spawns `claude -p`
so Claude Code performs its **own** credential refresh in that dir's isolated keychain item, and reads
the refreshed token back. This validates the six lifecycle facts that gate the build, decoded from the
stock **CC 2.1.181** binary (`~/.local/share/claude/versions/2.1.181`, 2026-06-30) — the method #100
used — plus **safe isolated live probes**. Provenance / redaction: every probe used **FAKE non-secret
tokens** (clearly labelled); no real token was ever read or logged; keychain inspection was metadata-only
(`dump-keychain`, no `-d`). The machine ran a live sessiometer daemon (pid-confirmed) managing 3 real
accounts; a **real** credential refresh was therefore **deliberately not performed** (a real refresh
exchanges a real refresh token — rotation could invalidate a managed account and race the daemon's swaps,
violating the issue's zero-impact mandate). After the probes the login keychain was byte-identical to
its starting state and the daemon untouched.

## Results at a glance

| AC | Question | Verdict | Evidence |
|---|---|---|---|
| **1** | CC refreshes in the isolated dir's own keychain item, seeded beforehand | ✅ **CONFIRMED** | binary (read path = `n1()`-resolved service) + live (seeded fake → CC used it) |
| **2** [BUILD-BLOCKER] | apple-tool: read-back succeeds **silently** after CC's own save | ✅ **FAVOURABLE — no heal-write** | binary (CC saves via apple-tool: `security`) + live (silent read-back of a CC-written item) + CI (`real_cli`) |
| **3** | `expiresAt` across repeated runs: sliding vs capped | ⚠️ **CC-side SLIDING (proven); server-side residual** | binary (store = `now+expires_in*1000`, no cap). Multi-day server datum → #102 telemetry / operator probe |
| **4** | Exact path-normalization before hashing the suffix | ✅ **CONFIRMED = #100** | binary (#100 `n1()`) + live (sha256/node cross-check + 401 at the suffixed item) |
| **5** | Minimal isolated `.claude.json`; proactive vs near-expiry | ✅ **CONFIRMED** | binary (`pQ` 5-min window + proactive scheduler) + live (print-mode = no onboarding; CC auto-writes `.claude.json`) |
| **6** | Simplification: honor a seeded plaintext `.credentials.json` + write back there | ✅ **REJECTED on macOS** | binary (`uc()` keychain-PRIMARY, plaintext-FALLBACK, migrate-to-keychain on save) |

Legend: ✅ resolved · ⚠️ partially resolved (residual named)

> Symbol names below (`n1`, `uc`, `pQ`, `E$s`, `HRr`, `kun`, `ZE`, `vO`, `Bn`/`Fb`, `Doe`) are the
> minified identifiers in CC 2.1.181; quoted expressions are decoded verbatim from the binary.

## AC-1 — CC refreshes in the isolated item, seeded beforehand ✅

CC's credential **read** resolves the service through `n1()` (the #100 config-dir-suffix function) and
reads the macOS-username `acct` with `-w`:

```js
await Bn("security",["find-generic-password","-a",vO()/*=$(whoami)*/,"-w","-s",n1(Doe)],…)
```

So under `CLAUDE_CONFIG_DIR=<dir>` CC reads exactly `Claude Code-credentials-<sha256(NFC(<dir>))[:8]>`,
acct = macOS username — the item the engine seeds. **Live**: a fake credential seeded at the computed
suffixed service (`…-e9e8e7bd` for the probe dir) made `claude -p` return `Failed to authenticate. API
Error: 401 Invalid bearer token` — distinct from the empty-dir `Not logged in · Please run /login`,
proving CC located, read, and *used* the seeded isolated item. (The default config dir does **not**
fall back to the suffixed item, and vice-versa — confirmed in #100.)

## AC-2 — apple-tool: read-back is silent after CC's own save ✅ (BUILD-BLOCKER cleared)

**This was the gating risk: if CC saved the refreshed token via the Security.framework SDK as its own
team identity, that write would re-stamp the item's partition list to CC's `teamid:` and evict
`apple-tool:` — and sessiometer's `security -w` read-back would then raise a SecurityAgent prompt /
hang.** (`macos-keychain-internals`: a `kSecValueData` write re-stamps the partition to the *writer's*
identity.)

Decoded, CC's save (`update(e)`) writes through the **Apple-signed `security` CLI** — the *same*
identity sessiometer uses, not the SDK:

```js
async update(e){ … let r=Oe(e), o=Buffer.from(r,"utf-8").toString("hex"),
  s=`add-generic-password -U -a "${vO()}" -s "${n1(Doe)}" -X "${o}"\n`;
  if(s.length<=CDu/*4032*/) await Fb("security",["-i"],{input:s,…})        // PRIMARY: security -i on stdin
  else await Fb("security",["add-generic-password","-U","-a",n,"-s",t,"-X",o],…) // argv fallback (large payload)
}
```

`add-generic-password -U` is an atomic in-place update; the blob is the credential JSON hex-encoded via
`-X` (sessiometer seeds raw via `-w`; both store identical bytes, both read back byte-exact with `-w`).
The native Security.framework symbols present in the binary (`SecItemAdd`, `kSecValueData`, …) are
dynamic-link symbols in a CoreFoundation/Security symbol cluster, **not** the credential code path —
every credential read/write/delete site spawns `security`.

⇒ Writer identity is `apple-tool:` throughout (CC saves, sessiometer seeds, sessiometer reads — all via
`/usr/bin/security`). The partition list is never re-stamped away from `apple-tool:`, so the read-back
**succeeds silently. No apple-tool: heal-write is required before reading.**

**Live**: a CC instance, on a 401, rewrote the login-keychain item in place via its apple-tool: path
(see the dead-token bonus below); a subsequent `security find-generic-password -w` read-back returned
**exit 0, silent** — a direct observation of "CC wrote the item → apple-tool: read-back is silent." **CI**
corroboration: `keychain::tests::real_cli` seeds via `security`, rewrites via sessiometer's `security
-i`, and reads via `security -w`, all green in non-interactive CI (a partition mismatch would surface
as exit 36 / hang).

## AC-3 — `expiresAt` evolution: CC-side sliding (proven); server datum residual ⚠️

> **Update 2026-07-28 (issue #876)**: open **question 2** below is now **resolved NEGATIVE** and
> **triggers this section's own "fixed-cap ⇒ reassess" contingency** — see the
> **"AC-3 question 2 — RESOLVED NEGATIVE"** subsection at the end of this section.
> Question 1 (access-token slide-vs-cap) remains open.

CC stores the refreshed expiry **verbatim from the server, with no client-side cap**:

```js
return {accessToken:e.access_token, refreshToken:e.refresh_token, expiresAt:Date.now()+e.expires_in*1000, …}
// refresh-success handler: {access_token:l, refresh_token:c=e/*keep old RT if response omits one*/, expires_in:u}=a, d=Date.now()+u*1000
```

So **CC-side the window SLIDES** — each successful refresh sets `expiresAt = now + expires_in`; CC
never caps it. Whether the *feature* delivers durable value over many days therefore reduces to two
**server** properties, both carried in the `/v1/oauth/token` response (which includes both `expires_in`
**and** `refresh_token_expires_in`):

1. Does `expires_in` stay constant across refreshes (slide) or shrink toward a deadline (cap)?
2. Does the server **rotate** the refresh token, and does the new RT get a fresh `refresh_token_expires_in`?
   (→ rotation **YES**, spike #262; fresh RT lifetime **NO** — **RESOLVED NEGATIVE**, see the subsection
   at the end of this section.)
   - rotates + fresh RT life ⇒ indefinitely sliding (durable).
   - no rotation (CC keeps the old RT via `c=e`) + fixed RT life ⇒ hard ceiling = the RT's original
     lifetime (capped ⇒ reassess).

This server datum is observable from a **single** real refresh (the integer TTLs + whether a new
`refresh_token` is returned), but obtaining it requires a real account's refresh token — **not** run
here (zero-impact mandate; live daemon + 3 real accounts), and the AC's "over several days" is
inherently longitudinal. **Resolution path** (either suffices):

- **Preferred — #102 telemetry**: the engine reads before/after `expiresAt` every cycle; emitting that
  delta (redacted) across its first days of operation *is* the multi-day observation, gathered safely
  through the engine's own CAS-protected flow. Wire an `expiresAt`-delta + RT-rotation breadcrumb into
  #102 and AC-3 settles itself in production.
- **Or — operator-gated probe**: pause the daemon, pick a disposable account, do one refresh, record the
  integer `expires_in` / `refresh_token_expires_in` / rotation flag (redacted), re-stash.
  (→ Now needed for **question 1 only**: the RT-lifetime half turned out readable **at rest** — see the
  RESOLVED NEGATIVE subsection at the end of this section.)

**Build is not blocked** (AC-2, the true blocker, is favourable). AC-3 gates *value*, not feasibility;
CC-side sliding + the forced-refresh lever (AC-5) make the engine able to drive refreshes deterministically.
Recommend **proceed**, carrying "fixed-cap ⇒ reassess" as the documented contingency.
(→ That contingency is now **TRIGGERED** — 2026-07-28, see the subsection at the end of this section.)

### AC-3 question 2 — RESOLVED NEGATIVE (2026-07-28, CC v2.1.218–220 · issue #876)

> Question 2 above: *"Does the server rotate the refresh token, and does the new RT get a fresh
> `refresh_token_expires_in`?"* The **rotation** half was already resolved YES (spike #262). The
> **fresh-RT-lifetime** half is now resolved **NO** — and, per the branch above, that is the
> `no rotation … + fixed RT life ⇒ hard ceiling` arm's outcome reached by a different route:
> the RT rotates, but its recorded **deadline does not move**. **This TRIGGERS this document's own
> "fixed-cap ⇒ reassess" contingency** (the last line of AC-3 above). Reassessment is a **product
> decision, tracked outside this ledger** — not a doc edit, and not resolved here.

**What was measured.** The datum turned out to be readable **at rest**, so no live `/v1/oauth/token`
interception was needed: CC v2.1.218–220 persists the refresh-token deadline into the `claudeAiOauth`
blob as `refreshTokenExpiresAt`. Across **6 accounts whose access tokens had all refreshed within
hours**, the refresh-token deadlines sat **unmoved at fixed absolute timestamps** — 4 of the 6 landing
in one ~4-minute window, 30 days after a single onboarding sitting.

**Why it does not move — and what that does, and does not, license concluding:**

```js
function ano(e,t){if(typeof e==="number")return Date.now()+e*1000; return t?Date.now()+sxg:void 0}
var sxg=2592000000                                    // 30 days
// login   path: refreshTokenExpiresAt: ano(e.refresh_token_expires_in, !0)   // true  -> 30d fallback
// refresh path: f =                    ano(l.refresh_token_expires_in, !1)   // false -> undefined
// blob merge  : refreshTokenExpiresAt: t.refreshTokenExpiresAt ?? e?.refreshTokenExpiresAt
```

The numeric test fires **first and unconditionally** — the `t` fallback flag is consulted **only** when
the value is absent or non-numeric. So a **numeric** `refresh_token_expires_in` on the refresh path
always becomes a fresh absolute deadline, and because a number is not nullish the `??` merge **stores
it** (traced through: the refresh result's `refreshTokenExpiresAt: f` reaches the blob via the same
`ltu` merge). **The deadline would therefore MOVE.**

⇒ "the server sends a fresh lifetime that CC discards" is **not available** as an explanation for a
numeric value. Given the observation, the server does **not** send a numeric
`refresh_token_expires_in` on refresh — it omits it, or sends it non-numerically.

**This is still NOT proof of a server-side fixed cap.** The recorded deadline reports what CC was
*told*, not what the server would *grant*; the server's own refresh-token lifetime policy is not
observable at rest. What IS settled is the operational consequence: **the deadline CC records and
warns on does not slide**, so the engine cannot extend it by refreshing.

**CC does not ENFORCE that deadline** — load-bearing for #102. All 12 `refreshTokenExpiresAt` sites in
2.1.220 are writes, the `ltu` merge, or the `NRr()` render read; there is **no refresh-refusal
predicate**. The refresh trigger stays the 5-minute pre-expiry check on `expiresAt` (the ACCESS token —
AC-5 above). So past the refresh-token deadline the engine keeps attempting refreshes and the failure
arrives **server-side**, surfacing through the existing step-6 `Dead` classification
(`refreshToken == ""`) — not as a client-side refusal the engine would need new handling for.

CC also **renders** the deadline — `daysLeft = Math.ceil((refreshTokenExpiresAt − now) / 86400000)`
gates a persistent `oauth-expiry` warning inside a 3-day window and an `oauth-expiry-warning` toast at
≤ 1 day. (This is the *"Your login expires in 3 days"* banner that prompted the investigation.)

**Supersedes** the AC-3 framing above on one point only: this ledger's own claim that obtaining the
RT-lifetime datum *"requires a real account's refresh token"* does not hold — the datum is readable at
rest. The `expires_in`-slide-vs-cap facet of the **access** token is untouched and still rides #102
telemetry.

**Version pin + re-verification trigger.** RE-derived from
`~/.local/share/claude/versions/{2.1.218,2.1.219,2.1.220}` on **2026-07-28** — note this is **above**
`CC_SUPPORTED_MAX` (2.1.217); this addendum is an observation on a newer client and **does NOT widen
the supported range** (widening additionally requires re-verifying H3 + the #100 `n1()` derivation and
updating the README + `src/cc_version.rs`). Minified identifiers are **build-specific** — the helper
above is `ano` in 2.1.220, `sno` in 2.1.219, `jeo` in 2.1.218 — so **re-verify semantically, never by
minified name**: `grep -a` the stock binary for `refresh_token_expires_in`, `refreshTokenExpiresAt`
and `daysLeft:Math.ceil`. **Re-verify on any CC bump touching the credential or OAuth path.**

**Divergence from the v2.1.198 record is UNRESOLVED.** `src/refresh.rs` (via PR #290) and the final
comment on closed spike **#281** asserted a six-field blob with no RT expiry and no Anthropic-path read
of `refresh_token_expires_in`, attributing the field solely to the bundled `@azure/msal-node` copy.
That MSAL copy is still present on v2.1.218–220 — but so is a genuine Anthropic-path use. The v2.1.198
binary is **not installed**, so *"CC changed after v2.1.198"* and *"the original RE was wrong"* cannot
be distinguished; **this ledger asserts neither**. **#281 is NOT reopened** — the correction is tracked
in **#876**.

## AC-4 — path-normalization before hashing ✅ (= #100, byte-for-byte)

No new normalization: the suffix is `sha256(NFC(raw CLAUDE_CONFIG_DIR value))[:8]`, **no path expansion**
(no `~`, realpath, relative→absolute, or trailing-slash) — the issue prose's "expandedPath" framing is
wrong; #100 decoded `n1()` from the binary and pinned it. **Live cross-check**: `printf %s '/abs/path' |
shasum -a256 | cut -c1-8` and `node -e 'sha256(NFC).slice(0,8)'` both yield `6d80187b`; `/opt/cc` →
`34fd9c6e` — matching the #100 `keychain::tests` assertions. The AC-1 live probe independently confirms
targeting: CC hit the item at `…-e9e8e7bd` = `sha256(<probe dir>)[:8]`.

## AC-5 — minimal `.claude.json`; proactive vs near-expiry ✅

**Refresh trigger.** The first-party getter refreshes iff a 5-minute pre-expiry predicate holds:

```js
function pQ(e){ if(e===null) return !1; let t=300000; return Date.now()+t>=e }  // refresh when ≤5 min to expiry, or past
async function zOr(e,t,n){ … let o=await h0(); if(!t){ if(o&&!pQ(o.expiresAt)) return "not_needed"; … } /* else POST /v1/oauth/token */ }
```

CC also *proactively* schedules a background refresh (`setTimeout` at ≈`expires_in − buffer`, 30 s floor)
in a long-lived session, and refreshes on-demand at request time. For the engine's short-lived `claude
-p`, the **on-demand** path governs: **CC refreshes only if the seeded `expiresAt ≤ now + 5 min`** (else
it returns `not_needed`). ⇒ **Engine lever**: seed the isolated copy with a **back-dated** `expiresAt`
(≤ now+5 min) to force a deterministic refresh on every run — safe, because real validity is server-side
and the still-valid refresh token does the work. Refreshes are serialized by a cross-process OAuth lock
(`tengu_oauth_token_refresh_lock_*`) scoped to the config dir, so the isolated instance never contends
with a live session.

**Minimal `.claude.json`.** None required for headless `claude -p`. **Live**: an isolated empty dir,
no `.claude.json`, no creds → `claude -p` printed `Not logged in · Please run /login` (exit 1) with **no
onboarding / theme / trust prompt** (print mode is non-interactive), and CC **auto-wrote** a minimal
`.claude.json` (0600): `firstStartTime`, `machineID`, `userID`, migration flags, `seenNotifications` —
**no** `hasCompletedOnboarding` / `theme` / `hasTrustDialogAccepted` needed. The engine may seed an
empty/minimal `.claude.json` (belt-and-suspenders) but onboarding keys are unnecessary.

## AC-6 — simplification probe (seeded plaintext `.credentials.json`) — REJECTED on macOS ✅

CC *does* have a plaintext backend — `<config_dir>/.credentials.json`, written 0600 with a `"Warning:
Storing credentials in plaintext."` — but it is only a **fallback**. The store is built unconditionally
keychain-primary:

```js
function uc(){ return E$s(HRr/*name:"keychain"*/, kun/*name:"plaintext"*/) }  // "keychain-with-plaintext-fallback"
// combinator E$s(e=primary, t=fallback):
//   read:   primary first; fall back to plaintext only if primary returns null
//   update: write primary; fall back to plaintext only if the primary write FAILS non-transiently;
//           on primary-write success with a previously-EMPTY primary →  await t.delete()  ← deletes the seeded file
```

There is **no platform branch and no force-plaintext knob** — `uc()` is keychain-primary everywhere (on
Linux the keychain primary simply fails → plaintext fallback). Consequence on macOS: seeding **only**
`.credentials.json` (keychain empty) makes CC *read* it once (primary null → fallback), but the first
refresh-**save** writes the new token to the **keychain** (`add-generic-password -U` succeeds on the
empty keychain) and, because the primary was previously empty, **deletes the seeded `.credentials.json`**.
The refreshed token ends up in the keychain regardless.

⇒ **The simplification does not hold on macOS**: teardown cannot be `rm -rf <dir>` — CC migrates the
credential into the suffixed keychain item, which must be removed with `security delete-generic-password`.
The engine must use the isolated keychain item (the #100/#102 approach). This costs nothing: AC-2 proved
the keychain path is silent (apple-tool: throughout), so the partition-handling the simplification aimed
to avoid was never a problem.

## Downstream design impact (propagated to #102)

- **Seed + read-back via apple-tool: `security` only** (sessiometer already does — `keychain.rs`). CC's
  own save uses the identical `security -i` apple-tool: path, so the partition stays apple-tool: and the
  read-back is silent. **No heal-write step needed** (drops a step from #102's plan).
- **Force the refresh deterministically**: seed the isolated copy with `expiresAt ≤ now + 5 min`
  (back-dated). A fresh seed left at its true (far) expiry yields `not_needed` and a wasted spawn.
- **Classify by `refreshToken`, not only `expiresAt`**: on a dead/invalid token CC rewrites the item in
  place setting `claudeAiOauth.refreshToken = ""` (siblings preserved) — see bonus below. #102 step 6
  (classify refreshed / no-change / dead / error): treat `refreshToken == ""` (or RT changed) as the
  **dead** signal; `expiresAt` alone is unreliable (CC may leave it untouched on failure). Dead ⇒ no
  re-stash, leave as-is, surface (#102 step 7).
- **Keychain item, not a plaintext file** (AC-6): teardown deletes the suffixed item via `security
  delete-generic-password` **and** `rm -rf <dir>`.
- **No keychain pinned by CC**: CC's `security` calls do **not** pin a keychain file (default search
  list); sessiometer pins `login.keychain-db`. Both resolve to the same item as long as the login
  keychain is on the default search list (it is, by default) — the engine should not assume CC and
  sessiometer pin identically, only that they converge on the login keychain.
- **Refresh is lock-serialized** per config dir; the isolated instance won't contend with a live session.

### Bonus — CC's dead-token handling (live)

Seeding a fake far-future-expiry credential (so `pQ` = false, **no** OAuth call) and running `claude -p`
produced `401 Invalid bearer token`; CC then **rewrote the keychain item in place** — `claudeAiOauth.
refreshToken` set to `""`, `accessToken` / `expiresAt` / `scopes` and an unrelated sibling top-level key
all preserved — and the post-write `security -w` read-back was silent (exit 0). This is the #102
dead-signal and a second live witness for AC-2.

## Provenance

- Decoded from the stock **CC 2.1.181** binary (`~/.local/share/claude/versions/2.1.181`); the user's
  `claude` is a byte-patched wrapper, so inspection targeted the stock binary (the engine should pin the
  binary it spawns). Live probes used the stock binary directly.
- Live probes: isolated `CLAUDE_CONFIG_DIR` under `.tmp/`, **fake non-secret tokens only**, far-future
  expiry (no OAuth call) for the targeting/round-trip probes; full cleanup verified (keychain identical
  to start, daemon untouched). No real token read or logged; keychain inspection metadata-only.
- AC-2 partition mechanics per the `macos-keychain-internals` skill (apple-tool: vs teamid: re-stamp on
  `kSecValueData` write); re-verify on macOS major bumps.
- Real-refresh-dependent residual (AC-3 server sliding-vs-cap) deferred to #102 telemetry / an
  operator-gated probe — see AC-3.

CC 2.1.181 · macOS 26.5.1 / 25F80 · sessiometer #101.

---

# #130 — isolated-`CLAUDE_CONFIG_DIR` **interactive**-login lifecycle ✅ PASS

Acceptance record for issue [#130](https://github.com/alexey-pelykh/sessiometer/issues/130): a
one-time empirical check that an **interactive** `claude /login` (browser-OAuth handoff), run under an
isolated `CLAUDE_CONFIG_DIR`, writes its credential to the **suffixed** keychain item (#100) and leaves
the shared `Claude Code-credentials` item a live session reads **byte-for-byte unchanged**. The
front-loaded gate for the interactive-login capture engine (#132). Delta over #101: interactive
`/login` (real browser handoff + credential-write target) vs #101's non-interactive `claude -p`.

## Environment

| Field | Value |
|---|---|
| Claude Code version | `2.1.197` (re-validated on the bump from `2.1.181` at #101) |
| macOS | `26.5.1` / `25F80` |
| Run | 2026-07-01 (two operator-driven interactive runs) |
| acct | macOS username (`whoami`) |

## Result — ✅ PASS (two independent runs)

Suffix derived byte-exactly by sessiometer's own #100 derivation (`printf %s <config-dir> | shasum
-a256 | cut -c1-8`, cross-checked live against the committed `keychain::tests` `/abs/path → 6d80187b`
vector). Shared-item integrity checked two ways **without surfacing the secret**: the attribute dump
(incl. `mdat`) and a `security -w | shasum` blob hash, captured before each run and re-verified after
teardown.

| AC | Check | Run 1 (`claude /login`) | Run 2 (bare `claude`, seeded) |
|---|---|---|---|
| 1a | interactive login → **suffixed** item gets a fresh blob | ✅ blob `de2a3701…` | ✅ blob `45066956…` |
| 1b | shared `Claude Code-credentials` **byte-for-byte unchanged** | ✅ attr `125cc3f0…` + blob `447f5211…` == baseline | ✅ attr `125cc3f0…` == baseline |
| 2  | browser OAuth completes under isolation | ✅ both handoffs completed; CC authenticated in the isolated dir |

Teardown (`security delete-generic-password` on the suffixed item + `rm -rf` the dir) ran clean each
time; the shared item was intact after both.

⇒ **The isolation premise holds for interactive `/login` on CC 2.1.197.** #132 (capture engine) is
**UNBLOCKED**.

## Onboarding / single-login mechanics (probe) → propagated to #132

Run 1 surfaced an operator-UX wrinkle: a **fresh** isolated dir made `claude /login` run first-start
onboarding (trust-folder + theme prompts) **and** a **double login** — an onboarding auto-login **then**
the explicit `/login`. Run 2 was a controlled probe to isolate the cause: a **seeded** `.claude.json`
(`{"hasCompletedOnboarding":true,"theme":"dark","hasTrustDialogAccepted":true}`) + a **bare** `claude`
(no `/login`). Observed:

- **No theme prompt** (seed `theme` honored); **no onboarding auto-login** — CC sat idle at `Not logged
  in · Run /login` until the operator typed `/login` once.
- ⇒ the run-1 auto-login was **onboarding's own login step**, removed by `hasCompletedOnboarding:true` —
  **not** a generic auth-gate. **Config-seeding alone removes the extra login; no auth pre-seed is
  needed** (which would defeat capturing a fresh login anyway).
- **Trust-folder dialog STILL appeared** — top-level `hasTrustDialogAccepted` does **not** cover it;
  trust is **CWD-scoped** (the accessed workspace was the operator's terminal cwd), stored per-project.

**#132 design impact (evidence-based):**

1. **Single login while keeping the AC-mandated `/login`:** seed the isolated `.claude.json` with
   `hasCompletedOnboarding:true` (+ `theme`), then pass `/login`. Onboarding login skipped (0) +
   explicit `/login` (1) = **one** login; the operator only completes the browser OAuth. (Directly
   observed: seeded ⇒ no onboarding auto-login; `/login` ⇒ exactly one login. #132's tests should
   confirm the composed `seeded + /login` case.)
2. **Seed content differs from the refresh path.** #101 AC-5 seeds `{}` (`MINIMAL_CLAUDE_JSON`) because
   headless `claude -p` skips onboarding; the **interactive** login path needs the onboarding keys
   above. If #131's shared seam parametrizes only argv/stdio/cancel-arm, #132 must supply this seed
   itself (or #131 adds seed-content as a seam parameter).
3. **Trust dialog** is a separate, CWD-scoped friction — suppress by seeding the per-project trust entry
   for the launch cwd (or launch from a pre-trusted/neutral dir). Minor (one keystroke); polish, not a
   blocker.

## Provenance

- Live, operator-driven, on the operator's Mac; **real** interactive OAuth (no fake tokens — this is the
  interactive-flow gate #101's `claude -p` probes could not cover). Two runs.
- Shared-item baseline captured before each run and re-verified after teardown; the secret blob was
  hashed, never printed. Isolation held both times.
- Suffix derivation identical to `keychain::service_for_config_dir` (#100); bash `shasum` cross-checked
  against the committed `/abs/path → 6d80187b` test vector.

CC 2.1.197 · macOS 26.5.1 / 25F80 · sessiometer #130.

---

# #145 — cross-machine credential portability ✅ PASS (move semantics)

Go/no-go for issue [#145](https://github.com/alexey-pelykh/sessiometer/issues/145): does a Claude Code
credential harvested on **machine A** still authenticate — and *refresh* — when written to a **second
Mac (machine B)**? This is the front-loaded feasibility gate for the export/import migration cluster
(#148 export, #149 import, #150 events/config). If the credential were machine-bound (e.g. hardware- or
keychain-ACL-tied), migration would be impossible and #148–#150 would need re-scoping. Two Macs required
— run as an operator-driven spike, machine B reached over SSH.

## Environment

| Field | Value |
|---|---|
| Machine A (source) | this Mac — CC `2.1.197`, macOS `26.5.1` / `25F80` |
| Machine B (target) | `Majordomos-Mini` — CC `2.1.195`, reached via `ssh` |
| Run | 2026-07-01 (operator-driven; A-side automated, B-side after operator `security unlock-keychain`) |
| acct | macOS username on each machine (per #130 — the item `acct` is `whoami`, never the Claude account) |
| Credential | the operator's **primary** account (recoverable via `/login`) — no throwaway available |

## Result — ✅ PASS (credential is portable)

Method: A-side read the primary `Claude Code-credentials` blob, **aged its `claudeAiOauth.expiresAt` to
1 h in the past** (to force a refresh), `scp`'d the aged blob + a minimal `oauthAccount`-only
`.claude.json` to B. B-side (in the SAME `ssh` session as the unlock) wrote the aged blob to an
**isolated, config-dir-suffixed** item (`Claude Code-credentials-<sha256(dir)[..8]>`, acct = B's
username) — **never** B's shared login item — seeded the isolated `.claude.json`, then forced
`claude -p "say pong"` under `CLAUDE_CONFIG_DIR=<isolated dir>`.

| Signal | Observation | Meaning |
|---|---|---|
| canary write/delete | `CANARY_OK` | same-session `unlock-keychain` is effective over SSH (a fresh `ssh` lands in a different security session — the unlock MUST share the session) |
| isolated-item write | `WRITE_OK sha=c3301eb0…` | aged blob written byte-exact (off-argv via `security -i` stdin) |
| probe | `PROBE rc=0`, `pong=1` | CC authenticated cross-machine and answered |
| read-back | `READBACK changed=YES` (`c3301eb0…`→`4fac0b28…`) | **CC rewrote the item = a real token refresh happened on machine B** |
| rejection markers | `invalid_grant=0 unauthorized=0 expired=0 revoked=0` | no auth rejection — the refresh was accepted, not merely a cached access token |
| teardown | `item_gone=YES iso_gone=YES staged_gone=YES` | isolated item + dir + staged blob all removed; B's shared item never touched |

⇒ **A credential harvested on machine A refreshes successfully on machine B on CC 2.1.195.** The
credential is **not** machine-bound. **#148–#150 (export/import migration) are UNBLOCKED and viable.**

## Move semantics — the cross-machine refresh invalidates the origin 🟡 (very likely; textbook OAuth)

Because the spike **forced a refresh** on B (aged `expiresAt`), and OAuth 2.0 refresh-token rotation
issues a new refresh token while **invalidating the one just used**, B's refresh almost certainly
**killed the origin's copy** of that refresh token. Consistent observations on machine A during the
spike: the two in-flight `do-all` subprocesses (running on A's shared credential) **died simultaneously**
at the refresh moment (`stop_sequence`, 0 tokens, ~2 s apart), and A needed a fresh `/login` afterward.

Calibration — this is **strong inference, not cleanly isolated**: synthetic-stop subprocess deaths have
a nonzero random base rate (two occurred *before* any cross-machine refresh, from API flakiness), and
the operator's `/login` was **precautionary per pre-spike guidance**, not proven-reactive. But the
*simultaneity* + textbook rotation semantics make origin-invalidation the overwhelmingly likely model.
A dedicated one-probe follow-up could isolate it if a design decision hinges on certainty.

⇒ Treat cross-machine credential transfer as **MOVE, not COPY**: once the target refreshes, the source
credential should be assumed dead. This is fine for *migration* (moving an account to a new machine);
it is **not** a path to run one account live on two machines simultaneously.

## Harness recipe — what CC 2.1.195 needs to adopt an injected credential

Two harness bugs produced false `Not logged in · Please run /login` results before the PASS; both are
**recipe**, not portability, failures — worth pinning for the #149 import path:

1. **The item `acct` MUST be the target's macOS username** (load-bearing, the dominant cause). CC reads
   the credential by `(service, acct=whoami)` (#130). An item stored under an arbitrary acct
   (`spike145`) is invisible to CC → "Not logged in", *regardless* of blob validity. First reproduced
   locally on machine A with A's own valid credential — ruling out machine-binding before B was retried.
2. **Seed `.claude.json` with a real `oauthAccount`** (part of the validated recipe). A bare `{}`
   (`MINIMAL_CLAUDE_JSON`, which #101's headless refresh path tolerated on CC 2.1.181) gave "Not logged
   in" here. NOT cleanly isolated from fix (1) — the working recipe changed both at once — so this is
   "sufficient as tested", not proven strictly necessary on 2.1.195. The `oauthAccount`-seeded config is
   also the #130/#134 co-write shape, so importing it is consistent with the rest of the system.

## Downstream design impact (propagated to #148–#150)

1. **#149 import writes under the TARGET machine's `whoami`**, not the source's. The exported artifact
   carries the blob + `oauthAccount` (already the #146 container shape); import resolves the acct locally
   via the existing `keychain` write path (which pins `acct` = the resolved username), never trusting a
   source-embedded acct. A brand-new target item (nothing to resolve from) must default acct to `whoami`.
2. **Import seeds `oauthAccount` into `~/.claude.json`** for display honesty (#134 reconcile already owns
   this co-write) — a token-only import lands but shows "Not logged in" until the identity is present.
3. **MOVE semantics** — document that using a migrated credential on the target invalidates it on the
   source (first refresh). #150's redacted events should make the transfer legible; no attempt to support
   concurrent two-machine use.

## Security / provenance

- Live, operator-driven; **real** primary credential (no throwaway available), refreshed cross-machine.
- Secret never printed (blob **hashed** for every check), never on argv (`security -i` stdin write), held
  only in mode-`600` files; `env -u CLAUDE_SECURESTORAGE_CONFIG_DIR CLAUDE_CODE_OAUTH_TOKEN
  ANTHROPIC_API_KEY` on the spawn. The isolated suffixed item was the sole write target — B's shared
  `Claude Code-credentials` login item was **never** touched.
- **Canary-guarded**: a throwaway write/delete gates the real work, so a still-locked keychain aborts
  before touching anything real (this fired as `INCONCLUSIVE`, not a false FAIL, on the first attempt).
- Full teardown verified (item + isolated dir + staged blob all `…_gone=YES`); the operator's login
  password reached only B's `security`, never the harness.
- Suffix derivation cross-checked against `keychain::service_for_config_dir` (#100) test vectors
  (`/abs/path → 6d80187b`) before use.

CC 2.1.195 (B) / 2.1.197 (A) · macOS 26.5.1 / 25F80 · sessiometer #145.

---

# Issue #470 — Claude Code scrubs the shared credential on the first `invalid_grant` ⚠ (CC 2.1.207)

The credential-lifecycle finding the **#463** umbrella rests on, recorded here from **observable**
Claude Code behavior (no reverse-engineered internals). Full rationale + mitigation decisions:
[ADR-0018](../docs/adr/0018-shared-credential-scrub-multi-writer-lockout.md).

## Finding — the first `invalid_grant` empties the shared item ⚠

On the shipped **2.1.207** build, when a refresh is refused with `invalid_grant`, Claude Code
**empties** the shared `Claude Code-credentials` keychain item (tokens cleared) rather than leaving
the existing token in place. Every session then shows **"Not logged in · Please run /login"** until an
operator re-authenticates. Claude Code re-reads the item per request and **self-heals a merely-stale
*in-memory* token** (it picks up a fresh token that has landed in the canonical), but it **cannot**
self-heal from an **emptied** item — there is nothing valid to re-read. The scrub is **guarded**: it
does not clobber a fresh token that already landed, so it bites specifically when a **dead token is the
item's current token with no valid replacement**.

Strictly worse than the two shared-item modes already in this ledger and the daemon's own #253/#254 fix
(active account excluded from poll-refresh): those leave *some* token in the canonical to re-read; the
scrub leaves **nothing**, defeating the per-request self-heal.

## Interaction + asymmetry (why it goes fleet-wide, silently)

- **Interaction**: one shared item + refresh-token rotation on **every** exchange (RFC 9700 default for
  a public OAuth client; observable as `rotated=true` in the daemon logs) + multiple writers (N sessions
  + daemon swaps + proactive keep-warm) ⇒ windows where a rotated-out (dead) token is the item's
  *current* token ⇒ a refresh against it → `invalid_grant` → scrub → **fleet-wide** "Not logged in."
- **Asymmetry (observability gap)**: Claude Code scrubs on the **1st** `invalid_grant`; the daemon
  declares DEAD + quarantines only after `monitor_401_n` **consecutive** 401s
  (`DEFAULT_MONITOR_401_N = 3`, `src/config.rs`). So the operator can hit the lockout with **no
  `credential_dead` event** in `sessiometer.log` (observed: a ~4 h window with zero recorded deaths yet
  live, fleet-wide lockouts).

## Does NOT widen the supported range

This 2.1.207 observation is a **failure-mode characterization**, **not** a re-verification of the
version-sensitive findings the supported range gates (H3 fresh-start adoption, the #100
keychain-service derivation). It was observed **above** `CC_SUPPORTED_MAX` (`2.1.197`) but does **not**
widen it: the range stays `2.1.181`–`2.1.197` until H3 / #100 are re-verified per the header protocol.
The scrub is a Claude Code auth behavior, not a macOS-keychain property.

> **Superseded as of #552**: that re-verification has since happened — H3 and #100 were re-walked on
> `2.1.217` and the range now reads `2.1.181`–`2.1.217` (see `# Issue #552` below). The paragraph
> above stands as the record of why *this* 2.1.207 entry did not itself widen it; the current range
> is always the `CC_SUPPORTED_*` pair at the top of this file.

## Deferred-live re-check trigger (the ADR-0002 / ADR-0003 pattern)

On a Claude Code **auth bump** (a new build touching login / token-refresh / credential storage),
re-verify — the same deferred-live-oracle discipline ADR-0002 / ADR-0003 record for their
platform-property premises:

- **Does the first `invalid_grant` still empty the shared item**, or has the behavior changed (token
  left in place, scrubbed differently, or a knob added)? The #463 mitigations
  ([ADR-0018](../docs/adr/0018-shared-credential-scrub-multi-writer-lockout.md)) target *this* observed
  behavior; a change silently invalidates their premise.
- **Whether a knob to disable the scrub now exists** (the **#466** spike — outcome **pending** as of
  this entry; if a knob lands upstream it attacks the root cause and is preferable to reactive recovery).

CC 2.1.207 · macOS 26.5.1 / 25F80 · sessiometer #470 → ADR-0018.

---

# Issue #466 — a knob to disable the `invalid_grant` scrub? **No knob.** (spike)

The knob half of the **#463** umbrella, and the resolution of the **pending** marker in **#470** above.
#470 records *that* CC 2.1.207 empties the shared `Claude Code-credentials` item on the first
`invalid_grant`; this spike asks whether a Claude Code **setting** stops it — the cheapest possible fix,
which if it existed would supersede or shrink the reactive-recovery work (#467/#468).

**Verdict: no knob.** No config / env / flag / feature-gate (a) **disables** the scrub, (b) adds
**retry / backoff** before it, or (c) **softens** it into a recoverable state. So #470's premise stands:
recovery must be the daemon's (#467/#468), not a Claude Code toggle. A knob-*absence* can only be
established by inspecting the shipped build (the ledger's #100/#101 method — an observable probe shows the
default scrub but cannot prove no disabling setting exists); the **behavior, interaction, and
"does-not-widen-the-range" caveat are #470's and are not repeated here.**

## Results at a glance

| # | Question | Verdict | Evidence |
|---|---|---|---|
| **a** | A knob to **disable** the scrub? | ❌ no knob | fires unconditionally on (invalid_grant ∧ had-RT); no `process.env` / settings key / feature-gate in the refresh function |
| **b** | A knob to **add retry / backoff**? | ❌ no knob | one `/v1/oauth/token` attempt → scrub, 0 retries; the only retry (`maxRetries:5`) is for **ELOCKED** lock-contention, hardcoded |
| **c** | A knob to **soften** to recoverable? | ❌ no knob | clears `refreshToken:"",accessToken:"",expiresAt:0` — no keep-last-good mode |
| — | The one timeout knob that exists | ⚠️ wrong path | `CLAUDE_CODE_OAUTH_401_WAIT_MS` / `HOST_AUTH_REFRESH_TIMEOUT_MS` govern the **env-token/host-auth** 401-recovery branch, never the first-party scrub |
| — | Upstream-report | 🟡 low value / optional | already concurrency-guarded; residual is a non-standard shared-item scenario |

## The scrub is unconditional — no gate to hang a knob off

The first-party refresh function (owns the shared item via `g.claudeAiOauth`) POSTs the refresh token
once; its failure branch, verbatim:

```js
let p=await BF();
if(p&&p.accessToken!==i)return N("tengu_oauth_token_refresh_race_recovered",{}),"refreshed"; // race guard: a concurrent writer already landed a fresh token
if(OXe(d)&&c){                                                                                // OXe=is-invalid_grant ; c=the RT used
  UBn.add(c),N("tengu_oauth_refresh_token_marked_dead_invalid_grant",{});
  let m=await Fc().mutate((g)=>{let y=g.claudeAiOauth;
    if(!y||y.refreshToken!==c)return g;                                                       // CAS: only scrub if the stored RT is still the dead one
    return f=!0,{...g,claudeAiOauth:{...y,refreshToken:"",accessToken:"",expiresAt:0}}});      // the scrub — both tokens
}
```
`OXe(e)` = axios err, status 400|401, body `code==="invalid_grant"`. Symbol names are 2.1.207 minified
identifiers (unstable across versions — the drift canary below keys on the stable `tengu_oauth_*` events).

- **(a) no disable.** The `Fc().mutate` scrub runs whenever `OXe(d)&&c` (invalid_grant, had an RT). No
  `process.env`, no settings.json key, no statsig/feature-gate anywhere in the function (a scan of the
  scrub window returns none). Its only two guards are automatic **race-checks** (`accessToken!==i`; CAS
  `refreshToken!==c`) — the "guarded" behavior #470 notes — not operator knobs.
- **(b) no retry/backoff.** A single refresh POST; `invalid_grant` → scrub, zero retries. The function's
  only retry loop is `ELOCKED` lock-acquisition (`maxRetries:5`, 1–2 s jittered) — hardcoded, unrelated.
  (A scope-fallback retry exists, but fires on an invalid *scope*, not grant.)
- **(c) no softening.** The mutate clears both tokens + `expiresAt:0`; no retain-dead mode, no setting.

## The one timeout knob — a different path

`function XTh(){let e=be.CLAUDE_CODE_OAUTH_401_WAIT_MS;if(e!==void 0)return e;return be.CLAUDE_CODE_REMOTE_SESSION_ID?60000:0}`
is read **only** in the env-token / host-auth 401-recovery branch (reached when `CLAUDE_CODE_OAUTH_TOKEN`
or the `CCR` token-file is set), where CC re-reads disk / **waits for a host-rotated env token** — it never
runs first-party refresh, so never scrubs. Pointed at the first-party path it has no effect; it is not an
answer to (b). (Same for `CLAUDE_CODE_HOST_AUTH_REFRESH_TIMEOUT_MS`.)

## Adjacent — auth-source precedence (out of scope; not recommended)

CC resolves its bearer `ANTHROPIC_API_KEY > ANTHROPIC_AUTH_TOKEN > CLAUDE_CODE_OAUTH_TOKEN > CCR-file >
apiKeyHelper > profile > firstParty-keychain`. A session whose bearer comes from `CLAUDE_CODE_OAUTH_TOKEN`
never runs first-party refresh → never scrubs — but that hands credential rotation to the *host*
(Sessiometer would then own the rotating-RT refresh itself, relocating the #465 race), a different
ownership model incompatible with the shared-keychain rotation of ADR-0002 / ADR-0003 without a redesign.
**Not** a drop-in setting; recorded for deliberate weighing, not recommended as this spike's answer.

**Re-read 2026-11-01, issue #1535.** After its first link, this order is the source-labelling order
at CC 2.1.294, not the selection order: those links are, in order, the branches of the function
that names a session's credential source. No 2.1.207 binary was re-read for that comparison. Its
`CCR-file` is that function's `CCR_OAUTH_TOKEN_FILE` label. That function reports a source and
chooses none. Claude Code chooses through a login gate,
an OAuth bearer builder and an API-key resolver, in another order. § "Issue #1535 — environment
inputs Claude Code consults ahead of the claude.ai login (CC 2.1.294)" below records that order.
The paragraph above is kept as it was recorded at 2.1.207.

## Downstream + upstream

- **#467 / #468 — confirmed necessary.** No setting disables, delays, or softens the scrub, so #470's
  mitigations stand; #466 removes the "a cheap knob supersedes the fix" branch and **resolves #470's
  pending knob-outcome marker**.
- **Drift canary** — [`scripts/spike-466-invalid-grant-scrub-probe.sh`](../scripts/spike-466-invalid-grant-scrub-probe.sh)
  re-asserts, offline against the stock binary, that the scrub is still present, still empties both
  tokens, and has **no `process.env`/gate at the scrub site** (anchored on the code occurrence, not merely
  the event name). It flips if a future CC adds a knob — operationalizing #470's "whether a knob now
  exists" re-check trigger.
- **Upstream-report: low value / optional.** CC already concurrency-guards the scrub (pre-scrub re-read +
  `accessToken` race-check + CAS on the stored RT); the residual #463 window is a rotating-RT shared item
  with many writers — outside CC's single-user model, where `invalid_grant` is an intentional
  deprovisioning hook (CC's own mock-API doc string: *"Return `401 {"error":"invalid_grant"}` to force
  re-login — this is your deprovisioning hook"*). A courteous low-priority observation (a brief pre-scrub
  grace / one re-read, or leaving `accessToken` intact) is defensible; do **not** block — Sessiometer owns
  recovery regardless.

## Provenance

Static decode of the stock **CC 2.1.207** binary (`~/.local/share/claude/versions/2.1.207`; a byte-patched
wrapper may sit on `$PATH`, so inspection targeted the stock binary). **No credential read or written; no
network call.** Quoted expressions are verbatim. Public-safety (#463): #470 carries the observable
behavior; this spike's build inspection is the ledger's established #100 / #101 method — the only way to
establish a *knob-absence* — and stays scoped to that one question. Cross-checks: #470 (observable scrub +
interaction), #101 (store model), #465 (refresh-token rotation).

CC 2.1.207 · macOS 26.5.2 / 25F84 · sessiometer #466.

---

# Issue #552 — supported-range re-verification: `2.1.197` → `2.1.217` ✅ WIDENED

The periodic re-walk the header protocol mandates when the installed CC moves above
`CC_SUPPORTED_MAX`. The range had been pinned at `2.1.197` while the machine ran `2.1.21x`, so every
finding this ledger gates was formally unverified on the build actually in use.

## Scope note — the issue's stated version was stale

Issue #552 was filed against an installed `2.1.211`. By the time of this re-walk the installed set
was `2.1.209`, `2.1.215`, `2.1.216`, `2.1.217`, with `claude --version` = **`2.1.217`**. The re-walk
targets `2.1.217` (the build on `$PATH`), not the `2.1.211` named in the issue.

## Method — offline decode + passive observation only

Every check below is either a **static read of the stock binary** (the ledger's established #100 /
#101 / #466 method) or a **passive read of the daemon's own event log**. **No credential was read,
written, or scrubbed; no `claude` was spawned; no network call was made.** This is deliberate: the
one check that *does* require mutating a real credential (the ADR-0018 scrub) is explicitly deferred
below rather than run unattended.

## Results at a glance

| Finding | Method | Verdict on `2.1.217` |
|---|---|---|
| **#100 — `n1()` keychain-service derivation** | static decode | ✅ **UNCHANGED** (semantically identical; renamed `n1`→`BG`, `sr`→`rn`) |
| **#101 AC-1 — credential read path** | static decode | ✅ **UNCHANGED** — `security find-generic-password -a <acct> -w -s <service>` |
| **#101 AC-2 — save via apple-tool: `security -i`** [was BUILD-BLOCKER] | static decode | ✅ **UNCHANGED** — both arms intact: `security -i` with the `add-generic-password -U -a "…" -s "…" -X "…"` command on **stdin** (primary), argv only as the oversize fallback ⇒ silent read-back holds |
| **#101 AC-6 — keychain-primary, plaintext-fallback** | static decode | ✅ **UNCHANGED** — `name:"plaintext"` is still the fallback arm only |
| **#466 — scrub present, empties both tokens, un-gated** | `scripts/spike-466-invalid-grant-scrub-probe.sh` | ✅ **PASS** (exit 0, all 4 assertions) |
| **H3 — fresh-start adoption** · **H2 — token/`oauthAccount` orthogonality** | production observation | ✅ **HOLDS** — see below |
| **New — the item `acct` derivation is `$USER`-first** | static decode | ⚠️ **OBSERVED**, then **MIRRORED** — exposed the isolated-item path only (the canonical path is immune). Closed by #711: the isolated path now replicates `uq()` and pins it with test vectors |
| **ADR-0018 — does the first `invalid_grant` still empty the shared item?** | — | ⏸ **DEFERRED** — see below |

Legend: ✅ re-verified · ⚠️ new observation · ⏸ deferred (live-oracle)

## #100 — the derivation is semantically identical (renamed and re-wrapped, not rewritten)

Decoded from `~/.local/share/claude/versions/2.1.217`, verbatim:

```js
function BG(e=""){                                      // was `n1` in 2.1.181
  let t=process.env.CLAUDE_SECURESTORAGE_CONFIG_DIR,
      r=t!==void 0?!t:!process.env.CLAUDE_CONFIG_DIR,    // suffix-ABSENT gate
      n=t!==void 0?t.normalize("NFC"):rn(),              // value HASHED  (`sr` in 2.1.181)
      o=r?"":`-${T0c.createHash("sha256").update(n).digest("hex").substring(0,8)}`;
  return `Claude Code${ks().OAUTH_FILE_SUFFIX}${e}${o}`
}
```

Identical to the `2.1.181` decode in `# Issue #100` above in every load-bearing respect: same
env-var precedence, same suffix-absent gate, same `sha256(NFC(raw value))[..8]`.

The **"no path expansion"** property lives in `rn()` (`sr()` in `2.1.181`), so it is quoted rather
than assumed:

```js
rn = Ur(()=>(Lgl()??Phe.join(Ngl.homedir(),".claude")).normalize("NFC"), Lgl)
function Lgl(){ return process.env.CLAUDE_CONFIG_DIR }   // bare accessor — no expansion
```

Same value semantics as `2.1.181`'s `sr = ()=>(process.env.CLAUDE_CONFIG_DIR ?? join(homedir(),
".claude")).normalize("NFC")`: still no `~` expansion, no relative→absolute, no trailing-slash
strip, no realpath.

Every delta is structural; the memoization is keyed on `Lgl`:

| Delta | `2.1.181` | `2.1.217` |
|---|---|---|
| service fn | `n1` | `BG` |
| config-dir fn | `sr` (plain arrow) | `rn`, **memoized** via `Ur(fn, Lgl)` |
| `CLAUDE_CONFIG_DIR` read | direct `process.env.…` | via the `Lgl()` accessor |
| `OAUTH_FILE_SUFFIX` | lazy `Is().OAUTH_FILE_SUFFIX` | lazy `ks().OAUTH_FILE_SUFFIX` — rename only |
| `createHash` | bare import | `T0c.createHash` |

The `OAUTH_FILE_SUFFIX` row was corrected under issue #1268 by re-reading the `2.1.181` binary:
the consumer was already a lazy accessor there, so that row is a rename rather than a structural
change. That same re-read shows the `config-dir fn` and `createHash` rows are **also wrong on their
`2.1.181` side** — `sr` is already memoized there (`sr=bn(compute, key)`, not a plain arrow) and
`createHash` is already namespaced (`kPs.createHash`, not a bare import). Both are outside #1268's
scope and are left for a follow-up: **do not read those two rows as verified.** The shared cause is
that these deltas were computed against the rendering quoted in `# Issue #100` above, which elided
the accessor prefixes, rather than against the `2.1.181` binary.

`Ur`'s own definition was **not** decoded (its minified name is module-scoped and the binary carries
many unrelated `Ur` bindings), so whether its memo invalidates on an `Lgl()` change is *unverified,
not falsified*. Immaterial here: the four path-semantics properties above are read directly off the
quoted source, and sessiometer re-derives the service name in Rust rather than sharing CC's process,
so an in-process cache is not a sessiometer-reachable state.

⇒ `keychain::service_for_config_dir` and its pinned test vectors (`/abs/path → 6d80187b`,
`/opt/cc → 34fd9c6e`) remain correct — both re-derived independently during this re-walk.

## H3 / H2 — re-verified from production, not a bench run

The original H3 (a fresh `claude` adopts a CLI-written token + `oauthAccount` pair) and H2
(token = auth/quota, `oauthAccount` = display) were bench checks that **write real credentials**.
Re-running them unattended is exactly the class of action this re-walk avoids — but they no longer
need a bench, because the daemon exercises them continuously in production:

> **Time base**: the daemon logs in **UTC**; binary mtimes below are quoted in UTC too. (The local
> filesystem shows them in CEST, +2 h — comparing a local mtime against a UTC log shifts every
> boundary by two hours, so both are normalized here.)

| Signal | Observation (`~/Library/Logs/sessiometer/sessiometer.log`) |
|---|---|
| CC `2.1.217` installed | `2026-07-21T21:36Z` (binary mtime; 23:36 CEST local) |
| `event=swap` since that install | **13** — `2026-07-21T22:14:48Z` → `2026-07-22T20:03:25Z`, reasons `session` / `weekly` / `blind_preempt` |
| CC `2.1.215` installed (first `2.1.21x`) | `2026-07-19T02:59Z` |
| `event=swap` since the `2.1.21x` line began | **40** — `2026-07-19T04:43:31Z` → `2026-07-22T20:03:25Z` |
| `event=credential_dead` / quarantine since the `2.1.215`+ era | **0** (the only two ever recorded are 2026-07-03 and 2026-07-10, both pre-`2.1.215`) |
| `event=usage_velocity` | continues per-account after each swap ⇒ quota is actually rerouting |

Each swap *is* an H3 trial: sessiometer writes the token (via `security -i`) and co-writes the
`oauthAccount`, and the running/next `claude` picks the pair up. Forty consecutive trials across the
`2.1.21x` line — **13** of them on `2.1.217` itself — with zero credential deaths and continued
per-account usage accrual, make a stronger sample than the original single bench run. H2's
orthogonality is implied by the same trials (the co-write pattern is unchanged and no re-auth was
triggered).

**Calibration**: this is *observational* (a natural experiment), not bench-isolated. It establishes
that the adoption mechanism works end-to-end on `2.1.217`; it does not isolate *which* of the two
writes carries which effect — that decomposition rests on the original H2/H3 record, taken on
`2.1.181` and not re-litigated here.

## New observation — the `acct` derivation is `$USER`-first (latent, not currently biting) ⚠

Not previously recorded. The ledger has consistently described the item's `acct` as "the macOS
username" (`vO()/*=$(whoami)*/` in the `2.1.181` decode). On `2.1.217` the function reads:

```js
function uq(){
  let e;
  try{ e=process.env.USER||FWn.userInfo().username }catch{ e="claude-code-user" }
  if(!xGh.test(e)) return "claude-code-user";            // xGh = /^[a-zA-Z0-9._-]+$/
  return e
}
```

So CC prefers **`$USER`** over the passwd login name, and falls back to the literal
`"claude-code-user"` for a name failing `/^[a-zA-Z0-9._-]+$/`. Sessiometer resolves the login name
from the passwd database (`paths::username` → `getpwuid(getuid()).pw_name`); Node's
`os.userInfo().username` is the same source, so the two agree **unless `$USER` is set to something
other than the passwd name**.

Blast radius is asymmetric across sessiometer's two keychain paths:

- **Canonical (shared) item — immune by construction.** `CredentialStore` reads the item's `acct`
  attribute *as stored* and never assumes `$USER` (`src/keychain.rs` § resolve). Whatever CC wrote
  is what sessiometer addresses.
- **Isolated item (#102 refresh / #132 capture) — the exposed seam.** That path pins `acct` up
  front from `paths::username`, so a divergent `$USER` would make CC read a *different* `acct` than
  the engine seeded and report `Not logged in` — precisely #145's harness bug 1.

**Not currently biting**: on this machine `$USER`, `id -un`, `whoami` and `getpwuid` all agree
(`alexey-pelykh`), and the same `uq()` shape is present in **all** installed builds
(`2.1.209`, `2.1.215`, `2.1.216`, `2.1.217`) — so this is a characterization of the current
derivation, **not** evidence of a regression introduced in the `2.1.21x` line. Whether `2.1.181`
already had this shape could not be re-checked (that build is no longer on disk). Tracked as #711
rather than fixed here; it does not gate the range bump.

**Resolution (#711).** The isolated path now replicates `uq()` rather than pinning `getpwuid`:
`keychain::claude_code_acct_from` takes `$USER` first, falls back to the passwd login name only when
`$USER` is unset or empty, sanitizes the resolved name against `/^[a-zA-Z0-9._-]+$/`, and substitutes
the literal `claude-code-user` for both a failed lookup and a failed charset test. The canonical path
was deliberately left alone — it reads the `acct` back *as stored*, so re-pointing it at any computed
name would have regressed it from immune to exposed. All three constituents (precedence, sanitize,
fallback) are pinned by test vectors written against CC's derivation, so a future CC change trips a
test rather than silently mis-targeting the item.

## Deferred — ADR-0018's live re-check trigger ⏸

`# Issue #470` above defines a deferred-live re-check to fire on a CC auth bump: **does the first
`invalid_grant` still empty the shared item?** That check is **not run here, by design** — it is
observable only by driving a real refresh to `invalid_grant`, which *deliberately scrubs the shared
credential* and would lock out every live session on the machine. It requires a live,
operator-supervised window; #552 explicitly scoped it out of unattended execution.

What *is* re-verified is the static half, and it is favourable: the `#466` drift canary passes
against `2.1.217` — the scrub is still reached
(`tengu_oauth_refresh_token_marked_dead_invalid_grant`), still writes the emptied item
(`tengu_oauth_refresh_token_cleared_on_disk`), still clears **both** tokens, and still has
**no `process.env` / feature-gate** at the scrub site. So the code path ADR-0018 targets is intact
and un-knobbed on `2.1.217`; the *observable* behavior test remains outstanding.

⇒ **ADR-0018's premise is unchanged as far as offline evidence can establish it.** The live
observable check stays open — the mitigations (#467/#468) rest on behavior last observed on
`2.1.207`, and this entry does not upgrade that to `2.1.217`.

## Verdict — range widened to `2.1.181`–`2.1.217`

The header protocol's bar for widening is "*at minimum* **H3** and the **#100** derivation". Both
are re-verified above (#100 by direct decode; H3 by 40 production swaps), and #101's read/save/store
model plus #466's scrub shape are re-verified alongside. The range moves to `2.1.181`–`2.1.217`
here and in the README `## Prerequisites`; the `doc-gates` job's
`scripts/check-readme-cc-range.sh` gates the README copy on every PR and `cargo test` gates the
constants.

## Provenance

- Static decode of the stock **CC 2.1.217** binary (`~/.local/share/claude/versions/2.1.217`; a
  byte-patched wrapper may sit on `$PATH`, so inspection targeted the stock binary — the
  #100/#101/#466 method). Quoted expressions are verbatim. The cross-version `uq()` check covered
  `2.1.209`–`2.1.217`.
- Production signals read passively from the daemon's own event log; the daemon (pid-confirmed,
  `sessiometer run -v`) was neither paused nor restarted.
- **No credential read, written, or scrubbed. No `claude` spawned. No network call.**
- Minified symbol names (`BG`, `rn`, `ks`, `uq`, `xGh`, `T0c`) are `2.1.217` identifiers and are
  unstable across versions — the `#466` canary keys on the stable `tengu_oauth_*` event strings.

CC 2.1.217 · macOS 26.5.2 / 25F84 · sessiometer #552.

---

# Issue #769 — reaping by service alone (the acct-less `delete-generic-password` contract)

Where `# Issue #552`'s `$USER`-first `acct` observation finally bit. That entry recorded the
derivation as **latent, not currently biting** and named the isolated item as the exposed seam;
**#711** then replicated `uq()` so the *seeding* side computes whatever CC would. #769 is the other
half: the startup orphan **reap** re-derived that same `acct` in a *different process*, so a `$USER`
that changed between the crashing daemon and the restarting one addressed a different name at an
identical, path-hash-derived service. `delete-generic-password` exited 44, which `delete` maps to
`Ok(())` by design, the strand-signalling dir was removed anyway, and a credential-bearing item
survived silently. The fix reaps by enumerating the **service**, which is `$USER`-independent.

This records the `/usr/bin/security` behaviours the acct-less arm of that reap rests on, verified
against a **throwaway** keychain (never the login keychain) on macOS 26.5.2 / 25F84, Darwin 25.x,
2026-08-14. They are CC-independent — `security` is an Apple binary and no part of this contract
involves Claude Code — but they *are* macOS-version-sensitive, which is why they are filed here and
not only at their use site.

## Finding — a service-only delete removes exactly ONE match, then 44 ✅

`delete-generic-password -s <service> <keychain>` with **no `-a`** removes **one** matching item per
call and exits **0**; once none is left it exits **44** (`errSecItemNotFound`). Probed with two
items seeded under one service under distinct `acct`s, counting items between calls (one item is two
`dump-keychain` lines — the `0x00000007` label blob and `"svce"` — verified before counting, so the
progression is items and not a grep artifact):

| Call | Exit | Items left under the service |
|---|---|---|
| 1 | `0` | 1 |
| 2 | `0` | 0 |
| 3 | `44` | 0 |

**Load-bearing for the delete ORDER, not merely the count.** A service-only delete takes an
*arbitrary* match, so issuing one while acct-bearing items are still present could consume one of
*those* instead of the acct-less item it was for — leaving the acct-less item behind with the sweep
reporting success. `ReapTargets::plan` therefore drains every acct-addressed delete first, leaving
only acct-less items under the service, so each service-only delete can reach nothing else. That
argument is sound *only* while one call removes exactly one item.

## Finding — `add-generic-password` refuses a call without `-a` ✅

`add-generic-password -s <service> -w <blob> <keychain>` with no `-a` is rejected outright: exit
**2** — the same usage/parse code `# Issue #39` records — printing `-a  Specify account name
(required)`. So nothing this crate or Claude Code writes **through the CLI** can land an acct-less
item under an isolated service; the arm is reachable only by a **Security-framework** writer. That
is why its composition is unit-tested (`IsolatedService::delete_args`, `ReapTargets::plan`) rather
than exercised end-to-end — a real-CLI test cannot create the item it would need.

## What would falsify this

Either half breaking turns the reap from correct into silently lossy, so re-verify on a **macOS
major bump** — the trigger the `## Provenance` block above already sets for keychain mechanics:

- **A service-only delete that removes *all* matches, or *none*, per call.** Removing all would make
  the drain-first ordering unnecessary but harmless. Removing none — or erroring where it now exits
  `0` — would strand every acct-less item while the sweep still reports a clean count.
- **`add-generic-password` accepting a call without `-a`.** The acct-less arm would become
  CLI-reachable, invalidating the stated reason it carries no end-to-end test; it would then be
  worth one, and the present unit tests would understate the coverage owed.

Recorded at the use site in `src/keychain.rs` (`ReapTargets::acctless`), where the contract is
load-bearing, and here, where it is re-walked: a doc comment is not re-verified on an OS bump, which
is the whole reason both exist. Keep the two in step.

CC-independent (Apple `/usr/bin/security`) · macOS 26.5.2 / 25F84 · sessiometer #769.

---

# Issue #1020 side probe — seeded argv `/exit` exits before login (patched wrapper); no resume-hint switch found (spike)

The operator proposed ending the isolated interactive login without typing `/exit`, by passing it on
the command line: `claude '/exit'`. Their reading was that an unauthenticated Claude Code would *"go
through login first and then once done execute exit"*. The same ask was the fourth part of the
2026-08-04 scope brief (`docs/briefs/2026-08-04-scope-gui-cli-capability-parity.md`), which set it
aside as moot under `auth login`. The operator also asked whether the `Resume this session with:`
lines the child prints on exit can be switched off. This entry records what Claude Code **2.1.294**
does with both, run through the operator's byte-patched wrapper (see Environment). It is a side
probe for #1020, not #1020's acceptance record. That record is the real-login walk the issue's
acceptance criteria name.

**Terms.** A *profile* is the configuration Claude Code starts with: the operator's default
`~/.claude`, or an isolated `CLAUDE_CONFIG_DIR`, either empty or *seeded*. The *seed* is the
`.claude.json` that `onboarding_seed` (`src/login.rs`) writes into the isolated directory. It holds
`hasCompletedOnboarding`, `theme` and `hasTrustDialogAccepted` at the top level, and a per-project
`hasTrustDialogAccepted` for the working directory. The shell block below writes the same content;
its key order differs from `onboarding_seed`'s output, which `serde_json` sorts. A *positional* is a
command-line argument that is not an option, here the root command's `[prompt]`. The measured *arms*
are the six rows lettered A to F of the results table. The two `B, re-run` rows repeat arm B, and
the two *canaries* are control runs. The *draft reviews* are the two automated reviews of earlier
drafts of this entry; each re-ran arm B. The instruments were: the *2026-10-21 rig*, a `pty.fork()`
program described under Provenance, which ran the arms and canaries; the two *re-run rigs*, one per
draft review; and the *earlier scratch rig* of 2026-09-09 and 2026-10-21, which produced the two
withdrawn readings. One more arm, the *operator-driven unseeded arm* proposed below, was not
measured. Each claim below names its evidence kind. *Measured*: a run or a probe whose result this
entry quotes, with who ran it and its date; reading a file on the operator's machine counts as a
probe. *Code reading*: a quoted excerpt of the stock binary, or a reading labelled as not quoted.
*Reported*: an operator report, with its date. *Source reading*: this repository's own code or
documents, earlier entries of this ledger included. *Review record*: an automated review's own
record of what it ran, not committed. *Inference*: a reading the entry draws from the records or
code named beside it; it is not itself measured.

Legend: ✅ measured at 2.1.294, through the operator's patched wrapper · ⚠️ open or partial.

**Verdict.** On the seeded profile that sessiometer's login child starts in today, argv `/exit` is
no route to *log in, then exit*. The positional runs as a slash command. The process exits 0 in
under 2 s (1.0 s, 1.9 s and 1.5 s in the three seeded runs) and offers no login. The status line
reads `Not logged in · Run /login`. The operator's own run of `claude '/exit'` by hand on a seeded
profile also exited without offering a login (*reported*, 2026-10-22). The three measured runs went
through the patched wrapper. The hand run did too, inferred from the launcher reading under
Environment. The stock binary was not run. A second positional did not run in the arms that passed
one: `claude '/login' '/exit'` opened the login dialog, and `/exit` had not run 25 s later, with the
dialog unanswered. Whether it would run after a completed login was not measured, and the parser
trace is incomplete. Without the seed, onboarding comes first. The one unseeded run had nobody at
the keyboard and waited at the theme picker. So whether onboarding still runs its own login, as `#
#130` recorded at 2.1.197, and whether `/exit` runs after it, is **unmeasured**. For the resume
hint, no switch was found. The one option that sets the guard the hint checks is
`--no-session-persistence`. By the code quoted below, which was not run, the start-up code refuses
that option in an interactive session. Also by the code, two environment variables turn transcript
saving off: `CLAUDE_CODE_SKIP_PROMPT_HISTORY` set to a non-empty value, and an inherited
`CLAUDE_CODE_CHILD_SESSION` marker under conditions given below. By the code, the local `--resume`
hint cannot print without a transcript, while the `--cloud` form for cloud sessions has no such
guard. Neither variable was run. Whether the hint prints when the seeded `/exit` exits is
unmeasured: the two re-runs that left a transcript captured neither the farewell their transcripts
record nor the hint, and the records do not say why.

**What is settled.** On the seeded profile, through the patched wrapper, argv `/exit` exits without
a login: the three measured runs of `claude '/exit'` there and the operator's run by hand agree.
#1020's move to `auth login --claudeai` (ADR-0032) stays the planned route for removing the typed
`/exit`.

**What is not.** Each open item names the section that holds it and the run that would close it.

- That `auth login --claudeai` exits by itself once its OAuth completes. #1020's body states it,
  and the 2026-08-04 brief says it exits on its own. ADR-0032's Decision assumes it when it says the
  change removes the operator's manual `/exit`, and its Consequences repeat that. The solution
  design states it in § 5.3 (`docs/design/gui-cli-capability-parity-solution-design.md`). The PRD
  (`docs/requirements/gui-cli-capability-parity.md`) says in § 1.3 that the command runs to
  completion. Its § 7 assumption registry does not list the self-exit: the registry's A-1, which the
  PRD calls "the one residual empirical claim from the spike", concerns where `auth login` writes
  the credential. No walk has measured the self-exit: the ADR-0032 walk stopped at its 20 s timeout
  without completing an OAuth. #1020's real-login walk would close it (Downstream).
- Whether an unseeded `claude '/exit'`, with an operator answering onboarding, logs them in and
  then exits. The operator-driven unseeded arm would close it (the onboarding Finding; Downstream).
- Whether a second positional runs once a login completes. An arm-D re-run in which an operator
  completes the login would close it (the second-positional Finding).
- Whether the hint prints when the seeded `/exit` exits. The two re-runs' captures hold neither the
  farewell their transcripts record nor the hint, and why is not established, so they say nothing
  about it. The shell block run by an operator in a plain terminal, watching for a farewell and then
  for the hint, would close it (the resume-hint Finding).
- Whether the patch in the operator's wrapper touches any path the arms exercised. Also whether
  `BROWSER`, `DISABLE_AUTOUPDATER`, or the `DISABLE_TELEMETRY`, `DISABLE_ERROR_REPORTING` and
  `DISABLE_BUG_COMMAND` that the production login child also sets (`src/isolated_spawn.rs`), change
  arm B. Arm B run on the stock binary with the production child's environment would close both
  (Environment; the seeded-exit Finding).
- What `CLAUDE_CODE_SKIP_PROMPT_HISTORY` or the inherited marker does to a real login child, and
  whether a notice or the hint stays in the terminal's scrollback after exit. One operator-run
  `sessiometer login` per case would close them; #1542 tracks them (the resume-hint Finding).

## Environment

| Field | Value |
|---|---|
| Claude Code version | `2.1.294` (`BUILD_TIME 2026-10-08T02:40:59Z`, `GIT_SHA 8f033c6ebe3d82a87f502e199307f38f5d55ccca`), above the crate's advertised supported range |
| Supported range | unchanged. This entry does not widen `CC_SUPPORTED_MAX`, and does not re-verify H3 or the #100 keychain-service derivation at 2.1.294; widening stays with #1306 |
| macOS | `27.0.1` / `26A434` |
| Runs | 2026-10-21, arms A to F and both canaries, by the author; one re-run of arm B in each draft review: the first on 2026-10-22 (UTC), by the review that ran from 2026-10-22 into 2026-10-23 (UTC); the second on 2026-10-23 (UTC) |
| `claude` that ran the arms | a byte-patched wrapper first on `PATH`, as `# Issue #101` above also records for the operator's `claude`. *Measured*: the author read the launcher file on 2026-10-23 (UTC). It is a bash launcher that sets `DISABLE_AUTOUPDATER=1` and runs a patched copy of the stock binary. Its modification time, 2026-10-08, predates the runs. So the arms and canaries ran the patched copy. The live probes `# Issue #101` records used the stock binary directly; these arms did not |
| Binary decoded | the stock `~/.local/share/claude/versions/2.1.294` (*code reading*). Each fragment quoted below, between elisions, was counted byte-exactly in both files. It occurs once in the stock binary, and once at the same offset in the wrapper's patched copy. That comparison covers only the quoted fragments. Whether the patch touches the other paths the arms exercised was not checked: onboarding and the theme picker, the status line and the `Not logged in` replies, and the login dialog. So the behavioural results stand for stock 2.1.294 only as far as the patch leaves those paths unchanged |

## Results at a glance

Verdict lines are quoted as each rig printed them; the first re-run rig puts a space before the `s`.
`TIMEOUT: still running at N.Ns, killed` means the child had not exited when the deadline passed.
"Never echoed" means the string did not appear on the captured screen before then. *Not recorded*
means the run's surviving record does not say. For each re-run, that record holds the raw
pseudo-terminal output and the transcript; the first also describes the final screen. The rigs' own
status-line detectors read false in both records, because cursor-positioning codes split the words;
the Screen cells read the raw bytes.

| Arm | Argv | Profile | Verdict line | Screen at the end | Transcript and hint |
|---|---|---|---|---|---|
| canary + | `claude --version` | default `~/.claude` | `EXITED code=0 at 0.1s` | the version string | no session |
| canary − | `claude` | isolated, seeded, unauthenticated | `TIMEOUT: still running at 12.2s, killed` | the REPL prompt | not recorded |
| A | `claude '/exit'` | default `~/.claude`, logged in | `EXITED code=0 at 2.3s` | not recorded | not recorded |
| B | `claude '/exit'` | isolated, seeded, unauthenticated | `EXITED code=0 at 1.0s` | `❯ /exit`; status line `Not logged in · Run /login` | not recorded |
| B, re-run 1 | `claude '/exit'` | isolated, seeded, unauthenticated | `EXITED code=0 at 1.9 s` | `❯ /exit`, a spinner verb, the empty input box and the footer with `Not logged in · Run /login`; no farewell | a transcript written, ending `Goodbye!`; the captured raw output holds neither that farewell nor a `Resume this session` line, and the records do not say why |
| B, re-run 2 | `claude '/exit'` | isolated, seeded, unauthenticated | `EXITED code=0 at 1.5s` | `❯ /exit`, a spinner verb, the empty input box and the footer with `Not logged in · Run /login`; no farewell | a transcript written, ending `Catch you later!`; the captured raw output holds neither that farewell nor a `Resume this session` line, and the records do not say why |
| C | `claude '/exit'` | isolated, empty (no `.claude.json`) | `TIMEOUT: still running at 20.2s, killed` | the first-run theme picker, unanswered | not recorded |
| D | `claude '/login' '/exit'` | isolated, seeded, unauthenticated | `TIMEOUT: still running at 25.1s, killed` | `❯ /login` and the "Select login method" dialog; `/exit` never echoed | not recorded |
| E | `claude 'ZZPROMPT' '/exit'` | isolated, seeded, unauthenticated | `TIMEOUT: still running at 25.1s, killed` | `ZZPROMPT` answered `Not logged in · Please run /login`; `/exit` never echoed | not recorded |
| F | `claude 'ZZPROMPT /exit'`, one argument | isolated, seeded, unauthenticated | `TIMEOUT: still running at 20.2s, killed` | the whole string submitted as one prompt and answered `Not logged in · Please run /login` | not recorded |

## Finding — on the seeded profile, argv `/exit` exits before any login ✅

*Measured* (arms B, C, E and F, and the re-runs of arm B). With `hasCompletedOnboarding:true`
seeded, Claude Code opens the REPL showing `Not logged in · Run /login` and waits for someone to
type it. A prompt does not change that: in arms E and F the prompt is answered
`Not logged in · Please run /login`, and no login flow opens. So on this profile `claude '/exit'`
exits in under 2 s having logged nobody in (arm B and its two re-runs). The seed is what skips the
first-run screens; arm C, without it, stopped at the theme picker. `onboarding_seed`
(`src/login.rs`) exists because first-start onboarding's own login made the operator log in twice
(*source reading*: `# #130` above, propagated to #132).

*Measured* (the re-runs' transcripts) and *code reading*. The exit is the interactive `exit`
command, not a silent shutdown. Each re-run of arm B left the session's transcript,
`<sessionId>.jsonl`, in the isolated directory's `projects/`. Its last two records are the command,
shown here by its `<command-name>` tag (the record also carries `<command-message>` and
`<command-args>`), and its output. From the first re-run:

```text
<command-name>/exit</command-name>
<local-command-stdout>Goodbye!</local-command-stdout>
```

The second re-run's output record reads `<local-command-stdout>Catch you later!</local-command-stdout>`.
Both strings sit in the module that exports the exit flow as its `call`. The minified names in this
excerpt and the later ones are specific to this build; Provenance says how to find each quoted site
on another build. At 2.1.294, the module's farewell array, its farewell function and its exported
call, in full:

```js
var ee=["Goodbye!","See ya!","Bye!","Catch you later!"];function L(){return S$(ee)??"Goodbye!"}async function Ne(d,o){if(Lt())return d(),mQ(),null;let p=Jc()!==null,s=HNo(),t=p||s.length>0?(m)=>e(VOt,{showWorktree:p,backgroundItems:s,messages:o.messages,isMidTurn:o.isMidTurn,getMessages:o.getMessages,getIsResponseStreaming:o.getIsResponseStreaming,onDone:d,onCancel:()=>d(),onBeforeExit:m}):null;if(DW()){let{queued:m}=await Foe({lightweight:!0},o.storageV5).catch(()=>({queued:[],expired:[]})),f=m.filter((h)=>h.source_session_id===K());if(f.length>0)return e(x,{sessionDrafts:f,messages:[...o.messages],renderExitFlow:t,onExit:()=>{d(L()),ape(EO(o),{responseStreaming:Hge(o)},o.storageV5)}})}if(t)return t();return d(L()),await ape(EO(o),{responseStreaming:Hge(o)},o.storageV5),null}export{Ne as call};
```

The farewell function draws one of the four strings through a sampler (`S$`, a random pick by a
reading of code not quoted here); the `"Goodbye!"` after `??` is a fallback a non-empty array never
reaches. The call has four paths, checked in this order. When `Lt()` (not decoded) holds, it
returns through `d()` with no farewell. When `DW()` (not decoded) holds and session drafts are
queued for this session, it returns a drafts dialog, whose exit draws the farewell through
`d(L())`. With a worktree or background items, it returns an exit-flow dialog. That dialog's exit
callback draws a farewell from a second copy of the same four strings (`Ie(Kt??Eat())`, by a
reading of code not quoted here). Otherwise it takes the final path. So a farewell record does not
show which path ran. That the re-runs took the final path is an inference from their conditions: a
fresh isolated profile with no worktree, no background items and no drafts. How the argv reaches
the REPL's submit handler was not traced; the finding rests on the exits and the transcripts, not on
that path.

Operator-reproducible without any rig: the shell block below runs arm B. Run it from a plain
terminal: a shell inside Claude Code carries `CLAUDE_CODE_CHILD_SESSION`, and any `CLAUDE*` or
`ANTHROPIC*` variable can change what is measured. The block removes no variable, and it runs
whatever `claude` the shell resolves, alias or function included. Every measured arm, by contrast,
ran with every `CLAUDE*` and `ANTHROPIC*` variable removed and `BROWSER=/usr/bin/true`, through the
wrapper described under Environment. So before running it, check that
`awk 'BEGIN { for (k in ENVIRON) if (k ~ /^(CLAUDE|ANTHROPIC)/) print k }'` prints nothing. That
check prints variable names only, never their values; a `grep` over `env` would print the value
beside each name. Check too that `type claude` names the program you mean. The block
sets no `BROWSER`. Whether `BROWSER`, `DISABLE_AUTOUPDATER` or the patched binary changes arm B was
not measured.

The block deletes and recreates `.tmp/seeded-unauth` under the current directory, so run it from a
scratch directory. It writes the physical working directory into JSON unescaped. A path holding a
double quote, a backslash or a control character gives invalid JSON, or valid JSON under a different
key; either way the trust entry does not match.

```sh
D="$PWD/.tmp/seeded-unauth"; rm -rf "${D:?}"; mkdir -p "${D:?}"
cat > "${D:?}/.claude.json" <<EOF
{"hasCompletedOnboarding":true,"theme":"dark","hasTrustDialogAccepted":true,"projects":{"$(pwd -P)":{"hasTrustDialogAccepted":true}}}
EOF
time CLAUDE_CONFIG_DIR="${D:?}" claude '/exit'; echo "exit=$?"
command -v claude; readlink -f "$(command -v claude)"; CLAUDE_CONFIG_DIR="${D:?}" claude --version
```

Expect the timed line to exit within a few seconds and print `exit=0`. The transcript records a
farewell such as `Goodbye!`; whether it, or a `Resume this session with:` line, shows on the screen
was captured in no arm or re-run, and the resume-hint Finding holds that as open, so note what you
see. A run still waiting after a few seconds has not reproduced arm B: interrupt it with Ctrl-C
rather than answer its prompts, and check the seed. The last line records which `claude` the shell
resolved, the file that name resolves to, and the version that `claude` reports, under the same
isolated directory. It runs after the arm, so that it cannot touch the seed first. It cannot tell a
stock binary from a wrapper's patched copy: behind this operator's wrapper it prints the launcher's
path, by the launcher reading under Environment, and only the launcher names the patched copy.

`${D:?}` is a guard. *Measured* by the author on 2026-10-23 against a stub `claude`, with `D` unset
and again with `D` empty, in `-c` strings under `env -i` (bash with `--noprofile --norc`; `zsh -f`
with a dummy `HOME`): neither shell ran the stub. Bash stopped at the guard. Zsh printed the guard's
message, then a time line and `exit=1`, and ran the next command. The guard catches only an unset or
empty `D`. So if you run one line of the block on its own, run it in the shell and directory where
the block's first line set `D`.

The guard matters because an empty `CLAUDE_CONFIG_DIR` is not isolation. *Code reading* of the two
functions below. The global config file resolves under `CLAUDE_CONFIG_DIR` when that variable is
non-empty, and otherwise under the directory `Ot()` returns, which is not decoded here. The keychain
service name ends either in a suffix, a hyphen and the first eight hex digits of a SHA-256, or in
nothing. `CLAUDE_SECURESTORAGE_CONFIG_DIR` decides whenever it is defined: a non-empty value is
hashed, and an empty value gives no suffix. When it is undefined, a non-empty `CLAUDE_CONFIG_DIR`
gives a suffix, hashed from what `we()` returns (not decoded here), and an empty or unset one gives
none. For the credential item the caller passes `-credentials` as `e`, and `cn().OAUTH_FILE_SUFFIX`
is empty in the production configuration, by a reading of code not quoted here. So with no suffix
the name is `Claude Code-credentials`, the operator's default item:

```js
function UEr(){let t=`.claude${jK()}.json`;return i(process.env.CLAUDE_CONFIG_DIR||Ot(),t)}
```

```js
function FF(e=""){let n=process.env.CLAUDE_SECURESTORAGE_CONFIG_DIR,t=n!==void 0?!n:!process.env.CLAUDE_CONFIG_DIR,r=n!==void 0?n.normalize("NFC"):we(),c=t?"":`-${i("sha256").update(r).digest("hex").substring(0,8)}`;return`Claude Code${cn().OAUTH_FILE_SUFFIX}${e}${c}`}
```

*Review record*: the first draft review ran an earlier draft's unguarded last line with `D` empty,
by accident, and Claude Code used the real `~/.claude.json` and the real account. Provenance has
that record.

## Finding — without the seed, onboarding comes first, and the operator-driven arm is unmeasured ⚠️

*Measured* (arm C) and *source reading* (`# #130` above, at 2.1.197). Arm C ran on an empty config
directory with nobody at the keyboard. It stopped at the first-run theme picker and was still there
at the 20.2 s deadline, so the positional never got its turn. What follows the picker was not
measured at 2.1.294. `# #130` recorded, at 2.1.197, that a fresh profile's onboarding ran its own
login and then ran the positional. There the positional was `/login`, which is what made the double
login. If 2.1.294 keeps that order, an unseeded `claude '/exit'` would walk an operator through
onboarding, log them in once, and then exit. That is the operator's original reading. Measuring it
needs an operator to answer onboarding's prompts and complete a real login, so it was not run here.
Dropping the seed would also bring back the theme picker and the per-folder trust prompt. `# #130`
recorded that prompt at 2.1.197, recorded that trust is scoped to the working directory, and
recommended seeding the per-project `hasTrustDialogAccepted` entry; it did not measure that entry
suppressing the prompt. No recorded run shows it doing so at any version. The seed sets both the
top-level key and the per-project entry, no arm varied either, and what arm B measured is only that
no trust prompt blocked its exit.

## Finding — a second positional did not run in arms D and E, so `/login /exit` did not chain there ⚠️

*Measured* (arms D to F). In arm D, `/login` opens the "Select login method" dialog. `/exit` had
not been echoed by the 25.1 s deadline, with the dialog unanswered. Arm E separates the second
positional from the dialog: `ZZPROMPT` runs and is answered on auth, and `/exit` had not been echoed
by 25.1 s either. Arm F folds both into one argument, which is submitted as a single prompt rather
than dispatched as `/exit`. All three ran on the seeded profile with no login completed.

*Code reading.* The parser is consistent with the second positional being dropped, and the trace is
incomplete. The root command's declaration takes one positional, and it is not variadic:
`.argument("[prompt]","Your prompt",String)`. Whether any other declaration adds one was not
searched. The bundled commander allows excess arguments (`_allowExcessArguments=!0`). Its action
wrapper hands the action the declared positionals, then the options (or, when
`_storeOptionsAsProperties` is set, the command itself), then the command object:

```js
action(t){let e=(i)=>{let n=this.registeredArguments.length,s=i.slice(0,n);if(this._storeOptionsAsProperties)s[n]=this;else s[n]=this.opts();return s.push(this),t.apply(this,s)}
```

Whether the root action reads the remaining positionals off that command object was not traced. A
reading in which the second positional is held until a login or a model turn completes fits arms D
and E, and was not excluded: arm D completed no turn, and arm E's only completed turn was a local
`Not logged in` reply. So the records show that `/exit` did not run within 25 s before a login.
That it would not run after one is inferred, not measured. No second-positional shape (arms D to F)
was seen to *log in, then exit*. The open measurements are the operator-driven unseeded arm (the
onboarding Finding) and an arm-D re-run in which an operator completes the login.

## Finding — no switch for the resume hint was found; whether it prints on the seeded `/exit` is unmeasured: the two re-runs' captures hold neither the farewell their transcripts record nor the hint ⚠️

*Code reading.* The hint comes from `printResumeHint`. At 2.1.294, in full, with the template
literals' own line breaks kept:

```js
printResumeHint(){if(this.resumeHintPrinted)return;if(process.stdout.isTTY&&fp())try{let e=Fn()?mr():null,n=e?.sessionId!==void 0&&!e.viewerOnly?UIe(Kd(e.sessionId)):null;if(n!==null){_A(1,ge.dim(`
Resume this session with:
claude --cloud ${n}
`)),this.resumeHintPrinted=!0;return}}catch{}if(process.stdout.isTTY&&fp()&&!Hx())try{let e=K();if(!gEn(e))return;let n=cm(e),r;if(n)r=`"${n.replaceAll("\\","\\\\").replaceAll('"',"\\\"")}"`;else r=e;let s=this.resumeHintOmitsWorktree?void 0:Fms(),g=s?`--worktree ${s} `:"";_A(1,ge.dim(`
Resume this session with:
claude ${g}--resume ${r}
`)),this.resumeHintPrinted=!0}catch{}}
```

The first `try` prints a `--cloud` form for a cloud session and checks no transcript file. The
local hint's command is `claude --resume <session>`, with `--worktree <name>` added in a worktree,
and it names no `CLAUDE_CONFIG_DIR`. It passes five guards:

1. `this.resumeHintPrinted` is unset, so the hint was neither printed already nor suppressed.
2. Stdout is a TTY.
3. The interactive-mode guard, `fp()`, holds. It reads a launch option:

   ```js
   function fp(){return n().host.launchOptions.isInteractive()}
   ```

4. The persistence flag, `Hx()`, is false. It reads a launch option too, which `dvo` sets:

   ```js
   function dvo(e){n().host.launchOptions.replaceSessionPersistenceDisabled(e)}function Hx(){return n().host.launchOptions.sessionPersistenceDisabled()}
   ```

   *Measured* by the author on 2026-10-24 by searching the stock binary: the method name
   `replaceSessionPersistenceDisabled` occurs three times, once outside the JavaScript text, once as
   the method's definition, and once as the call inside the setter function the excerpt shows. That
   setter function is called once, as `dvo(!0)`, by the start-up code that handles
   `--no-session-persistence`; the stock binary's three other `dvo(` sites are the setter's own
   definition, the definition of a second function of the same minified name elsewhere in the
   bundle, and that function's one call. That option describes itself as print-only. The start-up
   code refuses it, with the error below, in an interactive session: before the setter runs, it
   tests a value that it then passes on as `isNonInteractiveSession`. So the option is no switch for
   an interactive login child. Whether the error prints in an interactive session was not tested.

   ```js
   .option("--no-session-persistence","Disable session persistence - sessions will not be saved to disk and cannot be resumed (only works with --print)")
   ```

   ```js
   if(o.sessionPersistence===!1){if(!Y)return sn("Error: --no-session-persistence can only be used with --print mode.");dvo(!0)}gi({sdkUrl:He,isNonInteractiveSession:Y});
   ```

5. The transcript-file guard, `gEn(e)`, finds the session's transcript file:

   ```js
   function gEn(e){let n=Nj(),r=uc(n,`${e}.jsonl`),s=se();try{return s.statSync(r),!0}catch{return!1}}
   ```

**Two runs that left a transcript show no farewell and no `Resume this session` line in their
captured output.** *Measured* (the re-runs of arm B, by the draft reviews; their records, the rig
code included, re-read by the author on 2026-10-24). Both wrote `<sessionId>.jsonl`, and the last
record of each holds the farewell (`Goodbye!`, `Catch you later!`). Each rig polled for the child's
exit while it read the pseudo-terminal, by its code: the first left its read loop only once it had
seen both end-of-file and the exit, then drained for up to a second; the second left it at the exit
and then read on until end-of-file or a 0.2 s silence. The first rig recorded end-of-file and the
reap at the same instant, 1.9 s in, and no kill. The first transcript's farewell record,
23:23:23.54Z, precedes that end-of-file: the rig's report is dated 23:23:22Z and the arm started
after it, so end-of-file came at 23:23:23.91Z or later. The second transcript's farewell record,
00:55:06.44Z, precedes the 1.5 s exit its rig recorded after a start logged at 00:55:05Z; that rig
did not record the end-of-file instant. Neither captured raw output, 2,846 and 2,842 bytes, holds
any of the four farewell strings or a `Resume this session` line, with or without cursor-positioning
codes between the letters; after the echoed `/exit`, both end with a spinner verb, the empty input
box and the REPL footer, whose status line reads `Not logged in · Run /login` and whose last line
reads `◐ medium · /effort`. So the transcript records a farewell that the captured terminal output
does not hold, and the records do not say why. *Inference:* two readings fit, neither measured. In
one, the farewell and anything after it were written to the terminal and lost when the child closed
it; in the other, the farewell was never written to the terminal on this exit path, since the exit
call quoted in the seeded-exit Finding hands it to a callback, `d`, that is not decoded. Because the
records do not say which reading holds, the captures are no evidence about the hint: in the first
reading the hint would be lost with the farewell; in the second its absence would mean that a guard
failed, that the hint's own write was lost the same way, or that this exit path reached none of the
hint's call sites, none of which the re-runs instrumented. Whether the hint printed in those two
runs is therefore unmeasured. *Reported:* the operator's real `sessiometer login` run, which
completed a login and ended with a typed `/exit`, did print the hint. That report is from
2026-09-09, from a plain terminal. It reached the author as a pasted terminal transcript, is
recorded nowhere in the repository, and its Claude Code version was not recorded. It is the only
observation of the hint either way, and one unversioned run does not settle what a plain-terminal
login does at 2.1.294.

**No switch was found.** *Code reading.* Searches of the stock binary for `RESUME_HINT`,
`hideResumeHint`, `noResumeHint`, `resume_hint` and `resume-hint` find nothing. The only shutdown
option found that sets the first guard is `suppressResumeHint`:
`r?.suppressResumeHint)this.resumeHintPrinted=!0`. By a reading of code not quoted here, the calls
that pass it are:

- the `claude agents` paths and the fleet-view relaunch;
- the `refuse` handler that records `helper_failed`, which sits beside a settings `policyHelpers`
  predicate, and whose call path was not traced;
- the `cli_resume` path;
- a fatal-error shutdown;
- the two exits taken once a conversation has moved to a background session;
- the backgrounded-conversation return;
- `job_stop_self`.

Each passes the constant `true`, except the backgrounded-conversation return, whose value is
computed from the spawn's `resumeHintRequested` (origin not traced). Reaching a call does depend on
the command line: the `claude agents` paths on that subcommand, and the `cli_resume` path on
`--resume` given without a value and with several other options absent. By this reading, none of
them is a user-facing switch for an ordinary interactive exit.

**Two environment variables turn transcript saving off.** *Code reading.* The reason function,
`hEn()`, names the reason saving is off, and `function Na(){return hEn()!==null}` reads it; the
transcript writer's use of that predicate is a code reading not quoted here. The branches of the
reason function at 2.1.294:

```js
function hEn(){if(_As()==="test"&&!a.TEST_ENABLE_SESSION_PERSISTENCE)return"test_env";if(Hx())return"explicit_disable";if(a.CLAUDE_CODE_SKIP_PROMPT_HISTORY)return"skip_prompt_history";if(sKe())return"nested_marker";return null}
```

This build defines `function _As(){return"production"}`, so the first branch never fires, and the
second is the persistence flag above. That leaves `CLAUDE_CODE_SKIP_PROMPT_HISTORY`, and an
inherited `CLAUDE_CODE_CHILD_SESSION` marker, which the marker predicate `sKe()` reads, with the
team predicate `yc()`:

```js
function sKe(){if(a.CLAUDE_CODE_FORCE_SESSION_PERSISTENCE)return!1;if(!(a.CLAUDE_CODE_CHILD_SESSION&&fp()&&!yc()))return!1;return!n().isChildSessionMarkerAmbientInTmux()}
```

```js
function yc(){if(hA())return!0;let{dynamicTeamContext:t}=n();return!!(t?.agentId&&t?.teamName)}
```

So `CLAUDE_CODE_FORCE_SESSION_PERSISTENCE` overrides the marker. The marker counts only in an
interactive session that is neither in a dynamic team context nor in the state the team predicate's
first branch (`hA()`, not decoded) names. And a marker that the ambient probe judges ambient does
not count; that probe's rule is not decoded, and its name is the only ground for reading it as
tmux. With saving off there is no `<sessionId>.jsonl`, so by the transcript-file guard the local
hint cannot print. That is a reading of the code; neither variable was run. Instead of a line at
exit, each shows a notice while the session runs. The notice is registered under
`var fUe="persistence-suppressed"` at priority `"high"`, by a reading of code quoted only in part:
`Wg(fUe,"high",k==="skip_prompt_history"||k==="nested_marker"?k:null,yUe)`. Joined, the two text
nodes of each notice read:

> Transcript saving is off — CLAUDE_CODE_SKIP_PROMPT_HISTORY is set · --resume will not find this session; if unintended, unset it and restart

> Transcript saving is off — inherited CLAUDE_CODE_CHILD_SESSION marker · restart with CLAUDE_CODE_FORCE_SESSION_PERSISTENCE=1 to keep future transcripts

**For sessiometer, two things follow.** *Source reading* (`src/isolated_spawn.rs`, `src/login.rs`,
#103, #133) and *code reading*. First, the hint names no `CLAUDE_CONFIG_DIR`, while the transcript
it points at sits in the isolated directory. `IsolatedSession` teardown removes that directory,
best-effort, when sessiometer returns, panics, times out, is cancelled or takes SIGINT
(`src/isolated_spawn.rs`). After a crash, the orphan reaper (#103, extended to login in #133)
removes it later. So when the hint prints, it points at a transcript sessiometer deletes. Second,
the marker reaches the login child. Claude Code sets it for the processes it starts:

```js
function dGe(e){let n={CLAUDECODE:"1",CLAUDE_CODE_SESSION_ID:e.sessionId,CLAUDE_CODE_CHILD_SESSION:"1",…
```

`SPAWN_ENV_REMOVE` (`src/isolated_spawn.rs`) does not remove it, and `sessiometer login` refuses to
start unless its stdout is a terminal (`require_tty`, `src/login.rs`).

*Measured* (a probe by the author on 2026-10-23, in the Bash tool of the Claude Code session that
wrote this entry; that session's process command line, read with `ps` on 2026-10-23, names the
wrapper's patched copy of 2.1.294): `printenv CLAUDE_CODE_CHILD_SESSION` there printed `1` with
`TMUX` unset, and `[ -t 1 ]` was false. So the Bash tool itself cannot run `sessiometer login`; the
marker case is a terminal that inherited the marker from a Claude Code process.

*Code reading, not run:* in that case, if the marker predicate quoted above holds for the child, it
saves no transcript and shows the second notice. From a plain terminal the child would save a
transcript; that too is inferred from the code, and no login child was run here. The one reported
login printed the hint. The two re-runs of arm B left a transcript, and their captures hold neither
the farewell nor the hint, for the reasons left open above, so they say nothing about the hint. The
plain-terminal login and the inherited-marker login are both tracked in #1542, with the candidate of
setting `CLAUDE_CODE_SKIP_PROMPT_HISTORY` on the login child.

*Unmeasured:* whether a notice, or the hint, stays in the terminal's scrollback after the child
exits.

## What would falsify this

- On the seeded profile the shell block builds, argv `/exit` offers a login before it exits, or
  stops exiting.
- On an empty isolated `CLAUDE_CONFIG_DIR`, a run dispatches the positional before onboarding. Or
  onboarding at 2.1.294 no longer runs its own login, which would retire the operator-driven arm
  rather than falsify a claim here.
- On the seeded profile, an arm-D or arm-E re-run left unanswered echoes `/exit` within 25 s. On the
  code side, the root command takes a second positional (a variadic `[prompt...]`), the action
  wrapper passes excess positionals as parameters, or the root action reads them off the command
  object. An arm-D re-run in which an operator completes the login and `/exit` then runs would
  instead close the open item; it writes a credential, which the Downstream bullet on runs that
  complete a login covers.
- `CLAUDE_CONFIG_DIR="${D:?}" claude --no-session-persistence` starts an interactive session instead
  of printing the error quoted above; or the stock binary holds `replaceSessionPersistenceDisabled`
  more than three times, or a second call of the function that wraps it (at 2.1.294 `dvo(` has four
  sites: two definitions, one call of the other `dvo`, and `dvo(!0)`).
- The searches above find a hint switch; a `suppressResumeHint` argument is taken from an
  environment variable, a setting or a flag; or the reason function gains a branch.
- On a freshly rebuilt seeded profile, after re-running the block up to its `EOF` line,
  `CLAUDE_CODE_SKIP_PROMPT_HISTORY=1 CLAUDE_CONFIG_DIR="${D:?}" claude '/exit'` writes a
  `<sessionId>.jsonl` under `${D}/projects/`.
- On a freshly rebuilt seeded profile, from a plain terminal outside tmux and with
  `CLAUDE_CODE_FORCE_SESSION_PERSISTENCE` unset,
  `CLAUDE_CODE_CHILD_SESSION=1 CLAUDE_CONFIG_DIR="${D:?}" claude '/exit'` writes a
  `<sessionId>.jsonl` under `${D}/projects/`. The team predicate's undecoded first branch could
  also produce that, so such a run would narrow the reading rather than settle it.
- In sessiometer's source, `SPAWN_ENV_REMOVE` gains `CLAUDE_CODE_CHILD_SESSION`, or
  `IsolatedSession` teardown stops removing the isolated directory. Either changes what #1542
  tracks.
- Re-run the searches on any version bump that touches the login path, by the method under
  Provenance rather than by minified names.

## Downstream

- **#1020 stays the route** for removing the typed `/exit`; its body records it as blocked by
  #1009. Three lines for its real-login walk are proposed on that issue: whether
  `auth login --claudeai` exits by itself once its OAuth completes; whether
  `Resume this session with:` prints under it; and, if it does not exit by itself, the
  operator-driven unseeded arm below.
- **The operator-driven unseeded arm is the open measurement for argv `/exit`.** An operator runs
  `claude '/exit'` on an empty isolated config directory, answers onboarding, completes a real
  login if onboarding offers one, and records whether the process then exits. It matters only if
  #1020's route does not exit by itself.
- **Runs that complete a login**, the operator-driven arm and the arm-D re-run among the
  falsifiers, write a real OAuth credential to the login keychain. By the keychain-service function
  quoted in the seeded-exit Finding (*code reading*), the item is the operator's default one when
  `CLAUDE_SECURESTORAGE_CONFIG_DIR` is defined and empty, or undefined while `CLAUDE_CONFIG_DIR` is
  empty or unset. So start such a run only after the shell block's check lists no `CLAUDE*` or
  `ANTHROPIC*` variable, with `D` set as the block's first line sets it and passed as
  `CLAUDE_CONFIG_DIR="${D:?}"`; for the unseeded arm, skip the block's seed. The item's name is then
  `Claude Code-credentials-` followed by the first eight hex digits of
  `printf %s "$D" | shasum -a 256`, for an ASCII path. That is the derivation `# Issue #100`
  recorded at 2.1.181, and this entry does not decode the hashed value at 2.1.294. So after the
  run, confirm the name: `security find-generic-password -s '<name>'` must find the item. Remove it
  with `security delete-generic-password -s '<name>'`, check that the same `find` then reports that
  it could not be found, and delete `D`. If the computed name finds nothing, delete nothing, and
  compare `security dump-keychain | grep 'Claude Code'` with a listing taken before the run.
- **#1542** tracks the sessiometer side: the hint, whose command names no `CLAUDE_CONFIG_DIR` and
  points at a transcript that sessiometer deletes; the inherited marker; and the candidate of
  setting `CLAUDE_CODE_SKIP_PROMPT_HISTORY` on the login child. `--no-session-persistence` is not
  an alternative there, being refused in an interactive session by the code quoted above.
- **#1546** tracks the records this entry does not change. ADR-0032, the solution design, the PRD
  and the 2026-08-04 brief state the self-exit as settled, and the `onboarding_seed` doc comment in
  `src/login.rs` states the trust entry's effect more strongly than any record shows. Whether and
  when they name these as unproven is the owner's decision there.
- **#1306, which tracks widening the supported range:** every measured arm and re-run here ran
  2.1.294 through the patched wrapper, and every binary reading is of the stock 2.1.294; both are
  above the advertised range. Two observations this entry relies on carry no recorded Claude Code
  version: the 2026-09-09 operator report that the hint prints, and the operator's 2026-10-22 run
  by hand. The withdrawn 2026-09-09 scratch-rig reading, cited under Provenance and relied on for
  nothing, has none either. The `# #130` reading cited here was taken at 2.1.197, inside the range,
  and the `src/` claims are source readings with no Claude Code version.

## Provenance

- Arms A to F and both canaries ran on 2026-10-21, run by the author through the 2026-10-21 rig, a
  `pty.fork()` program. Each arm and each canary inherited the environment minus every `CLAUDE*`
  and `ANTHROPIC*` variable, with `BROWSER=/usr/bin/true`. Arm A and `canary +` ran on the
  operator's real, logged-in default `~/.claude`; arm A passed only `/exit`. Every other run used a
  fresh isolated `CLAUDE_CONFIG_DIR`. Arm C's was left empty, and the rest were seeded with the
  seed `onboarding_seed` builds. *Measured* by the author's re-reading of the rig's code on
  2026-10-23 (the rig is not committed): the rig starts `claude` through `pty.fork()` and `execv`,
  and itself runs no `security` command, reads or writes no credential, and starts no login or
  OAuth. What arm A's and `canary +`'s Claude Code processes read or wrote in `~/.claude`,
  `~/.claude.json` and the keychain, and what they fetched from the account, was not checked.
- The 2026-10-21 rig waits on the child with a non-blocking `waitpid`. At pseudo-terminal
  end-of-file it keeps reaping for up to 10 s, so an exit is not reported as a timeout. The positive
  canary shows the rig can see an exit, and the negative canary shows it can see a child that does
  not exit.
- The operator's run by hand (2026-10-22, an earlier draft of the shell block, from a plain
  terminal) is an operator report; its output was not captured.
- The operator's 2026-09-09 report that the hint printed is a pasted terminal transcript given to
  the author; it is recorded nowhere in the repository.
- Two earlier readings from the earlier scratch rig, uncommitted, are withdrawn. On 2026-09-09 it
  read a sole-positional `claude '/exit'` as never exiting. It did not record its Claude Code
  version (a static reading the same day was at 2.1.263), and which profile it ran on is not
  recorded in anything that survives. On 2026-10-21 it read the same argv at 2.1.294 as dispatched
  and hanging on a spinner. Its profile was past onboarding, since the reading says the positional
  was dispatched. That rig stopped reading at pseudo-terminal end-of-file without reaping the
  child, so an exited child looked alive. Its canary checked the output text rather than the exit
  status, so it passed anyway. Neither reading carries weight either way: the rig could not tell a
  child that had exited from one still waiting. Arms A to C are the measurements that replace them.
- The two re-runs of arm B were made by the draft reviews: the first re-run on 2026-10-22 (UTC), by
  the review that ran from 2026-10-22 into 2026-10-23 (UTC), and the second on 2026-10-23 (UTC).
  Each used its own re-run rig that reaps the same way, the same seed and environment policy, an
  isolated directory, and `claude` through the wrapper described under Environment.
- The incident behind the shell block's guard. On 2026-10-23 (UTC) a defective test harness in the
  first draft review ran an earlier draft's unguarded last line, `time CLAUDE_CONFIG_DIR="$D" claude
  '/exit'`, twice, in bash and in zsh, with `D` empty, stdin `/dev/null` and stdout a pipe. By that
  review's own record, which is not committed, Claude Code used the real `~/.claude.json` and the
  real account. It answered that `/exit` was not available in that environment, cost nothing, and
  ran no model turn and no login flow; the keychain credential item's modification time predates the
  runs. It also synced account skills, plugins and a model catalog into the harness's scratch
  directory, and wrote a backup of the real global config there. The same record compares the real
  global config with that backup afterwards: only `cachedGrowthBookFeaturesAt` and `skillUsage`
  differed, and the record notes that other Claude Code processes also write that file. The author
  did not check the file separately. How the writes reached the scratch directory was not traced.
  One reading that fits is that an empty `CLAUDE_CONFIG_DIR` resolves the config directory's
  sub-paths relative to the working directory, while the global config resolves under `Ot()`'s
  directory, as the excerpt in the seeded-exit Finding shows; the backup landed in a `backups/`
  directory under the harness's working directory. That reading is a hypothesis. The scratch copy
  was deleted after review. The run was a separate test, not an arm, and it was not isolated.
- None of the instruments Terms names, and none of the screens and transcripts they captured, is
  committed. What a reader can re-run is the shell block (arm B) and the static binary readings.
- Static readings decode the stock binary. Excerpts are verbatim except where `…` marks an elision,
  and the two notices are their text nodes joined, with the binary's escaped em dash and middle dot
  rendered. Every short identifier in an excerpt (`L`, `S$`, `gEn`, `Ot`, `we` and the like) is a
  minified name, specific to this build and renamed by others. At 2.1.294 each fenced excerpt,
  split at its elisions, occurs once in the stock binary, so a re-check at this version finds each
  site by searching for its excerpt. On another build, search instead for an excerpt's string
  literals, property names and option text, such as `printResumeHint`, `suppressResumeHint`,
  `persistence-suppressed`, `sessionPersistenceDisabled`, `isChildSessionMarkerAmbientInTmux`,
  `CLAUDE_CODE_SKIP_PROMPT_HISTORY`, `can only be used with --print mode`, `registeredArguments`
  and `Catch you later!`. Expect more than one match for some, and take the one whose surrounding
  code has the excerpt's shape.

CC 2.1.294 · macOS 27.0.1 / 26A434 · sessiometer #1020.

---

# Issue #1540 — a plaintext fallback file hides keychain swaps from live sessions

Recorded on CC `2.1.285`, which is **outside** the verified range above and does **not** widen it:
this entry characterizes one mechanism a field report surfaced, and re-verifies none of the
findings the range records beyond the AC-6 storage shape it builds on.

## Symptom, measured in the field

Running sessions stopped following swaps. `status` named the swapped-to account, the canonical
keychain item held its token, and the live sessions kept billing the outgoing account until their
in-memory token failed; new sessions were unaffected. Scored per swap by which account's usage moved
in the following hour (`usage-samples.jsonl` against `event=swap`):

| When | What the usage did |
|---|---|
| 2026-10-08 → 10-09, nine swaps | target climbs within ~2 min; outgoing account freezes |
| 2026-10-12 13:08 local | `~/.claude/.credentials.json` appears (0600; keychain item still present) |
| 2026-10-20, three swaps | outgoing account keeps climbing to its cap; target sits at 0% for up to ~6 h |
| 2026-10-20 ~19:55Z | file moved aside by hand; the **same running processes** move to the target on their next requests |

One binary throughout, and no `ANTHROPIC_*` / `CLAUDE_*` variable in any session's environment.

## Finding — the per-request change check is file-first ✅

Static decode of the `2.1.285` binary, paraphrased below (its minified names are unstable across
versions, so none is load-bearing). Storage is still AC-6's keychain-primary,
plaintext-fallback combinator, with the same delete-on-save-over-an-EMPTY-primary arm. What AC-6 did
not record is the check a live session runs before reusing its cached token:

```js
// before each request: has the credential changed under us?
//   <config dir>/.credentials.json EXISTS → compare its mtime (or a dev:ino:size:mtimeNs
//                                           version) against the last one seen; on change, clear
//                                           the token memos AND the 30 s keychain cache
//   ABSENT                                → re-read the keychain access token; on change, same
```

So while the file exists, a keychain-only write — which is every swap sessiometer makes — changes
nothing the check looks at, and no live session notices it. The file's directory resolves with the
same precedence as the keychain service-name suffix (`CLAUDE_SECURESTORAGE_CONFIG_DIR` when defined,
an empty value meaning `~/.claude`; else `CLAUDE_CONFIG_DIR`; else `~/.claude`), so the file always
pairs with the item sessiometer writes.

Two consequences beyond the hidden swap:

- **A stale login comes back on a scrub.** With the keychain item gone (ADR-0018), reads fall back
  to the file instead of "Not logged in" — and the file found here held an access token that had
  expired a week before.
- **Nothing removes it once the keychain is refilled.** CC deletes the file only when its own save
  lands over an *empty* keychain; after sessiometer's write refills the item, CC's later saves find
  it non-empty and leave the file in place indefinitely.

## Finding — removing the file is picked up without a restart ✅

Moving the file aside made every running session follow the canonical item on its next request
(the last row above).

## Finding — a bumped mtime alone is predicted to be picked up the same way; unmeasured ⚠️

The decode predicts the same from a bumped mtime alone, which is the `touch` mode — the default
(ADR-0039 Decision 3). That arm was **not** exercised live: the prediction rests on the change
check comparing the file's mtime (or its `dev:ino:size:mtimeNs` version) and nothing else. A
measured `touched` line followed by the running sessions moving to the target, scored as the table
above scores the removal, would promote this to ✅.

## What would falsify this

- **The check consulting the keychain while the file exists.** The settling would then be
  unnecessary, but harmless.
- **CC writing the file on a *successful* keychain save.** `remove` would then fight CC on every
  save, and `touch` would re-stamp a file CC had just written; the `event=plaintext_fallback`
  count would show either, at one line per swap.
- **The file holding a login *newer* than the keychain item.** A falsifier of the premise that
  the file is always stale, not of the mechanism, and the reason `remove` is not the default:
  CC writes the file when a keychain save *fails*, so right after that it is newer than the item,
  and refresh-token rotation (ADR-0007) can already have retired the keychain's copy of the
  outgoing account's token. Under `touch` nothing is lost. A measurement that CC's failed-save
  write never carries a rotated token would make `remove` safe as the default; none was taken.
- **The file's directory resolving differently from the service suffix.** The settling would then
  address a file no session reads; `host_fallback_path` in `src/plaintext_fallback.rs` mirrors the
  precedence, and `keychain::canonical_service_from` is its sibling.

Load-bearing at `FallbackSettlingStore` in `src/plaintext_fallback.rs`, which settles the file after
every canonical write, per `[credential].plaintext_fallback` (ADR-0039). Re-walk on the same trigger
as the range: a CC release whose storage or change-check code moved.

CC 2.1.285 · macOS 26.6.2 / 25G83 · sessiometer #1540.

---

# Issue #1535 — environment inputs Claude Code consults ahead of the claude.ai login (CC 2.1.294)

Recorded on CC `2.1.294`, which is **outside** the verified range above and does **not** widen it.
This entry records which environment variables decide a `claude` child's credential before the
claude.ai login in the keychain is reached. It also records `ANTHROPIC_BASE_URL`, which decides
which host Claude Code's first-party API client sends that credential to. Claude Code lists two
companions for that variable. Only one of them is scrubbed: `ANTHROPIC_CUSTOM_HEADERS`, a supplier.
`SPAWN_ENV_REMOVE` in `src/isolated_spawn.rs` is the list every isolated spawn removes, and its
membership rule cites this entry. The entry re-verifies none of the findings the range records.

**Terms.** The *claude.ai login* is the OAuth credential Claude Code keeps in its keychain item.
sessiometer seeds it into an isolated `CLAUDE_CONFIG_DIR` before a refresh. The *gate* is the
function that decides whether the API clients built by `EN`, the API client builder, may use that
login. The token refresh does not call it, though it does read the gate's provider test (below). The *builder* returns the OAuth
access token a request carries while the gate is open. The *resolver* picks an API key. An input
*supplies* a credential when its value, or the file or descriptor it names, is the credential the
child sends. It *selects* when it decides which credential or store the child uses without being
one. A *gate-closer* is an input that makes the gate return false. A *bypass* input closes the
gate, or stops the builder short of the keychain item, while supplying nothing; it selects in the
membership rule's sense. A *redirector* decides which host receives the credential the child
authenticates with. A *scrub seam* is a place that builds a child environment through
`SPAWN_ENV_REMOVE`: the refresh spawn, the login spawn and the issue #783 login-shell PATH harvest.
The *refresh seam* is the refresh spawn.

**Scope.** The scope ratified on issue #1535 adds only `ANTHROPIC_AUTH_TOKEN`,
`CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR` and `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`. It leaves to
their own issues the inputs it counts as bypassing or redirecting the claude.ai login without
supplying a credential. It named `ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS` among those.
Both later joined the list under issue #1625, whose analysis classes `ANTHROPIC_CUSTOM_HEADERS` as a
supplier and the redirector's companion (§ Left out by the ratified scope).

## Method

| Field | Value |
|---|---|
| Binary | the stock `~/.local/share/claude/versions/2.1.294`, Mach-O arm64, read statically with Python `bytes.find`. Offsets are byte offsets into that file |
| Read: scope investigation, 2026-11-01 | the investigation behind this issue's ratified scope read the binary first |
| Read: this entry, 2026-11-01 | this entry's own read. § Reads behind the cited offsets, below this table, lists the sections it covers |
| Reads: issue #1625 council, 2026-11-02 | council members' reads for issue #1625 resolved the names cited in § `ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS`, added under issue #1625, other than those credited below to another read. Each imported name was resolved through its chunk's import list and the only export list that carries it. Every offset and fragment cited for issue #1625 was re-located against the binary on 2026-11-02 |
| Reads: PR #1536, 2026-11-02 | the reads made for PR #1536 that day. § Reads behind the cited offsets, below this table, names each and what it located |
| Read: PR #1536, 2026-11-03 | a fix read that day located the `pn()` call at 202128736, for the resolver finding, and re-read `pn()` at 202121167 whole |
| Read: PR #1536 fix round after review, 2026-11-03 | this read located `Ufr()` at 194845688 and `jfr()` at 194845961, the callers of `Son()`, for the `_CLAUDE_CODE_ASSUME_FIRST_PARTY_BASE_URL` bullet. It re-read `Son()` at 194845225 whole, and found no other reference to `Son` in its chunk and no export of it. For § What the read did not settle, it located the `Ole` imports at 190473880 and 192126671, the export list at 190239571 that binds `Ole`, and the unexported `function Ole(` at 215211050, and re-read `Ole()` at 190233160 |
| Control | the stock `2.1.293`. The gate, the builder, the labelling function, the snapshot reader, the gateway check and the provider resolver have the same shape there, 896 bytes earlier. The resolver and the descriptor readers are byte-identical at that shift. The other helpers cited were not compared |
| Names | minified identifiers are 2.1.294's and change between builds. Anchor on the quoted strings, never on the names |
| Runs | dummy credentials only, a throwaway `HOME` and `CLAUDE_CONFIG_DIR`. § `ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS`, added under issue #1625, describes each run and what its instrument recorded |
| Credentials | no real credential read or written; no keychain item opened |
| macOS | `27.0.1` / `26A434` |

### Reads behind the cited offsets

The Method table's rows for this entry's read and for the 2026-11-02 PR #1536 reads point here.
Each read's label is defined where it appears, and each offset sits under the read that located it.

- **This entry's read, 2026-11-01**: this entry's own read. It located every offset that the
  sections listed next cite and that neither the Method table nor this list credits to another
  read. It is also the source of those offsets' quoted fragments. The sections are:
  - every § Finding section;
  - § What `SPAWN_ENV_REMOVE` removes, and why;
  - § Left out of the scrub, and why;
  - § What the read did not settle;
  - § What would falsify this.
- **The PR #1536 reads, 2026-11-02**: all the reads made for PR #1536 that day. Together they
  located:
  - the host credential slots, read by `co()` at 184051285, `ken()` at 184051670 and `Cen()` at
    184051825, cited under § What the read did not settle;
  - `Pl()` at 187086489, and the `S6()` fragments that open `lv()` at 187047767 and `Ul()` at
    187044587, in the § Finding sections.

  The reads below are among them, each under a label of its own.
  - **The review read, 2026-11-02**: one read made in reviewing PR #1536. It located:
    - `z9()` at 191058155, for the `_CLAUDE_CODE_ASSUME_FIRST_PARTY_BASE_URL` bullet of
      § `ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS`, added under issue #1625;
    - `Ole()` at 190233160, for § What the read did not settle;
    - the `EN` log fragment at 191060581.
  - **The review and validation reads, 2026-11-02**: the reads made in reviewing PR #1536 and in
    validating the review's findings. This entry does not record whether the review read is one
    of them. They found that `Ee` is a local definition in `Ren()`'s own chunk. They located:
    - the steps behind the token refresh: `j7()` at 187085939, `Pl()`'s provider test at
      187086876, `Pl()`'s calls of `aye()` at 187089311 and 187089510, `aye()` at 187117732 and
      `cn()` at 184092173;
    - the steps behind the gateway check: the init function at 200888923, `cYt()` at 187042300,
      `eQ()` at 184051902 and the export list that binds `Kn` at 184420677;
    - the header merge `Re` at 190517451, `EN`'s `Y9(ke,Ee())` call at 191061035 and `U0n()` at
      187852724;
    - the Files API header builder `wE()` at 191322666.
  - **The implementation read, 2026-11-02**: the read made in implementing changes for PR #1536
    that day. It located:
    - `vFe` at 184091959, `cYt()`'s `eQ(s)` call at 187043621 and `Wo()` at 191069708;
    - the start-up function `pn()` at 202121167 and `t4e()` at 185999908, in the resolver
      finding;
    - the `ht(!0)` call at 183769094 and the launch options' `reset()` at 184011406, for § What
      the read did not settle.

  Each of these offsets was re-located by its fragment on 2026-11-02.

## Finding — a gate decides whether the API clients `EN` builds use the claude.ai login ✅

The gate is `rl` at offset 187043719, quoted whole:

```js
function rl(){if(S6())return!1;if(a.ANTHROPIC_UNIX_SOCKET)return!!a.CLAUDE_CODE_OAUTH_TOKEN;if(ld())return!1;let e=!Kn(),n=Qn()||{},r=yr()?Yf():n.apiKeyHelper,s=Ab(),g;try{g=lv({skipRetrievingKeyFromApiKeyHelper:!0}).source}catch{return!1}let h=g==="ANTHROPIC_API_KEY"||g==="apiKeyHelper",b=b9("CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR"),w=(s||h)&&!oqe()||(r||b)&&!vr();return!(e||w)}
```

It returns false when any row below holds, and the API clients `EN` builds then do not use the
claude.ai login. The socket branch below and the `oqe()` and `vr()` exemptions after the table limit
which rows apply. The token refresh does not call the gate: the refresh path `Pl()` at 187086489
does not call `rl`. It does call the gate's provider test, `Kn()`. When the provider is not
first-party, `Pl()` returns `not_needed` at that test and skips the refresh, unless its caller
passes `usesLoginOffFirstParty: true` (§ What `SPAWN_ENV_REMOVE` removes, and why). That `Pl()`
does not call `rl` comes from a static read, not a run. So does `Pl()`'s `not_needed` return at
`Kn()` when the provider is not first-party. The 2026-11-02T05:18:35Z run corroborates that `Pl()`
does not call `rl`, as do the 2026-11-02T05:46:18Z arms for `ANTHROPIC_AUTH_TOKEN` and the
unopened `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`. Each set a gate-closer, and the child still sent a
`CONNECT` to the token host, `platform.claude.com:443`. The socket branch returns before the later
rows run. With simple mode off and `ANTHROPIC_UNIX_SOCKET` set, the gate returns true when
`CLAUDE_CODE_OAUTH_TOKEN` is also set.

| The gate closes on | Environment input | Evidence |
|---|---|---|
| simple mode | `CLAUDE_CODE_SIMPLE`, or the `--bare` flag | `S6()` calls `yr()` at 184085702: `Le(process.env.CLAUDE_CODE_SIMPLE)\|\|i("--bare")` |
| a Unix socket without an OAuth token | `ANTHROPIC_UNIX_SOCKET`, unless `CLAUDE_CODE_OAUTH_TOKEN` is also set | `rl` itself. The display string at 190340420 reads `ANTHROPIC_UNIX_SOCKET is set without CLAUDE_CODE_OAUTH_TOKEN, so requests on the socket carry no claude.ai login` |
| a profile or a workload identity, when `ld()` holds | `ANTHROPIC_PROFILE`; `ANTHROPIC_FEDERATION_RULE_ID` with `ANTHROPIC_ORGANIZATION_ID`; or a profile found in `ANTHROPIC_CONFIG_DIR`, else `$XDG_CONFIG_HOME/anthropic`, else `$HOME/.config/anthropic`. Each can make `ld()` hold, though not in every case (§ What the read did not settle) | `ld()` at 187040298, through the precedence source at 186228583 and the config directory at 186233078 |
| a provider other than first-party | `CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_FOUNDRY`, `CLAUDE_CODE_USE_ANTHROPIC_AWS`, `CLAUDE_CODE_USE_ANTHROPIC_GOOGLE_CLOUD`, `CLAUDE_CODE_USE_MANTLE`, `CLAUDE_CODE_USE_VERTEX`; or the gateway provider | `Kn()` at 184417795 asks the provider resolver at 184417401, which tests for the gateway first |
| a bearer token | `ANTHROPIC_AUTH_TOKEN` | `Ab()` at 187044531. The display string at 190340149 reads `ANTHROPIC_AUTH_TOKEN is set, so this session is using API-key auth` |
| an API key | the resolver's source is `ANTHROPIC_API_KEY` or `apiKeyHelper`. The first covers the variable and also a key read through `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`, which the resolver labels the same way | `h` in `rl`, taken from the resolver below |
| an API-key helper or descriptor | `apiKeyHelper` configured, which is a settings key; or `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR` merely set | `b9()` at 186263353 counts a variable as set when it is non-empty after trimming, or when its descriptor was already consumed |

`ld()` steps aside when another input already decides the credential (`Ihr()` at 187040127).
`CLAUDE_CODE_REMOTE`, `CLAUDE_CODE_ENTRYPOINT` and `CLAUDE_CODE_HOST_AUTH_ENV_VAR` decide whether
some rows apply, and none of them supplies a credential:

- The bearer and API-key rows do not close the gate while `oqe()` (187039266) holds. It needs
  `vr()`, an unset `CLAUDE_CODE_HOST_AUTH_ENV_VAR`, and a `CLAUDE_CODE_ENTRYPOINT` other than
  `claude-desktop-3p`.
- The helper row does not close the gate while `vr()` (187035146) holds. That is
  `CLAUDE_CODE_REMOTE` set, or `CLAUDE_CODE_ENTRYPOINT` equal to `claude-desktop`,
  `claude-desktop-3p` or `local-agent` (`Yd()` at 184514398).

## Finding — with the gate open, the builder reads environment inputs before the keychain ✅

The builder is `m$` at 187072942. Callers reach it through its cached accessor `mn()` (187074165),
which returns null in simple mode. Quoted with its two token objects shortened to `…`:

```js
function m$(){if(a.CLAUDE_CODE_OAUTH_TOKEN)return{accessToken:a.CLAUDE_CODE_OAUTH_TOKEN,…};let e=eM(),n=(r)=>({accessToken:r,…});if(e&&(!vz()||Ld()))return n(e);if(on())return null;try{let g=zn().read({fromStoreCopy:!0})?.claudeAiOauth;if(g?.accessToken)return g}catch(r){c(r)}if(e)return n(e);return null}
```

In the order the builder takes them:

1. `CLAUDE_CODE_OAUTH_TOKEN`. When set, it is the access token.
2. A token from `eM()` at 186263416, which takes the steps below in order.
   - It calls `VNn()` at 186261039, which consumes `CLAUDE_BG_AUTH_SNAPSHOT_PATH`. It reads the
     JSON file the variable names, then deletes the variable. The file's `accessToken` goes into
     the cache the next step reads, marked as coming from a snapshot. A `gatewayToken` goes instead
     to the store that `Qit()` at 186263815 reads a gateway token from. The gateway test `kl()` can
     read that store through `Qit()`. The provider resolver at 184417401 does not read it.
   - It reads `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR` through the shared reader `k()` at
     186258176. The reader takes `/dev/fd/N`, or a socket: `rEr()` at 185862568 is an `isSocket()`
     test. It reads a socket, and then deletes the variable, only while `CLAUDE_CODE_REMOTE` is
     unset and the process has no IPC channel. With the variable unset, `k()` reads the well-known
     file `/home/claude/.claude/remote/.oauth_token` instead. The guard that would skip that file,
     `kA()` at 186017792, is `return!1`, so the file is tried on every host.

   This token outranks the keychain item, unless it came from the snapshot: `vz()` at 184050494 is
   `return n().host.credentialSlots.oauthTokenFromBgSnapshot()`, the flag `VNn()` raises through
   `eOt(!0)` (`eOt` at 184050567) when it consumes an access token from the snapshot.
3. `CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST`, read by `Ld()` at 187035194 and `on()` at 187035254.
   When set, the builder returns before it reads the keychain item. It also lets a snapshot token
   outrank the item.
4. The claude.ai login in the keychain.
5. The snapshot token, when the keychain item holds no access token or cannot be read.

The builder also reads `CLAUDE_CODE_SUBSCRIPTION_TYPE` and `CLAUDE_CODE_RATE_LIMIT_TIER`. In the
builder they only label a token that did not come from the keychain item, and they choose nothing
there.

## Finding — the resolver and the bearer header choose without the login ✅

The resolver is `lv` at 187047767. Under simple mode (the gate table's first row), the list below
does not run. The resolver then returns `ANTHROPIC_API_KEY` if set. Failing that, it returns the
`apiKeyHelper` key if one is configured, else no key. The fragment opens `lv`'s body:
`if(S6()){if(a.ANTHROPIC_API_KEY)return{key:a.ANTHROPIC_API_KEY,…`. Otherwise, for a
non-interactive child such as the `-p` refresh child, it takes these in order:

1. `ANTHROPIC_API_KEY`, whenever `Ren()` at 184053466 holds. `Ren()` holds for a non-interactive
   process outside the VS Code client. The read traced that through these steps:
   - `Ren()` is `return Ee()&&n().host.launchOptions.clientType()!=="claude-vscode"`.
   - Its first operand, `Ee`, is a local function in `Ren()`'s own chunk (183950003–184074179).
     That chunk imports no `Ee`. Its definition there is
     `function Ee(){return!n().host.launchOptions.isInteractive()}` at 184043027.
   - At start-up, `pn()` at 202121167 computes `w=n.kind==="non-interactive"||t4e(e)`. It marks
     the process non-interactive when `w` holds. Its caller supplies `n` as its `interactivity`
     argument.
   - The call at 202128736, inside the function its chunk exports as `main`, passes
     `{kind:"detect"}`. So there `t4e()` at 185999908 decides the mark.
   - `t4e()` holds when the arguments carry `-p` ahead of any `--`. So the refresh child, a
     `claude -p`, starts non-interactive and takes this key whenever it is set.
   - With `/login` as its only argument, `t4e()` holds only when stdout is not a terminal.
     sessiometer's login refuses such a stdout (`require_tty` in `src/login.rs`). The login child
     inherits sessiometer's stdout. So the login child starts interactive. It takes the key only
     once the key has been approved.

   Who records that approval was not traced. Neither was whether a later write changes the mark
   `pn()` sets, in either child. § What the read did not settle lists these open questions.
2. A key read through `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR` by `cre()` at 186264228, using the same
   reader `k()`. With the variable unset, it reads `/home/claude/.claude/remote/.api_key`. The
   resolver labels this key `ANTHROPIC_API_KEY`.
3. `apiKeyHelper`, a settings key.
4. The key `/login` stored, from `RTt()` at 187067436.

One branch, guarded by `Le(!1)`, never runs in this build: `Le` at 183922235 returns false for
`false`.

`Y9()` at 191068619 writes an `Authorization: Bearer` header into the API client's default headers.
`EN` calls it only when neither `Me` nor `co()` holds. § `ANTHROPIC_BASE_URL` and
`ANTHROPIC_CUSTOM_HEADERS`, added under issue #1625, describes these tests. It writes only when it
finds a token: `ANTHROPIC_AUTH_TOKEN`, else the output of `apiKeyHelper`. While `Me` holds, the SDK
instead builds the bearer from the client's `authToken`, the OAuth access token, unless a custom
`Authorization` header replaces it (§ `ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS`, added
under issue #1625).

## Finding — the 2.1.207 precedence line, after its first link, is the 2.1.294 labelling order ✅

`Ul()` at 187044587 names the source a session's credential came from. Under simple mode it
returns `apiKeyHelper` if one is configured, else `none`, and nothing below. The fragment
`if(S6()){if(Yf())return{source:"apiKeyHelper",…` opens its body. Otherwise it returns, in order:

1. `ANTHROPIC_AUTH_TOKEN`, unless `oqe()` holds;
2. `CLAUDE_CODE_OAUTH_TOKEN`;
3. a token from `eM()`, whichever of the descriptor, the well-known file or the snapshot supplied
   it. It is labelled `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR` when `b9()` counts that variable as
   set, and `CCR_OAUTH_TOKEN_FILE` otherwise;
4. `apiKeyHelper`, unless `vr()` holds;
5. `profile`, then `claude.ai`, then `none`.

That is the order `# Issue #466` records under
"Adjacent — auth-source precedence (out of scope; not recommended)", after its first link. Its
`CCR-file` is this function's `CCR_OAUTH_TOKEN_FILE` label. The function reports a source; it does
not choose one. Claude Code chooses through the gate, the builder and the resolver above, and in a
different order. At 2.1.294 the function has no `ANTHROPIC_API_KEY` branch. Whether its 2.1.207
version had one was not re-checked; no 2.1.207 binary was read for this entry.

## What `SPAWN_ENV_REMOVE` removes, and why

Its membership rule: a variable is eligible if Claude Code reads it from the environment to decide
which credential, which credential store, or which OAuth client identity the child authenticates or
refreshes with. Selecting a source counts as well as supplying one. A variable is also eligible if
Claude Code reads it to decide which host receives the credential the child authenticates with.
Eligibility is not membership: the scope ratified for each issue decides which eligible variables
join, and a variable the engine itself depends on stays inherited (`USER`, whose role
`SPAWN_ENV_REMOVE`'s doc records).

| Variable | Role, read at 2.1.294 unless the row says otherwise |
|---|---|
| `CLAUDE_CODE_OAUTH_TOKEN` | supplies an OAuth token that outranks the keychain item |
| `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR` | names a descriptor whose OAuth token outranks the keychain item while the descriptor is readable and no snapshot access token was consumed first. Items 2 and 3 of the builder finding record the mechanism |
| `ANTHROPIC_API_KEY` | supplies an API key, and can close the gate when the resolver picks it. The gate finding says when it does |
| `ANTHROPIC_AUTH_TOKEN` | supplies a bearer, which `Y9()` writes when neither `Me` nor `co()` holds (§ Finding — the resolver and the bearer header choose without the login). It can close the gate, and the gate finding says when |
| `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR` | can close the gate when set to a value non-empty after trimming. It also names a descriptor an API key is read from while the descriptor is readable. The resolver labels that key `ANTHROPIC_API_KEY`, so the API-key row of the gate table can close the gate too. The gate finding says when each row closes it |
| `ANTHROPIC_BASE_URL` | a redirector: it is the base URL of the API client builder's first-party client, the host that receives the credential that client carries (issue #1625, below) |
| `ANTHROPIC_CUSTOM_HEADERS` | a supplier: a header it names replaces an earlier header of the same name. So on the API client builder's first-party client, a custom `Authorization` header replaces the bearer the SDK builds from the client's `authToken`. A header `Y9()` writes replaces a custom `Authorization` the variable names once, in that exact letter case. Other client branches can drop or replace it (issue #1625, below). Claude Code lists it as one of the base URL's two companions, and it is the only one of them scrubbed |
| `CLAUDE_SECURESTORAGE_CONFIG_DIR` | picks the keychain service name, and so the store (`# Issue #100`) |
| `CLAUDE_CODE_OAUTH_REFRESH_TOKEN`, `CLAUDE_CODE_OAUTH_SCOPES`, `CLAUDE_CODE_OAUTH_CLIENT_ID` | the refresh short-circuit of `auth login` and the OAuth client identity, from issue #1009. Recorded at `SPAWN_ENV_REMOVE`; not re-read here |

The 2026-11-02T05:46:18Z run set each of the following inputs in the refresh child's environment,
one arm per input: `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR`,
`ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN` and `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`. It recorded
which hosts the child attempted to `CONNECT` to, through a refusing proxy. The run's table is in
§ `ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS`, added under issue #1625. Its results differ
by input:

- `CLAUDE_CODE_OAUTH_TOKEN`, or a readable `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR`: the child
  attempted no `CONNECT` to the token host before its arm timed out. The static read of the builder
  offers the cause: each hands it a token, so the child has no refresh of the seeded item to
  attempt. That cause is inferred from the read, not measured.
- `ANTHROPIC_API_KEY` or `ANTHROPIC_AUTH_TOKEN`: the child still attempted a `CONNECT` to the token
  host, which the proxy refused. By the gate reading, the API clients `EN` builds then carry the
  inherited credential instead of the seeded login. That half is a static read: the run recorded
  hosts, not headers.
- `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR` set, with nothing readable behind it: the child attempted one
  `CONNECT` to the token host, which the proxy refused, then exited 1. It printed
  `Not logged in · Please run /login` to its own stdout. The refresh seam nulls the child's stdout
  and stderr and discards its exit status (`SpawnPlan::build_command` and `SpawnPlan::run` in
  `src/isolated_spawn.rs`), so sessiometer sees only a refresh that did not land.

The gate finding records that the refresh path does not call the gate, and the run corroborates it:
under the inputs that close the gate the child still attempted the token-host `CONNECT`. Not
measured: a readable `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`, whose key the resolver would read,
because the run's arm had nothing open on the descriptor. Also not measured: whether a refresh that
succeeds is written back to the item while the request carries an inherited credential, and what
any of these does at the login spawn.

Issue #1535 added `ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR` and
`CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`. The test
`the_recorded_env_credential_sources_are_scrubbed_by_name` pins `CLAUDE_CODE_OAUTH_TOKEN`,
`CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR`, `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN` and
`CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR` by name at each scrub seam. The tests' `scrub_seams` helper
lists those seams: the refresh spawn, the login spawn and the issue #783 login-shell PATH harvest.
Issue #1625 added `ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS`, and the test
`the_base_url_and_its_companion_headers_are_scrubbed_by_name` pins them at each scrub seam.

### `ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS`, added under issue #1625

The scope ratified on issue #1535 left both out, each to be filed as its own issue. The
[maintainer's scope comment](https://github.com/alexey-pelykh/sessiometer/issues/1535#issuecomment-6564262030),
posted at 2026-11-01T21:39:19Z, records that scope. On 2026-11-02 the maintainer delegated that
held decision to a council of security, Rust and delivery members, each in its own context. The
council converged with high confidence: scrub both in PR #1536, under their own issue #1625. Both
joined the list on 2026-11-02. The remaining redirect and bypass inputs are filed as issue #1626.

**`ANTHROPIC_BASE_URL` is a redirector.** The API client builder `EN` at 191059516 takes one bearer,
`Te=mn()` at 191060937, whatever its source. Its call at 191067838 passes
`oauthAccessToken:Te?.accessToken` to `Xcs()`, and keeps what `Xcs()` returns as `Ne`. It then
builds its first-party client's options from `Ne` at 191068464:
`st={apiKey:Ne.apiKey,authToken:Ne.authToken,...a.ANTHROPIC_BASE_URL?{baseURL:a.ANTHROPIC_BASE_URL}:!1,…}`.
Without a managed provider policy, no host test sits between choosing the credential and the base
URL. In that case, whatever credential the child selects goes to `ANTHROPIC_BASE_URL` on that
client. Of the credential-selection functions this entry decoded, only the gateway test `kl()`
reads it. `kl()` sits at 187026260. It accepts `CLAUDE_CODE_USE_GATEWAY` only when the base URL is
set and a gateway token is found (below).

**`ANTHROPIC_CUSTOM_HEADERS` is a supplier, and the redirector's companion.** `Nqe()` at 185326108
parses it, one `Name: value` header per line. `lwt()` at 191069890 turns those headers into an
object with no host test. It drops only `anthropic-beta`, and only while the organization's policy
disables experimental betas. `EN` spreads that object into the client's default headers (`_e=lwt()`
at 191060081).

The SDK builds its auth headers from the client's `apiKey` and `authToken` options, and merges the
default headers after them (190649800). Its merge, `Re=(e)=>{let n=new Headers` at 190517451, takes
the header sets in order. A header in a later set replaces any earlier header of the same name,
compared in lower case. The exception is `x-stainless-helper`, whose values it joins. Headers of
other names are kept.

`EN` builds its first-party client last, from the options `st={…}` at 191068464, and that client
takes the default headers whole. So on the first-party client a custom `Authorization` header
replaces the bearer the SDK built, and other named headers ride beside the auth headers.

`EN`'s other client branches can drop or replace a custom `Authorization`. The gateway branch, and
the branch that `EN` builds from what `Zhe()` returns, remove it with `Wo()` at 191069708 and write
their own. `Zhe()` itself was not decoded. A provider branch can also drop it, or pass it on. How
each provider branch treats it is listed under what the read did not settle.

`Y9()` at 191068619 writes into the same default headers. `EN` calls it after the custom headers are
in place, when neither `Me` nor `co()` holds (`Y9(ke,Ee())` at 191061035). `Y9()` writes
`Authorization` only when it finds a token, from `ANTHROPIC_AUTH_TOKEN` or the API-key helper. That
write replaces a custom `Authorization` that `ANTHROPIC_CUSTOM_HEADERS` names once, in that exact
letter case. Without a token it returns null and writes nothing, so a custom `Authorization` header
stands.

`Me` is `U0n()` at 187852724, which holds when the gate is open and the OAuth token carries the
`user:inference` scope. There `Y9()` does not run. So on the first-party client, a custom
`Authorization` header replaces the login's bearer. Claude Code's own client builder checks for such
a header: `EN` logs `has Authorization header: ${!!_e.Authorization}` at 191060581.

This account of `ANTHROPIC_CUSTOM_HEADERS` rests on static reads, not runs. No run set
`ANTHROPIC_CUSTOM_HEADERS`. Claude Code lists two companions for the base URL: `LKe` at 184657724 is
`[{endpoint:"ANTHROPIC_BASE_URL",companions:["_CLAUDE_CODE_ASSUME_FIRST_PARTY_BASE_URL","ANTHROPIC_CUSTOM_HEADERS"]},…`.
Of the two, only `ANTHROPIC_CUSTOM_HEADERS` is scrubbed. It is scrubbed together with the base URL
because, with only the base URL removed, a gateway's headers, an `Authorization` value or a key
header, would go to `api.anthropic.com`.

**Runs.** These back this subsection and the per-input result above. All ran the stock 2.1.294
binary, with dummy credentials only and a throwaway `HOME` and `CLAUDE_CONFIG_DIR`. Each run's
instrument recorded only what reached it. In the 2026-11-01T22:37Z and 2026-11-02T05:14:47Z runs, a
loopback listener recorded the requests sent to it, and nothing recorded the rest of the child's
traffic. In the 2026-11-02T05:18:35Z run and the 2026-11-02T05:46:18Z arms, a loopback proxy
recorded each `CONNECT` request line and refused every request.

- 2026-11-01T22:37Z, an environment token. A dummy `CLAUDE_CODE_OAUTH_TOKEN`, with
  `ANTHROPIC_BASE_URL` pointed at a loopback listener on `127.0.0.1`. Two
  `POST /v1/messages?beta=true` requests reached the listener. Each carried the dummy token as
  `Authorization: Bearer` and no `x-api-key`. The client did not strip the bearer for that
  non-Anthropic host. This run took place about an hour after the maintainer's scope comment on
  issue #1535 was posted, while the issue #1535 change was being planned. So it did not inform the
  ratified scope.
- 2026-11-02T05:14:47Z, a stored token. A dummy `.credentials.json` sat in the throwaway config dir,
  with a far-future `expiresAt`, the scopes `user:inference` and `user:profile`, and no refresh
  token. No credential was in the environment. The environment held the refresh seam's own
  variables: `CLAUDE_CONFIG_DIR`, plus `DISABLE_AUTOUPDATER`, `DISABLE_TELEMETRY`,
  `DISABLE_ERROR_REPORTING` and `DISABLE_BUG_COMMAND` set to `1`. It also held `PATH`, `HOME` and
  `TERM`, and `ANTHROPIC_BASE_URL` pointed at a loopback listener. Two `POST /v1/messages?beta=true`
  reached `127.0.0.1`, each carrying the dummy stored token as `Authorization: Bearer` and no
  `x-api-key`. The child exited 1 printing `Failed to authenticate. API Error: 401 probe`, and the
  stored file was unchanged. So a stored token that was unexpired and carried `user:inference`
  reached the inherited base URL. The macOS keychain read itself was not exercised: the store here
  was the plaintext file.
- 2026-11-02T05:46:18Z, which inherited input stops the refresh. Its arms ran in parallel. Each had
  a dummy stored credential with a past `expiresAt` and a dummy refresh token, and the refresh
  seam's environment. Each had its own loopback HTTPS proxy, which refused every `CONNECT` with 403
  and recorded its host.

| Arm | `CONNECT`s to the token host `platform.claude.com:443` | `CONNECT`s to `api.anthropic.com:443` | Exit |
|---|---|---|---|
| control, no credential input | 2, including the arm's first recorded `CONNECT` | 12 | timed out at 75 s |
| `CLAUDE_CODE_OAUTH_TOKEN` | 0 | 23 | timed out |
| `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR`, a readable pipe holding a dummy token | 0 | 23 | timed out |
| `ANTHROPIC_API_KEY` | 12, including the arm's first recorded `CONNECT` | 22 | timed out |
| `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR=97`, nothing open on 97 | 1 | 3 | 1 after 1.8 s, stdout `Not logged in · Please run /login` |
| `ANTHROPIC_AUTH_TOKEN` | 1 | 11 | timed out |

`ANTHROPIC_AUTH_TOKEN` was also run alone, at 2026-11-02T05:18:35Z: one token-host `CONNECT` among
12 in all, every one refused by the proxy.

**What the scrub changes.** Before issue #1535, an inherited `ANTHROPIC_BASE_URL` could already
receive the claude.ai login's token from `EN`'s first-party client. That needed the gate to stay
open and the token to carry `user:inference`. It also needed the builder to reach the keychain
item, which an inherited `CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST` prevents. These conditions are
necessary, not sufficient. One setup that met them was `ANTHROPIC_BASE_URL` inherited together with
`ANTHROPIC_API_KEY`, which was already scrubbed. Issue #1535's removals let more inherited setups
meet them:

- `ANTHROPIC_BASE_URL` with `ANTHROPIC_AUTH_TOKEN`, the usual bearer-gateway setup. Before
  issue #1535, the child sent the operator's own gateway token there instead.
- `ANTHROPIC_BASE_URL` with `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`.
- `ANTHROPIC_BASE_URL` with a readable `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR`.
- `CLAUDE_CODE_USE_GATEWAY` with `ANTHROPIC_BASE_URL` and `ANTHROPIC_AUTH_TOKEN`. Without a gateway
  token, which `kl()` also seeks on a descriptor or the snapshot, `kl()` logs `ignoring` and fills
  no gateway slot. The provider then reverts to first-party. That is a static read. It holds unless
  a gateway slot is filled by other means. `cYt()`'s stored-gateway restore is one, described below;
  the read did not trace every other.

The stored-token run above measured a stored token reaching an inherited base URL as the bearer.
That token was unexpired, had no refresh token, and sat in the plaintext store. The keychain
read rests on the shared builder and client. The refresh seam's own seed differs: sessiometer
back-dates its `expiresAt` (`backdate`, below). No run measured that case, which is listed under
what the read did not settle.

Scrubbing the pair removes the base URL and the custom headers from the environment each scrub seam
builds: the refresh spawn, the login spawn and the issue #783 login-shell PATH harvest. That closes
the inherited-environment route through the pair at those seams. So at those seams, the question
whether a request after `/login` uses an inherited `ANTHROPIC_BASE_URL` no longer arises: the
environment they build no longer carries one.

Removing `ANTHROPIC_BASE_URL` changes where the refresh child's API requests go. It leaves
sessiometer's usage poll alone: the poll calls `https://api.anthropic.com/api/oauth/usage` itself
(`USAGE_URL` in `src/usage.rs`). It does not move the token endpoint either. The token refresh is
`aye()` at 187117732, which `Pl()` calls at 187089311 and 187089510. It posts with
`kt.post(cn().TOKEN_URL,…)`. `TOKEN_URL` defaults to `https://platform.claude.com/v1/oauth/token`
(184090125). `cn()` at 184092173 rebinds it to `${e}/v1/oauth/token` when
`CLAUDE_CODE_CUSTOM_OAUTH_URL` is one of the origins listed in `vFe` (184091959). For any other
non-empty value, `cn()` throws `CLAUDE_CODE_CUSTOM_OAUTH_URL is not an approved endpoint.` The name
`ANTHROPIC_BASE_URL` does not occur in the chunk that holds `cn()`.

Removing the base URL can still change whether the refresh runs, in one inherited setup. This is a
static read; nothing was run. `Pl()` at 187086489 returns `not_needed` at `if(!Kn()&&!k)`
(187086876). Its `Kn` is imported from `chunk-k18q62jm.js`. The only export list that carries the
name, at 184420677, binds it to `Kn()` at 184417795: `return Pe()==="firstParty"`. `Pe()` at
184417401 returns `gateway` when `co()`, `ken()` or `Cen()` holds, and `co()` reads the
`gatewayAuth` slot. `k` is the `usesLoginOffFirstParty` option, which `j7()` at 187085939 defaults
to false. `EN` calls `j7()` without it.

Start-up reaches `kl()`. The init function at 200888923, which logs `init_started`, awaits `cYt()`
at 187042300 once, and `cYt()` calls `kl()` first. With `CLAUDE_CODE_USE_GATEWAY` set, `kl()` reads
`ANTHROPIC_BASE_URL` and a gateway token. Given both, `kl()` returns true with `gatewayAuth` filled.
It writes the slot through `eQ()` at 184051902, or finds it already holding a pinned credential or
the gateway token. When the slot holds no URL yet, a base URL it cannot parse makes it throw
instead. The token can come from `CLAUDE_CODE_GATEWAY_TOKEN_FILE_DESCRIPTOR` or the snapshot, and
both stay inherited. So with the base URL inherited, `Pe()` returns `gateway`. `Pl()` then returns
`not_needed` at its provider test, and skips the refresh, for a caller that passes no
`usesLoginOffFirstParty`. With the base URL removed, `kl()` logs `ignoring`, fills no slot and
returns false.

A false `kl()` does not end `cYt()`. `kl()` returns false whenever `CLAUDE_CODE_USE_GATEWAY` is
unset, and whenever the base URL or a gateway token is missing. `cYt()` then goes on, in this order:

- With `CLAUDE_CODE_USE_GATEWAY` set, no `ANTHROPIC_AUTH_TOKEN` and `CLAUDE_BG_AUTH_SNAPSHOT_PATH`
  still set, it retries reading that snapshot and calls `kl()` again. It returns if `kl()` now
  holds, and throws if the snapshot stays unread.
- It returns when `on()` holds. `on()` at 187035254 returns `Ld()`, and `Ld()` at 187035194 returns
  `CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST`.
- Otherwise it restores a stored gateway credential. It reads Claude Code's secure-storage object
  through `zn().readAsync(e)`; the builder reads `claudeAiOauth` from that same store. The restore
  needs an `enterpriseGateway` entry whose host has a `gatewayTrust` pin, and whose token is
  unexpired or carries an `idpRefreshToken`. Given that, `cYt()` calls `eQ(s)` at 187043621 and
  fills `gatewayAuth`. A TLS-fingerprint probe of the gateway stops the restore only when it returns
  a different fingerprint. A probe that fails lets the restore go ahead.

So with the base URL removed, `co()` can still hold through that restore. `Pe()` then returns
`gateway`, and `Pl()` still skips the refresh for `EN`'s `j7()` call. This account is a static read;
no run stored a gateway credential. sessiometer's refresh seed rewrites only
`claudeAiOauth.expiresAt` in the blob it copies (`backdate` in `src/refresh.rs`). So the refresh
child's store holds an `enterpriseGateway` entry whenever the copied item does. The login child's
isolated item starts empty. Whether stashed items carry such an entry in practice was not settled.

`Cen()` and `ken()` can also hold by other means. Init sets the reader behind `Cen()` to `KDe()`.
Whether `KDe()` or `ken()` can hold for the refresh child was not traced. A gateway token held only
in `ANTHROPIC_AUTH_TOKEN` is already removed at the scrub seams. In that setup, removing the base URL
changes nothing about `kl()`. Whether init's `cYt()` runs before the child's first refresh check,
with its `kl()` call and its restore, was not traced either. These open points are listed under
what the read did not settle.

Removing `ANTHROPIC_CUSTOM_HEADERS` changes which headers ride the child's API requests. Whether
the token-refresh request carries the headers it names was not settled, so what that removal
changes about the refresh is listed below as open.

`HTTPS_PROXY` stays inherited. The 2026-11-02T05:18:35Z run and the 2026-11-02T05:46:18Z arms set
it, with `HTTP_PROXY`, `https_proxy` and `http_proxy`, to a loopback proxy that refused every
request with 403. The 2026-11-01T22:37Z and 2026-11-02T05:14:47Z runs set no proxy. In the proxied
runs, the refresh child's `CONNECT`s to `platform.claude.com:443` and to `api.anthropic.com:443`
went to that proxy, so none opened a TLS session through it. The 2026-11-02T05:18:35Z run and each
arm left its credentials file unchanged. The control arm ran until its 75 s timeout, longer than the
refresh seam's 40 s `SPAWN_TIMEOUT` (`src/isolated_spawn.rs`). At the refresh seam, that bound would
kill such a child first, so sessiometer would see a refresh that did not land. That last point is
inferred from the bound, not run. This entry reads the membership rule as not reaching the proxy: a
`CONNECT` tunnel relays TLS to the host the client chose, rather than choosing that host. That is
analysis, not a recorded decision. Whether a proxy could read the credential was not examined.

**Which process inherits them.** The `poke` and `login` verbs spawn the refresh and login children
from the operator's own shell, so each run carries that shell's environment. A daemon started from a
shell inherits that shell's environment too. The managed macOS agent's plist carries only
`XDG_CONFIG_HOME` (`passthrough_environment` in `src/service.rs`), and the app-embedded
`apps/menubar/LaunchAgents/org.sessiometer.agent.plist` carries no `EnvironmentVariables` key at all.
But launchd also hands its agents the variables `launchctl setenv` sets in the user's context, so
neither plist alone bounds it. The repository ships no Linux service definition — `src/service.rs`
renders only a launchd plist — so on Linux the daemon has whatever environment its starter gives it.

**What stays inherited beside them.**

- `_CLAUDE_CODE_ASSUME_FIRST_PARTY_BASE_URL`, `LKe`'s other companion. It stays inherited, and
  issue #1626 holds it. In the host classification `pi()` at 184418421 it decides only for a base
  URL that is set. `pi()` returns true when the variable is set, and otherwise returns `Of()` at 184418502.
  `Of()` already returns true when `ANTHROPIC_BASE_URL` is unset. So with the base URL removed,
  `pi()` has nothing left for the variable to classify. `Ikn()`, `Son()` and `jdr()` also read it,
  whatever the base URL. `Ikn()` at 191057856 returns false off first-party, or when `pi()` is
  false. Otherwise it returns true on it, and failing that returns `z9()` at 191058155, in the same
  chunk:
  `if(a.ANTHROPIC_BASE_URL!==void 0||!dK())return!0;let e=Ole();return e===null||e!==void 0&&$g(e)`.
  On first-party, `Son()` at 194845225 returns true on it, and otherwise runs that same test
  inline. Off first-party it returns true, but both its callers, `Ufr()` at 194845688 and `jfr()`
  at 194845961 in its own chunk, call it only under `case "firstParty"`. `jdr()` at 194770498 skips
  a check on it. So with `ANTHROPIC_BASE_URL` unset, `Ikn()` and `Son()` classify
  the value `Ole()` returns rather than that variable. The gateway model-discovery log in `vps()` at
  186713455 names the variable too. Those reads were not traced to a credential or a host.
- `CLAUDE_CODE_API_BASE_URL`. `Zd()` at 191322218 is
  `return process.env.ANTHROPIC_BASE_URL||process.env.CLAUDE_CODE_API_BASE_URL||"https://api.anthropic.com"`.
  In the 2026-11-02 read it feeds only the Files API helpers. With `ANTHROPIC_BASE_URL` removed,
  `Zd()` falls through to an inherited `CLAUDE_CODE_API_BASE_URL`. The helpers' header builder
  `wE()` at 191322666 sends its caller's `oauthToken` as `Authorization: Bearer`. Each helper sends
  it to `config.baseUrl||Zd()`, so `Zd()` decides the host only for a caller that passes no
  `baseUrl`. Every caller found on 2026-11-02 passes one: `cn().BASE_API_URL`, or
  `ANTHROPIC_BASE_URL||cn().BASE_API_URL`. So no path was found on which an inherited
  `CLAUDE_CODE_API_BASE_URL` receives a token. Whether the refresh or login child reaches those
  callers, and whose token each passes, is listed under what the read did not settle. It stays
  inherited, and issue #1626 holds it.

## Left out of the scrub, and why

### Left out by the ratified scope

The scope ratified on issue #1535 (2026-11-01) leaves out every input that bypasses or redirects the
claude.ai login without supplying a credential, each to be filed as its own issue. It named
`ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS` among them. Both joined the list under
issue #1625 (above), whose analysis classed `ANTHROPIC_CUSTOM_HEADERS` as a supplier and the
redirector's companion. Issue #1626 holds the rest. The scope also leaves out Claude Code's
fixed-path token files, which no environment scrub reaches; issue #1618 holds them.

- **`ANTHROPIC_UNIX_SOCKET`.** It closes the gate unless `CLAUDE_CODE_OAUTH_TOKEN` is set. The
  ratified scope names it.
- **Provider selectors.** `CLAUDE_CODE_USE_BEDROCK` and its siblings in the gate table close the
  gate. `CLAUDE_CODE_USE_GATEWAY` is read by `kl()` at 187026260, which accepts the gateway only
  when `ANTHROPIC_BASE_URL` is set and a gateway token is found. That token is
  `ANTHROPIC_AUTH_TOKEN`, or one from `CLAUDE_CODE_GATEWAY_TOKEN_FILE_DESCRIPTOR` or the snapshot
  (`Qit()` at 186263815). Without one, `kl()` logs `CLAUDE_CODE_USE_GATEWAY is set but …; ignoring`
  (187026393) and returns false. With one, `kl()` fills the `gatewayAuth` slot the provider resolver
  reads, or finds it already filled (§ What `SPAWN_ENV_REMOVE` removes, and why). What else can set
  the provider to `gateway` is listed under what the read did not settle. The ratified scope names
  `CLAUDE_CODE_USE_BEDROCK` and its siblings.
- **The well-known token files** `/home/claude/.claude/remote/.oauth_token` and
  `/home/claude/.claude/remote/.api_key`. The reader tries them on every host when the descriptor
  variable is unset. No environment scrub reaches a fixed path, and the ratified scope leaves them
  out.

### Found by this entry's read, outside the ratified scope

The read behind the ratified scope recorded these only in part, or not at all. Each is left out
because the ratified scope adds only `ANTHROPIC_AUTH_TOKEN`,
`CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR` and `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`. Issue #1626
holds the bypass inputs this subsection lists. It also holds `CLAUDE_BG_AUTH_SNAPSHOT_PATH`,
`CLAUDE_CODE_GATEWAY_TOKEN_FILE_DESCRIPTOR`, `CLAUDE_CODE_WEBSOCKET_AUTH_FILE_DESCRIPTOR`,
`CCR_AGENT_PROXY_TOKEN_FILE_DESCRIPTOR` and `CLAUDE_CODE_API_BASE_URL`. It leaves
`CLAUDE_CODE_REMOTE`, `CLAUDE_CODE_ENTRYPOINT` and `CLAUDE_CODE_HOST_AUTH_ENV_VAR` undecided. The
fixed-path token files are issue #1618. Sweeping the descriptors the process inherits at start, so
that no spawned child inherits one, is issue #1622. A drift canary for this precedence is
issue #1620, and the question whether the scrub should become an allowlist is issue #1619.

- **`CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST`.** When set, the builder returns before it reads the
  keychain item, so the claude.ai login goes unused. It supplies no credential, which makes it a
  bypass input of the same kind as `ANTHROPIC_UNIX_SOCKET`.
- **`CLAUDE_BG_AUTH_SNAPSHOT_PATH`.** It names a file that supplies an OAuth access token or a
  gateway token. The builder reads it before the keychain item but ranks it below the item. It ranks
  above only when `CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST` is set, or the item holds no access token
  or cannot be read. The second condition holds in the login spawn, whose isolated item starts
  empty. The read behind the ratified scope recorded it only as "a background snapshot", without the
  variable. Claude Code clears this variable in the environment it builds for its own bridge workers
  (`CLAUDE_BG_AUTH_SNAPSHOT_PATH:void 0` at 210029419), together with every variable on its
  credential-descriptor list (184660438): `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR`,
  `CLAUDE_CODE_GATEWAY_TOKEN_FILE_DESCRIPTOR`, `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`,
  `CLAUDE_CODE_WEBSOCKET_AUTH_FILE_DESCRIPTOR` and `CCR_AGENT_PROXY_TOKEN_FILE_DESCRIPTOR`.
- **Profile and workload identity.** `ANTHROPIC_PROFILE`, and `ANTHROPIC_FEDERATION_RULE_ID` with
  `ANTHROPIC_ORGANIZATION_ID`, can close the gate in favour of that identity. So can a stored
  profile that `ANTHROPIC_CONFIG_DIR`, `XDG_CONFIG_HOME` or `HOME` locates. Not every one does, and
  when each does is listed under what the read did not settle. The managed macOS agent passes
  `XDG_CONFIG_HOME` through, so a profile stored under it reaches that daemon's children too.
  `XDG_CONFIG_HOME` and `HOME` locate far more than the profile store, so no scrub can take them.
- **`CLAUDE_CODE_SIMPLE`.** It closes the gate, and the builder's accessor returns nothing under it.
  It supplies no credential, which makes it a bypass input.
- **`CLAUDE_CODE_REMOTE`, `CLAUDE_CODE_ENTRYPOINT` and `CLAUDE_CODE_HOST_AUTH_ENV_VAR`.** They
  decide whether some gate rows apply, and supply no credential. With `ANTHROPIC_API_KEY`,
  `ANTHROPIC_AUTH_TOKEN` and `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR` scrubbed, the rows they can
  cancel are left holding only `apiKeyHelper` and the well-known API-key file. Cancelling a row
  opens the gate, and the builder above then decides. `CLAUDE_CODE_HOST_AUTH_ENV_VAR` holds the name
  of another variable: `k9()` at 184663427 returns that name unless it is one of Claude Code's own
  selectors, and `yEt()` at 187655538 defaults it to `ANTHROPIC_AUTH_TOKEN`. None of the
  credential-selection functions this read decoded reads the named variable's value. The gate, the
  labelling function and the bearer header read `ANTHROPIC_AUTH_TOKEN` directly: `Ab()` at
  187044531 is `return hw()?void 0:a.ANTHROPIC_AUTH_TOKEN`, and `hw()` is `return!1`. So naming a
  variable through `CLAUDE_CODE_HOST_AUTH_ENV_VAR` adds no credential to the child's selection in
  this build. Outside credential selection, the host-auth 401 recovery (194806723) reads the named
  variable's value. It runs while a host application has registered a refresh callback (`WFe()` at
  184040688), and it compares and replaces that value. The code that builds the environments Claude
  Code gives its own children also reads the named variable's value (198073822).
  `CLAUDE_CODE_HOST_AUTH_ENV_VAR` itself marks the environment as host-managed (187669076). What
  that child-environment read and the host-managed marker change was not traced. What else
  `CLAUDE_CODE_REMOTE` and `CLAUDE_CODE_ENTRYPOINT` change outside the gate was not traced either.
- **`CLAUDE_CODE_GATEWAY_TOKEN_FILE_DESCRIPTOR`.** It supplies a token only for the gateway, in the
  paths this read traced. `kl()` reads it through `Qit()` once `CLAUDE_CODE_USE_GATEWAY` is set and
  `ANTHROPIC_AUTH_TOKEN` is not, and uses it only with `ANTHROPIC_BASE_URL` set (above). It is on
  Claude Code's own credential-descriptor list (184660438). The ratified scope does not name it.
- **`CLAUDE_CODE_CUSTOM_OAUTH_URL`.** It is eligible. An allow-listed value selects the keychain
  service suffix `-custom-oauth`, and rebinds `TOKEN_URL`, where the token refresh posts (`cn()` at
  184092173). Any other non-empty value makes every `cn()` call throw. The ratified scope names it
  neither way. Whether it joins the list is left to its own issue, not to issue #1626. What else it
  changes is listed under what the read did not settle.
- **`CLAUDE_CODE_WEBSOCKET_AUTH_FILE_DESCRIPTOR` and `CCR_AGENT_PROXY_TOKEN_FILE_DESCRIPTOR`.** Both
  are on Claude Code's own credential-descriptor list (184660438), and its bridge-worker environment
  clears both. Neither appears in the gate, the builder, the resolver, or any helper this read
  decoded. The websocket one has readers of its own, `x()` at 186264793 and `Dys()` beside it, for
  a session-ingress token file. The gate, the builder and the resolver call neither directly.

## What the read did not settle

- What else makes the provider resolver return `gateway`. `Pe()` at 184417401 returns `gateway` when
  `co()`, `ken()` or `Cen()` holds, and each reads a host credential slot (`gatewayAuth` at
  184051285, `gatewayServerProcess` at 184051670, `gatewayRequiredByHostPolicy` at 184051825).
  `CLAUDE_CODE_USE_GATEWAY` reaches it through `kl()`, which fills `gatewayAuth` through `eQ()`
  (§ What `SPAWN_ENV_REMOVE` removes, and why). Every write of a credential into `gatewayAuth` goes
  through `eQ()`. Besides `kl()`, the callers of `eQ()` that fill the slot are `cYt()`'s
  stored-gateway restore and a gateway sign-in flow. Its other callers update a credential already
  in the slot, or clear it. `eQ()` is also exported under the name `setGatewayAuth`, whose users
  were not traced. Whether a stashed item carries an `enterpriseGateway` entry in practice was not
  settled; the refresh seed keeps one if it does. Init sets the reader behind `Cen()` to `KDe()`.
  Whether `KDe()` or `ken()` can hold for a refresh or login child was not traced. Whether a host
  fills a gateway slot for a CLI child was not settled either. Any of these would keep the provider
  at `gateway` after `kl()` ignores `CLAUDE_CODE_USE_GATEWAY`.
- Which refresh call the refresh child makes first, and whether init's `cYt()` runs before it,
  with its `kl()` call and its stored-gateway restore. A caller that passes
  `usesLoginOffFirstParty: true` to `j7()` skips the provider check in `Pl()`.
- Whether a later write changes the interactive mark `pn()` sets at start-up, in a refresh or login
  child. The `ht(!0)` call at 183769094, where `ht` is `setIsInteractive`, marks the process
  interactive. It sits on the path that starts the `agents_view` session type. The launch options'
  `reset()` at 184011406 marks it non-interactive. Who calls `reset()`, whether either write runs
  in these children, and whether other writes exist was not traced.
- Who records the approval that an interactive child needs before the resolver takes
  `ANTHROPIC_API_KEY`.
- Exactly when a profile or a workload identity closes the gate. `ld()` at 187040298 returns false
  for some of them, so not every such input closes it. Its full conditions were not enumerated.
- Which scope a token must carry before the labelling function reports `claude.ai`. Its test `t2()`
  was not read.
- What the login spawn does with an inherited `CLAUDE_BG_AUTH_SNAPSHOT_PATH`, whose token the
  builder falls back to while the isolated item is empty.
- Whether the macOS keychain read behaves as the plaintext store did in the 2026-11-02T05:14:47Z
  run, which sent the stored token to an inherited base URL. That run's store was the plaintext
  file, so the keychain read itself was not exercised.
- Which bearer the refresh child sends to an inherited base URL under the refresh seam's own seed.
  sessiometer back-dates that seed's `expiresAt` (`backdate` in `src/refresh.rs`). `EN` awaits the
  refresh check `j7()` before it reads the bearer with `Te=mn()`, and that order is a static read.
  No run measured this case: the 2026-11-02T05:14:47Z run's stored token was unexpired and had no
  refresh token.
- Whether a refresh that succeeds is written back to the item while the request carries an
  inherited credential.
- Whether the token-refresh request carries the headers `ANTHROPIC_CUSTOM_HEADERS` names.
- Which `Authorization` value the first-party client sends when `ANTHROPIC_CUSTOM_HEADERS` also
  names `Authorization` in another letter case, and `Y9()` writes its own.
- How each of `EN`'s provider branches treats a custom `Authorization`. The issue #1625 subsection
  records the client branches by class, and that record was not checked for completeness.
- Whether an inherited `HTTPS_PROXY` lets a proxy read the credential the child sends. This entry
  reads the membership rule as not reaching the proxy, and that reading is analysis, not a recorded
  decision (§ `ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS`, added under issue #1625).
- What `_CLAUDE_CODE_ASSUME_FIRST_PARTY_BASE_URL` changes through `Ikn()`, `jdr()` and `Son()`,
  which read it whatever the base URL. The `Ole()` that `Son()` calls, and `Ikn()` reaches through
  `z9()`, is the one their chunks import from `chunk-k1d76t3c.js`, at 190473880 and 192126671. The
  only export list that carries `Ole`, at 190239571, binds it to
  `function Ole(){return A().resolvedBaseUrlSnapshot}` at 190233160. A second `function Ole(`, at
  215211050, is not exported. What `resolvedBaseUrlSnapshot` holds was not traced.
- Whether Claude Code sends other requests that carry the login's token without consulting the
  gate.
- Whether the refresh or login child reaches a caller of the Files API helpers `Zd()` feeds, and
  whose token each caller hands to `wE()`. `wE()` sends that token as `Authorization: Bearer`. The
  callers found pass their own `baseUrl`, so none was found on which an inherited
  `CLAUDE_CODE_API_BASE_URL` decides the host.
- How the key `/login` stored is read: the helpers behind `RTt()` were not decoded.
- Whether the 2.1.207 labelling function had an `ANTHROPIC_API_KEY` branch. No 2.1.207 binary was
  read for this entry; the comparison with `# Issue #466` starts after the chain's first link.
- What the host-managed marker that `CLAUDE_CODE_HOST_AUTH_ENV_VAR` sets (187669076) changes. What
  the child-environment code at 198073822 does with the value of the variable
  `CLAUDE_CODE_HOST_AUTH_ENV_VAR` names. What else `CLAUDE_CODE_REMOTE` and `CLAUDE_CODE_ENTRYPOINT`
  change outside the gate.
- What else `CLAUDE_CODE_CUSTOM_OAUTH_URL` changes. `cn()` at 184092173 reads it. An allow-listed
  value rebinds `TOKEN_URL`, the token endpoint (§ What `SPAWN_ENV_REMOVE` removes, and why). It
  also selects the keychain service suffix `-custom-oauth` (`# Issue #100`, its `OAUTH_FILE_SUFFIX`
  bullet). Any other non-empty value makes every `cn()` call throw. What the other URLs `cn()`
  rebinds change, and where else the variable is read, was not traced. `SPAWN_ENV_REMOVE`'s doc
  records the variable as eligible and leaves whether it joins the list to its own issue.
- Anything outside the functions above. This entry is not a census of every environment read in
  the binary.
- Later builds. No build after 2.1.294 was read.

## What would falsify this

- A 2.1.294 request from an API client `EN` builds that carries the claude.ai login's access token
  while the gate returns false. The gate table would then not decide what those clients
  authenticate with. A request from other code does not count here; whether one carries the
  login's token without the gate is listed under what the read did not settle.
- A run in which an inherited `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`, set to a value non-empty after
  trimming, with nothing open on the descriptor it names, `CLAUDE_CODE_REMOTE` unset and
  `CLAUDE_CODE_ENTRYPOINT` neither `claude-desktop`, `claude-desktop-3p` nor `local-agent`, leaves
  the API clients `EN` builds in the refresh child carrying the seeded claude.ai login. That would
  contradict the gate reading above. A refresh attempt would not. In the 2026-11-02T05:46:18Z
  run's arm for this input, the child attempted one `CONNECT` to the token host, which the proxy
  refused. The arm exited 1 after 1.8 s, with `Not logged in · Please run /login` on its stdout.
- A 2.1.294 run with no managed provider policy, in which `ANTHROPIC_BASE_URL` names another
  host. In it, the first-party client of the API client builder `EN` sends that host no request.
  That would break the reading of `ANTHROPIC_BASE_URL` as a redirector. The 2026-11-01T22:37Z and
  2026-11-02T05:14:47Z runs each recorded two `POST /v1/messages?beta=true` requests reaching the
  loopback listener the base URL named. The first run's requests carried an environment token as
  the bearer, and the second's an unexpired stored token with no refresh token.
- A 2.1.294 request from that first-party client whose `Authorization` header is not the custom
  value, sent while `ANTHROPIC_CUSTOM_HEADERS` names `Authorization` once, in that exact letter
  case. The request must also be sent while `Me` holds: the gate is open and the OAuth token
  carries `user:inference`. That would break the reading of `ANTHROPIC_CUSTOM_HEADERS` as a
  supplier. No run set that variable.
- A 2.1.294 run with the gate open, `CLAUDE_CODE_OAUTH_TOKEN` unset, simple mode off, no snapshot
  token and `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR` unset, that never opens
  `/home/claude/.claude/remote/.oauth_token`. `k()` would then not try the well-known file on every
  host, and `kA()` would not be the constant `return!1` this read found.
- A 2.1.294 run with the gate open, `CLAUDE_CODE_OAUTH_TOKEN` set and a seeded keychain token
  present, whose requests carry the keychain token. The builder would then not rank the
  environment token ahead of the item.
- A non-interactive 2.1.294 child outside the VS Code client, with `ANTHROPIC_API_KEY` set, whose
  first-party `EN` client sends as `x-api-key` a key from `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`,
  `apiKeyHelper` or the stored key. The resolver's order would then be wrong. A bearer that `Y9()`
  writes from `apiKeyHelper` does not count, because it rides in the default headers beside
  `x-api-key`.
- A 2.1.294 status line that, with neither `oqe()` nor `vr()` holding and simple mode off, names a
  session's source in an order other than `ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN`, the
  `eM()` token, `apiKeyHelper`, `profile`, `claude.ai`, `none`. The labelling order, and its
  match with the 2.1.207 chain after the first link, would then be wrong.

Load-bearing at `SPAWN_ENV_REMOVE` in `src/isolated_spawn.rs`, whose doc comment states the
membership rule and cites this entry. `the_recorded_env_credential_sources_are_scrubbed_by_name`
pins `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR`, `ANTHROPIC_API_KEY`,
`ANTHROPIC_AUTH_TOKEN` and `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR` by name, and
`docs/specs/spawn-env-scrub.feature.md` records it under "Rule 5 — the issue #1535 variables are
scrubbed too". `the_base_url_and_its_companion_headers_are_scrubbed_by_name` pins
`ANTHROPIC_BASE_URL` and `ANTHROPIC_CUSTOM_HEADERS`, and the spec records it under "Rule 6 — the API
base URL and its companion custom headers are scrubbed". Re-walk on the same trigger as the range: a
CC release whose gate, builder, resolver or API client code moved. A drift canary for this
precedence is outside this issue's ratified scope.

CC 2.1.294 · macOS 27.0.1 / 26A434 · sessiometer #1535, #1625.

---

# Issue #1695 — a keychain write past one `security -i` read goes on argv as `-X <hex>`

Recorded on macOS 26 (Darwin 25.6) by the reporter of #1695 with Claude Code 2.1.318, and on
macOS 27.0.1 (Darwin 27.0.0) by the council on PR #1696, 2026-11-11 and 2026-11-12, against
`/usr/bin/security` on throwaway keychains. One later reading, a locked write at an unlocked
console (§ The argv form), was taken on macOS 27 by verify run 6 of PR #1696 on 2026-12-30; that
run's record states neither the point release nor the Darwin version. The decision is ADR-0040,
which amends ADR-0002; the code is `src/security_write.rs`.

## The limit — one `fgets` into a 4096-byte buffer

`security -i` reads each command with one `fgets` into a 4096-byte buffer, one byte of it the
terminating NUL. A line longer than 4095 bytes, its trailing `\n` included, is split: the first
4095 bytes run as one command, the rest as a second.

| line length, `\n` included | macOS 26 (Darwin 25.6), #1695 | macOS 27.0.1 (Darwin 27.0.0), the council |
|---|---|---|
| ≤ 4095 | stored whole, exit 0 | one read; the command's own status (a failing `find-generic-password` exited 44, a failing `show-keychain-info` 50) |
| 4096–4097 | stored whole, exit 0 — but only because the tokenizer tolerates the unterminated quote the split leaves | split; exit 0 from the empty second fragment (44 → 0, 50 → 0) |
| ≥ 4098 | prefix stored, exit 1 | split, exit 1, `security: unknown command …`; at 4098 bytes the whole secret was stored in the default keychain, the pinned path cut by its last byte; a prefix where the cut falls inside the secret |

On macOS 27.0.1, under a sandboxed `HOME` whose default keychain was a throwaway, the unfixed `-i`
write at L=4098 printed `-i exit=1 stderr='security: unknown command "b""\nb": returned 1'
stored_in_pinned_kc=None stored_in_FAKE_default=3941`: nothing in the pinned keychain, and the
whole 3941-byte secret in the default one. The leftover fragment `b"` is the keychain path's last
byte (the `b` of `.keychain-db`) and the closing quote, so the first fragment carried the whole
`-w` value and a keychain path one byte short. That path named no existing keychain, and the
write landed in the default keychain: one measured instance. A prefix is stored where the cut
falls inside the secret: #1695's reporter found three of four `Sessiometer/<uuid>` `credential`
stashes holding exactly 3729 bytes of invalid JSON. A line of 8200 bytes splits twice
(`unknown_cmd=2`).

## Exit masking — why the bound is 4095, not 4097

`security -i` exits with the status of the **last** command it ran. At 4096 and 4097 bytes the
second fragment is empty and exits 0, so it hides the first fragment's failure: the same failing
`show-keychain-info` exited 50 at 4095 bytes and 0 at 4096 and at 4097. A failed write at those
lengths would read as a success, so #1695's "4096–4097 stored whole, exit 0" row is not reliable
either.

## No continuation, no other off-argv channel

- Backslash-newline does not continue a `-i` line: `security: unknown command "X""`, exit 1.
- `add-generic-password -h` lists `-w`, `-p` and `-X` only. None of `security`'s subcommands
  reads a generic-password value from a file or stdin; `import -h` lists only
  `pub|priv|session|cert|agg`; `security` reads no value from the environment.
- `-w` with no value prompts through `getpass`, which keeps `_PASSWORD_LEN` (128) bytes
  (`man 3 getpass`; `pwd.h`) and cannot target a named keychain.
- A value-taking flag whose value is missing takes the next argument:
  `add-generic-password -a acctA -s svcA -w <throwaway.keychain-db>` exited 0 and stored the item
  in `login.keychain-db` with the keychain path as its password (`find` in the throwaway: 44). So
  `-w` and `-p` never go on argv; `-X` always carries its hex.

## The argv form

`/usr/bin/security add-generic-password -U -s <service> -a <acct> -X <hex> <keychain>`, stdin
null. `-X` read back byte-exact at 5,096, 6,044, 8,337 and 200,000 bytes. On a scratch keychain an
`-i` write followed by an argv `-X -U` overwrite (payload 5096 bytes, hex 10192 chars) exited 0,
left the ACL entries identical and read back byte-exact. Past `ARG_MAX` (`getconf ARG_MAX` →
1048576) the spawn fails with `E2BIG` before anything is written.

A write to a locked, password-protected throwaway keychain exited at once where no unlock prompt
was raised, on both channels (the kind of session is not recorded): `security: SecKeychainItemModifyContent: Unable to obtain authorization for this
operation.` `argv_write_exit=152`; `add-generic-password: returned -60008` `interactive_exit=152`
(macOS 27, Darwin 27.0.0, 2026-11-12). `152` maps to `KeychainLocked` beside `36`. At an unlocked
console `security` may raise the unlock prompt and wait instead: on 2026-12-30, with
`IOConsoleLocked: False`, a locked write bounded at 6 s blocked for the whole bound (macOS 27, the
point release and the Darwin version not recorded; verify run 6 of PR #1696, with a user at the
console).

## Who can read the argv

| Actor | Reads the hex on argv? | Already has the secret? | Added exposure |
|---|---|---|---|
| Same-uid process | Yes (`KERN_PROCARGS2` for its own uid) | Yes: `apple-tool:` lets a same-uid `/usr/bin/security find-generic-password -w` read the item silently | None |
| Another local non-root user | The kernel denies `KERN_PROCARGS2` across uids (`errno=22`), but setuid-root `/bin/ps` (`-rwsr-xr-x root wheel`) shows full command lines, a 10,192-char argument included (`ps -ww`, no width cap) | No | Real |
| Root / admin | Yes | Yes, while the keychain is unlocked. A write that waits on an unlock prompt runs while the keychain is locked, but root can replace sessiometer's own binary, which SIP does not protect, and take every credential it handles that way (reasoned, not probed) | Negligible |
| Endpoint Security / EDR (`es_exec_arg`) | Yes: every exec argument | No; retained in third-party telemetry | Real on managed Macs |
| BSD process accounting | No (`ac_comm[10]` only) | — | None |
| Unified log | No marker hex in 21 writes, read as non-root | — | None observed |

An `-X` write lived 20.6–371.6 ms (mean 77 ms); one naive `ps` poller (92 polls in about 12 s)
caught 1 of 20 writes.

## What Claude Code 2.1.318 does for the same item

Decoded from the stock 2.1.318 binary (not the 2.1.181 decode recorded under § Issue #101),
with `var S=2000,z=4032,…` nearby:

```js
if(s.length<=z)u=await $_("security",["-i"],…);else t(`Keychain payload (${n.length}B JSON) exceeds security -i stdin limit; using argv`,…),u=await $_("security",["add-generic-password","-U","-a",o,"-s",a,"-X",i],…)
```

Its `-i` line carries the secret as hex (`` add-generic-password -U -a "${o}" -s "${a}" -X
"${i}" ``), so it switches to argv at roughly 2 KB of JSON, below sessiometer's roughly 3.9 KB.
Every over-length credential that Claude Code itself saved on this host, and that sessiometer
then sends to argv here, has already been on argv on this host through Claude Code's own saves.
`sessiometer import` is the exception: it writes credentials from a migration artifact into the
stash, Claude Code has never saved them on the importing host, and so that argv write is their
first exposure there. The parity also covers length only: a short credential carrying a
newline or a NUL goes to argv in sessiometer and stays on stdin in Claude Code, whose test is
length-only.

## Mitigations considered

Refuse with a typed error; split the stash across several items; Security.framework via FFI;
osascript/JXA by proxy; the `-w` prompt form; shrinking the line; an opt-in config flag; asking
Claude Code upstream. Each is weighed in ADR-0040 § Alternatives considered. Kept: argv `-X <hex>`
for any line that is not one well-formed read (≤ 4095 bytes, one trailing `\n`, no NUL), chosen
from the composed line before any process starts, never as a retry.

Re-measure on a macOS major-version bump. The real-CLI tests at exactly 4095 bytes that #1696
added (`*_never_appears_in_the_process_argv_at_a_4095_byte_line`, the seed and stash round trips,
`the_canonical_write_starts_its_planned_runner_on_both_sides_of_the_interactive_line_limit`, and
`write_generic_password_runs_the_runner_its_channel_decision_names`) each run
`assert_the_host_reads_a_4095_byte_interactive_line_whole` before they write, so they fail on any
shrink of the limit. The contributor's canonical round trip,
`write_round_trips_a_blob_on_both_sides_of_the_interactive_line_limit`, runs no such check and
catches only a shrink of three bytes or more. A shrink of one or two bytes leaves an empty second
fragment, which exits 0, so a 4095-byte write still stores whole and that round trip passes over
it; `a_failing_command_on_a_4095_byte_interactive_line_keeps_its_own_exit` also catches that case,
with a read-only `show-keychain-info` that fails on a 4095-byte line and must keep its non-zero
exit. The same test detects the first event of ADR-0040's retirement trigger, a `security` with a
larger line buffer, which retires the length half only: its 4096-byte half asserts that the
failing line exits 0, masked by the empty second fragment, so a `security` that reads a 4096-byte
line whole fails it. On that failure, re-measure the bound and move it, and in the same change
move the detector and every pin sized from the literal 4095 or 4096 to the new bound: the
literal-sized tests in `src/security_write.rs`, `src/security_write_formulate_tests.rs`
(`the_interactive_line_bound_is_the_measured_4095_bytes` among them) and
`src/security_write_test_support.rs`, and the literal 4095 in the caller formulate modules
(`planned_channel` in `src/keychain_formulate_tests.rs`, and the round-trip legs there and in
`src/stash_formulate_tests.rs`). A raised constant fails the pin on its value and every pin that
expects a 4096-byte line on argv, and the detector keeps failing on that `security`, so none of
those failures is a regression to fix on its own. The formulate modules' docs allow the edit,
because the rule they pin changes. A line with an interior `\n` or a NUL stays on argv either way.

Claude Code 2.1.318 · macOS 26 / Darwin 25.6, macOS 27.0.1 / Darwin 27.0.0, and macOS 27 (point release not recorded; verify run 6, 2026-12-30) · sessiometer #1695, #1696.
