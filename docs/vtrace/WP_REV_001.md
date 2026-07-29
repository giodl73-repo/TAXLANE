# WP-REV-001-R1 — independent review and convergence substrate

Status: `proposed; acceptance_candidate; not_accepted; not_entered`

Date: 2026-07-29

Primary boundaries: `PKG-REV-001` plus configuration-only membership touch to
`PKG-WS-001`

## 1. Controlled baseline and authority

This exact revision is based on child-repository commit
`21418c49e44a0fc00c2552dbb77ec79c88431272` and binds the accepted governance
successors recorded by Pulse 15 SHA-256
`94af734543943e606ff54d9ccfe80208349e61ffc7c77af239ec5d015b2a3c5b`.

| Controlled artifact | SHA-256 |
|---|---|
| `PACKAGE_BOUNDARIES.md` / `AN-PB-SUCC-002` | `535c0f6e6c699b01c3521bd6dac189bc3fc32eb08a2bf3c8ead09d939fd59853` |
| `IMPLEMENTATION_PLAN.md` / `AN-PLAN-SUCC-002` | `15719c36b55d12614758f08f3373bffdb80882e0ce4ab315b9a74254449faeb1` |
| `WORK_PACKAGES.md` / `AN-WP-SUCC-002` | `e8a52da5ccea8efa5742a9d62ea34d9bfeadc09795f43b7bb9982cd67ed259d7` |
| `VERIFICATION.md` / `AN-VER-SUCC-002` | `067247bf76501fbd40ee33b2455d0cabbe798aaa2e2aa7e72a038fe66d1b9ebc` |
| `VALIDATION.md` / `AN-VAL-SUCC-002` | `b7819ac70057a1d27b79c8b1f1bed95f362f04acb573968eceb807cb1e8c7085` |
| `CHANGE_CONTROL.md` / `AN-CC-SUCC-002` | `6f75988793ab3fcf5b46d545bb3169a921561c4b9d29598e04494bdd76941bea` |

Any mismatch holds entry. All 15 held pairs remain open. This WP accepts no
product result and authorizes no person record, benefit or eligibility result,
actuarial certification, policy, rate, allocation, Taxlane state, HND/XREL
emission, official use, external action, publication, or release.

## 2. Objective and stop condition

Create the dependency-free `anchor-review` Rust library that evaluates a
frozen digest-bound review packet without mutating its subject. Stop after the
crate can deterministically return only a typed `PassRecommended`, `Hold`, or `Reject`
control disposition, retains every finding and dissent, and cleanly passes the
exact bounded evidence suite below.

This WP does not create a product/domain crate, source parser, serializer,
network or filesystem adapter, cryptographic digest generator, test-harness
crate, external fixture, generated output, handoff, runner, Taxlane adapter,
release path, or producer dependency on review code.

## 3. Exact implementation surface

The implementation allowlist is exact:

1. root `Cargo.toml`: add only member/default-member
   `crates/anchor-review` while preserving every accepted workspace policy;
2. `Cargo.lock`: Cargo-generated zero-external-dependency package entry only;
3. `crates/anchor-review/Cargo.toml`;
4. `crates/anchor-review/src/lib.rs`;
5. `tools/review_gate.ps1`, a coordination/evidence runner only; and
6. separately committed governance, pulse, review, and evidence records under
   `docs/vtrace/` and the existing foundation wave.

The package manifest fixes `name = "anchor-review"`, `version = "0.1.0"`,
workspace edition/rust-version/lints, `publish = false`, and no dependency,
feature, build script, binary, example, benchmark, procedural macro, native
surface, or unsafe allowance.

Implementation occurs on branch `codex/wp-rev-001` from a clean isolated
child worktree after a separate acceptance and entry record. No TRACKER file
or submodule pointer is part of this WP.

## 4. Exact public concepts and decisions

All public types are domain-neutral review-control types:

- `Identifier`: 1–128 bytes of ASCII alphanumeric plus `.`, `_`, `-`, `:`,
  and `/`; no empty, whitespace, control, or non-ASCII value.
- `Digest256`: exactly 64 lowercase ASCII hexadecimal characters. It validates
  a caller-supplied identity and does not hash content.
- `RecordBinding`: stable record ID, caller-supplied content `Digest256`,
  `u64` version, and optional exact predecessor record ID/digest/version. A
  successor never overwrites or reuses its predecessor identity. The digest
  domain is the externally canonical record payload excluding this binding, so
  it is not a self-referential hash; the crate validates and carries the bond.
- `ReviewPolicy`: its own `RecordBinding`, exact bytewise-sorted required role
  IDs, exact required assurance-gate IDs, exact expected evidence-method IDs,
  and role-corpus version. This policy is frozen independently before packet
  assembly.
- `FrozenSubject`: subject ID, producer ID, subject digest, context digest,
  review generation, and the exact review-policy ID/digest/version.
- `EvidenceState`: `Planned`, `Absent`, `Executed`, `Passed`, `Failed`,
  `Stale`, `Conflicted`, `Held`, `Rejected`, or `Superseded`.
- `EvidenceRecord`: `RecordBinding`, subject/context digests, method ID, and
  state. It contains no product value.
- `Severity`: `Critical`, `Major`, `Minor`, or `Editorial`.
- `FindingDisposition`: `Open`, `Remediated`, `Deferred`, `AcceptedRisk`, or
  `Rejected`.
- `Finding`: `RecordBinding`, frozen subject ID/digest/context/generation,
  policy digest, role, severity, affected-claim ID, evidence IDs, disposition,
  owner, destination, controlled closure-condition ID, independence flag, and
  retained dissent IDs. Closure content remains in the external controlled
  corpus and cannot enter this crate.
- `RoleDecision` and `AssuranceDecision`: their own `RecordBinding`, stable
  role/gate ID, independent reviewer ID, policy digest, frozen subject
  ID/digest/context/generation, and `Pass`, `Hold`, or `Reject` disposition.
- `ReviewDisposition`: `PassRecommended`, `Hold`, or `Reject`. It is a review
  result only and is never a fixed-point or authority state.
- `AcceptanceReceipt`: input-only external stage-governance record containing
  its own `RecordBinding`, exact accepted review-decision binding, stage-
  controller role ID, and governance-only acceptance posture. The evaluator
  can validate a supplied receipt bond but cannot create one.
- `PriorReviewSnapshot`: complete immutable prior decision binding and
  disposition, subject/context/policy bonds, external `AcceptanceReceipt` when
  the prior decision was accepted, and exact retained prior finding, defer,
  and dissent bindings. It is the sole history/successor input.
- `ReviewPacket`: its own `RecordBinding`, frozen subject, exact independently
  frozen `ReviewPolicy`, evidence, findings, role decisions, assurance
  decisions, dissent record bindings, and optional `PriorReviewSnapshot`.
  Required sets come only from the policy, not caller-selected packet lists.
- `BlockerCode`: exhaustive stable reasons including digest/context mismatch,
  self-approval, reviewer conflict, missing role, missing assurance, failed
  assurance, evidence-free pass, absent/failed/stale/conflicted evidence,
  incomplete finding/defer, open critical/major, false approval, duplicate ID,
  invalid bound, and prohibited input surface.
- `ReviewDecision`: its own caller-supplied prospective `RecordBinding`,
  `ReviewDisposition`, unchanged subject/context/policy digests, optional
  exact predecessor acceptance binding (without a supersession claim), and
  deterministically sorted blockers, finding IDs, and dissent bindings. The
  crate validates and carries external content digests; it does not generate
  or claim to cryptographically verify them.

The sole evaluator is pure with respect to the subject: it accepts immutable
borrowed input, produces a new decision, performs no I/O, reads no ambient
state or clock, and exposes no mutation callback. `PassRecommended` requires
exactly one current `Passed` evidence record for every expected method and no
other current method/state, exact digest/context/policy agreement, distinct
producer/reviewer identities, and exact equality between the independently
frozen policy sets and supplied role/assurance/evidence records,
zero failed gate, zero open evidence conflict, zero incomplete defer, and zero
unresolved critical or major finding. Minor/editorial findings remain visible
and require explicit disposition. Authority-shaped input is rejected rather
than converted into a decision.

Every non-passing evidence state blocks recommendation: `Planned`, `Absent`,
`Executed`, `Stale`, `Conflicted`, `Held`, or `Superseded` yields `Hold`;
`Failed` or `Rejected` yields `Reject`. Mixed states, duplicate records for one
method, and unexpected methods block before convergence.

## 5. Determinism and finite bounds

Constructors enforce these exact bounds before allocation-dependent work:

The same per-class maxima apply separately to the current packet and its one
optional immutable prior snapshot; deeper history is represented by digest
links and is not recursively loaded.

- at most 1,024 evidence rows, 1,024 findings, 128 required roles, 128 role
  decisions, 32 assurance gates, 32 assurance decisions, 1,024 dissent IDs,
  128 evidence references per finding, and 128 dissent references per finding;
- each identifier at most 128 bytes; there is no free-form text or payload
  field and controlled closure content is referenced only by `Identifier`;
- generation is `u64` and checked without increment inside review;
- every successor version must be strictly greater than its exact predecessor
  version; predecessor digest/ID substitution, broken chains, and in-place
  reuse reject before gate evaluation;
- no recursion, threads, async work, retry, random input, locale, wall clock,
  filesystem order, map/set iteration, parser, or unsafe code; and
- canonical output order is bytewise ascending by stable ID, with duplicate
  IDs rejected before convergence evaluation.

The evaluator uses bounded loops over caller-owned slices and owned result
vectors only. The accepted executable memory bound is the evidence runner's
enforced 1 GiB process-tree ceiling; no lower unmeasured heap claim is made.
Evidence commands also enforce 60 seconds wall time and 10 MiB combined
generated output per run.

## 6. Exact command bindings

`tools/review_gate.ps1` is a non-product successor verification runner. It
inherits the accepted `ws_policy_gate.ps1` fail-closed environment allowlist,
Windows Job Object process-tree memory enforcement, canonical JSON evidence,
and toolchain checks. Its SHA-256 is fixed at implementation review before any
evidence run. Each command is invoked from repository root as:

`pwsh -NoLogo -NoProfile -NonInteractive -File tools/review_gate.ps1 -Mode <MODE>`

| Identity | MODE | Exact internal command/assertion |
|---|---|---|
| `CMD-L0-FORMAT` | `L0Format` | `cargo +1.95.0 fmt --all -- --check` |
| `CMD-L0-CHECK` | `L0Check` | `cargo +1.95.0 check -p anchor-review --locked --offline --all-targets` |
| `CMD-L0-FOCUSED-TEST` | `L0FocusedTest` | `cargo +1.95.0 test -p anchor-review --locked --offline` |
| `CMD-L1-WORKSPACE-CHECK` | `L1WorkspaceCheck` | `cargo +1.95.0 check --workspace --locked --offline --all-targets` |
| `CMD-L1-LINT` | `L1Clippy` | `cargo +1.95.0 clippy --workspace --locked --offline --all-targets -- -D warnings` |
| `CMD-L1-TEST` | `L1Test` | `cargo +1.95.0 test --workspace --locked --offline` |
| `CMD-L1-DOC` | `L1Doc` | `cargo +1.95.0 doc --workspace --locked --offline --no-deps`, then `cargo +1.95.0 test -p anchor-review --doc --locked --offline` |
| `CMD-L1-STATIC` | `L1Static` | fail on unsafe/FFI, panic escapes, unwrap/expect/todo/unimplemented, recursion, I/O, ambient time/env, forbidden paths, or producer dependency on `anchor-review` |
| `CMD-L1-SUPPLY-CHAIN` | `L1SupplyChain` | Cargo metadata/lock assertion: one workspace package, zero external/transitive dependency, feature, build, proc-macro, native, registry, git, or path dependency |
| `CMD-L2-CONTRACT-MATRIX` | `L2Contract` | execute every required `IF-REV-001.v1` identity/digest/version/policy/acceptance-separation positive and failure partition below |
| `CMD-L2-PROPERTY` | `L2Property` | generated bounded cases for determinism, immutable replay, successor monotonicity, evidence-state preservation, exact set equality, and no favorable default |
| `CMD-L2-MODEL` | `L2Model` | exhaustive bounded review-disposition/successor cases, external-acceptance separation, append preservation, and deterministic permutation equality |
| `CMD-L2-ADVERSARIAL` | `L2Adversarial` | stale/mismatch, self-approval, conflict, missing-role/gate, false-pass, duplicate/oversize, erased-dissent and incomplete-defer attacks |
| `CMD-L2-NO-EMISSION` | `L2NoAuthority` | prove no I/O, HND/XREL/Taxlane/release symbol, product value, or authority-returning surface exists |

All modes must emit `review-gate-evidence.v1` JSON binding repository, WP,
mode, implementation/acceptance/WP/runner/toolchain/manifest/lock digests,
exact argv and sanitized environment, bounds, start/end, exit/result, captured
stream hashes, subject assertions, and negative-case results.

## 7. Required cases and acceptance gate

Positive cases: complete current packet; independently frozen applicability
policy; exact role/assurance/evidence-set equality; both applicable assurance gates
pass; explicit remediated/deferred minor finding; retained dissent; successor
recommendation with exact externally accepted prior snapshot; replay of prior
current state; append-
preserved prior finding/defer/dissent; deterministic input permutation;
immutable repeated evaluation; valid Identifier and Digest256 lower/upper
constructor boundaries.

Fail-closed cases: stale subject or context; evidence digest mismatch; zero
evidence; each planned/absent/executed/failed/stale/conflicted/held/rejected/
superseded state alone and mixed with passed evidence; duplicate/unexpected
evidence method; producer/reviewer
identity collision; missing or duplicate role; missing/failed assurance;
policy ID/digest/version mismatch; omitted/extra applicable role, gate, or
evidence method; context-only substitution in evidence, finding, role, or
assurance records;
record ID/content-digest/version/predecessor substitution; non-monotone or
broken successor; missing/mismatched acceptance receipt or controller bond
(external authenticity remains governance evidence outside this crate);
attempted caller assertion of accepted/superseded state (structurally absent);
incomplete finding; ownerless/destinationless/closureless defer; open critical
or major; false approval; duplicate identity; every cardinality/text limit plus
one; empty/oversize/non-ASCII/whitespace/control/illegal-character Identifier;
short/long/uppercase/non-hex Digest256; attempted payload insertion through
every identifier constructor; prior snapshot disposition/bond mismatch; erased,
omitted, or rewritten historical finding/defer/dissent; subject mutation attempt;
and any dependency/unsafe/I/O/producer-backedge insertion.

Exit requires all 14 command identities to pass at one implementation digest,
all evidence retained under `EVID-WP-REV-001`, independent Role review,
Methodology, Scope, Citation, Numeracy, privacy, rights, and maintainer lanes,
zero unresolved critical/major finding, and an exact acceptance pulse. Scaffold
evidence proves only this review substrate; it passes no producer and closes no
held pair. Rollback atomically reverts the exact implementation commit,
including crate, workspace member/default-member, Cargo.lock entry, and runner;
it retains all evidence and dissent and returns REV to absent without altering
the accepted empty `WP-WS-001` predecessor record.

Disposition: **exact WP candidate; independent acceptance required before
entry or implementation**.
