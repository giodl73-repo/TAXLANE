# Pulse 07 — DESIGN repo-local fixed-point decision

Date: 2026-07-28
Assignment: `ASG-ANCHOR-DESIGN-001`
Writer lease: exclusive DESIGN author

| Controlled artifact | SHA-256 |
|---|---|
| Fixed `MISSION.md` | `f76c5faf633f87de39418df9f11bba549b2f21aa2776c4bc19193e4c3e42d47b` |
| Fixed `CONOPS.md` | `bdce63267f9e16ee9c75b2540b0fe4d5509c0f1c91629f446a8cbfa057e855e6` |
| Fixed `REQUIREMENTS.md` | `e7a603024cc7be77a9ffc69b31005d2f639b76b369b31d76cc6f17cb03e102ec` |
| Fixed `SPECIFICATION_BASELINE.md` | `ece73ddfa9fac1be3e4db4f04d21b49951afafcb192f32ca62875d7fa3215657` |
| Fixed `ARCHITECTURE.md` | `172f2294a52a1b052a6a9840b6a5f88e123e20be975bb29623e89251d0f44742` |
| Fixed `PACKAGE_BOUNDARIES.md` | `b84a89d3fede511023e144b0f5e19e81290cc515d807bcf13410cd373545739d` |
| Fixed `INTERFACES.md` | `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66` |
| Frozen pre-remediation `DESIGN.md` input | `3f4b734b9a0957a8b8d09cee348cdf90d8cf65b7ce659bf2533bad3e74611635` |
| Remediation-001 `DESIGN.md` input | `0975e5511cd60b8bcf84e18beb3d9716af31f5f95894c7c72f07a261ab0e2866` |
| Remediation-002 `DESIGN.md` input | `840c724373396d0db88a93fca6acdd520a801734275fabd2941a80b0d16ae721` |
| Remediation-003 `DESIGN.md` output | `f694426540b01018abb14a18596003c02f8352b8a8a5521ba85fab5c13a30b99` |

## Objective

Translate the complete fixed left-side chain through INTERFACES into a
review-ready encoding-neutral conceptual design, without selecting or creating
an implementation representation, policy value, package change, work package,
runtime, Taxlane action, or release.

## Inputs read

- ANCHOR `AGENTS.md`, `README.md`, `PRODUCT_PLAN.md`, `CLAUDE.md`, and
  `.roles/ROLE.md`;
- the complete fixed VTRACE chain from MISSION through INTERFACES and Pulses
  01 through 06;
- all 19 substantive role records plus the role manifest;
- VTRACE DESIGN adoption template, canonical design reference, staged process,
  specificity guidance, and a mature applied-system DESIGN example; and
- the Infrastructure 2.0 common-pattern reading copy.

All fixed input digests matched before authoring. No prior controlled artifact
was edited.

## Output summary

- Remediated `docs/vtrace/DESIGN.md` with 18 controlled conceptual decisions.
- Allocated every one of the 67 fixed requirements and 34 fixed functional
  specifications, plus all 12 nonfunctional constraints.
- Allocated all 12 logical components, all 10 physical boundaries, and all 13
  fixed interfaces without adding a producer, consumer, package, dependency,
  or public surface.
- Added an authoritative 18-row per-DES matrix with exact REQ, SPEC, NF, hold,
  ARC, PKG, IF, owner/concurrence, verification, and intentional N/A cells;
  removed every open-ended normative allocation qualifier.
- Preserved all 15 `SPEC-UNK-*` / `TBD-*` pairs as exact open, non-defaulted,
  conjunctive holds; regenerated the exhaustive direct/transitive hold-to-DES
  closure from exact IF consumers and a matching reverse DES-to-hold index.
- Defined deterministic semantic procedures for custody/privacy, scenario,
  adequacy, separate retirement/disability service paths, employer incidence,
  payment integrity, accounting, candidates, adaptive pathways, delivery,
  review, and held handoff.
- Preserved exactly six controlled interface postures; stale remains an
  invalidation reason, not a seventh posture.
- Defined a finite conceptual invocation DAG, ordered one-pass guards,
  terminal state outcomes, monotone version/rank, no retry edges, and separate
  successor invocation identities for ACC and DEL feedback.
- Made `G6-outcome` exhaustive, disjoint, and deterministic by partitioning
  supplied-outcome cardinality first. Zero holds; a singleton is then divided
  into recognized/permitted pass, recognized/contract-incompatible reject, or
  unrecognized reject; more than one rejects before member classification.
  Every branch records one exclusive reason identity and exact evaluation
  digest bond.
- Kept privacy, cohort distribution, disability rights, appeals, and all
  applicable floors non-waivable and non-compensable by fiscal benefit,
  delivery speed, or majority agreement.
- Preserved ACC version `n` reconciliation feedback only through custody to
  SCN successor `n+1`, and DEL version `n` observation feedback only through
  custody to ADP successor `n+1`.
- Kept XREL dormant, HND deterministic no-emission while `TBD-HND-001` is
  open, and Taxlane external and exclusive for admission, combination,
  allocation, rebalance, and rate testing/setting.
- Corrected and audited HND to use ANCHOR posture exclusively; no foreign lane
  terminology remains.
- Defined invariants, state transitions, edge cases, rejected alternatives,
  migration/rollout posture, and future code-rigor hooks without choosing a
  representation or implementation mechanism.
- Added an 18-row per-DES planned-verification table with explicit expected
  results, accepted approach, and mapped rejected alternatives.
- Synthesized the complete role/harm matrix without transferring semantic
  ownership or turning reviewers into interface consumers; retained exactly
  20 role records: one manifest plus 19 substantive files.

## Remediation-001 finding dispositions

| Finding | Author disposition in successor DESIGN |
|---|---|
| M01 — decision allocation was not exact per DES | Added the normative 18-row control matrix covering exact REQ/SPEC/NF/hold/ARC/PKG/IF/ownership/verification fields and intentional N/A; family tables are audit views only and no open-ended qualifier remains. |
| M02 — hold propagation was incomplete | Regenerated all 15 direct/transitive hold closures through exact IF consumers and CND, stopped at Taxlane, treated successor feedback as a new invocation, and added the exhaustive reverse index for all 18 DES decisions. |
| M03 — conceptual flow/state model was not total and finite | Added the finite S0–S8 DAG, mandatory review sidecars, six ordered guards including cardinality-first exhaustive/disjoint `G6-outcome` with one exclusive reason/digest bond per branch, terminal six-posture outcomes, monotone rank/version, no retry, and separately identified successor invocation rules. |
| M04 — foreign BASTION posture appeared in HND | Replaced it with ANCHOR, audited HND inputs/gates/determinism/no-emission/external authority, and confirmed zero foreign references. |
| M05 — verification and alternative dispositions were not per DES | Added one planned verification/expected-result/accepted-approach/rejected-ALT row for every DES and stable IDs for all 12 rejected alternatives. |

These were bounded author remediations. Independent digest-bound convergence
and finding closure are recorded below.

## Author validation performed

| Check | Result |
|---|---|
| Seven fixed input digests | Exact match |
| Design decision inventory | 18 unique `DES-*` rows |
| Authoritative per-DES matrix | 18 expected; 18 present; every required control column populated or intentionally N/A |
| Requirement allocation | 67 expected; 67 allocated; zero missing |
| Functional specification allocation | 34 expected; 34 allocated; zero missing |
| Nonfunctional allocation | 12 expected; 12 allocated; zero missing |
| Unknown preservation | 15 expected; 15 exact `SPEC-UNK-*` / `TBD-*` pairs present; zero missing or closed |
| Forward/reverse hold closure | 15 forward rows and 18 reverse DES rows; exact transitive IF/CND closure; no retry/backflow traversal |
| Logical component allocation | 12 expected; 12 present; fixed package placement retained |
| Physical boundary allocation | 10 expected; 10 present; no added edge or package |
| Interface allocation | 13 expected; 13 present; no added interface or consumer |
| Role incorporation | 20 expected; one manifest plus 19 substantive role records; complete fixed harm matrix inherited |
| State model | Six fixed postures; stale reason fail-closed; G6 partitions zero, the three exclusive singleton cases, and multiple before meaning inspection, with one exclusive reason/digest bond per result |
| Finite execution model | S0–S8 DAG; six ordered guards; terminal outcomes; monotone rank/version; separately identified successor invocations |
| Feedback order | ACC→custody→SCN successor and DEL→custody→ADP successor only; no same-version reverse mutation |
| Safety and authority | Privacy/rights/floors non-waivable; paths distinct; XREL dormant; HND no-emission; Taxlane exclusive |
| HND terminology audit | ANCHOR only; zero foreign BASTION references |
| Per-DES verification/alternatives | 18 expected; 18 present; explicit expected results and accepted/rejected mappings; all unexecuted |
| Representation boundary | No type, API, schema, encoding, serialization, path, CLI, storage, dependency, runtime, deployment, algorithm, threshold, or policy value selected |
| Planned evidence | Edge cases and code-rigor hooks are conceptual and unexecuted |
| Whitespace | Zero trailing-whitespace lines; no diff-check errors |
| Assigned-file scope | Only `DESIGN.md` and this Pulse 07 authored under the lease |

These are author-side structural and semantic inspections, not independent
review or executed verification evidence.

## Independent convergence and fixed-point decision

Both independent reviews evaluated the exact remediation-003 `DESIGN.md`
digest without changing the artifact.

| Independent review | Frozen target | Result |
|---|---|---|
| Convergence review 1 | `f694426540b01018abb14a18596003c02f8352b8a8a5521ba85fab5c13a30b99` | Zero findings; the exact allocation, hold transpose, finite state/flow model, ANCHOR-only HND posture, and per-DES verification/alternative mappings converged. |
| Convergence review 2 | `f694426540b01018abb14a18596003c02f8352b8a8a5521ba85fab5c13a30b99` | Zero findings; the cardinality-first G6 partition is exhaustive, mutually exclusive, deterministic, and aligned across guards, edge cases, and `DES-016` verification. |

Decision: **`pass_with_risk`; repo-local DESIGN fixed point** for the exact
digest above. The risk is explicit rather than closed: all 15 inherited holds
remain open and conjunctive, and every named fixture, verification case, and
code-rigor proof remains planned and unexecuted. No finding closure supplies a
held method, threshold, value, schema, implementation, or evidence result.

`CODE_RIGOR.md` is the next eligible VTRACE artifact only under a new explicit
assignment. This decision itself authorizes no implementation, work package,
Taxlane action or admission, public release, or other external action.

## Limitations and held posture

- `DESIGN.md` has a **repo-local `pass_with_risk` fixed point only for the exact
  digest above**. Any content change invalidates this digest-bound decision and
  requires new review.
- All 15 inherited holds remain open and promotion-gating. No privacy method,
  service measure, disability taxonomy, employer measure, payment bridge,
  operational rule, distribution method, adequacy definition, scenario method,
  baseline/tolerance, candidate threshold, comparator, observation cadence,
  handoff mapping, accounting schema, threshold, or value was chosen.
- No Rust/Cargo/package/workspace change, type, trait, function, module,
  schema, encoding, serialization, file/path, config, CLI, transport, database,
  storage, dependency, runtime, deployment, corpus, fixture implementation,
  test, generator, implementation, or release artifact exists or is authorized.
- No LaneEvidencePack is emitted. Taxlane state, admission, combination,
  allocation, rebalancing, rates, and official use remain external.
- No verification plan, code-rigor artifact, work package, implementation,
  repository action, commit, push, integration, official action, or public
  action is authorized or claimed.

## Disposition

Disposition: **repo-local `pass_with_risk` DESIGN fixed point** for
`docs/vtrace/DESIGN.md` SHA-256
`f694426540b01018abb14a18596003c02f8352b8a8a5521ba85fab5c13a30b99`.

The two independent digest-bound reviews returned zero findings. Residual risk
remains carried by all 15 open holds and all planned, unexecuted evidence.
`CODE_RIGOR.md` may begin only through a new explicit assignment. This fixed
point creates no implementation, work-package, Taxlane, release, official-use,
or external-action authority.
