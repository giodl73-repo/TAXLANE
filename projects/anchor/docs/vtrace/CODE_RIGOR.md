# ANCHOR Code Rigor

## 1. Status and controlled inputs

Repo: ANCHOR

Assignment: `ASG-ANCHOR-CODE-RIGOR-001`

State: **review-ready high-assurance pre-code constraint baseline; not a fixed
point**.

Planned implementation language: Rust for the six fixed product boundaries.
No Rust workspace, crate, source file, manifest, toolchain version, dependency,
feature, schema, parser, generator, runtime, storage, transport, deployment,
fixture, or work package is selected, accepted, or created here.

| Controlled input | SHA-256 |
|---|---|
| `docs/vtrace/MISSION.md` | `f76c5faf633f87de39418df9f11bba549b2f21aa2776c4bc19193e4c3e42d47b` |
| `docs/vtrace/CONOPS.md` | `bdce63267f9e16ee9c75b2540b0fe4d5509c0f1c91629f446a8cbfa057e855e6` |
| `docs/vtrace/REQUIREMENTS.md` | `e7a603024cc7be77a9ffc69b31005d2f639b76b369b31d76cc6f17cb03e102ec` |
| `docs/vtrace/SPECIFICATION_BASELINE.md` | `ece73ddfa9fac1be3e4db4f04d21b49951afafcb192f32ca62875d7fa3215657` |
| `docs/vtrace/ARCHITECTURE.md` | `172f2294a52a1b052a6a9840b6a5f88e123e20be975bb29623e89251d0f44742` |
| `docs/vtrace/PACKAGE_BOUNDARIES.md` | `b84a89d3fede511023e144b0f5e19e81290cc515d807bcf13410cd373545739d` |
| `docs/vtrace/INTERFACES.md` | `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66` |
| `docs/vtrace/DESIGN.md` fixed point | `f694426540b01018abb14a18596003c02f8352b8a8a5521ba85fab5c13a30b99` |
| `pulse-07-design.md` fixed-point record | `0b3fdba4349d94efebbc1c584db261721b0edf8230fefd1819489cb35b95323b` |

## 2. Scope, exact aliases, and authority boundary

This artifact constrains any later implementation before code exists. It does
not authorize code or choose the deferred representation. It preserves every
DES decision, package direction, interface meaning, invariant, hold, owner,
concurrence, and external-authority boundary.

The following aliases are exact and add no member:

- `DES-ALL` = `{DES-001, DES-002, DES-003, DES-004, DES-005, DES-006,
  DES-007, DES-008, DES-009, DES-010, DES-011, DES-012, DES-013, DES-014,
  DES-015, DES-016, DES-017, DES-018}`.
- `PKG-PRODUCT` = `{PKG-CUST-001, PKG-DOM-001, PKG-ACC-001,
  PKG-PATH-001, PKG-REV-001, PKG-HND-001}`.
- `PKG-SUPPORT` = `{PKG-WS-001, PKG-DOC-001, PKG-TST-001, PKG-GEN-001}`.
- `PKG-ALL` = `PKG-PRODUCT` union `PKG-SUPPORT`, exactly 10 packages.
- `IF-ALL` = `{IF-SRC-001.v1, IF-PRIV-001.v1, IF-XREL-001.v1,
  IF-SCN-001.v1, IF-ADQ-001.v1, IF-SRV-001.v1, IF-EMP-001.v1,
  IF-PAY-001.v1, IF-ACC-001.v1, IF-ADP-001.v1, IF-DEL-001.v1,
  IF-REV-001.v1, IF-HND-001.v1}`.
- `IF-ACTIVE-NONCUST` = `{IF-SCN-001.v1, IF-ADQ-001.v1,
  IF-SRV-001.v1, IF-EMP-001.v1, IF-PAY-001.v1, IF-ACC-001.v1,
  IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}`.
- `HOLD-ALL` = `{TBD-PRIV-001, TBD-SRV-001, TBD-DIS-001, TBD-EMP-001,
  TBD-PAY-001, TBD-OPS-001, TBD-DST-001, TBD-ADQ-001, TBD-SCN-001,
  TBD-SRC-001, TBD-CND-001, TBD-ADP-001, TBD-OBS-001, TBD-HND-001,
  TBD-ACC-001}`.
- `INV-ALL` = `{INV-01, INV-02, INV-03, INV-04, INV-05, INV-06,
  INV-07, INV-08, INV-09, INV-10, INV-11, INV-12, INV-13, INV-14,
  INV-15, INV-16, INV-17, INV-18, INV-19, INV-20}`, the local references
  to the 20 DESIGN section 8 invariants defined in section 8 below.

Every numeric range in this artifact is inclusive. An exact alias may be used
only with the membership enumerated above; “all,” “applicable,” or “affected”
does not silently add an allocation.

The fixed package matrices remain deny-by-default. Taxlane remains external and
exclusive for admission, combination, allocation, rebalancing, and rate
testing or setting. No code-rigor rule closes a hold or grants policy, legal,
official-use, implementation, release, or external-action authority.

## 3. Normative coding constraints

Every constraint is mandatory for its exact scope. “Planned evidence” is not
executed evidence. A later implementation that lacks a required accepted bound,
test, review, or tool result remains ineligible; it does not receive a favorable
default.

| ID | Normative pre-code constraint | Failure disposition | Exception rule |
|---|---|---|---|
| `CR-001` | No implementation unit may be created outside an accepted, digest-bound work package that names its exact DES, package, interfaces, owners, holds, and verification obligations. | Block implementation. | Not waivable by CODE_RIGOR. |
| `CR-002` | A hand-authored Rust function or method has the VTRACE default soft cap of 60 logical lines and one reviewable semantic responsibility. A larger unit must be split before acceptance because this baseline accepts no waiver. | Block code-rigor acceptance. | No waiver accepted. |
| `CR-003` | Each conditional, match arm, state mutation, and early return must trace to one named contract rule, guard, posture, or failure reason. A unit that mixes semantic owners or whose control-flow paths cannot be exhaustively enumerated must be decomposed. | Hold the unit and its dependents. | No semantic-complexity waiver accepted. |
| `CR-004` | Every loop must have an input-derived finite bound, a monotone progress measure, and a tested exhaustion/failure path. Polling, implicit retry, and iteration whose bound depends on untrusted growth are prohibited. | Reject the control flow. | Bound value is deferred; absence of an accepted value blocks code. |
| `CR-005` | Recursion is prohibited unless a later review accepts a well-founded decrease proof, maximum depth, resource bound, and adversarial tests for the exact call graph. | Reject recursion by default. | No recursion exception is accepted now. |
| `CR-006` | Product paths must not hide termination or invalid states behind panic, abort, `unwrap`, `expect`, assertion-only input validation, `todo`, `unimplemented`, or claimed-unreachable behavior. Internal assertions supplement typed handling; they do not replace it. | Reject promotion and retain a safe typed failure. | Only an independently proved impossible internal state may be proposed later through the waiver process. |
| `CR-007` | `unsafe` Rust, foreign calls, unchecked conversions, or equivalent escape hatches are prohibited unless separately authorized upstream, minimized to an isolated boundary, and supported by a safety argument and targeted evidence. | Reject the proposed surface. | No unsafe authorization or waiver exists. |
| `CR-008` | Wildcard/default arms, implicit `Default`, zero fill, empty substitution, coercive conversion, and ambient fallback must not convert missing, unknown, stale, incompatible, held, rejected, null, or N/A meaning into a favorable value. | Reject the conversion. | Not waivable for semantic states. |
| `CR-009` | Artifact outcomes, interface failures, review decisions, invalidation reasons, and successor relations must be explicit typed concepts that preserve all six DESIGN postures and stale as an invalidation reason, not a seventh posture. Errors must retain safe reason, owner, affected identity/digest, and retry/successor eligibility without rejected content. | Hold or reject under the exact contract rule. | No lossy error or posture mapping accepted. |
| `CR-010` | G6 outcome evaluation must partition supplied-outcome cardinality before meaning: zero, the three exclusive singleton cases, and more than one. Exactly one reason/digest bond is emitted for each evaluation. | Apply the fixed held/rejected result; reject overlap or fallthrough. | Not waivable. |
| `CR-011` | Semantic identity, canonical ordering, equality, digest inputs, and supersession must be deterministic from explicit accepted inputs. Map/set iteration order, locale, wall clock, environment, random seed, thread schedule, filesystem order, or incidental encoding must not alter semantic output. | Hold nondeterministic output. | Representation and digest algorithm remain deferred. |
| `CR-012` | If parallelism or concurrency is later proposed, its merge order, cancellation, failure aggregation, and resource bounds must be deterministic and reproduce the sequential semantics. Shared mutable semantic state is prohibited. | Reject the concurrent path. | No concurrency mechanism is selected or accepted. |
| `CR-013` | Accepted artifacts are immutable. ACC-to-SCN and DEL-to-ADP feedback may create only separately identified monotone successors through custody. No same-invocation reverse edge, in-place mutation, retry edge, or rank decrease is permitted. | Reject the transition and preserve history. | Not waivable. |
| `CR-014` | Physical and logical dependencies must match the fixed deny-by-default matrices. Product code cannot depend on tests, fixtures, generated output, documents, dormant XREL, Taxlane backflow, or a package that would transfer semantic ownership. | Reject the dependency or reopen the fixed upstream artifact. | Convenience is not an exception. |
| `CR-015` | Only public aggregate or explicitly marked synthetic evidence may enter product logic. Every accepted value remains bound to source identity, version, vintage, cohort, scenario, horizon, unit, denominator, provenance, derivation, limitations, and applicable evidence/privacy posture. | Hold incomplete custody; reject unsafe input. | Person records and individual advice/eligibility are prohibited. |
| `CR-016` | Privacy checks must cover direct fields and composition, linkage, differencing, rare cells, changed joins, context, audience, and expiry. Failure logs or telemetry may retain only independently accepted minimum non-reconstructive metadata; no rejected values, joins, cells, recipes, or reconstructive digests. | Reject unsafe processing and invalidate bound dependents. | No diagnostic convenience waiver. |
| `CR-017` | Privacy, distribution, disability rights, notice, accommodation, appeals, hardship, and every non-waivable floor must be executable assertions at every applicable promotion boundary. Fiscal benefit, speed, majority vote, or passing unrelated tests cannot compensate for failure. | Reject unsafe/floor-failing promotion. | Assurance gates cannot be waived. |
| `CR-018` | Retirement and disability paths, adequacy facets, payment states, employer incidence, cohort distributions, pathway classes, parties, owners, and review voices must remain distinct. Shared control types may not acquire domain meaning. | Hold omission; reject semantic collapse or inference. | No co-location-based exception. |
| `CR-019` | Missing, `null`, reviewed `not_applicable`, `held`, `rejected`, `result`, and `superseded` must remain distinguishable. N/A requires contract permission, reason, owner, evidence, and independent review; missing never becomes zero. | Apply G6 and exact interface failure behavior. | Not waivable. |
| `CR-020` | Arithmetic must be checked and dimensionally explicit. Ledgers, units, price/time bases, cohorts, horizons, uncertainty, gross/net values, transfers, costs, overlap, residuals, depletion/exhaustion, and realization state remain separate until an accepted exact reconciliation. Rounding and conversion must be explicit and tested before use. | Hold incompatible/incomplete arithmetic; reject false netting, overflow, or silent conversion. | Numeric methods and tolerances remain held. |
| `CR-021` | Candidate and comparator logic must preserve complete alternative classes, valid null, non-comparable portions, evidence thresholds, non-goals, authority, ownership, overlap, and burden. A peer gap cannot become a target, mandate, savings, allocation, or rate. | Hold incomplete/non-comparable branches; reject authority conversion. | Not waivable. |
| `CR-022` | Every candidate/pathway/floor/null branch requires a typed delivery posture with owner, authority, capacity, dependencies, measures, milestones, observations, stops, rollback, transition, floors, and realization evidence before realization or handoff. | Retain research-hypothesis/held posture or reject unsafe branch. | No paper-savings exception. |
| `CR-023` | Review code is non-mutating and digest-bound. It must enforce independent ownership, conflict checks, required roles and assurance gates, complete findings/defer/dissent custody, and no self-approval or evidence-free pass. | Hold promotion. | Review independence is not waivable. |
| `CR-024` | XREL remains dormant with no producer, consumer, artifact, dependency, approval, or emission. HND emits no pack while `TBD-HND-001` is open, accepts no Taxlane backflow, and never represents external admission or state. | Reject activation/backflow; preserve deterministic no-emission/held HND posture. | Requires upstream reopening, not a waiver. |
| `CR-025` | Every hold in `HOLD-ALL` is a conjunctive typed gate over the exact forward/reverse closure. No placeholder, default, feature flag, fixture, or local configuration may close, bypass, narrow, or simulate acceptance of a hold. | Hold the exact affected DES branches. | Holds close only through their fixed acceptance process. |
| `CR-026` | Each of the 20 DESIGN invariants must have at least one runtime check, type/ownership proof, property/state test, static inspection, or independent review evidence at every applicable boundary; enforcement elsewhere must be traceable rather than assumed. | Block code-rigor acceptance for uncovered invariants. | No invariant may be declared irrelevant without upstream review. |
| `CR-027` | Property tests must cover determinism, round-trip semantic preservation, immutability, successor monotonicity, hold propagation, ledger conservation/separation, idempotent evaluation, and no favorable default over generated public-aggregate/synthetic cases. | Hold acceptance on any counterexample. | Planned; framework and case counts deferred. |
| `CR-028` | State-transition tests must exercise every permitted and forbidden transition, all six postures, stale invalidation, all five G6 partitions, terminality, no retry, monotone rank, and separately identified successor invocations. | Reject any overlap, fallthrough, mutation, or cycle. | Planned and unexecuted. |
| `CR-029` | Adversarial tests must cover privacy composition/linkage/differencing, rights and appeals bypass, path/facet collapse, stale/mismatched digest, arithmetic overflow/rounding/double count, burden shift, peer conversion, self-approval, generated-input inversion, XREL activation, HND emission, and Taxlane backflow. | Fail closed under the mapped hold/reject rule. | Planned and unexecuted. |
| `CR-030` | Every interface in `IF-ALL` requires positive, omission, malformed, unknown, stale, incompatible, unauthorized-consumer, round-trip, supersession, and failure-minimization cases where applicable. Exact producer/consumer and common/domain group boundaries must be asserted. | Reject incompatible or unauthorized use; hold missing required meaning. | Encoding and fixture form remain deferred. |
| `CR-031` | If a parser, decoder, serializer, schema boundary, or other untrusted-input recognizer is later accepted, every entry point requires bounded parsing, total error handling, truncation/oversize/malformed cases, differential or round-trip checks where meaningful, and fuzzing with only safe public-aggregate or synthetic corpora. | Reject parser acceptance without the full plan and clean evidence. | No parser or fuzz tool is selected now. |
| `CR-032` | Golden and regression evidence must bind exact semantic inputs, context, method/version, ordering, expected posture, reason, digest, and predecessor. A changed accepted input creates a reviewed successor expectation; snapshots cannot silently bless change. | Hold mismatch and require reviewed successor evidence. | No update-by-default behavior. |
| `CR-033` | Product packages must not condition semantic behavior on test-only code, fixture contents, documentation, generated files, environment-specific test hooks, or compilation modes. Tests consume public interfaces and may not become source of truth. | Reject the dependency or conditional behavior. | Not waivable. |
| `CR-034` | Generated output must be derivative, reproducible from an accepted source and generator identity, marked generated, content-addressed where later accepted, never hand edited, and never a product input. Generator selection requires a separate accepted boundary and tests. | Reject generated authority or hand edits. | No generator is accepted now. |
| `CR-035` | Any later Rust implementation must provide clean, reproducible planned evidence for compiler warnings, formatting, Clippy/linting, unit and integration tests, documentation build/tests, static analysis, and applicable target/build checks. Warning suppression requires the waiver record; no tool result exists yet. | Block code-rigor verification until clean or lawfully waived. | Toolchain versions, commands, and configuration remain deferred. |
| `CR-036` | Every proposed direct and transitive dependency, feature, build script, proc macro, native component, and tool must have purpose, owner, source, version policy, maintenance posture, minimal enabled surface, license compatibility, advisory/vulnerability audit, and reproducibility evidence before acceptance. | Reject unreviewed dependency surface. | No dependencies are selected; no blanket license or advisory waiver. |
| `CR-037` | Before implementation, each bounded operation must receive accepted input-size, collection-cardinality, iteration, memory, time, output-size, and failure/degradation budgets with an owner and evidence method. Exhaustion must fail deterministically without silent truncation or semantic loss. | Hold code while any applicable bound lacks an accepted value. | This artifact intentionally invents no performance or resource value. |
| `CR-038` | Exceptions require the complete waiver record in section 10 and independent approval before use. A waiver cannot alter DES/interface meaning, package direction, a hold, privacy/rights/floor protection, Taxlane authority, or release posture. | Treat an absent, incomplete, expired, or overbroad waiver as no waiver. | Waiver register currently contains zero accepted waivers. |
| `CR-039` | Every verification claim must distinguish planned, implemented, executed, passed, failed, held, and waived evidence; bind exact artifact/tool/configuration digests; retain failures and dissent; and forbid planned-as-executed claims. | Hold advancement and correct the evidence ledger. | Not waivable. |
| `CR-040` | Public and internal interfaces, safety invariants, units, ownership, failure behavior, and non-authority boundaries require reviewable documentation tied to the exact code and contract. Comments cannot create semantics absent from fixed artifacts. | Block acceptance for undocumented or contradictory behavior. | Documentation is evidence, never product authority. |

### 3.1 Exact state, guard, and finite-DAG obligations

The six and only six controlled postures are `result`, `null`,
`not_applicable`, `held`, `rejected`, and `superseded`. Stale is an
invalidation reason, not a posture. Unknown representations fail closed and
cannot be mapped to an existing favorable posture.

Every producer node evaluates exactly once, in this order:

1. `G1-custody`: exact source identity, digest, provenance, version, and
   privacy bonds; missing/unresolved holds and unsafe/mismatched rejects.
2. `G2-contract`: exact common and interface-specific groups, dimensions, and
   compatibility; the fixed interface failure rule determines held or rejected.
3. `G3-holds`: every member of the exact reverse DES-to-hold set must be closed
   by separately accepted evidence; any open hold holds.
4. `G4-authority`: exact owner, concurrence, privacy, rights, floor, and
   distribution gates; missing holds and unsafe/failed non-waivable gates reject.
5. `G5-review`: independent review bound to exact artifact/context with no
   unresolved critical/major finding; absent, stale-reason, conflicted, or
   unresolved review holds.
6. `G6-outcome`: cardinality first. Zero outcomes holds with
   `G6-OUTCOME-MISSING`; one recognized/contract-permitted outcome passes with
   `G6-OUTCOME-PERMITTED`; one recognized/contract-incompatible outcome rejects
   with `G6-OUTCOME-CONTRACT-INCOMPATIBLE`; one unrecognized outcome rejects
   with `G6-OUTCOME-UNRECOGNIZED`; more than one rejects before member
   classification with `G6-OUTCOME-MULTIPLE`. Each evaluation records one and
   only one reason bound to the exact evaluation digest.

The same-invocation DAG is exactly:

```text
S0 CUST(SRC + PRIV) -> S1 SCN
S1 SCN -> S2 ADQ
S1 SCN -> S2 SRV
S0 CUST -> S2 EMP
S2 SRV -> S3 PAY
S1 SCN + S2 EMP + S3 PAY -> S4 ACC
S2 ADQ + S2 SRV + S2 EMP + S3 PAY + S4 ACC -> S5 CND
S1 SCN + S2 ADQ + S2 SRV + S2 EMP + S3 PAY + S4 ACC + S5 CND -> S6 ADP
S2 ADQ + S2 SRV + S3 PAY + S4 ACC + S6 ADP -> S7 DEL
S4 ACC + S6 ADP + S7 DEL + SRC + PRIV + REV concurrences -> S8 HND
S8 HND -> external Taxlane consideration only after every fixed prerequisite
```

Every product node `Sx` is followed by a non-mutating `REV(Sx)` gate. Product
rank is `(v, x, 0)` and review rank is `(v, x, 1)`; every within-invocation edge
strictly increases `(x, gate)`. ACC or DEL feedback may create only a distinct
`INV-(k+1)@(v+1)` successor at `S0`. No same-invocation reverse edge, node
revisit, implicit retry, receipt backflow, or active XREL edge exists.

### 3.2 Exact waiver classes

| Class | Non-waivable content |
|---|---|
| `NW-AUTH` | Scope, stage authority, official use, Taxlane exclusivity, allocation/rate boundary, and release posture. |
| `NW-PRIV` | Public-aggregate boundary, person-data prohibition, composition/linkage safety, and minimum non-reconstructive failure custody. |
| `NW-RIGHTS` | Disability rights, notice, accommodation, appeals, distribution, hardship, and every non-waivable floor. |
| `NW-SEM` | DES meaning, six postures, stale meaning, G1–G6 order, G6 partition, interface groups, null/N/A/missing distinction, and accounting/category separation. |
| `NW-GRAPH` | Producer/consumer direction, package ownership, S0–S8 DAG, monotone successor rules, test/doc/generated isolation, XREL dormancy, and no Taxlane backflow. |
| `NW-HOLD` | Any member of `HOLD-ALL`, its paired `SPEC-UNK-*`, acceptance condition, or exact propagation closure. |
| `NW-EVID` | Evidence-state truth, digest binding, failure/dissent retention, review independence, and prohibition on planned-as-executed claims. |
| `W-REVIEW` | Only a reviewability/tooling exception not touching an `NW-*` class may be proposed through section 10; none is accepted. |

## 4. Authoritative CR-to-DES/package/interface evidence map

Each row is planned, not executed. Exact aliases are defined in section 2.
`N/A` means the constraint is governance-only and adds no package or interface
allocation.

| CR | Exact DES allocation | Exact package allocation | Exact interface allocation | Planned evidence class |
|---|---|---|---|---|
| `CR-001` | `DES-017`, `DES-018` | `PKG-WS-001`, `PKG-DOC-001` | `N/A` | Assignment/WP gate inspection and forbidden-code check |
| `CR-002` | `DES-017`, `DES-018` | `PKG-PRODUCT`, `PKG-TST-001` | `N/A` | Logical-line report and focused review |
| `CR-003` | `DES-ALL` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ALL` | Branch/guard trace and complexity review |
| `CR-004` | `DES-003`–`DES-016`, `DES-018` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ACTIVE-NONCUST` | Bound/progress inspection and exhaustion tests |
| `CR-005` | `DES-003`–`DES-016`, `DES-018` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ACTIVE-NONCUST` | Call-graph and termination-proof inspection |
| `CR-006` | `DES-ALL` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ALL` | Panic/escape scan plus invalid-state tests |
| `CR-007` | `DES-017`, `DES-018` | `PKG-PRODUCT`, `PKG-WS-001` | `IF-ALL` | Unsafe/foreign/unchecked surface scan |
| `CR-008` | `DES-001`–`DES-016`, `DES-018` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ALL` | Default/wildcard/fallback scan and negative tests |
| `CR-009` | `DES-001`–`DES-016` | `PKG-PRODUCT` | `IF-ALL` | Typed posture/error exhaustiveness and safe-error inspection |
| `CR-010` | `DES-016` | `PKG-CUST-001`, `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-REV-001`, `PKG-HND-001`, `PKG-TST-001` | `IF-ALL` | Five-part partition enumeration and reason/digest uniqueness tests |
| `CR-011` | `DES-001`, `DES-003`, `DES-004`, `DES-008`, `DES-010`, `DES-012`–`DES-016` | `PKG-PRODUCT`, `PKG-GEN-001`, `PKG-TST-001` | `IF-SRC-001.v1`, `IF-SCN-001.v1`, `IF-ADQ-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-DEL-001.v1`, `IF-REV-001.v1`, `IF-HND-001.v1` | Reproduction, ordering, digest, and golden-semantic tests |
| `CR-012` | `DES-003`–`DES-016`, `DES-018` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ACTIVE-NONCUST` | Sequential/parallel equivalence and schedule perturbation if later authorized |
| `CR-013` | `DES-001`, `DES-003`, `DES-008`, `DES-010`, `DES-012`–`DES-016` | `PKG-CUST-001`, `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-REV-001`, `PKG-HND-001` | `IF-SRC-001.v1`, `IF-SCN-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-DEL-001.v1`, `IF-REV-001.v1`, `IF-HND-001.v1` | DAG/rank/state and successor property tests |
| `CR-014` | `DES-017` | `PKG-ALL` | `IF-ALL` | Fixed dependency-matrix and forbidden-edge inspection |
| `CR-015` | `DES-001`–`DES-016` | `PKG-PRODUCT` | `IF-ALL` | Provenance completeness, aggregate-boundary, and omission tests |
| `CR-016` | `DES-001`, `DES-002`, `DES-006`, `DES-014`–`DES-016` | `PKG-CUST-001`, `PKG-DOM-001`, `PKG-REV-001`, `PKG-HND-001`, `PKG-TST-001` | `IF-SRC-001.v1`, `IF-PRIV-001.v1`, `IF-EMP-001.v1`, `IF-REV-001.v1`, `IF-HND-001.v1` | Privacy composition and safe-failure-metadata adversarial tests |
| `CR-017` | `DES-002`, `DES-004`, `DES-005`, `DES-007`, `DES-009`–`DES-011`, `DES-014`–`DES-016` | `PKG-CUST-001`, `PKG-DOM-001`, `PKG-PATH-001`, `PKG-REV-001`, `PKG-HND-001`, `PKG-TST-001` | `IF-PRIV-001.v1`, `IF-ADQ-001.v1`, `IF-SRV-001.v1`, `IF-PAY-001.v1`, `IF-ADP-001.v1`, `IF-DEL-001.v1`, `IF-REV-001.v1`, `IF-HND-001.v1` | Rights/floor/assurance bypass and non-compensation tests |
| `CR-018` | `DES-003`–`DES-011`, `DES-015`, `DES-016` | `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-HND-001`, `PKG-TST-001` | `IF-SCN-001.v1`, `IF-ADQ-001.v1`, `IF-SRV-001.v1`, `IF-EMP-001.v1`, `IF-PAY-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-DEL-001.v1`, `IF-HND-001.v1` | Path/facet/category conservation properties |
| `CR-019` | `DES-001`–`DES-016` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ALL` | Posture/null/N/A/missing exhaustive tests |
| `CR-020` | `DES-003`, `DES-004`, `DES-006`–`DES-012`, `DES-015`, `DES-016` | `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-HND-001`, `PKG-TST-001` | `IF-SCN-001.v1`, `IF-ADQ-001.v1`, `IF-EMP-001.v1`, `IF-PAY-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-DEL-001.v1`, `IF-HND-001.v1` | Checked-arithmetic, dimension, conservation, residual, and false-netting tests |
| `CR-021` | `DES-009`–`DES-011`, `DES-015`, `DES-016` | `PKG-PATH-001`, `PKG-HND-001`, `PKG-TST-001` | `IF-ADP-001.v1`, `IF-DEL-001.v1`, `IF-HND-001.v1` | Alternative completeness, non-comparability, burden, and authority tests |
| `CR-022` | `DES-009`–`DES-011`, `DES-013`, `DES-015`, `DES-016` | `PKG-PATH-001`, `PKG-HND-001`, `PKG-TST-001` | `IF-ADP-001.v1`, `IF-DEL-001.v1`, `IF-HND-001.v1` | Delivery completeness, stop/rollback, realization, and successor tests |
| `CR-023` | `DES-014`, `DES-016`, `DES-018` | `PKG-REV-001`, `PKG-TST-001`, `PKG-DOC-001` | `IF-REV-001.v1` | Independence, digest, conflict, finding/dissent, and self-approval tests |
| `CR-024` | `DES-002`, `DES-015`–`DES-017` | `PKG-CUST-001`, `PKG-HND-001`, `PKG-TST-001` | `IF-XREL-001.v1`, `IF-HND-001.v1` | Dormancy, no-emission, external-authority, and backflow tests |
| `CR-025` | `DES-001`–`DES-016` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ALL` | Hold matrix transpose, bypass, and exact-branch propagation properties |
| `CR-026` | `DES-001`–`DES-017` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ALL` | Invariant coverage report and enforcement inspection |
| `CR-027` | `DES-001`–`DES-016`, `DES-018` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ALL` | Property-test evidence set |
| `CR-028` | `DES-003`, `DES-007`–`DES-016`, `DES-018` | `PKG-CUST-001`, `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-REV-001`, `PKG-HND-001`, `PKG-TST-001` | `IF-SCN-001.v1`, `IF-PAY-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-DEL-001.v1`, `IF-REV-001.v1`, `IF-HND-001.v1` | Transition-table and model-based tests |
| `CR-029` | `DES-ALL` | `PKG-PRODUCT`, `PKG-TST-001`, `PKG-GEN-001`, `PKG-DOC-001` | `IF-ALL` | Adversarial cross-surface suite |
| `CR-030` | `DES-001`–`DES-016`, `DES-018` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ALL` | Per-interface contract and negative fixture matrix |
| `CR-031` | `DES-001`, `DES-002`, `DES-015`–`DES-018` | `PKG-CUST-001`, `PKG-HND-001`, `PKG-TST-001`, `PKG-GEN-001` | `IF-SRC-001.v1`, `IF-PRIV-001.v1`, `IF-XREL-001.v1`, `IF-HND-001.v1` | Parser plan, fuzz results, bounded-input and corpus review if applicable |
| `CR-032` | `DES-001`–`DES-016`, `DES-018` | `PKG-PRODUCT`, `PKG-TST-001`, `PKG-GEN-001` | `IF-ALL` | Golden/regression identity and successor review |
| `CR-033` | `DES-017`, `DES-018` | `PKG-ALL` | `IF-ALL` | Build/dependency-mode and test-isolation inspection |
| `CR-034` | `DES-016`–`DES-018` | `PKG-PRODUCT`, `PKG-GEN-001`, `PKG-DOC-001`, `PKG-TST-001` | `N/A` | Generator provenance, reproducibility, no-hand-edit, and reverse-dependency checks |
| `CR-035` | `DES-017`, `DES-018` | `PKG-WS-001`, `PKG-PRODUCT`, `PKG-TST-001` | `N/A` | Planned compiler/fmt/Clippy/test/doc/static outputs |
| `CR-036` | `DES-017`, `DES-018` | `PKG-WS-001`, `PKG-PRODUCT`, `PKG-TST-001`, `PKG-GEN-001` | `N/A` | Dependency, feature, license, advisory, and reproducibility review |
| `CR-037` | `DES-001`–`DES-016`, `DES-018` | `PKG-PRODUCT`, `PKG-TST-001` | `IF-ALL` | Accepted resource-bound register and boundary/exhaustion tests |
| `CR-038` | `DES-014`, `DES-017`, `DES-018` | `PKG-REV-001`, `PKG-DOC-001`, `PKG-TST-001`, `PKG-WS-001` | `IF-REV-001.v1` | Waiver-ledger completeness and expiry review |
| `CR-039` | `DES-014`, `DES-018` | `PKG-REV-001`, `PKG-DOC-001`, `PKG-TST-001` | `IF-REV-001.v1` | Evidence-state/digest ledger and false-claim tests |
| `CR-040` | `DES-ALL` | `PKG-ALL` | `IF-ALL` | Contract/documentation trace and contradiction review |

The table above and the completion table below are one authoritative matrix
split vertically on the unique `CR-*` key for readability. No row in either
table is optional.

Owner labels below are exact: `Maintainer` is the ANCHOR maintainer; `Review`
is the Role review steward; `Citation`, `Numeracy`, and `Scope` are the three
editorial roles; `Privacy` and `Rights` are the two assurance roles; `Actuary`,
`Disability`, `Operations`, `Employer`, `Adequacy`, `Finance`, and `Integrity`
are the seven parliament roles; `Methodology` is the methodology panel;
`Data`, `Delivery`, and `Handoff` are the fixed public-data, delivery, and
ANCHOR Taxlane-adapter semantic owners in DESIGN. Multiple labels mean required
concurrence, not shared semantic ownership.

`Fixed-DES-owner`, `Fixed-IF-owner`, and `Fixed-HOLD-owner` are exact frozen
lookups, not open groups: respectively they mean only the accountable owner and
concurrence cells for the DES IDs in that CR row in DESIGN section 4.5, the
owner/concurrence cells for the IF IDs in INTERFACES, and the owner cells for
the TBD IDs in REQUIREMENTS. No other role is added by those labels.

| CR | Exact invariant allocation | Exact hold allocation | Accountable owner / required concurrence | Planned verification | Expected result | Waiver class |
|---|---|---|---|---|---|---|
| `CR-001` | `INV-19`, `INV-20` | `HOLD-ALL` | Maintainer / Review, Scope | `CR-EVID-001`: assignment/WP and forbidden-code inspection | No code exists outside a later accepted exact WP; every hold remains open. | `NW-AUTH`, `NW-HOLD` |
| `CR-002` | `INV-02`, `INV-19` | `N/A` | Maintainer / Review | `CR-EVID-001`: logical-line report and focused review | Every hand-authored function/method is at or below 60 logical lines and has one responsibility. | `W-REVIEW`; none accepted |
| `CR-003` | `INV-02`, `INV-05`, `INV-19` | `HOLD-ALL` | Maintainer / Review, `Fixed-DES-owner` | `CR-EVID-001`: complete branch/guard trace | Every path maps to one fixed rule; no mixed owner or unenumerated path. | `NW-SEM`, `NW-HOLD` |
| `CR-004` | `INV-12`, `INV-13` | `TBD-SCN-001`, `TBD-ADP-001`, `TBD-OBS-001` | Maintainer / Review, Methodology | `CR-EVID-001`: loop-bound/progress and exhaustion tests | Every loop terminates at its accepted bound and fails deterministically on exhaustion. | `NW-SEM`; bound values not waivable |
| `CR-005` | `INV-12`, `INV-13` | `TBD-SCN-001`, `TBD-ADP-001`, `TBD-OBS-001` | Maintainer / Review, Methodology | `CR-EVID-001`: call graph, decrease proof, depth/resource tests | No recursion, unless a later exact proof and bounds are independently accepted. | `W-REVIEW`; none accepted |
| `CR-006` | `INV-06`, `INV-20` | `HOLD-ALL` | Maintainer / Review | `CR-EVID-002`: panic/escape scan and invalid-state tests | No product panic/abort/unwrap/expect/todo/unimplemented/unproved-unreachable path. | `NW-SEM`, `NW-HOLD` |
| `CR-007` | `INV-01`, `INV-19` | `TBD-PRIV-001` | Maintainer / Privacy, Scope | `CR-EVID-002`: unsafe/foreign/unchecked scan | Zero unauthorized unsafe, foreign, or unchecked surfaces. | `NW-PRIV`, `NW-AUTH` |
| `CR-008` | `INV-06`, `INV-20` | `HOLD-ALL` | Maintainer / Review, Methodology | `CR-EVID-002`: default/wildcard/fallback scan and negative tests | No missing/unknown/held meaning receives a favorable default. | `NW-SEM`, `NW-HOLD` |
| `CR-009` | `INV-02`, `INV-06` | `HOLD-ALL` | Review / Maintainer, Privacy, Rights | `CR-EVID-002`: typed posture/error exhaustiveness | Exactly six postures; stale remains an invalidation reason; safe errors preserve exact reason/digest. | `NW-SEM`, `NW-PRIV`, `NW-RIGHTS` |
| `CR-010` | `INV-06` | `HOLD-ALL` | Review / Maintainer, Methodology | `CR-EVID-002`: five-part G6 mechanical enumeration | Every finite supplied set selects exactly one G6 result/reason/digest branch. | `NW-SEM`, `NW-HOLD` |
| `CR-011` | `INV-02`, `INV-12`, `INV-13`, `INV-18` | `TBD-SCN-001`, `TBD-SRC-001`, `TBD-ADP-001`, `TBD-OBS-001`, `TBD-HND-001` | Data / Maintainer, Citation, Review | `CR-EVID-003`: repeated-order/digest/golden tests | Identical accepted semantic inputs reproduce identity, ordering, digest, and posture. | `NW-SEM`, `NW-EVID` |
| `CR-012` | `INV-02`, `INV-12`, `INV-13` | `TBD-SCN-001`, `TBD-ADP-001`, `TBD-OBS-001` | Maintainer / Review, Methodology | `CR-EVID-003`: sequential/concurrent equivalence if authorized | No concurrency exists, or every schedule reproduces sequential semantics and bounds. | `NW-SEM`; no concurrency waiver |
| `CR-013` | `INV-12`, `INV-13`, `INV-14` | `TBD-SCN-001`, `TBD-ADP-001`, `TBD-OBS-001`, `TBD-ACC-001` | Review / Maintainer, Data, Delivery | `CR-EVID-003`: DAG/rank/successor model tests | Every edge/rank increases; feedback creates only a distinct successor; no retry or cycle. | `NW-GRAPH`, `NW-SEM` |
| `CR-014` | `INV-17`, `INV-19` | `TBD-HND-001` | Maintainer / Review, Scope | `CR-EVID-003`: exact dependency-matrix inspection | Only fixed edges exist; tests/docs/generated/XREL/Taxlane never become product dependencies. | `NW-GRAPH`, `NW-AUTH` |
| `CR-015` | `INV-01`, `INV-02` | `TBD-PRIV-001`, `TBD-SRC-001` | Data / Citation, Privacy, Scope | `CR-EVID-004`: provenance/aggregate completeness and omission tests | Only complete public-aggregate or marked synthetic custody passes. | `NW-PRIV`, `NW-SEM`, `NW-HOLD` |
| `CR-016` | `INV-01`, `INV-03` | `TBD-PRIV-001` | Privacy / Data, Citation, Scope | `CR-EVID-004`: linkage/composition and safe-failure adversarial tests | Unsafe composition rejects; retained failure material is minimum and non-reconstructive. | `NW-PRIV` |
| `CR-017` | `INV-03`, `INV-04`, `INV-08` | `TBD-PRIV-001`, `TBD-DIS-001`, `TBD-DST-001`, `TBD-OPS-001` | Rights / Privacy, Disability, Operations, Review | `CR-EVID-004`: assurance/floor bypass and non-compensation tests | Every applicable assurance/floor passes independently or promotion rejects. | `NW-PRIV`, `NW-RIGHTS` |
| `CR-018` | `INV-02`, `INV-04`, `INV-05`, `INV-09` | `TBD-SRV-001`, `TBD-DIS-001`, `TBD-EMP-001`, `TBD-PAY-001`, `TBD-DST-001`, `TBD-ADQ-001` | Review / Disability, Operations, Employer, Adequacy, Integrity, Rights | `CR-EVID-004`: path/facet/category conservation properties | Every fixed path/facet/category and owner remains distinct with no inferred conversion. | `NW-SEM`, `NW-RIGHTS`, `NW-HOLD` |
| `CR-019` | `INV-06`, `INV-20` | `HOLD-ALL` | Review / Methodology, `Fixed-DES-owner` | `CR-EVID-004`: posture/null/N/A/missing exhaustive tests | Missing, null, reviewed N/A, held, rejected, result, and superseded never collapse. | `NW-SEM`, `NW-HOLD` |
| `CR-020` | `INV-07`, `INV-09` | `TBD-PAY-001`, `TBD-DST-001`, `TBD-SCN-001`, `TBD-ACC-001` | Finance / Actuary, Numeracy, Integrity, Rights | `CR-EVID-004`: checked arithmetic/dimension/conservation/false-netting tests | Overflow/conversion/netting fails closed; exact ledgers, dimensions, residuals, and history reconcile. | `NW-SEM`, `NW-RIGHTS`, `NW-HOLD` |
| `CR-021` | `INV-07`, `INV-10`, `INV-11` | `TBD-DST-001`, `TBD-CND-001`, `TBD-ADP-001`, `TBD-ACC-001` | Delivery / Adequacy, Finance, Rights, Review | `CR-EVID-004`: alternative/comparator/burden/authority tests | Complete bounded alternatives remain distinct; peer gaps grant no authority or savings. | `NW-AUTH`, `NW-SEM`, `NW-RIGHTS` |
| `CR-022` | `INV-07`, `INV-08`, `INV-11`, `INV-13` | `TBD-SRV-001`, `TBD-DIS-001`, `TBD-OPS-001`, `TBD-CND-001`, `TBD-ADP-001`, `TBD-OBS-001` | Delivery / Operations, Disability, Rights, Review | `CR-EVID-004`: delivery completeness/rollback/realization/successor tests | Incomplete delivery holds; unsafe/floor-failing or paper-realization branches reject. | `NW-RIGHTS`, `NW-SEM`, `NW-HOLD` |
| `CR-023` | `INV-03`, `INV-08`, `INV-14`, `INV-20` | `HOLD-ALL` | Review / Maintainer, Privacy, Rights | `CR-EVID-004`: independence/digest/conflict/finding/dissent tests | No mutation/self-approval/evidence-free pass; unresolved major/critical findings hold. | `NW-EVID`, `NW-PRIV`, `NW-RIGHTS` |
| `CR-024` | `INV-15`, `INV-16`, `INV-17` | `TBD-PRIV-001`, `TBD-HND-001`, `TBD-ACC-001` | Handoff / Privacy, Finance, Scope, Review | `CR-EVID-004`: dormancy/no-emission/backflow/authority tests | XREL has no flow; HND emits nothing while held and contains no Taxlane state. | `NW-AUTH`, `NW-GRAPH`, `NW-HOLD` |
| `CR-025` | `INV-20` | `HOLD-ALL` | Review / `Fixed-HOLD-owner`, Maintainer | `CR-EVID-004`: hold-pair/transpose/bypass/propagation properties | All 15 pairs remain open and block exactly their fixed closure; zero defaults close them. | `NW-HOLD`, `NW-EVID` |
| `CR-026` | `INV-ALL` | `HOLD-ALL` | Review / Maintainer, `Fixed-DES-owner` | `CR-EVID-005`: 20-row invariant coverage report | Every invariant has at least one effective, traced proof mechanism; none is assumed. | `NW-SEM`, `NW-HOLD`, `NW-EVID` |
| `CR-027` | `INV-01`, `INV-02`, `INV-05`, `INV-06`, `INV-09`, `INV-12`, `INV-13`, `INV-18`, `INV-20` | `HOLD-ALL` | Methodology / Review, `Fixed-DES-owner` | `CR-EVID-005`: property-test suite | All generated safe cases preserve determinism, separation, immutability, hold closure, and no defaults. | `NW-SEM`, `NW-HOLD`, `NW-EVID` |
| `CR-028` | `INV-06`, `INV-11`–`INV-17`, `INV-20` | `TBD-SCN-001`, `TBD-CND-001`, `TBD-ADP-001`, `TBD-OBS-001`, `TBD-HND-001`, `TBD-ACC-001` | Review / Methodology, Delivery, Handoff | `CR-EVID-005`: total transition/model-based suite | Every permitted/forbidden transition, G1–G6, G6 partition, terminal, rank, and successor case matches DESIGN. | `NW-SEM`, `NW-GRAPH` |
| `CR-029` | `INV-ALL` | `HOLD-ALL` | Review / Privacy, Rights, Numeracy, Scope, Methodology | `CR-EVID-005`: exact adversarial suite in CR-029 | Every named attack fails under its exact held/rejected/no-flow result without unsafe retention. | `NW-PRIV`, `NW-RIGHTS`, `NW-SEM`, `NW-GRAPH`, `NW-HOLD` |
| `CR-030` | `INV-01`–`INV-17`, `INV-20` | `HOLD-ALL` | Review / `Fixed-IF-owner` | `CR-EVID-005`: 13-interface positive/negative matrix | Each IF accepts only exact valid groups/consumers and fails missing, malformed, stale, incompatible, or unauthorized use exactly. | `NW-SEM`, `NW-PRIV`, `NW-RIGHTS`, `NW-HOLD` |
| `CR-031` | `INV-01`, `INV-02`, `INV-06`, `INV-15`–`INV-18`, `INV-20` | `TBD-PRIV-001`, `TBD-SRC-001`, `TBD-HND-001` | Data / Privacy, Handoff, Methodology, Review | `CR-EVID-006`: parser/fuzz plan and results only if a parser is authorized | No parser exists, or every accepted entry is bounded, total, fuzzed, and uses only safe corpora. | `NW-PRIV`, `NW-SEM`; no parser waiver |
| `CR-032` | `INV-02`, `INV-06`, `INV-12`–`INV-16`, `INV-18`, `INV-20` | `HOLD-ALL` | Review / Citation, `Fixed-DES-owner` | `CR-EVID-006`: golden/regression identity and successor review | Snapshot change never self-approves; exact predecessor and expected successor remain reproducible. | `NW-EVID`, `NW-HOLD` |
| `CR-033` | `INV-18`, `INV-19` | `N/A` | Maintainer / Review, Scope | `CR-EVID-006`: build/dependency-mode and isolation inspection | Product semantics are identical without tests/docs/generated inputs or test-only modes. | `NW-GRAPH` |
| `CR-034` | `INV-18`, `INV-19` | `TBD-PRIV-001`, `TBD-SRC-001` | Maintainer / Data, Citation, Privacy, Review | `CR-EVID-006`: provenance/regeneration/hand-edit/reverse-edge tests | Every generated artifact is reproducible derivative output and never product input. | `NW-GRAPH`, `NW-PRIV`, `NW-EVID` |
| `CR-035` | `INV-19`, `INV-20` | `HOLD-ALL` | Maintainer / Review | `CR-EVID-007`: compiler/fmt/Clippy/test/doc/static evidence | Every selected gate is clean and digest-bound; until tools exist, result remains planned/absent. | `W-REVIEW`; `NW-EVID`; none accepted |
| `CR-036` | `INV-01`, `INV-18`, `INV-19` | `TBD-PRIV-001` | Maintainer / Privacy, Scope, Review | `CR-EVID-008`: dependency/feature/license/advisory/reproducibility audit | Zero unreviewed dependency, feature, build/proc/native, license, or advisory risk enters. | `NW-PRIV`, `NW-GRAPH`; no blanket waiver |
| `CR-037` | `INV-01`, `INV-02`, `INV-04`, `INV-06`, `INV-09`, `INV-11`–`INV-16`, `INV-20` | `HOLD-ALL` | Maintainer / `Fixed-DES-owner`, Numeracy, Review | `CR-EVID-009`: accepted resource-bound register and exhaustion tests | Every operation has accepted finite budgets and deterministic exhaustion; absent values hold code. | `NW-SEM`, `NW-HOLD`; values not waivable |
| `CR-038` | `INV-03`, `INV-08`, `INV-10`, `INV-14`–`INV-20` | `HOLD-ALL` | Review / Maintainer, Privacy, Rights, Scope | `CR-EVID-010`: waiver completeness/expiry/non-waivable-class audit | Register has zero accepted waivers; invalid proposals confer no exception. | `NW-AUTH`, `NW-PRIV`, `NW-RIGHTS`, `NW-SEM`, `NW-GRAPH`, `NW-HOLD`, `NW-EVID`; `W-REVIEW` process only |
| `CR-039` | `INV-14`, `INV-20` | `HOLD-ALL` | Review / Citation, Maintainer | `CR-EVID-010`: evidence-state/digest and false-claim audit | Every claim has one truthful state/digest; planned evidence is never reported executed. | `NW-EVID`, `NW-HOLD` |
| `CR-040` | `INV-ALL` | `HOLD-ALL` | Maintainer / Review, Citation, Numeracy, Scope, Privacy, Rights | `CR-EVID-010`: exact contract/invariant documentation trace | Documentation matches fixed code semantics and non-authority; no comment invents behavior. | `NW-AUTH`, `NW-PRIV`, `NW-RIGHTS`, `NW-SEM`, `NW-GRAPH`, `NW-HOLD`, `NW-EVID` |

## 5. Complete DES coverage

This inverse index proves that every one of the 18 fixed decisions has named
rigor constraints. It does not narrow the authoritative per-CR allocations.

| DES | Exact controlling CR set (transpose of section 4) |
|---|---|
| `DES-001` | `{CR-003, CR-006, CR-008, CR-009, CR-011, CR-013, CR-015, CR-016, CR-019, CR-025, CR-026, CR-027, CR-029, CR-030, CR-031, CR-032, CR-037, CR-040}` |
| `DES-002` | `{CR-003, CR-006, CR-008, CR-009, CR-015, CR-016, CR-017, CR-019, CR-024, CR-025, CR-026, CR-027, CR-029, CR-030, CR-031, CR-032, CR-037, CR-040}` |
| `DES-003` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-011, CR-012, CR-013, CR-015, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-004` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-011, CR-012, CR-015, CR-017, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-005` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-012, CR-015, CR-017, CR-018, CR-019, CR-025, CR-026, CR-027, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-006` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-012, CR-015, CR-016, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-007` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-012, CR-015, CR-017, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-008` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-011, CR-012, CR-013, CR-015, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-009` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-012, CR-015, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-010` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-011, CR-012, CR-013, CR-015, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-011` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-012, CR-015, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-012` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-011, CR-012, CR-013, CR-015, CR-019, CR-020, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-013` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-011, CR-012, CR-013, CR-015, CR-019, CR-022, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `DES-014` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-011, CR-012, CR-013, CR-015, CR-016, CR-017, CR-019, CR-023, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-038, CR-039, CR-040}` |
| `DES-015` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-011, CR-012, CR-013, CR-015, CR-016, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-024, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-031, CR-032, CR-037, CR-040}` |
| `DES-016` | `{CR-003, CR-004, CR-005, CR-006, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-015, CR-016, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-023, CR-024, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-031, CR-032, CR-034, CR-037, CR-040}` |
| `DES-017` | `{CR-001, CR-002, CR-003, CR-006, CR-007, CR-014, CR-024, CR-026, CR-029, CR-031, CR-033, CR-034, CR-035, CR-036, CR-038, CR-040}` |
| `DES-018` | `{CR-001, CR-002, CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-012, CR-023, CR-027, CR-028, CR-029, CR-030, CR-031, CR-032, CR-033, CR-034, CR-035, CR-036, CR-037, CR-038, CR-039, CR-040}` |

## 6. Package ownership and dependency constraints

| Package | Rigor responsibility | Prohibited dependency or authority | Exact controlling CR set (transpose of section 4) |
|---|---|---|---|
| `PKG-CUST-001` | Custody, privacy, identity, immutable successor admission, and dormant XREL enforcement. | No person data, unsafe failure retention, active XREL, generated/test/doc semantic input, or Taxlane backflow. | `{CR-002, CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-016, CR-017, CR-019, CR-024, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-031, CR-032, CR-033, CR-034, CR-035, CR-036, CR-037, CR-040}` |
| `PKG-DOM-001` | Separate SCN, ADQ, SRV, EMP, and PAY semantics with no co-location inference. | No domain collapse, hidden shared owner, direct reverse feedback, or implicit arithmetic conversion. | `{CR-002, CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-016, CR-017, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-033, CR-034, CR-035, CR-036, CR-037, CR-040}` |
| `PKG-ACC-001` | Checked separated-ledger reconciliation, residuals, depletion/exhaustion, and ACC successor requests. | No false netting, unchecked arithmetic, silent unit conversion, or same-version ACC-to-SCN edge. | `{CR-002, CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-033, CR-034, CR-035, CR-036, CR-037, CR-040}` |
| `PKG-PATH-001` | Complete CND, separate ADP pathways, delivery posture, observation, and monotone successors. | No peer-to-target conversion, paper realization, missing delivery, or same-version DEL-to-ADP mutation. | `{CR-002, CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-033, CR-034, CR-035, CR-036, CR-037, CR-040}` |
| `PKG-REV-001` | Non-mutating independent review, findings, dissent, convergence, and evidence-state custody. | No domain mutation, self-approval, evidence-free pass, or semantic ownership transfer. | `{CR-002, CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-016, CR-017, CR-019, CR-023, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-033, CR-034, CR-035, CR-036, CR-037, CR-038, CR-039, CR-040}` |
| `PKG-HND-001` | Deterministic held/no-emission posture and future exact mapping custody only. | No pack while held, Taxlane state, admission inference, backflow, release, or unsafe rejection content. | `{CR-002, CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-016, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-024, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-031, CR-032, CR-033, CR-034, CR-035, CR-036, CR-037, CR-040}` |
| `PKG-WS-001` | Future membership and workspace-wide policy coordination only. | No product semantics, runtime edge, dependency invention, or implicit work-package authority. | `{CR-001, CR-007, CR-014, CR-033, CR-035, CR-036, CR-038, CR-040}` |
| `PKG-DOC-001` | Normative VTRACE, role, context, and pulse evidence. | Never a compiled/runtime semantic dependency or release authority. | `{CR-001, CR-014, CR-023, CR-029, CR-033, CR-034, CR-038, CR-039, CR-040}` |
| `PKG-TST-001` | Future independent consumer-side tests, properties, adversarial fixtures, and evidence capture. | Never a product dependency or source of domain truth; no sensitive/person fixture. | `{CR-002, CR-003, CR-004, CR-005, CR-006, CR-008, CR-010, CR-011, CR-012, CR-014, CR-016, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-023, CR-024, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-031, CR-032, CR-033, CR-034, CR-035, CR-036, CR-037, CR-038, CR-039, CR-040}` |
| `PKG-GEN-001` | Future derivative generated-output custody under accepted regeneration. | Never hand edited, authoritative input, independent owner, or product dependency. | `{CR-011, CR-014, CR-029, CR-031, CR-032, CR-033, CR-034, CR-036, CR-040}` |

## 7. Per-interface rigor matrix

| Interface | Required implementation assertions and planned negative evidence | Exact controlling CR set (transpose of section 4) |
|---|---|---|
| `IF-SRC-001.v1` | Exact custody/provenance completeness, immutable version/digest, stale invalidation, safe rejection metadata, unknown/malformed/unauthorized-consumer cases. | `{CR-003, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-013, CR-014, CR-015, CR-016, CR-019, CR-025, CR-026, CR-027, CR-029, CR-030, CR-031, CR-032, CR-033, CR-037, CR-040}` |
| `IF-PRIV-001.v1` | Exact context/digest/join/cohort/audience/expiry gate, direct and compositional adversarial cases, no domain value, no favorable stale/missing mapping. | `{CR-003, CR-006, CR-007, CR-008, CR-009, CR-010, CR-014, CR-015, CR-016, CR-017, CR-019, CR-025, CR-026, CR-027, CR-029, CR-030, CR-031, CR-032, CR-033, CR-037, CR-040}` |
| `IF-XREL-001.v1` | Compile/dependency/runtime no-flow inspection; every attempted producer, consumer, artifact, approval, or emission rejects. | `{CR-003, CR-006, CR-007, CR-008, CR-009, CR-010, CR-014, CR-015, CR-019, CR-024, CR-025, CR-026, CR-027, CR-029, CR-030, CR-031, CR-032, CR-033, CR-037, CR-040}` |
| `IF-SCN-001.v1` | Versioned rule/scenario identity, explicit method/basis/horizon, deterministic reproduction, unsupported/incompatible basis hold, successor-only feedback. | `{CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-033, CR-037, CR-040}` |
| `IF-ADQ-001.v1` | Six facets remain complete and distinct; omission holds, inference/composite rejects, null and reviewed N/A are separate. | `{CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-014, CR-015, CR-017, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-029, CR-030, CR-032, CR-033, CR-037, CR-040}` |
| `IF-SRV-001.v1` | Retirement/disability paths, stages, owners, waits, drop-offs, dimensions, notice/accommodation/appeal/floors; missing holds and unsafe floor failure rejects. | `{CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-012, CR-014, CR-015, CR-017, CR-018, CR-019, CR-025, CR-026, CR-027, CR-029, CR-030, CR-032, CR-033, CR-037, CR-040}` |
| `IF-EMP-001.v1` | Aggregate-only incidence, partition conservation, no linkage, explicit burden shifts, incomplete reconciliation hold. | `{CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-012, CR-014, CR-015, CR-016, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-029, CR-030, CR-032, CR-033, CR-037, CR-040}` |
| `IF-PAY-001.v1` | Distinct integrity/realization states, checked quantity bridge, hardship/rights, recovery, no double count or false savings. | `{CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-012, CR-014, CR-015, CR-017, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-033, CR-037, CR-040}` |
| `IF-ACC-001.v1` | Stock/flow and separated ledgers, dimensions, residuals, depletion/exhaustion, no false netting, only custody-mediated SCN successor. | `{CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-018, CR-019, CR-020, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-033, CR-037, CR-040}` |
| `IF-ADP-001.v1` | Six non-additive pathways, comparator/non-comparable portions, lifecycle history, no peer conversion, only separately identified successors. | `{CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-033, CR-037, CR-040}` |
| `IF-DEL-001.v1` | Complete owner/authority/capacity/dependency/measure/floor/stop/rollback/transition/realization posture, observation trace, only custody-mediated ADP successor. | `{CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-033, CR-037, CR-040}` |
| `IF-REV-001.v1` | Frozen exact-digest independent review, conflict and assurance checks, immutable finding/defer/dissent history, no self-approval or mutation. | `{CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-016, CR-017, CR-019, CR-023, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-033, CR-037, CR-038, CR-039, CR-040}` |
| `IF-HND-001.v1` | Current deterministic no-emission/held result, future mapping round-trip and golden semantics only after hold closure, category/provenance/floor/overlap preservation, external Taxlane authority and no backflow. | `{CR-003, CR-004, CR-005, CR-006, CR-007, CR-008, CR-009, CR-010, CR-011, CR-012, CR-013, CR-014, CR-015, CR-016, CR-017, CR-018, CR-019, CR-020, CR-021, CR-022, CR-024, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-031, CR-032, CR-033, CR-037, CR-040}` |

## 8. Twenty-invariant proof obligations

`INV-01` through `INV-20` below are local references to DESIGN section 8 in
the same order; they do not rename or change the fixed invariants.

| Invariant | Fixed meaning | Minimum planned proof obligations | Exact controlling CR set (transpose of section 4) |
|---|---|---|---|
| `INV-01` | Public aggregate only; no person/advice path. | Aggregate-boundary property and adversarial linkage cases. | `{CR-007, CR-015, CR-016, CR-026, CR-027, CR-029, CR-030, CR-031, CR-036, CR-037, CR-040}` |
| `INV-02` | Required common groups; domain groups stay domain-owned. | Interface group completeness and ownership inspection. | `{CR-002, CR-003, CR-009, CR-011, CR-012, CR-015, CR-018, CR-026, CR-027, CR-029, CR-030, CR-031, CR-032, CR-037, CR-040}` |
| `INV-03` | Privacy and rights/appeals assurance non-waivable. | Independent-gate bypass cases. | `{CR-016, CR-017, CR-023, CR-026, CR-029, CR-030, CR-038, CR-040}` |
| `INV-04` | All adequacy/solvency/service/rights/distribution constraints simultaneous. | Non-compensation and cross-constraint properties. | `{CR-017, CR-018, CR-026, CR-029, CR-030, CR-037, CR-040}` |
| `INV-05` | Retirement/disability paths remain distinct. | Path conservation and collapse rejection. | `{CR-003, CR-018, CR-026, CR-027, CR-029, CR-030, CR-040}` |
| `INV-06` | Missing is not zero; null and reviewed N/A first-class. | Posture and G6 exhaustiveness. | `{CR-006, CR-008, CR-009, CR-010, CR-019, CR-026, CR-027, CR-028, CR-029, CR-030, CR-031, CR-032, CR-037, CR-040}` |
| `INV-07` | Denial/abandonment/burden shift is not savings. | Burden and false-savings adversarial cases. | `{CR-020, CR-021, CR-022, CR-026, CR-029, CR-030, CR-040}` |
| `INV-08` | Floors cannot trade for fiscal/delivery/majority benefit. | Non-compensation properties. | `{CR-017, CR-022, CR-023, CR-026, CR-029, CR-030, CR-038, CR-040}` |
| `INV-09` | Ledgers/classes/parties/cohorts/horizons/overlap stay separate until accepted reconciliation. | Dimensional and conservation properties. | `{CR-018, CR-020, CR-026, CR-027, CR-029, CR-030, CR-037, CR-040}` |
| `INV-10` | Peer gap grants no target/mandate/savings/allocation/rate. | Comparator authority-rejection cases. | `{CR-021, CR-026, CR-029, CR-030, CR-038, CR-040}` |
| `INV-11` | Complete candidate plus delivery posture before testing/realization. | Omitted-boundary and shortcut cases. | `{CR-021, CR-022, CR-026, CR-028, CR-029, CR-030, CR-037, CR-040}` |
| `INV-12` | ACC `n` reaches only SCN successor `n+1` through custody. | DAG/rank and same-version rejection properties. | `{CR-004, CR-005, CR-011, CR-012, CR-013, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `INV-13` | DEL `n` reaches only ADP successor `n+1` through custody. | DAG/rank and mutation rejection properties. | `{CR-004, CR-005, CR-011, CR-012, CR-013, CR-022, CR-026, CR-027, CR-028, CR-029, CR-030, CR-032, CR-037, CR-040}` |
| `INV-14` | REV is non-mutating and cannot self-approve/create authority. | Mutation, conflict, and self-approval cases. | `{CR-013, CR-023, CR-026, CR-028, CR-029, CR-030, CR-032, CR-037, CR-038, CR-039, CR-040}` |
| `INV-15` | HND emits no pack while hold open. | Exact no-emission assertion. | `{CR-024, CR-026, CR-028, CR-029, CR-030, CR-031, CR-032, CR-037, CR-038, CR-040}` |
| `INV-16` | HND implies no Taxlane or release authority. | Backflow and authority-claim rejection. | `{CR-024, CR-026, CR-028, CR-029, CR-030, CR-031, CR-032, CR-037, CR-038, CR-040}` |
| `INV-17` | XREL remains no-flow. | Forbidden-edge inspection and activation cases. | `{CR-014, CR-024, CR-026, CR-028, CR-029, CR-030, CR-031, CR-038, CR-040}` |
| `INV-18` | Generated output derivative, reproducible, never hand edited. | Provenance, regeneration, hand-edit, and reverse-dependency checks. | `{CR-011, CR-026, CR-027, CR-029, CR-031, CR-032, CR-033, CR-034, CR-036, CR-038, CR-040}` |
| `INV-19` | Product does not depend on tests/fixtures/generated/docs. | Dependency-graph/build-mode inspection. | `{CR-001, CR-002, CR-003, CR-007, CR-014, CR-026, CR-029, CR-033, CR-034, CR-035, CR-036, CR-038, CR-040}` |
| `INV-20` | Unknowns remain open until separately accepted. | Hold ledger and false-closure tests. | `{CR-001, CR-006, CR-008, CR-019, CR-023, CR-025, CR-026, CR-027, CR-028, CR-029, CR-030, CR-031, CR-032, CR-035, CR-037, CR-038, CR-039, CR-040}` |

## 9. Controlled holds preserved

No value, method, threshold, schema, or acceptance is supplied below.

| Exact TBD / specification pair | Code-rigor effect | Planned evidence before any affected code could pass |
|---|---|---|
| `TBD-PRIV-001` / `SPEC-UNK-PRIV-001` | Keep exact privacy admission/composition branches held; prohibit person/linkage defaults. | Accepted privacy rules plus direct/compositional adversarial evidence. |
| `TBD-SRV-001` / `SPEC-UNK-SRV-001` | Keep service definitions/measures, downstream delivery, accounting, and handoff held. | Accepted service semantics and path-conservation evidence. |
| `TBD-DIS-001` / `SPEC-UNK-DIS-001` | Keep disability path/rights meaning held. | Accepted taxonomy, access/rights/floor evidence, and assurance pass. |
| `TBD-EMP-001` / `SPEC-UNK-EMP-001` | Keep employer/labor incidence meaning held. | Accepted aggregate partitions, measures, and no-linkage/burden evidence. |
| `TBD-PAY-001` / `SPEC-UNK-PAY-001` | Keep integrity-to-realization bridge held. | Accepted states, checked bridge, hardship/rights and false-savings evidence. |
| `TBD-OPS-001` / `SPEC-UNK-OPS-001` | Keep degraded/restoration, delivery, and operational criteria held. | Accepted degraded/restoration and readiness/capacity/rollback evidence. |
| `TBD-DST-001` / `SPEC-UNK-DST-001` | Keep distribution and cohort-incidence treatment held. | Accepted distribution/tail/burden methods and stakeholder assurance. |
| `TBD-ADQ-001` / `SPEC-UNK-ADQ-001` | Keep adequacy facet meaning held. | Accepted six-facet definitions, denominators, horizons, null/N/A evidence. |
| `TBD-SCN-001` / `SPEC-UNK-SCN-001` | Keep scenario methods and reproduction basis held. | Accepted scenario/method/version and deterministic reproduction evidence. |
| `TBD-SRC-001` / `SPEC-UNK-SRC-001` | Keep baseline/source selection and reproduction branch held. | Accepted custody/source/baseline rules and provenance evidence. |
| `TBD-CND-001` / `SPEC-UNK-CND-001` | Keep candidate evidence threshold and promotion held. | Accepted complete alternative/boundary/threshold and negative evidence. |
| `TBD-ADP-001` / `SPEC-UNK-ADP-001` | Keep comparator and adaptive-pathway method held. | Accepted comparator/pathway/lifecycle rules and non-comparability evidence. |
| `TBD-OBS-001` / `SPEC-UNK-OBS-001` | Keep observation cadence/reopen/trigger behavior held. | Accepted observation, trigger, successor, stop/rollback evidence. |
| `TBD-HND-001` / `SPEC-UNK-HND-001` | Enforce deterministic no-emission/held posture. | Future joint mapping acceptance and round-trip/golden/adversarial evidence; Taxlane admission remains external. |
| `TBD-ACC-001` / `SPEC-UNK-ACC-001` | Keep accounting schema, dimensions, reconciliation, residual, and thresholds held. | Accepted accounting semantics and checked conservation/false-netting evidence. |

## 10. Exceptions and waivers

A waiver record must contain every field below before review. A proposal is not
an accepted waiver.

| Field | Required content |
|---|---|
| Waiver identity | Stable unique ID and status: proposed, accepted, rejected, expired, or superseded. |
| Constraint and scope | Exact `CR-*`, code/artifact identity and digest, DES, package, interface, and affected invariant/hold. |
| Rationale | Why compliant decomposition is impossible and why the exception is necessary. |
| Risk and blast radius | Safety, privacy, rights, accounting, determinism, dependency, resource, and downstream effects. |
| Compensating controls | Exact planned/implemented/executed evidence and why it is at least as strong. |
| Authority and concurrence | Accountable owner, maintainer, independent reviewer, affected semantic owners, editorial roles, and both assurance roles where applicable. |
| Time boundary | Decision date, expiry, revisit trigger, successor/migration plan, and invalidation conditions. |
| Evidence bond | Exact code, toolchain, dependency, configuration, test, result, and review digests. |

Accepted waivers: **none**.

No waiver may close a member of `HOLD-ALL`, introduce person data, weaken
privacy/rights/floors, change contract meaning, widen a consumer, reverse a
dependency, activate XREL, emit HND while held, infer Taxlane state, authorize
release, or substitute for an upstream change.

## 11. Planned verification and tool posture

All entries are required evidence destinations for later authorized work. None
is implemented or executed.

| Evidence ID | Constraint coverage | Planned evidence | Current result |
|---|---|---|---|
| `CR-EVID-001` | `CR-001`–`CR-005` | Work-package/trace gate, 60-line report, branch map, loop bounds, recursion proof scan | planned; absent |
| `CR-EVID-002` | `CR-006`–`CR-010` | Panic/unsafe/default scan, typed error/posture tests, mechanical G6 partition proof | planned; absent |
| `CR-EVID-003` | `CR-011`–`CR-014` | Reproduction, ordering, concurrency-if-used, DAG/rank/successor, dependency-graph evidence | planned; absent |
| `CR-EVID-004` | `CR-015`–`CR-025` | Provenance/privacy/rights/path/accounting/candidate/delivery/review/handoff/hold suites | planned; absent |
| `CR-EVID-005` | `CR-026`–`CR-030` | Invariant coverage, property/state/adversarial/interface matrices | planned; absent |
| `CR-EVID-006` | `CR-031`–`CR-034` | Parser/fuzz-if-applicable, golden/regression, test isolation, generated-output evidence | planned; absent |
| `CR-EVID-007` | `CR-035` | Clean compiler-warning, formatter, Clippy/lint, test, documentation, static-analysis, and applicable target/build evidence | planned; tools/configuration absent |
| `CR-EVID-008` | `CR-036` | Direct/transitive dependency, feature, build/proc/native surface, license, advisory, maintenance, and reproducibility audit | planned; no dependency set exists |
| `CR-EVID-009` | `CR-037` | Accepted resource-bound register plus boundary, exhaustion, and degradation evidence | planned; values intentionally absent |
| `CR-EVID-010` | `CR-038`–`CR-040` | Waiver ledger, evidence-state/digest audit, interface/invariant documentation trace | planned; no waivers and no code evidence |

The later Rust gate must treat compiler warnings, formatting drift, Clippy/lint
findings, test failures, documentation failures, static-analysis findings,
dependency/advisory/license failures, missing bounds, and expired waivers as
blocking until remediated or lawfully resolved. This statement selects no
toolchain version, exact command, lint set, audit product, threshold, or
dependency.

## 12. Role synthesis and review routing

This author synthesis incorporates the one role manifest and all 19 substantive
role files without treating a reviewer as a semantic consumer.

| Review group | Required code-rigor challenge |
|---|---|
| Retirement-System Actuary; Public Finance & Solvency Steward | Scenario reproduction, uncertainty, horizons, checked accounting, residuals, depletion/exhaustion, false netting, and peer non-authority. |
| Disability Policy & Access; Benefits Operations; Payment Integrity & Due Process | Separate service paths, notice/accommodation/appeals, burden, accuracy, hardship, degraded restoration, delivery, and no denial-as-savings. |
| Labor & Employer Economist; Aging & Adequacy Advocate | Aggregate incidence, no linkage, six adequacy facets, cohort/tail effects, caregiving/longevity, and no burden shift. |
| Citation Auditor; Numeracy Checker; Scope Keeper | Provenance/digest custody, dimensions/arithmetic, deterministic evidence, aggregate/non-official boundary, and no planned-as-executed claim. |
| Privacy & Identity Minimization assurance | Direct/compositional privacy, safe failure metadata, parser/fuzz corpus safety, logging/telemetry minimization, and no person path. |
| Distribution, Disability Rights & Appeals assurance | Non-waivable floors, distribution/tails, accommodations, notice, contestability, transition/rollback, and waiver prohibition. |
| Six stakeholder lenses | Retiree, disabled claimant, worker/caregiver, employer/payroll, frontline worker, and future beneficiary/taxpayer harms in properties and adversarial cases. |
| Methodology panel | Falsifiability, state/branch totality, determinism, null/N/A integrity, bounded iteration, reproduction, and no hidden method. |
| Role review steward and maintainer | Exact CR/DES/package/interface trace, independence, findings/dissent, waiver/evidence ledger, dependency/toolchain/resource gate, and stage authority. |

Both assurance roles must independently pass every applicable safety-sensitive
promotion. Majority agreement, delivery urgency, economic benefit, a clean tool
run, or a waiver cannot replace either assurance gate.

## 13. Review readiness and disposition

This baseline defines 40 normative constraints, an exact CR-to-DES/package/
interface evidence map, inverse coverage for all 18 DES decisions, rules for all
10 packages and 13 interfaces, proof obligations for all 20 invariants, and
unchanged rigor effects for all 15 holds. It accepts zero waivers.

Disposition: **review-ready author baseline; not a fixed point**. Every evidence
item is planned, absent, and unexecuted. Independent digest-bound code-rigor,
parliament, stakeholder, editorial, methodology, and both assurance reviews are
required before any fixed-point decision.

No Cargo/Rust/code/schema/API/dependency/toolchain/runtime/storage/transport/
deployment/generator/fixture/work-package implementation, Taxlane action,
official action, allocation, rebalance, rate change, or public release is
authorized or created.
