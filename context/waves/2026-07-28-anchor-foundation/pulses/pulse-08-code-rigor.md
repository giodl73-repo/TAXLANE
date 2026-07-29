# Pulse 08 — CODE_RIGOR repo-local fixed-point decision

Date: 2026-07-28

Assignment: `ASG-ANCHOR-CODE-RIGOR-001`

Writer lease: exclusive `CODE_RIGOR.md` and Pulse 08 author

## Objective

Translate the fixed ANCHOR DESIGN into reviewable high-assurance Rust pre-code
constraints without creating code, Cargo state, a work package, a dependency,
an encoding/schema, a method value, a runtime choice, or downstream authority.

## Controlled inputs and output

| Controlled artifact | SHA-256 |
|---|---|
| Fixed `MISSION.md` | `f76c5faf633f87de39418df9f11bba549b2f21aa2776c4bc19193e4c3e42d47b` |
| Fixed `CONOPS.md` | `bdce63267f9e16ee9c75b2540b0fe4d5509c0f1c91629f446a8cbfa057e855e6` |
| Fixed `REQUIREMENTS.md` | `e7a603024cc7be77a9ffc69b31005d2f639b76b369b31d76cc6f17cb03e102ec` |
| Fixed `SPECIFICATION_BASELINE.md` | `ece73ddfa9fac1be3e4db4f04d21b49951afafcb192f32ca62875d7fa3215657` |
| Fixed `ARCHITECTURE.md` | `172f2294a52a1b052a6a9840b6a5f88e123e20be975bb29623e89251d0f44742` |
| Fixed `PACKAGE_BOUNDARIES.md` | `b84a89d3fede511023e144b0f5e19e81290cc515d807bcf13410cd373545739d` |
| Fixed `INTERFACES.md` | `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66` |
| Fixed-point `DESIGN.md` | `f694426540b01018abb14a18596003c02f8352b8a8a5521ba85fab5c13a30b99` |
| DESIGN fixed-point record `pulse-07-design.md` | `0b3fdba4349d94efebbc1c584db261721b0edf8230fefd1819489cb35b95323b` |
| Author `CODE_RIGOR.md` output | `82c2b2afb4c2756a1fef2d81ae1546469336fab507d2724b0db51cf4bd9e1811` |

All controlled input digests matched before authoring. No fixed artifact was
changed.

## Author result

`docs/vtrace/CODE_RIGOR.md` now defines:

- 40 normative high-assurance constraints, each with exact DES, package,
  interface, invariant, hold, owner/concurrence, planned verification,
  expected result, and waiver-class allocation;
- exact forward allocation and mechanically equal reverse indexes for all 18
  DES decisions, 10 packages, 13 interfaces, and 20 DESIGN invariants;
- the exact six postures, ordered `G1` through `G6`, exhaustive five-way
  cardinality-first G6 partition, `S0` through `S8` DAG, product/review rank,
  monotone successor invocation, and no same-invocation retry/cycle rules;
- the VTRACE default 60-logical-line review trigger, one semantic
  responsibility per unit, total branch tracing, bounded iteration, and
  recursion prohibited absent a later accepted termination/depth/resource
  proof;
- fail-closed prohibitions for hidden panic/abort/unwrap/expect/todo/
  unimplemented/unproved-unreachable paths, unauthorized `unsafe` or foreign
  surfaces, wildcard/default semantic conversion, and ambient nondeterminism;
- explicit typed posture/error, deterministic ordering/identity/digest,
  immutable history, checked accounting, privacy/provenance, rights/floor,
  path/facet/category, delivery, independent review, dormant XREL, held HND,
  and exact hold-propagation obligations;
- planned property, state-transition, adversarial, per-interface, regression,
  parser/fuzz-if-later-applicable, generated-output, static/tooling,
  dependency/license/advisory, and resource-bound evidence destinations;
- clean future compiler-warning, formatting, Clippy/lint, test,
  documentation, static-analysis, dependency, license, and advisory posture as
  required but entirely planned and unexecuted;
- performance/resource-bound fields that must receive accepted values before
  implementation, without inventing any bound here;
- seven explicit non-waivable classes, a complete proposed-waiver schema, and
  zero accepted waivers; and
- all 15 exact `TBD-*` / `SPEC-UNK-*` pairs open with their inherited
  acceptance conditions and code-rigor effects unchanged.

## Author validation

| Check | Result |
|---|---|
| Controlled input digests | 9 expected; 9 exact matches |
| Normative CR inventory | 40 expected; `CR-001` through `CR-040`; 40 unique |
| Authoritative allocation halves | 40 DES/PKG/IF rows and 40 invariant/hold/owner/verification/expected/waiver rows; unique CR key equality |
| DES forward/reverse equality | 18 reverse rows; zero transpose mismatches |
| Package forward/reverse equality | 10 reverse rows; zero transpose mismatches |
| Interface forward/reverse equality | 13 reverse rows; zero transpose mismatches |
| Invariant forward/reverse equality | 20 reverse rows; zero transpose mismatches |
| Controlled unknown preservation | 15 unique TBDs and 15 unique paired `SPEC-UNK-*`; zero missing or closed |
| State model | Exactly six postures; stale reason separate; `G1`–`G6` ordered; five mutually exclusive/exhaustive G6 branches |
| Finite graph | Exact `S0`–`S8`, REV sidecars, `(v,x,0/1)` rank, new successor invocation, no retry/reverse/backflow edge |
| Package direction | Six product and four support boundaries; no new edge, package, interface, or owner |
| Waiver posture | Seven non-waivable classes plus process-only proposal path; zero accepted waivers |
| Evidence destinations | 10 `CR-EVID-*` groups covering every CR; all planned, absent, and unexecuted |
| Role synthesis | One manifest plus 19 substantive role records retained; reviewers do not become semantic consumers |
| Representation boundary | No crate, module, type, schema, API, command, tool version, dependency, runtime, storage, transport, deployment, generator, or method value selected |
| Assigned-file scope | Only `docs/vtrace/CODE_RIGOR.md` and this Pulse 08 authored |
| Whitespace | Zero trailing-whitespace lines; diff check clean |

These are author-side structural and semantic checks. They are not independent
review or executed tool output and verification evidence.

## Independent convergence and fixed-point decision

Both independent reviews evaluated the exact `CODE_RIGOR.md` SHA-256
`82c2b2afb4c2756a1fef2d81ae1546469336fab507d2724b0db51cf4bd9e1811`
without changing the artifact.

| Independent review | Frozen target | Result |
|---|---|---|
| Convergence review 1 | Exact `CODE_RIGOR.md` digest above | Zero findings; high-assurance Rust pre-code constraints, state/DAG controls, hold preservation, package/interface ownership, tests/tooling posture, resource gating, generated-output rules, and zero-waiver posture converged. |
| Convergence review 2 | Exact `CODE_RIGOR.md` digest above | Zero findings; the authoritative per-CR allocation and exact reverse coverage of all 18 DES, 10 packages, 13 interfaces, and 20 invariants converged with all 15 TBD/SPEC-UNK pairs open and every evidence item planned/unexecuted. |

Decision: **`pass_with_risk`; repo-local CODE_RIGOR fixed point** for the exact
digest above. Residual risk is explicit: all 15 inherited holds remain open and
conjunctive, and every property, adversarial, state-transition, interface,
parser/fuzz-if-applicable, tooling, dependency/license/advisory, generated, and
resource-bound evidence item remains planned, absent, and unexecuted.

`IMPLEMENTATION_PLAN` and `WORK_PACKAGES` are the next eligible artifacts only
under a new explicit assignment. This fixed point accepts no code or work
package and creates no implementation, Taxlane, release, official-use, or
external-action authority.

## Role synthesis

- The actuary and public-finance roles challenge scenario reproduction,
  uncertainty, checked accounting, residuals, and peer non-authority.
- Disability, operations, integrity, employer, and adequacy roles challenge
  service/path/facet conservation, access, appeals, burden, restoration, and
  denial-as-savings failure modes.
- Citation, numeracy, and scope challenge provenance/digests, dimensions,
  evidence truth, and the aggregate/non-official boundary.
- Privacy and Rights assurance independently challenge every applicable
  safety-sensitive promotion and remain non-waivable.
- Six stakeholder lenses remain required in properties and adversarial cases.
- Methodology challenges totality, falsifiability, determinism, boundedness,
  null/N/A integrity, and reproduction.
- The role review steward and maintainer challenge exact trace, independence,
  dependencies, toolchain/resource gates, waivers, evidence state, and stage
  authority.

This synthesis records no role pass and transfers no semantic ownership.

## Limitations and held posture

- `CODE_RIGOR.md` has a **repo-local `pass_with_risk` fixed point only for the
  exact digest above**. Any content change invalidates this digest-bound
  decision and requires new review.
- All 15 inherited holds remain open and conjunctive. No privacy, service,
  disability, employer, payment, operations, distribution, adequacy, scenario,
  source/baseline, candidate, adaptive, observation, handoff, or accounting
  method, threshold, schema, tolerance, cadence, mapping, or value is supplied.
- The 60-logical-line trigger is inherited from the VTRACE template. No
  numeric complexity, recursion, iteration, performance, memory, time,
  cardinality, output-size, fuzz-count, coverage, or other resource value is
  invented.
- All tests, properties, fixtures, parser/fuzz obligations, tool outputs,
  static checks, dependency/license/advisory audits, and resource-bound records
  are planned, absent, and unexecuted.
- No waiver is accepted. A proposed waiver cannot touch authority, privacy,
  rights/floors, semantic/interface/state meaning, graph/ownership direction,
  a hold, or evidence truth.

## Disposition

Disposition: **repo-local `pass_with_risk` CODE_RIGOR fixed point** for
`docs/vtrace/CODE_RIGOR.md` SHA-256
`82c2b2afb4c2756a1fef2d81ae1546469336fab507d2724b0db51cf4bd9e1811`.

Both independent digest-bound reviews returned zero findings. All 15 holds and
all planned, unexecuted evidence remain residual risk. `IMPLEMENTATION_PLAN`
and `WORK_PACKAGES` may begin only under a new explicit assignment.

No Cargo, Rust source, workspace/package change, schema, API, dependency,
toolchain/runtime/storage/transport/deployment choice, code acceptance, work-
package acceptance, implementation, Taxlane action or admission, official
action, allocation, rebalance, rate change, or public release is authorized or
created.
