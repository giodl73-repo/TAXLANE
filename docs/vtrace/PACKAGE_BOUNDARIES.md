# ANCHOR Package Boundaries

**Status:** Review-ready planned baseline; not a fixed point

**Authority:** PACKAGE_BOUNDARIES stage only

**Fixed architecture input:** `172f2294a52a1b052a6a9840b6a5f88e123e20be975bb29623e89251d0f44742`

**Implementation state:** No workspace, package, crate, test, fixture, or generator is authorized or created by this baseline.

## 1. Decision

ANCHOR will use six planned product crate boundaries for its twelve logical
architecture components, plus four non-product boundaries for workspace
coordination, documentation, tests and fixtures, and generated artifacts.
This is intentionally not one crate per logical component. Components are
co-located only where they share a cohesive change surface and can retain the
logical ownership, safety, and dependency separations fixed by ARCHITECTURE.

This baseline decides physical custody and allowed dependency direction. It
does not decide Rust names, paths, manifests, types, encodings, signatures,
third-party dependencies, deployment topology, runtime behavior, or release.
Those remain subject to later controlled stages and accepted work packages.

## 2. Governing source chain

This decision is subordinate to, in order:

1. `AGENTS.md`, `MISSION.md`, and repository governance;
2. `docs/vtrace/CONOPS.md`;
3. `docs/vtrace/REQUIREMENTS.md`;
4. `docs/vtrace/SPECIFICATION_BASELINE.md`;
5. the fixed `docs/vtrace/ARCHITECTURE.md` at the digest above;
6. the VTRACE package-boundary framework and template; and
7. the portfolio's
   `../../../docs/reading/infrastructure-2.0-common-pattern.md` reading copy.

The 34 controlled specifications, 13 controlled interface identifiers, 12
non-functional requirements, and 15 held unknowns remain normative in their
upstream records. This document allocates them without rewriting or resolving
them.

## 3. Boundary-selection rules

- Preserve privacy, rights, auditability, reversibility, and explicit human
  authority as architectural boundaries, not optional implementation detail.
- Preserve retirement and disability as distinct semantic domains even when
  their components occupy the same physical crate boundary.
- Keep accounting authority separate from domain analysis and from adaptive
  delivery mechanics.
- Keep the external Taxlane adapter isolated and held until its controlled
  mapping is accepted.
- Keep review non-mutating and tests non-production dependencies.
- Do not introduce a generic `shared`, `common`, or cross-domain semantics
  package. Reuse must be demonstrated before extraction and cannot erase the
  owner of a rule.
- Keep generated artifacts derivative, attributable, reproducible once a
  generator is accepted, and never hand-edited.
- Treat every dependency not expressly allowed below as forbidden.

## 4. Planned boundary inventory

The public-interface column uses the auditable grammar
`none | IF-ID (";" IF-ID)*`, where every `IF-ID` must be one of the 13
controlled identifiers. Status annotations belong only in the `State` column.
An identifier authorizes neither an encoding nor a callable API.

| Boundary | Planned physical unit | Primary purpose | Accountable physical custodian | Public interfaces | State |
|---|---|---|---|---|---|
| `PKG-WS-001` | Repository-root Rust workspace coordination boundary | Membership and workspace-wide build-policy coordination only | ANCHOR maintainer | `none` | Present; accepted empty membership; no product crate or semantics |
| `PKG-CUST-001` | Custody, identity, and privacy crate; name and path deferred | Admission, provenance, source custody, privacy gates, and dormant cross-release custody | Public-data steward, with privacy-assurance concurrence | `IF-SRC-001.v1`; `IF-PRIV-001.v1`; `IF-XREL-001.v1` | Planned; absent; `IF-XREL-001.v1` remains dormant |
| `PKG-DOM-001` | Domain-analysis crate; name and path deferred | Scenario, adequacy, service, employer/labor, and payment-integrity analysis | ANCHOR maintainer as physical custodian; semantic owners retained in section 5 | `IF-SCN-001.v1`; `IF-ADQ-001.v1`; `IF-SRV-001.v1`; `IF-EMP-001.v1`; `IF-PAY-001.v1` | Planned; absent |
| `PKG-ACC-001` | Fiscal-accounting crate; name and path deferred | Shared accounting, reconciliation, and fiscal constraint evaluation | Public-finance steward | `IF-ACC-001.v1` | Planned; absent |
| `PKG-PATH-001` | Candidate, adaptation, and delivery crate; name and path deferred | Candidate assembly, bounded adaptation, delivery evaluation, and versioned feedback initiation | ANCHOR maintainer as physical custodian; component owners retained in section 5 | `IF-ADP-001.v1`; `IF-DEL-001.v1` | Planned; absent |
| `PKG-REV-001` | Review/control crate; name and path deferred | Non-mutating review records, dissent, trace, and convergence evidence | Role-review steward | `IF-REV-001.v1` | Planned; absent |
| `PKG-HND-001` | External-handoff adapter crate; name and path deferred | Held, explicit ANCHOR-to-Taxlane handoff mapping only | Adapter steward | `IF-HND-001.v1` | Planned; absent and blocked by held unknowns |
| `PKG-DOC-001` | Existing governance, role, VTRACE, context, and pulse documents | Normative planning evidence and human-readable explanation | ANCHOR maintainer | `none` | Present as documents; not a product dependency |
| `PKG-TST-001` | Test and fixture boundary; layout deferred | Verification assets, conformance cases, fixtures, and negative tests | Methodology-panel steward with role-review concurrence | `none` | Planned; absent |
| `PKG-GEN-001` | Generated-artifact output boundary; layout deferred | Custody of derivative machine-produced artifacts only | The accountable source-boundary owner for each artifact | `none` | Planned; absent; generator unspecified |

`PKG-WS-001`, `PKG-DOC-001`, `PKG-TST-001`, and `PKG-GEN-001` own no
logical ARCH component. They may not acquire product semantics by convenience.

## 5. Exact logical-component allocation

Each of the 12 fixed logical components has exactly one accountable physical
boundary. Co-location does not merge logical authority.

| Logical component | Sole physical boundary | Controlled specification ownership preserved by reference | Semantic owner / required concurrence |
|---|---|---|---|
| `ARCH-CUST-001` | `PKG-CUST-001` | `SPEC-SCP-001`; `SPEC-DAT-001`–`003` | Public-data steward / Privacy Assurance owner |
| `ARCH-SCN-001` | `PKG-DOM-001` | `SPEC-SCP-002`; `SPEC-SCN-001`–`003` | Rule and scenario steward / Retirement-system actuary and Citation Auditor |
| `ARCH-ADQ-001` | `PKG-DOM-001` | `SPEC-ADQ-001`–`002` | Cohort and adequacy analyst / Aging & Adequacy Advocate |
| `ARCH-SRV-001` | `PKG-DOM-001` | `SPEC-SRV-001`–`005` | Benefits operations analyst and Disability access analyst / Payment-integrity reviewer and Rights & Appeals owner |
| `ARCH-EMP-001` | `PKG-DOM-001` | `SPEC-EMP-001`–`002` | Employer and labor analyst / Labor & Employer Economist |
| `ARCH-PAY-001` | `PKG-DOM-001` | `SPEC-PAY-001`–`002` | Payment-integrity reviewer / Fiscal and economics analyst |
| `ARCH-ACC-001` | `PKG-ACC-001` | `SPEC-ACC-001`–`003` | Public Finance & Solvency Steward / Retirement-system actuary and Numeracy Checker |
| `ARCH-CND-001` | `PKG-PATH-001` | `SPEC-CND-001`–`002` | Cohort and adequacy analyst / Role review steward and Delivery owner |
| `ARCH-ADP-001` | `PKG-PATH-001` | `SPEC-ADP-001`–`004` | Fiscal and economics analyst / Retirement-system actuary, Scope Keeper, Role review steward, and ANCHOR maintainer |
| `ARCH-DEL-001` | `PKG-PATH-001` | `SPEC-CND-003` | Delivery owner / Benefits operations analyst and Role review steward |
| `ARCH-REV-001` | `PKG-REV-001` | `SPEC-VFY-001`–`003` | Role review steward / Methodology panel steward and ANCHOR maintainer |
| `ARCH-HND-001` | `PKG-HND-001` | `SPEC-HND-001`–`002` | ANCHOR Taxlane adapter steward / external Taxlane mapping acceptance only |

Allocation check: 12 of 12 components are assigned once; their referenced
specification ownership covers 34 of 34 controlled specifications. The
retirement and disability rules remain separately owned inside `PKG-DOM-001`;
neither may call, inherit, or silently generalize the other's eligibility,
adequacy, service, or rights semantics.

## 6. Interface custody and deferrals

All 13 fixed interface identifiers are allocated once in section 4. Their
meaning remains exactly that of the fixed architecture. Encoding, schema,
serialization, Rust types, traits, function signatures, transport, version
negotiation, and error representation are deferred to INTERFACES. No package
may expose an additional public interface without package-boundary and
interface change control.

`IF-XREL-001.v1` remains dormant. It has no admitted producer, consumer,
outbound route, release path, or package dependency. Listing it under custody
does not activate it.

`IF-HND-001.v1` is the only planned external handoff surface. `PKG-HND-001`
may emit no pack while the applicable handoff unknown is open. Taxlane remains
external to ANCHOR and is not a workspace member, package dependency, or
back-channel authority.

## 7. Cross-cutting participation

Cross-cutting responsibilities participate without taking semantic ownership:

- `PKG-CUST-001` enforces admission, provenance, and privacy before any other
  product boundary may consume material. Rejected or unadmitted unsafe
  material is never ingested or persisted. Audit evidence is limited to the
  minimum privacy-reviewed, non-reconstructive metadata.
- `PKG-REV-001` observes all controlled stages and records review, dissent,
  trace, and convergence. It cannot mutate source, domain, accounting,
  candidate, adaptive, delivery, or handoff artifacts.
- `PKG-DOC-001` records authority and explanation but cannot become a runtime
  dependency or override controlled source artifacts.
- `PKG-TST-001` may exercise every product boundary and generated artifact.
  No product boundary may depend on test code, fixtures, snapshots, mocks, or
  test-only helpers.
- `PKG-GEN-001` receives derivative output from an accountable source boundary
  but owns no independent truth or semantics.
- Privacy, rights, accessibility, beneficiary, worker, employer, delivery,
  actuarial, public-finance, and methodology roles retain the gates fixed by
  ARCHITECTURE even where their components share a crate.

No person-level decision, recommendation, eligibility path, case path, or
operational action is authorized in any boundary.

## 8. Deny-by-default physical dependency model

For every matrix below, `source -> target` means the target may depend on or
consume the source only in the named edge class. It never means the source may
depend on the target. An edge in one class grants nothing in another class.
Every unlisted, unresolved, reverse, or ambiguously classified edge is
forbidden and reopens PACKAGE_BOUNDARIES before it may be introduced.

No API, type, encoding, signature, transport, dependency library, manifest, or
outer-runner design is selected. If a later interface cannot realize this
model without adding an edge, that is evidence to reopen this baseline, not
permission to hide the edge in an adapter or common crate.

### 8.1 Complete physical edge matrix

| Edge class | Source | Authorized target or containment | Exact physical rule |
|---|---|---|---|
| normal/build | `PKG-CUST-001` | `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-HND-001`, `PKG-REV-001` | Targets may depend downward on custody/gate behavior settled later by INTERFACES; no reverse build edge is allowed. |
| normal/build | `PKG-DOM-001` | `PKG-ACC-001`, `PKG-PATH-001`, `PKG-REV-001` | Only the logical consumer relations in section 8.3 are allowed. There is no `PKG-DOM-001 -> PKG-HND-001` edge. |
| normal/build | `PKG-ACC-001` | `PKG-PATH-001`, `PKG-HND-001`, `PKG-REV-001` | Accounting remains downstream of its authorized domain inputs and upstream of candidate/pathway and handoff consumers only. |
| normal/build | `PKG-PATH-001` | `PKG-HND-001`, `PKG-REV-001` | Internal logical order and consumer restrictions remain exact; co-location does not widen them. |
| normal/build | `PKG-HND-001` | `PKG-REV-001` | Review may consume the frozen handoff candidate; HND never depends on the REV implementation. |
| dev/test | `PKG-CUST-001`, `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-HND-001`, `PKG-REV-001`, `PKG-DOC-001`, `PKG-GEN-001` | `PKG-TST-001` | The terminal test boundary may depend on or inspect listed sources only in dev/test scope. No source may depend on tests or fixtures. |
| generated | Each accountable source boundary among `PKG-CUST-001`, `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-HND-001`, `PKG-REV-001`, `PKG-DOC-001` | Its derivative output under `PKG-GEN-001` | Direction is accepted source of truth to generated output. `PKG-GEN-001` is never product input, and no generated output has an independent semantic owner. |
| control | `PKG-CUST-001` | `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-HND-001`, `PKG-REV-001` | `IF-SRC-001.v1` and `IF-PRIV-001.v1` gate posture only; the edge cannot carry an unauthorized domain value or activate dormant release. |
| control | `PKG-REV-001` | the applicable controller in `PKG-CUST-001`, `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, or `PKG-HND-001` | `IF-REV-001.v1` digest-bound pass/hold/reject/disposition only; no product boundary depends on the REV implementation and REV cannot mutate producer values. |
| containment | `PKG-WS-001` | `PKG-CUST-001`, `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-REV-001`, `PKG-HND-001`, `PKG-TST-001` | Workspace membership/configuration only; it owns no semantics and creates no build, runtime, control, generated, or release edge. |

There is no planned outer runner. If one is later proposed, product boundaries
must not depend on it, it must add no semantics or uncontrolled conversion, and
its containment/build edges require a successor package-boundary decision.
`PKG-DOC-001` and `PKG-GEN-001` are not Rust product members. External Taxlane
is outside workspace containment and has no build, dev, test, or generated
dependency on ANCHOR.

The exhaustive normal/build topological order is:

```text
PKG-CUST-001 < PKG-DOM-001 < PKG-ACC-001 < PKG-PATH-001
             < PKG-HND-001 < PKG-REV-001 < PKG-TST-001 (dev/test only)
```

Every normal/build edge in the matrix points strictly right in this order.
There is no outgoing normal/build edge from `PKG-REV-001` or
`PKG-TST-001`. Generated edges terminate at `PKG-GEN-001`; containment has no
semantic direction; and review responses are non-value control dispositions,
not build dependencies. Therefore the planned physical build/dev/test graph is
acyclic without relying on an API decision.

### 8.2 Cross-cutting and support-boundary prohibitions

- No product boundary depends on `PKG-DOC-001`, `PKG-TST-001`,
  `PKG-GEN-001`, a future outer runner, or the implementation of
  `PKG-REV-001`.
- `PKG-TST-001` is a dev/test-only terminal consumer. Test helpers, fixtures,
  snapshots, mocks, expected outputs, and test dependencies never enter a
  product or normal-build dependency.
- `PKG-GEN-001` is an output sink. A generator consumes an accepted
  source-of-truth boundary and writes derivative output; a product never reads
  generated output as input.
- `PKG-WS-001` coordinates membership only and cannot supply behavior,
  defaults, semantics, data, or authority.
- `PKG-DOC-001` is normative through governance and review, never by a hidden
  compiled/runtime dependency.
- Review consumes frozen artifacts and returns only a controlled disposition.
  A producer cannot import review implementation, call around independence, or
  treat a pass as a domain value.

### 8.3 Exact controlled semantic/data/control crossings

Co-location is not permission. Each row below is exhaustive for its controlled
interface. Internal crossings name the logical producer and consumer even when
both occupy one physical crate. Gate failure always holds/rejects the dependent
branch, preserves the causal posture, and never substitutes a default.

| Interface | Logical producer -> authorized logical consumers | Physical source -> authorized target | Failure, gate, and version semantics |
|---|---|---|---|
| `IF-SRC-001.v1` | `ARCH-CUST-001` -> every active analytic component and `ARCH-REV-001` | `PKG-CUST-001` -> `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-HND-001`, `PKG-REV-001` | Only admitted identity/version/provenance/derivation posture flows. Every derived or changed artifact, including a custody transformation, invokes fresh custody for its exact digest/context before downstream use; missing, stale, rejected, or mismatched posture holds/rejects. |
| `IF-PRIV-001.v1` | `ARCH-CUST-001` -> every active analytic boundary; no release consumer | `PKG-CUST-001` -> `PKG-DOM-001`, `PKG-ACC-001`, `PKG-PATH-001`, `PKG-HND-001`, `PKG-REV-001` | Privacy gate only. Unsafe/reconstructive/expired/mismatched posture rejects promotion; rejected content is not ingested or persisted. It carries no domain value and cannot grant release. |
| `IF-XREL-001.v1` | dormant `ARCH-CUST-001` custody -> none | `PKG-CUST-001` -> none | No producer behavior, consumer, dependency, outbound edge, approval, or emission. Activation reopens the authorized upstream chain. |
| `IF-SCN-001.v1` | `ARCH-SCN-001` -> `ARCH-ADQ-001`, `ARCH-SRV-001`, `ARCH-ACC-001`, `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-REV-001` | internal `PKG-DOM-001`; `PKG-DOM-001` -> `PKG-ACC-001`, `PKG-PATH-001`, `PKG-REV-001` | Compatible version-`n` scenario/baseline only. Missing method, evidence, downside, reconciliation, or basis holds; ACC feedback cannot reverse this edge in version `n`. |
| `IF-ADQ-001.v1` | `ARCH-ADQ-001` -> `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-REV-001` | `PKG-DOM-001` -> `PKG-PATH-001`, `PKG-REV-001` | Six facets remain separate; missing facet/definition/tail/review holds. No composite or cross-facet inference. |
| `IF-SRV-001.v1` | `ARCH-SRV-001` -> `ARCH-PAY-001`, `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-REV-001` | internal `PKG-DOM-001`; `PKG-DOM-001` -> `PKG-PATH-001`, `PKG-REV-001` | Retirement and disability paths remain distinct. A missing dimension or failed floor blocks promotion; no cross-path inference. |
| `IF-EMP-001.v1` | `ARCH-EMP-001` -> `ARCH-CND-001`, `ARCH-ACC-001`, `ARCH-ADP-001`, `ARCH-REV-001` | `PKG-DOM-001` -> `PKG-ACC-001`, `PKG-PATH-001`, `PKG-REV-001` | Aggregate incidence only. Person-linkable input rejects; unresolved cost shift holds efficiency/net-pressure claims. |
| `IF-PAY-001.v1` | `ARCH-PAY-001` -> `ARCH-CND-001`, `ARCH-ACC-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-REV-001` | `PKG-DOM-001` -> `PKG-ACC-001`, `PKG-PATH-001`, `PKG-REV-001` | Gross-to-realization and due-process quantities remain separate. Missing taxonomy, appeal, cost, timing, uncertainty, reconciliation, or concurrence holds. |
| `IF-ACC-001.v1` | `ARCH-ACC-001` -> `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-HND-001`, `ARCH-REV-001`; `ARCH-SCN-001` only through custody in `n+1` | `PKG-ACC-001` -> `PKG-PATH-001`, `PKG-HND-001`, `PKG-REV-001`; feedback through `PKG-CUST-001` -> `PKG-DOM-001` in `n+1` | Incompatible dimensions, broken identity, unresolved residual, absent concurrence, stale feedback, or in-place scenario mutation holds. Accounting cannot override privacy, rights, or domain authority. |
| `IF-ADP-001.v1` | `ARCH-ADP-001` -> `ARCH-DEL-001`, `ARCH-HND-001`, `ARCH-REV-001` | internal `PKG-PATH-001`; `PKG-PATH-001` -> `PKG-HND-001`, `PKG-REV-001` | Six pathways remain distinct/non-additive with null, lifecycle, ownership, realization, overlap, and concurrence intact. Missing required field or concurrence holds. |
| `IF-DEL-001.v1` | `ARCH-DEL-001` -> `ARCH-HND-001`, `ARCH-REV-001` in `n`; `ARCH-ADP-001` only through custody in `n+1` | `PKG-PATH-001` -> `PKG-HND-001`, `PKG-REV-001`; feedback through `PKG-CUST-001` -> internal `PKG-PATH-001/ARCH-ADP-001` in `n+1` | Missing owner, authority, readiness, capacity, measurement, floor, rollback, evidence, fresh custody, or version step holds. Delivery cannot become realized savings automatically. |
| `IF-REV-001.v1` | `ARCH-REV-001` -> every applicable promotion controller and `ARCH-HND-001` | `PKG-REV-001` -> the exact accountable controller as a non-build control disposition; its implementation may consume frozen subjects only through the product-to-REV normal/build edges, qualified by the applicable product interface row or, for the HND candidate itself, this controlled review invocation | Digest-bound finding/defer/dissent/pass/hold/reject posture only. Frozen-subject inspection and the disposition are not reciprocal value mutation or a widened IF producer. Stale review, failed gate, critical/major finding, incomplete defer, mismatch, or self-approval blocks promotion. No producer imports REV implementation; REV cannot supply or mutate product values. |
| `IF-HND-001.v1` | `ARCH-HND-001` -> external Taxlane admission boundary only | `PKG-HND-001` -> external Taxlane only after every prerequisite below is satisfied | While `TBD-HND-001` is open, no pack is emitted. A future held pack never implies fiscal admission; unsafe rejection contains no rejected or reconstructive detail. No Taxlane backflow exists. |

`IF-SRC-001.v1` and `IF-PRIV-001.v1` are gate postures, not value
shortcuts. `IF-REV-001.v1` is a sidecar disposition, not a domain-value or
implementation shortcut. None may be used to bypass a narrower interface
consumer list or to manufacture a dependency absent from the tables above.

### 8.4 Conjunctive HND prerequisites

`PKG-HND-001` has no direct `PKG-DOM-001` input. A future handoff candidate is
eligible to be formed only when all of the following bind the same version and
artifact identities:

1. accepted `IF-SRC-001.v1` provenance/custody and `IF-PRIV-001.v1` privacy
   posture for every input and the composed candidate;
2. accepted `IF-ACC-001.v1` accounting with dimensions, ledgers, residuals,
   horizons, distribution, and required concurrence intact;
3. final `IF-ADP-001.v1` pathway/null lifecycle posture and matching
   `IF-DEL-001.v1` delivery posture, not an intermediate domain result;
4. matching `IF-REV-001.v1` independent review, dissent, and gate disposition;
5. every applicable upstream semantic-owner concurrence and rights/floor gate;
6. every inherited dependent unknown hold closed by its controlled acceptance
   evidence, including `TBD-HND-001`; and
7. the accepted future mapping without changing Taxlane's exclusive authority.

Failure of any prerequisite retains held/rejected state and emits no pack.
There is no domain-to-handoff shortcut, privacy-to-value shortcut,
review-to-value shortcut, release path, or inferred Taxlane state.

### 8.5 Version-feedback custody

Only these cross-version feedback routes are allowed:

```text
PKG-ACC-001/ARCH-ACC-001[n]
  -> PKG-CUST-001[n+1]
  -> PKG-DOM-001/ARCH-SCN-001[n+1]

PKG-PATH-001/ARCH-DEL-001[n]
  -> PKG-CUST-001[n+1]
  -> PKG-PATH-001/ARCH-ADP-001[n+1]
```

Feedback uses the applicable controlled `IF-ACC-001.v1` or
`IF-DEL-001.v1` semantics plus fresh `IF-SRC-001.v1` and
`IF-PRIV-001.v1` custody gates. It cannot mutate version `n`, bypass custody,
or form a same-version cycle. Review findings follow the same custody rule
before influencing a successor.

### 8.6 Explicit forbidden dependencies

- Any edge absent from the physical matrix or controlled-interface registry.
- Any consumer bypassing source, privacy, ownership, rights/floors, accounting,
  delivery, review, or held-unknown gates applicable to its exact input.
- Any same-version ACC-to-SCN or DEL-to-ADP reverse edge.
- Any widened physical consumer inferred from co-location in `PKG-DOM-001` or
  `PKG-PATH-001`.
- Any direct `PKG-DOM-001 -> PKG-HND-001` edge.
- Any product dependency on review implementation, docs, tests, fixtures,
  generated outputs, or a future outer runner.
- Any dependency on dormant `IF-XREL-001.v1`.
- Any Taxlane-to-ANCHOR return dependency, shared workspace membership, or
  implicit release coupling.
- Any dependency that combines retirement and disability semantics, hides a
  domain rule in an unowned generic helper, or introduces person-level
  material or operational action.

## 9. Non-functional requirements and held unknowns

All 12 non-functional requirements remain controlled by reference to
REQUIREMENTS and ARCHITECTURE. Physical participation is allocated as follows:

| Requirement | Primary enforcing boundaries | Cross-cutting check |
|---|---|---|
| `SPEC-NF-001` | `PKG-REV-001` | all product boundaries; `PKG-TST-001` |
| `SPEC-NF-002` | `PKG-CUST-001` | all product boundaries, especially `PKG-HND-001` |
| `SPEC-NF-003` | `PKG-CUST-001` | `PKG-DOM-001` for `ARCH-EMP-001`; `PKG-HND-001`; privacy assurance |
| `SPEC-NF-004` | `PKG-DOM-001` for `ARCH-SRV-001` | `PKG-DOM-001` for `ARCH-PAY-001`; `PKG-PATH-001` for `ARCH-CND-001` and `ARCH-DEL-001` |
| `SPEC-NF-005` | `PKG-DOM-001` for `ARCH-ADQ-001` | `PKG-DOM-001` for `ARCH-EMP-001`; `PKG-ACC-001` |
| `SPEC-NF-006` | `PKG-ACC-001` | `PKG-DOM-001` for `ARCH-SCN-001` and `ARCH-PAY-001` |
| `SPEC-NF-007` | `PKG-PATH-001` for `ARCH-ADP-001` | `PKG-ACC-001` |
| `SPEC-NF-008` | `PKG-PATH-001` for `ARCH-CND-001` | `PKG-CUST-001`; `PKG-DOM-001` for `ARCH-SCN-001` and `ARCH-ADQ-001`; `PKG-PATH-001` for `ARCH-ADP-001` |
| `SPEC-NF-009` | `PKG-REV-001` | `PKG-CUST-001`; `PKG-HND-001` |
| `SPEC-NF-010` | `PKG-REV-001` | `PKG-CUST-001`; `PKG-DOM-001` for `ARCH-SCN-001`; `PKG-PATH-001` for `ARCH-ADP-001` |
| `SPEC-NF-011` | `PKG-HND-001` | `PKG-DOM-001` for `ARCH-SCN-001`; `PKG-PATH-001` for `ARCH-ADP-001`; `PKG-REV-001` |
| `SPEC-NF-012` | `PKG-REV-001` | all boundaries; `PKG-TST-001` |

The exact 15 held unknown controls remain open and unchanged:

| Specification unknown / held question | Physical boundaries that retain the hold |
|---|---|
| `SPEC-UNK-PRIV-001` / `TBD-PRIV-001` | `PKG-CUST-001`; `PKG-HND-001` and all dependent product boundaries remain held |
| `SPEC-UNK-SRV-001` / `TBD-SRV-001` | `PKG-DOM-001`; dependent `PKG-PATH-001` work remains held |
| `SPEC-UNK-DIS-001` / `TBD-DIS-001` | `PKG-DOM-001`, preserving the distinct disability path |
| `SPEC-UNK-EMP-001` / `TBD-EMP-001` | `PKG-DOM-001`; dependent efficiency and fiscal claims remain held |
| `SPEC-UNK-PAY-001` / `TBD-PAY-001` | `PKG-DOM-001`; dependent accounting and pathway claims remain held |
| `SPEC-UNK-OPS-001` / `TBD-OPS-001` | `PKG-DOM-001`; `PKG-PATH-001` delivery and realization remain held |
| `SPEC-UNK-DST-001` / `TBD-DST-001` | `PKG-ACC-001`; dependent pathway and handoff claims remain held |
| `SPEC-UNK-ADQ-001` / `TBD-ADQ-001` | `PKG-DOM-001`; adequacy-dependent candidate promotion remains held |
| `SPEC-UNK-SCN-001` / `TBD-SCN-001` | `PKG-DOM-001`; dependent `PKG-ACC-001` and `PKG-PATH-001` use remains held |
| `SPEC-UNK-SRC-001` / `TBD-SRC-001` | `PKG-CUST-001` and `PKG-DOM-001`; unreproduced baseline-dependent conclusions remain held |
| `SPEC-UNK-CND-001` / `TBD-CND-001` | `PKG-PATH-001`; candidate, delivery, and realization promotion remains held |
| `SPEC-UNK-ADP-001` / `TBD-ADP-001` | `PKG-PATH-001`; peer comparison remains diagnostic only |
| `SPEC-UNK-OBS-001` / `TBD-OBS-001` | `PKG-PATH-001`; stale promotion remains blocked |
| `SPEC-UNK-HND-001` / `TBD-HND-001` | `PKG-HND-001`; no pack is emitted |
| `SPEC-UNK-ACC-001` / `TBD-ACC-001` | `PKG-ACC-001`; all dependent scenario, domain, pathway, delivery, and handoff uses retain their upstream holds |

Their dependent sets and exit evidence remain normative in the fixed upstream
records. This baseline does not narrow those sets, synthesize answers, or
convert a hold into implementation permission.

## 10. Generated artifacts

Every future generated artifact must declare:

- its accountable source boundary and controlled source artifact;
- its owning role;
- the accepted generator and version;
- the reproducible regeneration command;
- the expected output location; and
- the verification that detects drift or hand edits.

No generator, version, command, or output path is accepted at this stage. The
regeneration command is therefore **unavailable and unexecuted**; none is
invented here. Until those fields are accepted, `PKG-GEN-001` remains empty.
Generated output can never replace its controlled source, and direct hand
editing is forbidden.

## 11. Planned tooling and verification levels

Rust is the planned implementation language for the six product boundaries.
The accepted repository-root workspace fixes Rust/Cargo 1.95.0 and empty
membership. No product crate, test target, fixture layout, external dependency,
or generator is accepted or present yet.

| Level | Intended future coverage | Command state | Execution state |
|---|---|---|---|
| L0 | Formatting, document structure, manifest metadata, and local boundary checks | Unavailable; command definition deferred | Not executed |
| L1 | Unit, contract, negative, privacy, rights, and deterministic fixture checks | Unavailable; command definition deferred | Not executed |
| L2 | Cross-boundary integration, version-feedback, handoff, generated-artifact, and release-readiness checks | Unavailable; command definition deferred | Not executed |

Later CODE_RIGOR/VERIFICATION decisions and accepted work packages must define
commands without weakening the gates here. A test command existing later does
not authorize product code to depend on test assets.

## 12. Role coverage

The repository role corpus contains **20 role records: one governance manifest
(`.roles/ROLE.md`) plus 19 substantive parliament, stakeholder, editorial,
assurance, and methodology-panel role files**. Physical co-location does not
collapse concurrence or permit self-approval.

| Role record | Required package-boundary participation |
|---|---|
| `.roles/ROLE.md` | Governance index and complete role-routing check across all boundaries |
| `.roles/parliament/aging-adequacy-advocate.md` | `PKG-DOM-001` for adequacy; `PKG-PATH-001` for candidates and pathways |
| `.roles/parliament/benefits-operations.md` | `PKG-DOM-001` for service; `PKG-PATH-001` for delivery and pathways |
| `.roles/parliament/disability-policy-access.md` | Distinct disability service and payment semantics in `PKG-DOM-001`; candidate rights review in `PKG-PATH-001` |
| `.roles/parliament/labor-employer-economist.md` | `PKG-DOM-001` for employer/labor; `PKG-ACC-001`; `PKG-PATH-001` |
| `.roles/parliament/payment-integrity-due-process.md` | `PKG-DOM-001` for service and payment; `PKG-ACC-001` |
| `.roles/parliament/public-finance-solvency.md` | scenario in `PKG-DOM-001`; `PKG-ACC-001`; pathways and handoff concurrence |
| `.roles/parliament/retirement-system-actuary.md` | scenario in `PKG-DOM-001`; `PKG-ACC-001`; adaptive-pathway concurrence |
| `.roles/stakeholders/retiree.md` | adequacy, retirement service, payment, and pathway harm review |
| `.roles/stakeholders/disabled-claimant.md` | distinct disability service, payment, and delivery harm review |
| `.roles/stakeholders/worker-caregiver.md` | employer/labor, service, adequacy, and pathway harm review |
| `.roles/stakeholders/employer-payroll.md` | employer/labor, payment, accounting, and delivery harm review |
| `.roles/stakeholders/frontline-benefits-worker.md` | service, delivery, and pathway feasibility/harm review |
| `.roles/stakeholders/future-beneficiary-taxpayer.md` | adequacy, scenario, accounting, pathways, and handoff harm review |
| `.roles/editorial/citation-auditor.md` | source custody, scenario, review, and handoff provenance |
| `.roles/editorial/numeracy-checker.md` | scenario, accounting, payment, pathway, and handoff numeracy |
| `.roles/editorial/scope-keeper.md` | custody, scenario, pathways, handoff, dormant release, and authority boundaries |
| `.roles/assurance/privacy-identity-minimization.md` | `PKG-CUST-001`, every analytic boundary, generated custody, and external handoff |
| `.roles/assurance/cohort-distribution-disability-rights-appeals.md` | adequacy, service, payment, candidate, and delivery rights/distribution gates |
| `.roles/panel-reviewer/panel.md` | scenario, adequacy, candidate, pathway, review, and `PKG-TST-001` methodology |

Coverage check: the one manifest and all 19 substantive role files are routed,
for 20 of 20 role records. Role names here are routing labels; their full
duties remain defined in the role files and fixed architecture matrix.

## 13. Ownership and change control

- The physical custodian keeps a boundary coherent but cannot change another
  role's controlled semantics.
- The semantic owner named in section 5 approves component-level meaning;
  required concurrence remains mandatory.
- A public-interface change requires fixed INTERFACES control and
  package-boundary impact review before implementation.
- A boundary move, new boundary, new edge or edge-class change, owner change,
  source-of-truth change, validation-profile change, or shared extraction
  creates a successor `PACKAGE_BOUNDARIES.md` with a new digest and explicit
  supersession of this digest.
- Every successor requires affected independent parliament, stakeholder,
  editorial, assurance, and methodology review, with both assurance gates
  where applicable. The author or affected owner cannot self-approve.
- A successor invalidates or requires explicit digest-bound reconciliation of
  every downstream interface, design, verification, work-package,
  implementation, review, generated artifact, handoff, and release record.
  Derivative output is regenerated from an accepted source; it is never
  patched to appear current.
- A normative change to architecture flow, safety/privacy/rights posture,
  component responsibility, contract semantics or consumers, external-system
  authority, version-feedback custody, logical owner/concurrence, or a held
  dependency must reopen ARCHITECTURE first.
- A normative change to a specification, unknown dependent set, owner,
  concurrence, controlled term, or hold/exit condition must reopen
  SPECIFICATION_BASELINE (and its parent requirement when applicable) before
  ARCHITECTURE and this allocation may change.
- No author may self-approve a safety, privacy, rights, accounting, generated,
  or external-handoff change.

## 14. Future work-package and integration rules

No work package is created or authorized by this baseline. Because every
planned implementation boundary is unborn, work-package execution and parallel
work remain forbidden until later controlled artifacts and accepted work
packages make them eligible.

Every future work package must satisfy all of the following:

1. Select exactly one scope class: **package**, **module**, **interface**,
   **generated artifact**, or **discovery**. A work package cannot combine
   classes to route around review.
2. Name exactly one primary `PKG-*` boundary (or one discovery owner before a
   boundary decision), one accountable owner, one dedicated worktree, exact
   allowed paths, and exact forbidden paths.
3. Name its parent fixed digests, objective, entry evidence, applicable open
   holds, stop condition, rollback/migration posture, and planned validation
   level/evidence. Planned or unavailable commands cannot be reported as run.
4. A discovery work package is read-only unless separately authorized and must
   stop at the named evidence question, time/evidence bound, and decision
   destination. It cannot create implementation, close a hold, or silently
   become another scope class.
5. A package or module work package retains the component's semantic owner and
   concurrence even when code is physically co-located.
6. An interface work package requires fixed `INTERFACES.md` first and cannot
   invent a field, encoding, type, signature, default, compatibility rule, or
   consumer.
7. A generated-artifact work package may operate only from its accepted source
   of truth using the later accepted generator and command; the generated path
   is output-only and never hand-edited.
8. Any cross-boundary work package names every integration point, exact
   controlled `IF-*` crossing, producing and consuming owners, failure and
   version semantics, and requires an accepted `INTEGRATION_PLAN.md` before
   integration begins.
9. Cross-boundary security/privacy, rights, accounting, review, handoff, or
   external-system work requires every applicable independent role and cannot
   waive a failed gate by majority agreement.
10. Tests and fixtures are separately scoped to `PKG-TST-001`; product work
    never edits or imports them for convenience. Generated outputs are
    separately scoped to `PKG-GEN-001`.

Parallel future work packages require an accepted common baseline commit,
disjoint primary boundaries and allowed-path sets, separate owners, separate
worktrees, explicit integration order, and no shared uncommitted dependency.
They remain forbidden while the packages, modules, interfaces, tests,
fixtures, generated paths, and worktrees described here are unborn.

## 15. Alternatives considered

### One crate per logical component

Rejected as premature. Twelve crates would encode coordination overhead before
interfaces or implementation evidence exists and would confuse logical
ownership with physical packaging.

### One monolithic product crate

Rejected. It would obscure privacy admission, accounting authority, review
non-mutation, external handoff, and the dependency direction needed to prevent
unsafe cycles.

### Generic shared/common crate

Rejected. No stable reuse evidence exists, and early extraction could hide
domain ownership or merge retirement and disability semantics. A future
shared boundary requires at least three independent domain implementations
demonstrating the same non-domain invariant, a fixed controlled contract before
any shared implementation, a named owner, explicit dependency direction, and
review of every moved rule. Eligibility, adequacy, service, payment, rights,
retirement, disability, accounting, pathway, and handoff semantics remain in
their accountable domain boundaries and may not migrate into the shared layer.

### Put tests, generated artifacts, or Taxlane inside product crates

Rejected. Tests must remain consumers, generated outputs must remain
derivative, and Taxlane is an external system with an explicit held adapter
seam.

## 16. Risks, migration, and revisit triggers

Current risks are premature interface assumptions, hidden cycles between
review and handoff, accidental generic-domain abstractions, generated output
becoming source truth, and physical co-location being mistaken for semantic
merger. The controls above keep those risks visible while interfaces and
implementation remain deferred.

There is no current code migration because no implementation boundary exists.
If code is later discovered or introduced, migration must inventory its actual
dependencies, map every item to one boundary, preserve history where
practical, add tests from the independent test boundary, and use an accepted
work package with rollback evidence.

Revisit this baseline when any of the following occurs:

- INTERFACES proves an allowed flow cannot be made cycle-free;
- implementation evidence demonstrates a boundary has multiple independent
  release or ownership cadences;
- stable reuse evidence justifies a narrowly owned extraction;
- a held unknown closes and materially changes custody or external handoff;
- a new interface, external system, generated-artifact class, or deployment
  unit is proposed; or
- privacy, rights, retirement/disability separation, accounting authority, or
  no-person-path guarantees cannot be preserved.

## 17. Review posture

This document is review-ready but not fixed. It establishes a minimal planned
physical baseline, allocates all fixed logical components and interfaces, and
declares an exhaustive deny-by-default dependency policy. It intentionally
stops before manifests, directories, packages, APIs, tests, generators,
work-package execution, release, or repository actions.

## WP-WEB-002 delivery edge

The accepted frozen SSA browser package adds the internal anchor-web ->
anchor-program edge solely to replay SEM-003 source selection. No cross-repo
Rust dependency, admission contract, reusable policy engine or canonical
source-spine hold is introduced or advanced. Existing native semantics remain.
