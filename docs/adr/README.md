# Architecture Decision Records

This directory holds **Architecture Decision Records (ADRs)** — short,
immutable, point-in-time notes that capture a load-bearing technical decision
together with the context that made it, the alternatives weighed, and the
consequences accepted.

An ADR exists so a contributor does not have to reverse-engineer *why* the code
is the way it is. Rationale that today lives only in module doc-comments and
issue threads is consolidated here in a stable, discoverable place.

## Index

| ADR | Title | Status |
|-----|-------|--------|
| [0001](0001-current-thread-tokio-runtime.md) | Single-threaded (`current_thread`) Tokio runtime | Accepted |
| [0002](0002-keychain-via-security-cli-zero-ffi.md) | Keychain access via `/usr/bin/security` CLI (zero FFI) | Accepted (amended by 0028 and 0040) |
| [0003](0003-no-torn-swap-invariant.md) | No-torn-swap invariant | Accepted |
| [0004](0004-incidental-libc-ffi-kept-raw.md) | Incidental `libc` FFI kept raw (no wrapper crate) | Accepted |
| [0005](0005-config-parsed-by-crate-emitted-by-hand.md) | Config parsed with the `toml` crate, emitted by hand | Accepted |
| [0006](0006-migration-schema-evolution-policy.md) | Migration-artifact schema-evolution policy; v1 format frozen | Accepted (amended 2026-08-09 by #1053 — the config-text surface the freeze did not anticipate) |
| [0007](0007-decided-against-credential-recovery-options.md) | Decided-against credential-recovery options for dead accounts | Accepted |
| [0008](0008-login-decouples-unquarantine-from-activation.md) | `login` decouples un-quarantine from activation | Accepted |
| [0009](0009-rate-limit-backoff-per-account.md) | Rate-limit back-off is scoped per-account, not endpoint-global | Accepted |
| [0010](0010-macos-app-repo-topology.md) | macOS app repo topology — monorepo, first-party daemon, Rust crate at root | Accepted |
| [0011](0011-menubar-transport-raw-posix-af-unix.md) | menubar↔daemon transport — raw POSIX AF_UNIX from Swift (not Network.framework) | Accepted |
| [0012](0012-active-reobservation-via-schedule-interleave.md) | Active-account re-observation via schedule interleave, not a lower `poll_secs` | Accepted (amended 2026-09-02 by #1454 — Decision 4's interval was never derived for a mid-cycle change of active) |
| [0013](0013-session-floor-default-on-reserve-emergency-exempt.md) | `session_floor` (renamed `target_max_usage` #415, then `target_max_session_usage` #443) is a default-on swap-target reserve, exempt on the emergency path | Accepted (amended 2026-11-02 by #1593 — every window the account has hard-resets, not both) |
| [0014](0014-refresh-error-backoff-is-tick-owned.md) | Refresh error back-off is tick-owned, not on `AccountHealth` | Accepted |
| [0015](0015-reactive-refresh-unconditional-proactive-gated.md) | Reactive on-401 refresh is unconditional; `[refresh].enabled` gates only proactive maintenance | Accepted |
| [0016](0016-dead-active-no-target-surfaced-not-relaxed.md) | A dead active with no viable target is a surfaced capacity signal, not a swap-eligibility bug | Accepted |
| [0017](0017-bounded-blindness-preemptive-swap-not-header-observation.md) | Bounded-blindness preemptive swap-away, not header-based active-observation | Accepted (amended 2026-11-02 by #1593 — a weekly-only active has no session anchor; the weekly-anchor arm stays open — and again 2026-11-11 by #1692 — the rejected header probe covers every self-sent model request and every credential class; an inference-only credential is to be refused at capture; disqualifier (a) decayed, the rejection stands on (b) — and again 2026-11-12 by #1599 — a fourth, report-only `status` arm reads auto-protection DEGRADED for a session-less anchor blind past the gate) |
| [0018](0018-shared-credential-scrub-multi-writer-lockout.md) | Shared-credential scrub on the first `invalid_grant`: the multi-writer "Not logged in" lockout | Accepted |
| [0019](0019-slow-poll-out-of-rotation-peers.md) | Out-of-rotation (exhausted) peers are slow-polled on a widened, reset-aware cadence | Accepted |
| [0020](0020-stats-framing-guard-permits-neutral-runway.md) | The `stats` framing guard permits a neutral runway, bans the acquisitive call | Accepted (amended 2026-08-10 by #1123 — the non-acquisitive remedy directive, on operator advisories) |
| [0021](0021-homebrew-tap-topology.md) | Homebrew tap topology — an org-owned distribution repo, not a second product repo | Accepted |
| [0022](0022-session-trigger-one-predicate-two-estimators.md) | `session_trigger` is one predicate on two estimators of the same quantity, not two knobs | Superseded by [0023](0023-session-trigger-ceiling-semantics.md) |
| [0023](0023-session-trigger-ceiling-semantics.md) | `session_trigger` is a settled ceiling both swap arms derive their fire point backward from | Accepted (amended by [0024](0024-reactive-lookahead-gap-percentile-max-window-coverage.md), extended by [0025](0025-weekly-trigger-ceiling-semantics.md)) |
| [0024](0024-reactive-lookahead-gap-percentile-max-window-coverage.md) | The reactive swap arm looks ahead over the measured re-observation gap (max-window coverage) | Accepted |
| [0025](0025-weekly-trigger-ceiling-semantics.md) | `weekly_trigger` is a settled ceiling too, with an independently calibrated tail margin | Accepted (amended 2026-11-02 by #1593 — the anti-thrash invariant holds on every dimension the account has) |
| [0026](0026-daemon-fault-severity-rank-is-cross-surface.md) | Daemon-payload-fault severity is a cross-surface rank, not a per-surface colour register | Accepted |
| [0027](0027-macos-app-bundle-identity.md) | macOS app bundle identity — freeze `org.sessiometer.menubar` on the `<surface>` axis | Accepted |
| [0028](0028-version-range-provenance-canary-runtime-guard.md) | CC version range is provenance, not a runtime gate; the #714 behavioral canary is the runtime compatibility guard | Accepted (#730 hardening has since landed) |
| [0029](0029-linux-is-a-supported-build-target.md) | Linux is a supported build target for the CLI and daemon; the menu-bar app stays macOS-only | Accepted (amended 2026-09-08 by #962 — reverses the macOS-only decision this number recorded; decision in force, port is #963 and the enforcing CI job #964) |
| [0030](0030-one-resolution-policy-cli-included.md) | One `claude`-resolution policy for every caller — `poke` / `login` resolve via the login-shell `PATH` too | Accepted |
| [0031](0031-ui-verification-tiers-bounded-by-structural-blindness.md) | UI verification is a tier stack bounded by structural blindness; no gate ships without a proven falsifier | Accepted |
| [0032](0032-login-is-daemon-routable-tty-gate-is-ours.md) | `login` is daemon-routable; the TTY gate is sessiometer's own conservatism, not a Claude Code requirement | Accepted |
| [0033](0033-weekly-saturated-session-low-stays-unknown.md) | The weekly-saturated / session-low peer stays UNKNOWN; rotation state is not carried into the census | Accepted (amended 2026-11-02 by #1593 — a structurally absent session window is excluded from the census (D5, ratified by council 2026-11-03)) |
| [0034](0034-log-handle-charset-is-a-reader-obligation.md) | The log handle charset is unconstrained; surviving one is each reader's obligation | Accepted |
| [0035](0035-at-cap-time-stays-cadence-bounded.md) | `time_at_cap_secs` stays cadence-bounded; the asymmetry with the census is stated on the surface | Accepted |
| [0036](0036-prior-configuration-witness.md) | An absent `config.toml` is a first run only when no prior-configuration witness survives | Accepted |
| [0037](0037-windows-control-transport-named-pipe.md) | The Windows daemon control transport is a named pipe; peer identity is the caller's user SID | Accepted (amended 2026-09-09 by #1511 — a second proof's measured output — and again 2026-09-09 by #976, which landed the peer-identity read, the single-instance lock and the client-side owner-SID check; decision in force, the cross-user, foreign-account and standard-user measurements stay open on #976 and the enforcing CI job is #978) |
| [0038](0038-owner-only-file-policy-one-abstraction.md) | The owner-only file policy is one abstraction, not forty `cfg` gates; on Windows it is an explicit protected DACL | Accepted (decision in force; the Windows arm is unmeasured until the enforcing CI job #978) |
| [0039](0039-settle-claude-code-plaintext-fallback-after-canonical-writes.md) | Every canonical write settles Claude Code's plaintext fallback; the default re-stamps it | Accepted |
| [0040](0040-keychain-write-past-security-i-line-limit-goes-on-argv.md) | A keychain write past one `security -i` read goes on argv as `-X <hex>` | Accepted (amended 2026-12-31 by #747 — a change that moves the `-i` line bound keeps it below the pipe buffer, or lands the concurrent drain) |

## Conventions

- **Filename**: `NNNN-kebab-case-title.md`, `NNNN` zero-padded and sequential;
  numbers are never reused, even after supersession.
- **Sections**: every ADR carries **Context**, **Decision**, **Alternatives
  considered**, and **Consequences** (positive and negative/trade-offs).
- **Status vocabulary**: `Accepted` (in force) · `Superseded` (replaced by a
  later ADR — link both ways) · `Deprecated` (no longer applies, not replaced).
- **Immutability**: ADRs are historical artifacts. Do not rewrite an accepted
  ADR to match newer thinking — write a new ADR that supersedes it, and mark the
  old one `Superseded by ADR-NNNN`.
- **Provenance**: cite the code (`file` / symbol) and the originating issue
  numbers, matching this repo's house style.
