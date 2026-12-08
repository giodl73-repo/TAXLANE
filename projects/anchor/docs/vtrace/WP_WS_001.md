# ANCHOR WP-WS-001 Exact Revision

## 1. Status and authority

Status: `proposed; acceptance candidate; not accepted; not entered`.

Assignment: `WP-WS-001`.

This exact revision proposes only an empty, policy-bearing Rust workspace root
for `PKG-WS-001`. It creates no Cargo file, workspace, package, crate, source,
test, fixture, generated artifact, dependency, command run, evidence result,
hold closure, product meaning, or accepted work package. Independent review
and an ANCHOR maintainer/stage-controller decision are still required.

It authorizes no person record, individual benefit or eligibility result,
actuarial certification, policy or benefit change, rate, allocation,
rebalance, Taxlane state or admission, HND emission, XREL activation, official
use, external action, push, publication, or release.

## 2. Controlled baseline

| Controlled input | SHA-256 or Git identity |
|---|---|
| Governance-only repository base commit | `4e8e20b14a4b438e88c1d408b8c6273abdbc2afd` |
| `MISSION.md` | `f76c5faf633f87de39418df9f11bba549b2f21aa2776c4bc19193e4c3e42d47b` |
| `CONOPS.md` | `bdce63267f9e16ee9c75b2540b0fe4d5509c0f1c91629f446a8cbfa057e855e6` |
| `REQUIREMENTS.md` | `e7a603024cc7be77a9ffc69b31005d2f639b76b369b31d76cc6f17cb03e102ec` |
| `SPECIFICATION_BASELINE.md` | `ece73ddfa9fac1be3e4db4f04d21b49951afafcb192f32ca62875d7fa3215657` |
| `ARCHITECTURE.md` | `172f2294a52a1b052a6a9840b6a5f88e123e20be975bb29623e89251d0f44742` |
| `PACKAGE_BOUNDARIES.md` | `b84a89d3fede511023e144b0f5e19e81290cc515d807bcf13410cd373545739d` |
| `INTERFACES.md` | `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66` |
| `DESIGN.md` | `f694426540b01018abb14a18596003c02f8352b8a8a5521ba85fab5c13a30b99` |
| `CODE_RIGOR.md` | `82c2b2afb4c2756a1fef2d81ae1546469336fab507d2724b0db51cf4bd9e1811` |
| `IMPLEMENTATION_PLAN.md` | `f28f5be6f510194563271b235f4806a5898f65841f50cb7972685af986f3cfbc` |
| `WORK_PACKAGES.md` | `f5b1ddded1b1caa77c55365dc572c365638e757943e172f3f084fd3df94d7ad2` |
| `VERIFICATION.md` | `bf193ada41b66518112b020ca6ff7e426ad3c32897ca174b435004729bb86020` |
| `VALIDATION.md` | `284c75bd5e6f6ced80edf3bbc94db59e3e36bc4a4b8396de167fac2ef02e8ba5` |
| `CHANGE_CONTROL.md` / `CHG-AN-CMD-BIND-001` | `f6dc38962d9eb8d721a3e325d2144344b1ca89ac994f15d89735de493fa395d2` |

Any mismatch holds acceptance and requires a controlled successor. All 15
held pairs remain open and unchanged. None is allocated to the empty WS
surface, and this revision cannot close, bypass, narrow, or simulate one.

## 3. Exact scope and representation

The only implementation boundary is `PKG-WS-001`. It owns no requirement,
specification, logical `ARCH-*` component, interface, product behavior, domain
meaning, runtime behavior, or external surface. Its exact controls are
`DES-017` and `{CR-001, CR-007, CR-014, CR-033, CR-035, CR-036, CR-038,
CR-040}`.

The proposed representation is one virtual Cargo workspace at the repository
root with:

- no `[package]` table, source target, build target, example, benchmark, or
  publishable unit;
- `members = []` and `default-members = []`;
- Cargo feature resolver `3`;
- Rust edition `2024` and MSRV `1.95.0` as inherited workspace policy;
- no package, product, test, fixture, generated, documentation, or external
  member; and
- an empty dependency graph. The fixed future package directions remain
  planning constraints and are not manifest edges.

The exact implementation allowlist is:

1. `Cargo.toml`;
2. `Cargo.lock`; and
3. `rust-toolchain.toml`; and
4. `tools/ws_policy_gate.ps1`.

No other implementation path is authorized. In particular, `src/`, `tests/`,
`benches/`, `examples/`, other tool scripts, crate-member directories,
`.cargo/`, build scripts,
fixtures, generated output, product documentation, CI/release configuration,
and TRACKER files are outside this revision.

Governance, review, trace, and evidence records named in section 8 are
separately allowed control records. They are not implementation surfaces and
cannot add Cargo membership, code, dependencies, semantics, or authority.

## 4. Exact toolchain and workspace policy

`rust-toolchain.toml` must select channel `1.95.0`, profile `minimal`, the
`rustfmt` and `clippy` components, and no additional target. Commands execute
for the installed host target only.

The policy runner is Windows PowerShell `pwsh` `7.6.4`, invoked with
`-NoLogo -NoProfile -NonInteractive`. `tools/ws_policy_gate.ps1` is a
coordination-only verification runner, not a Cargo member or product surface.
It accepts only the exact `-Mode` values in section 5, emits one canonical
JSON result to standard output, writes no implementation file, and exits
nonzero on an unknown mode or failed assertion.

`Cargo.toml` must fix edition `2024`, `rust-version = "1.95.0"`,
`publish = false`, resolver `3`, empty membership/default membership, and:

| Profile | Exact policy |
|---|---|
| `dev` | `opt-level = 0`; `debug = 2`; `overflow-checks = true`; `incremental = false` |
| `test` | `opt-level = 0`; `debug = 2`; `overflow-checks = true`; `incremental = false` |
| `release` | `opt-level = 3`; `debug = 1`; `overflow-checks = true`; `incremental = false`; `lto = "thin"`; `codegen-units = 1`; `panic = "unwind"` |

Workspace Rust lint policy is `unsafe_code = "forbid"` and
`warnings = "deny"`. Workspace Clippy policy is `all = "deny"` and
`pedantic = "deny"`. There are exactly zero direct or transitive
dependencies, features, build scripts, procedural macros, native components,
foreign calls, or unsafe surfaces. `Cargo.lock`, if emitted by an accepted
command, must contain no package entry; it is never hand-populated.

## 5. Concrete command bindings

All commands run from the ANCHOR repository root at the exact accepted
implementation commit. Each command has expected exit code `0`, a wall-clock
limit of 60 seconds, and an aggregate process-tree resident-memory limit of
1 GiB. Timeout, memory excess, missing tool/component, warning, changed
allowlist, non-empty package/member/dependency set, or nonzero exit fails the
WP. The runner must record the exact host, installed-tool digests/versions,
start/end times, peak memory, exit code, and stdout/stderr digest.

| Symbolic identity | Exact invocation |
|---|---|
| `CMD-WS-LOCK` | `cargo +1.95.0 generate-lockfile --offline` |
| `CMD-L0-FORMAT` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L0Format` |
| `CMD-L0-CHECK` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L0Check` |
| `CMD-L0-FOCUSED-TEST` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L0FocusedTest` |
| `CMD-L1-WORKSPACE-CHECK` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L1WorkspaceCheck` |
| `CMD-L1-LINT` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L1Lint` |
| `CMD-L1-TEST` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L1Test` |
| `CMD-L1-DOC` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L1Doc` |
| `CMD-L1-STATIC` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L1Static` |
| `CMD-L1-SUPPLY-CHAIN` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L1SupplyChain` |
| `CMD-L2-MODEL` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L2Model` |
| `CMD-L2-ADVERSARIAL` | `pwsh -NoLogo -NoProfile -NonInteractive -File tools/ws_policy_gate.ps1 -Mode L2Adversarial` |

`CMD-L2-SOURCE-SPINE`, `CMD-L2-CONTRACT-MATRIX`, `CMD-L2-PROPERTY`,
`CMD-L2-HOLD-CLOSURE`, and `CMD-L2-NO-EMISSION` are reasoned `N/A` for this
WP because it owns no source, product contract, product property, hold, HND,
or emission surface. That N/A is valid only while the scope remains exactly
empty and coordination-only; any added semantic or external surface
invalidates this revision.

The runner invokes `cargo +1.95.0 metadata --format-version 1 --no-deps
--locked --offline` for every mode and applies all section 6 assertions.
Cargo 1.95.0 correctly returns a nonzero “no package/target” result for
`fmt`, `check`, `clippy`, `test`, `doc`, and `tree` against a zero-member
virtual workspace. The required slot still executes the runner; modes
`L0Format`, `L1Lint`, `L1Test`, and `L1Doc` emit a reasoned `N/A-C`, never a
fabricated target pass. That disposition is proved by the same digest-bound
metadata showing `packages=[]`, `workspace_members=[]`,
`workspace_default_members=[]`, and `resolve=null`. Once any member exists,
every target-dependent slot becomes required and this revision is invalid.

The runner rejects inherited `RUSTC_WRAPPER`, `RUSTC_WORKSPACE_WRAPPER`,
`RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_TARGET_DIR`, or Cargo network
configuration; records every inherited `CARGO_*`, `RUST*`, and proxy variable;
uses offline Cargo; and inspects tracked, untracked, ignored, symlink, and
reparse-point paths. It launches Cargo with redirected output, kills the
process tree at 60 seconds, fails above 1 GiB peak process-tree resident
memory or 10 MiB combined output, and includes elapsed time, peak bytes,
output bytes, exit code, tool versions, command, implementation/base digests,
and stdout/stderr SHA-256 values in canonical JSON. The same bounds apply to
the runner process; a missing measurement is failure.

## 6. Exact cases and expected observations

The metadata-bearing command records canonical JSON as evidence. The focused,
static, model, supply-chain, and adversarial checks must assert all of:

| Case | Expected observation |
|---|---|
| `WS-POS-001` | The manifest is virtual, resolver is `3`, workspace members and default members are empty, and the package set is empty. |
| `WS-POS-002` | Edition/MSRV/toolchain/components/profiles/lints exactly match section 4. |
| `WS-POS-003` | The resolved dependency, feature, target, build-script, proc-macro, native, and unsafe sets are empty. |
| `WS-POS-004` | Every changed implementation path is one of the four section 3 paths; control records are only the exact section 8 paths. |
| `WS-NEG-001` | A synthetic comparison containing a member/package/source target is detected and fails the assertion without creating it. |
| `WS-NEG-002` | A synthetic comparison containing a dependency, feature, build script, proc macro, native target, unsafe allowance, or extra component/target is detected and fails without creating it. |
| `WS-NEG-003` | A synthetic comparison containing a product/test/fixture/generated/docs/CI/release/TRACKER path is detected and fails without creating it. |
| `WS-NEG-004` | Any build, runtime, review, generated, documentation, release, XREL, HND, Taxlane, or semantic dependency edge is absent; a synthetic added edge fails. |

Synthetic comparisons are in-memory expected/invalid structures executed by
`tools/ws_policy_gate.ps1`. They create no fixture file or additional implementation
surface. No domain value, person record, benefit case, policy, rate, Taxlane
state, or release content is permitted.

## 7. Acceptance, entry, and exit gates

Acceptance requires the exact baseline and this revision digest, independent
systems-engineering, requirements-traceability, V&V, software-assurance, and
configuration/change-control decisions, plus explicit ANCHOR maintainer,
Scope Keeper, and Role review steward dispositions with zero unresolved
critical or major finding.

Privacy/security, safety/mission, and source-custody lanes are reasoned `N/A-C`
because the exact surface has no product semantics, data, source, person,
rights, service, fiscal, handoff, or external behavior. Any scope growth
invalidates each N/A and requires a successor with the newly applicable lanes.

Acceptance does not enter or execute the WP. Entry additionally requires the
accepted revision, exact acceptance-pulse digest, predecessor commit, branch
`codex/wp-ws-001-bootstrap`, a clean isolated worktree, available pinned
toolchain, active 60-second/1-GiB enforcement, exact evidence destinations,
and no unrelated or TRACKER change.

Exit requires only the four implementation paths, every applicable section 5
command and section 6 case passing at the exact implementation digest,
complete `EVID-WP-WS-001` and `TRACE-WP-WS-001`, independently accepted role
decisions, the empty dependency graph, no semantics, and a proven rollback.
It does not accept `WP-REV-001`, `WP-TST-001`, or any producer.

## 8. Evidence, trace, control records, and rollback

The exact separately allowed control-record paths are:

- `docs/vtrace/WP_WS_001.md`;
- `context/waves/2026-07-28-anchor-foundation/pulses/pulse-12-wp-ws-001-acceptance.md`;
- `context/waves/2026-07-28-anchor-foundation/evidence/wp-ws-001/EVID-WP-WS-001.md`;
- `context/waves/2026-07-28-anchor-foundation/evidence/wp-ws-001/TRACE-WP-WS-001.md`; and
- `context/waves/2026-07-28-anchor-foundation/pulses/pulse-13-wp-ws-001-execution.md` for a later execution/exit record only.

At this candidate stage, both evidence records and Pulse 13 are `planned;
absent`; every command and case is `not run`. Pulse 12 may record only
independent acceptance review and the stage-controller decision.

Rollback is a reviewed `git revert` of the exact future `WP-WS-001`
implementation commit. The failed evidence, review decisions, and revert
digest remain append-preserved. History may not be rewritten, evidence may not
be deleted, and rollback accepts no successor WP.

## 9. Current disposition

Disposition: **review-ready exact acceptance candidate**.

No reviewer decision or stage-controller acceptance is recorded here.
`WP-WS-001` remains proposed, unaccepted, not entered, and unexecuted.
`WP-REV-001`, `WP-TST-001`, every producer, and every other implementation WP
remain unaccepted and entry-blocked. All 15 holds remain open. No Cargo state,
code, evidence, HND emission, Taxlane state, XREL activation, external action,
push, official use, or release is created or authorized.
