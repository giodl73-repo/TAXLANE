# Pulse 06 — interface-control fixed-point decision

Date: 2026-07-28
Assignment: `ASG-ANCHOR-INTERFACES-001`
Writer lease: exclusive INTERFACES author
Fixed package-boundary input SHA-256:
`b84a89d3fede511023e144b0f5e19e81290cc515d807bcf13410cd373545739d`
Fixed architecture input SHA-256:
`172f2294a52a1b052a6a9840b6a5f88e123e20be975bb29623e89251d0f44742`
Frozen pre-remediation interface input SHA-256:
`e74e6ab86e57c860f851e4c6902bbd045a5e093c26f0e9b47b554eafaf6e133b`
Remediation-001 interface output SHA-256:
`d45032e5117faae8e2aca404fa2ffa4ab7b5441aefecfd7624522ebed977aef6`
Remediation-002 interface output SHA-256:
`a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66`

## Objective

Refine the 13 fixed logical interfaces into a review-ready,
encoding-neutral semantic control baseline without selecting an API, schema,
transport, storage system, implementation, test harness, or release action.

## Inputs read

- ANCHOR governance and planning context, the complete role-record set, and
  the preceding VTRACE artifacts and wave pulses;
- digest-verified fixed `ARCHITECTURE.md` and `PACKAGE_BOUNDARIES.md`;
- VTRACE interface-adoption guidance, staged-execution guidance, process,
  specificity map, and the VTRACE reference interface baseline; and
- the Infrastructure 2.0 common-pattern reading copy.

## Output summary

- Remediated `docs/vtrace/INTERFACES.md` as a review-ready successor author
  baseline for exactly the 13 fixed `IF-*` identifiers.
- Preserved each fixed logical producer, physical custodian, authorized
  consumer set, and custody-mediated `n` to `n+1` feedback route.
- Defined an encoding-neutral, non-domain semantic envelope for identity,
  digest, custody, context, posture, concurrence, review, and supersession;
  made every applicable required group mandatory for every active interface,
  with exact conditional predicates and an explicit dormant-XREL exception.
- Defined common `result`, `null`, reviewed `not_applicable`, `held`,
  `rejected`, and `superseded` meanings without choosing concrete types.
- Defined stale consistently as an invalidation reason/condition, never a
  seventh posture: attempted use becomes held/rejected and an accepted prior
  version becomes superseded, with the stale reason retained fail-closed.
- Specified required, conditional, and prohibited semantic payload groups;
  identity, state, failure, invalidation, ownership, concurrence, harm, and
  compatibility controls for every interface.
- Preserved all 15 open `SPEC-UNK-*` / `TBD-*` pairs as non-defaulted,
  promotion-gating controls and recorded their interface propagation.
- Kept privacy and review as posture gates rather than value shortcuts,
  retained distinct retirement and disability semantics, and prohibited
  person-level or reconstructive content.
- Enumerated every exact PRIV logical consumer, including HND where privacy is
  applicable, without analytic shorthand or reviewer-to-consumer widening.
- Restored required source, service-path, employer/handoff, accounting,
  comparator, candidate, and delivery semantic groups without choosing any
  held method or value.
- Kept `IF-XREL-001.v1` dormant with no active producer, consumer, or
  emission; kept `IF-HND-001.v1` no-emission while `TBD-HND-001` is open; and
  kept Taxlane admission entirely external.
- Added a per-interface planned fixture matrix covering the fixed positive,
  negative, stale, bypass, N/A/null, reviewer/concurrence, reconciliation,
  double-count, lifecycle, and semantic round-trip branches; every fixture is
  unexecuted and states fail-closed expected flow.
- Defined encoding-neutral HND determinism: identical accepted semantic
  inputs, mapping, and interface version yield identical semantic artifact
  identity, semantic digest, and posture, with no byte-level claim.
- Made the role navigation table expressly non-exhaustive and normatively
  incorporated the complete fixed ARCHITECTURE owner, concurrence,
  candidate/promotion, harm, and reviewer matrix without making reviewers
  consumers.
- Deferred Rust signatures and types, schemas, serialization, transport,
  storage, CLI, algorithms, thresholds, runtime, deployment, and the future
  LaneEvidencePack mapping.

## Remediation-001 dispositions

| Finding | Author disposition in successor baseline |
|---|---|
| M1 — common-envelope obligation and conditional predicates | Made all applicable required groups conjunctively mandatory for every active interface; defined exact predicates for predecessor/successor, expiry/re-review, and safe failure metadata; exempted only dormant XREL. |
| M2 — PRIV consumer ambiguity | Replaced shorthand with the exact 11-component logical consumer set and explicitly retained the HND privacy gate without turning reviewers into consumers. |
| M3 — omitted required semantic groups | Restored the cited SRC, SRV, EMP, ACC, ADP, and DEL groups while preserving every applicable TBD and selecting no value. |
| M4 — incomplete verification branches | Replaced every per-interface fixture summary with an explicit branch/case/expected-result matrix and added cross-interface reconciliation, double-count, role, and concurrence failures. |
| M5 — HND determinism | Required deterministic semantic identity/digest/posture for identical accepted semantic inputs, mapping, and version; planned semantic golden/regeneration equivalence without byte claims. |
| m1 — role-table exhaustiveness ambiguity | Made the role table a non-exhaustive index and normatively incorporated the complete fixed ARCHITECTURE owner, concurrence, candidate/promotion, harm, and reviewer matrix. |

These are bounded author remediations, not independent finding closure.

## Remediation-002 disposition

| Finding | Author disposition in successor baseline |
|---|---|
| n1 — stale used as a controlled posture | Preserved the six-state table unchanged; declared stale an invalidation reason only; changed common-envelope, source/privacy, review, HND, and fixture language so resulting posture is `held`, `rejected`, or, after successor acceptance, `superseded`, with the stale reason retained and downstream flow blocked. |

This is a bounded author remediation, not independent finding closure.

## Digest-bound review, remediation, and convergence sequence

Every decision below is bound to the exact interface digest named in its row.
Any change to `INTERFACES.md` makes the final reviews and this fixed-point
decision stale.

| Stage | Bound interface digest | Decision and evidence posture |
|---|---|---|
| Initial author baseline | `e74e6ab86e57c860f851e4c6902bbd045a5e093c26f0e9b47b554eafaf6e133b` | Review-ready only. Independent review raised M1–M5 and m1 covering common-envelope obligation, exact PRIV consumers, omitted semantic groups, verification coverage, HND determinism, and role/harm-matrix incorporation. |
| Remediation 001 | `d45032e5117faae8e2aca404fa2ffa4ab7b5441aefecfd7624522ebed977aef6` | Author addressed M1–M5 and m1 without changing the 13-interface set, 15 holds, fixed producers/consumers, or representation boundary. |
| Focused independent review | `d45032e5117faae8e2aca404fa2ffa4ab7b5441aefecfd7624522ebed977aef6` | Accepted closure of M1–M5 and m1; found one minor n1 because stale was used once as though it were a controlled posture. No critical or major finding remained. |
| Remediation 002 | `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66` | Author preserved the six-state table and made stale only an invalidation reason producing held/rejected/superseded fail-closed results. |
| Final focused convergence review A | `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66` | Zero current critical, major, or minor findings; n1 closed; all earlier M1–M5 and m1 closures retained. Eligible for `pass_with_risk`. |
| Final focused convergence review B | `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66` | Independently confirmed zero current findings, exact protected sets, six-posture consistency, prior closures, and fixed-point eligibility. |
| Repo-local decision | `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66` | `pass_with_risk` INTERFACES fixed point for this exact digest; all 15 inherited holds and all planned fixtures remain open/unexecuted. |

Current interface findings: **zero critical; zero major; zero minor**. The two
final convergence decisions establish digest-bound acceptance; they do not
execute a fixture, close an inherited hold, select a representation, or
authorize downstream work.

## Author validation performed

| Check | Result |
|---|---|
| Fixed package-boundary input digest | Exact match |
| Fixed architecture input digest | Exact match |
| Controlled interface inventory | 13 expected; 13 present; exact fixed identifier set |
| Detailed interface controls | 13 expected; 13 present; one for every inventory identifier |
| Logical producer/custodian/consumer posture | Inspected against fixed architecture and package registry; no added producer, consumer, or physical grant |
| Specification basis | Every interface inventory row names its controlled specification basis |
| Unknown preservation | 15 expected; 15 unique `SPEC-UNK-*` / `TBD-*` pairs present |
| Role routing | 20 exact role paths: one manifest plus 19 substantive role files |
| Planned fixture matrices | 13 expected; 13 present; all expressly unexecuted |
| Controlled postures | Exactly six: `result`, `null`, `not_applicable`, `held`, `rejected`, and `superseded`; stale remains an invalidation reason only |
| Common-envelope obligation | Every active interface receives every applicable required group; conditional predicates exact; XREL dormant exception explicit |
| PRIV consumer set | 11 exact logical consumers enumerated; HND explicit; no reviewer/role widening |
| Restored required semantic groups | SRC, SRV, EMP, ACC, ADP, and DEL review finding groups present; no held value selected |
| Fixed verification branches | SCN, ADQ, SRV, ACC, ADP, DEL, HND, and cross-interface reconciliation/double-count branches explicit with expected hold/reject/no-flow |
| HND determinism | Semantic input/mapping/version equality requires semantic identity/digest/posture equality; byte encoding deferred |
| Role/harm incorporation | Navigation table non-exhaustive; complete fixed ARCH harm/candidate/promotion matrix normative; reviewers are not consumers |
| Six-state and stale-reason consistency | Six-state table unchanged; no fixture or control uses stale as a posture; stale reason produces held/rejected/superseded fail-closed result |
| Privacy and review controls | Sidecar posture gates; no domain-value or release shortcut |
| Retirement/disability separation | Preserved across service, payment, delivery, review, and harm controls |
| Dormant and handoff posture | XREL dormant; HND no-emission while held; no inferred Taxlane state |
| Whitespace | Zero trailing-whitespace lines |
| Assigned-file scope | Only `INTERFACES.md` and this Pulse 06 authored under this lease |

These are author-side structural and semantic inspection results. They are
not independent review, executed verification, acceptance, or convergence.

## Limitations and held posture

- `INTERFACES.md` is a digest-bound **`pass_with_risk` fixed point** only for
  `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66`.
  Any content change invalidates the reviews and reopens this decision.
- All 15 inherited unknown controls remain open, non-defaulted, and
  promotion-gating. No method, threshold, taxonomy, measure, cadence,
  fallback, mapping, or value was selected.
- No Rust type, trait, function, module, crate, Cargo change, JSON or other
  schema, serialization, file format, database, storage, CLI, transport,
  protocol, service, dependency, runtime, deployment, or release mechanism
  exists or is authorized by this baseline.
- Every named fixture is a planned semantic review case and is unexecuted. No
  fixture file, test harness, generator, command, or observed evidence exists.
- `IF-XREL-001.v1` remains dormant and has no active producer, consumer,
  artifact, outbound edge, approval, or emission.
- `TBD-HND-001` remains open, so ANCHOR emits no LaneEvidencePack. Taxlane
  remains external and retains exclusive admission, combination, allocation,
  rebalancing, and rate authority.
- No representation, DESIGN work, verification execution, work package,
  implementation, repository action, Taxlane action, official use, release, or
  public action is authorized or claimed. `DESIGN.md` is the next eligible
  staged deliverable only under a new explicit assignment.

## Disposition

Decision: **`pass_with_risk` INTERFACES fixed point reached** for
`docs/vtrace/INTERFACES.md` SHA-256
`a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66`,
with zero current findings, exactly 13 controlled interfaces, 15 inherited
open holds, 20 role records, 13 unexecuted planned fixture matrices, and six
controlled postures.

`DESIGN.md` is next eligible only under a new explicit assignment. This
decision does not create or authorize a representation, schema, API,
verification execution, work package, implementation, Taxlane admission or
rate action, release, commit, push, remote mutation, integration, or public
action.
