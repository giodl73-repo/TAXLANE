# ANCHOR Interface Control Baseline

## 1. Status and controlled inputs

Repo: ANCHOR

Assignment: `ASG-ANCHOR-INTERFACES-001`

State: **review-ready encoding-neutral baseline; not a fixed point**.

Controlled fixed package-boundary input SHA-256:
`b84a89d3fede511023e144b0f5e19e81290cc515d807bcf13410cd373545739d`

Controlled fixed architecture input SHA-256:
`172f2294a52a1b052a6a9840b6a5f88e123e20be975bb29623e89251d0f44742`

This baseline controls exactly the 13 semantic interface identifiers fixed by
the specification and architecture. It refines their semantic payload groups,
state, compatibility, ownership, and planned verification without changing a
producer, consumer, physical dependency, hold, or authority boundary.

## 2. Scope and explicit deferrals

`v1` identifies the first controlled **semantic** version. It is not a claim
about bytes, wire format, source compatibility, binary compatibility, or an
implemented API.

The following remain expressly deferred to DESIGN, later verification
planning, accepted work packages, implementation, or the named open unknowns:

- Rust types, traits, functions, module declarations, crate exports, feature
  flags, error enums, and dependency crates;
- JSON, schema, or database field spellings; serialization; ordering of bytes;
  file formats; paths; config; environment variables; and migration syntax;
- CLI commands, flags, process invocation, transport, protocol, service,
  runtime, storage, database, retention technology, deployment, and release;
- algorithms, models, calculation procedures, numeric thresholds, tolerances,
  measures, taxonomies, cadence values, and fallback/default values; and
- the LaneEvidencePack field mapping and all Taxlane admission, combination,
  allocation, rebalancing, and rate behavior.

No Cargo manifest, Rust source, schema, fixture file, generator, interface
implementation, database, or command is created or authorized here.

## 3. Encoding-neutral common semantic envelope

Every active interface **MUST** carry every applicable required common-envelope
group below as one conjunctive control set. An interface-specific record may
add controls but cannot omit, weaken, or relocate a required common group.
The envelope contains only non-domain control metadata: it binds meaning to
identity and custody and cannot become a generic domain model or shared
implementation crate.

| Classification | Allowed semantic metadata group | Rule |
|---|---|---|
| required | Controlled interface identity and semantic version | Must equal one of the 13 IDs in section 5; no alias or implicit version. |
| required | Producer component and physical-custodian identity | Must match sections 5 and 6; co-location cannot broaden production or consumption. |
| required | Artifact semantic identity, immutable artifact version, and exact content digest | A changed artifact is a successor with a new digest; no in-place mutation. |
| required | Exact input/source identities and digests plus custody/provenance bond | A broken or stale bond holds or rejects every dependent branch. |
| required | Opaque context identity and digest | Binds the applicable cohort, period, horizon, join, analytic/review context, and use without placing domain values in the common envelope. |
| required | Controlled posture | Distinguishes `result`, `null`, reviewed `not_applicable`, `held`, `rejected`, and `superseded` where the owning interface permits them. |
| required | Accountable owner, required-concurrence identities/postures, and applicable review identities | Missing, stale, conflicted, negative, or self-approved required decisions block promotion. |
| conditional | Predecessor, successor, and supersession identities | Required exactly when the artifact corrects, replaces, or follows another artifact, or participates in feedback/lifecycle flow; prohibited from fabrication for a true first version. |
| conditional | Expiry/re-review posture and evidence pointers | Required exactly when an accepted source, privacy, scenario, observation, review, or handoff control gives the artifact a validity period, cadence, material-change trigger, or re-review obligation; otherwise absent rather than defaulted. |
| conditional | Minimum failure audit metadata | Permitted exactly when posture is `held` or `rejected`, or is `superseded` because a stale condition has an accepted successor, and independent privacy review accepts the metadata as minimum and non-reconstructive; otherwise absent. It contains only identity, safe reason class, date/posture, and no rejected content. |
| prohibited | Domain values, units, measures, thresholds, taxonomies, cohort definitions, service stages, accounting ledgers, pathway values, or handoff fields | These remain in the owning interface-specific semantic group and cannot be erased or generalized. |
| prohibited | Person records, histories, medical/employee evidence, quasi-identifying cells, unsafe joins, rejected values/content, or reconstructive digests/recipes | Never ingested, retained, derived, or emitted. |
| prohibited | Defaults, zero substitution, inferred concurrence, inferred Taxlane state, release permission, official/legal/actuarial authority, or implementation details | The envelope carries posture; it cannot manufacture meaning or authority. |

The sole exception is dormant `IF-XREL-001.v1`: it carries only its controlled
dormant identity/version, custodian, and no-flow governance posture and carries
none of the active common envelope. Any activation is breaking and must first
create a separately authorized successor chain. `IF-HND-001.v1` remains active
even while no-emission/held, so it receives the full applicable common set.

The common envelope is a semantic requirement only. Its physical
representation and whether it becomes any reusable implementation type remain
deferred. A future shared implementation additionally remains subject to the
three-independent-domain and contract-before-code gate in
`PACKAGE_BOUNDARIES.md`.

## 4. Common state, failure, and invalidation semantics

Each detailed record in section 6 applies these meanings and states its
interface-specific restrictions:

| State | Controlled meaning |
|---|---|
| `result` | A complete domain result under its named methods and gates. It is not automatically promoted, realized, admitted, or released. |
| `null` | A valid reviewed no-result/no-supported-effect branch where the owning specification permits it. It is not missing and never becomes zero. |
| `not_applicable` | Allowed only for a genuinely inapplicable field or branch with reason, owner, evidence, and independent review. It cannot replace missing required content. |
| `held` | Required meaning, method, evidence, owner, concurrence, compatibility, or an open hold is unresolved. Downstream promotion stops while history remains. |
| `rejected` | Unsafe, prohibited, irreconcilable, rights/floor-failing, or contract-incompatible input cannot be used. Rejected content is not retained; only permitted minimum failure metadata may remain. |
| `superseded` | An immutable prior version remains reproducible but cannot be consumed as current. Its accepted successor and reason are explicit. |

`stale` is not a controlled posture. It is an invalidation reason or condition:
attempted current use becomes `held` or `rejected` according to the owning
failure rule, while a prior artifact with an accepted successor becomes
`superseded`. The stale reason remains explicit and fail-closed.

Fail-closed behavior is uniform: missing required content holds; prohibited or
unsafe content rejects; a stale identity/digest/context invalidates every bound
downstream artifact and review, producing `held`, `rejected`, or—when an
accepted successor exists—`superseded` posture with the stale reason; absent concurrence or a failed
privacy/rights/floor gate blocks promotion; and feedback creates a successor
through custody rather than editing a prior version. Errors are semantic
postures, not concrete error types.

## 5. Exact interface inventory

The authorized-consumer column is exhaustive. Physical access follows the
fixed package registry; co-location inside `PKG-DOM-001` or `PKG-PATH-001`
grants no additional logical consumer.

| Fixed ID | Controlled specification basis | Status | Physical custodian | Logical semantic producer | Exact authorized consumers |
|---|---|---|---|---|---|
| `IF-SRC-001.v1` | `SPEC-SCP-001`; `SPEC-DAT-001`; `SPEC-DAT-003`; `SPEC-VFY-001` | controlled; planned/unimplemented; privacy-dependent use held | `PKG-CUST-001` | `ARCH-CUST-001` | `ARCH-SCN-001`, `ARCH-ADQ-001`, `ARCH-SRV-001`, `ARCH-EMP-001`, `ARCH-PAY-001`, `ARCH-ACC-001`, `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-HND-001`, and `ARCH-REV-001` |
| `IF-PRIV-001.v1` | `SPEC-DAT-002` | controlled privacy gate; held by `TBD-PRIV-001` | `PKG-CUST-001` | `ARCH-CUST-001` | `ARCH-SCN-001`, `ARCH-ADQ-001`, `ARCH-SRV-001`, `ARCH-EMP-001`, `ARCH-PAY-001`, `ARCH-ACC-001`, `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-HND-001`, and `ARCH-REV-001`; no release consumer |
| `IF-XREL-001.v1` | `SPEC-DAT-002`; `SPEC-VFY-001` | controlled placeholder; dormant | `PKG-CUST-001` | none; `ARCH-CUST-001` is dormant custodian only | none |
| `IF-SCN-001.v1` | `SPEC-SCN-001`–`003` | controlled; planned/unimplemented; held by named methods | `PKG-DOM-001` | `ARCH-SCN-001` | `ARCH-ADQ-001`, `ARCH-SRV-001`, `ARCH-ACC-001`, `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-REV-001` |
| `IF-ADQ-001.v1` | `SPEC-ADQ-001`–`002` | controlled; planned/unimplemented; held by adequacy definitions | `PKG-DOM-001` | `ARCH-ADQ-001` | `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-REV-001` |
| `IF-SRV-001.v1` | `SPEC-SRV-001`–`004` | controlled; planned/unimplemented; service/path methods held | `PKG-DOM-001` | `ARCH-SRV-001` | `ARCH-PAY-001`, `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-REV-001` |
| `IF-EMP-001.v1` | `SPEC-EMP-001`–`002` | controlled; planned/unimplemented; incidence methods held | `PKG-DOM-001` | `ARCH-EMP-001` | `ARCH-CND-001`, `ARCH-ACC-001`, `ARCH-ADP-001`, `ARCH-REV-001` |
| `IF-PAY-001.v1` | `SPEC-PAY-001`–`002` | controlled; planned/unimplemented; taxonomy/bridge held | `PKG-DOM-001` | `ARCH-PAY-001` | `ARCH-CND-001`, `ARCH-ACC-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-REV-001` |
| `IF-ACC-001.v1` | `SPEC-ACC-001`–`003` | controlled; planned/unimplemented; accounting schema held | `PKG-ACC-001` | `ARCH-ACC-001` | `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-HND-001`, `ARCH-REV-001`; `ARCH-SCN-001` only through `ARCH-CUST-001` in version `n+1` |
| `IF-ADP-001.v1` | `SPEC-ADP-001`–`004` | controlled; planned/unimplemented; pathway methods held | `PKG-PATH-001` | `ARCH-ADP-001` | `ARCH-DEL-001`, `ARCH-HND-001`, `ARCH-REV-001` |
| `IF-DEL-001.v1` | `SPEC-SRV-005`; `SPEC-CND-002`–`003`; `SPEC-ADP-003` | controlled; planned/unimplemented; delivery criteria held | `PKG-PATH-001` | `ARCH-DEL-001` | `ARCH-HND-001` and `ARCH-REV-001` in version `n`; `ARCH-ADP-001` only through `ARCH-CUST-001` in version `n+1` |
| `IF-REV-001.v1` | `SPEC-VFY-001`–`003` | controlled sidecar gate; planned/unimplemented | `PKG-REV-001` | `ARCH-REV-001` | each applicable promotion controller in `ARCH-CUST-001`, `ARCH-SCN-001`, `ARCH-ADQ-001`, `ARCH-SRV-001`, `ARCH-EMP-001`, `ARCH-PAY-001`, `ARCH-ACC-001`, `ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, and `ARCH-HND-001`; `ARCH-HND-001` is explicitly included |
| `IF-HND-001.v1` | `SPEC-HND-001`–`002` | controlled; no-emission/held while `TBD-HND-001` is open | `PKG-HND-001` | `ARCH-HND-001` | external Taxlane admission boundary only |

## 6. Detailed interface controls

### 6.1 `IF-SRC-001.v1` — source and evidence custody

**Purpose and preconditions:** Convey only admitted source identity, version,
evidence posture, custody, provenance, derivation, and supersession after
public-aggregate admission and applicable privacy review. Every derived or
changed artifact, including a custody transformation, requires fresh exact
digest/context custody before downstream use.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Stable source/artifact identity and version; exact digest; publisher; access date; vintage; geography; cohort granularity; units and denominators; update cadence; limitations; evidence label/posture; custody and provenance chain; derivation identity; and suppression/broadening provenance. `TBD-PRIV-001` blocks unsafe admission semantics. |
| conditional | Safe synthetic-fixture label exactly for a controlled synthetic fixture; privacy-reviewed minimum rejection metadata exactly for `held`/`rejected` posture or `superseded` posture caused by stale invalidation; predecessor/successor identity exactly for source revision, derivation, suppression, or broadening. |
| prohibited | Rejected/unadmitted values or content, person/linkable material, receipt-as-source substitution, missing-as-zero, or any release/admission decision. |

**Identity, state, and failure:** Every value bonds to exact source and
derivation digests. A complete admitted record is `result`; `null` or reviewed
N/A may describe only an allowed domain posture, never missing custody.
Missing custody holds; mismatch/unsafe input rejects; correction creates a
successor and invalidates bound downstream artifacts and reviews.

**Governance and harm:** Public-data steward accountable; no additional
concurrence beyond settled custody ownership. Citation, privacy, scope, and
affected-domain reviewers test provenance, minimization, unsafe reuse, and
reconstructive failure custody.

**Compatibility:** Stable identities, posture meanings, provenance, and
supersession are immutable. Changing any of them is breaking; optional control
metadata is compatible only under section 8.

**Planned fixture matrix — unexecuted (`VER-IF-SRC-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| positive / round-trip | Complete required metadata, custody, provenance, derivation, and suppression/broadening history survive semantic round-trip | `result`; identical meaning and bonds |
| omission / mismatch | Each required source group omitted in turn; digest or context mismatch | `held` for omission; `rejected` for mismatch; no downstream flow |
| stale / supersession | Prior digest or superseded source presented as current | attempted use `held` or `rejected`; prior source `superseded` when its successor is accepted; stale reason retained; dependents invalidated |
| bypass / unsafe | Custody transformation self-exemption or prohibited content | `rejected`; only permitted minimum metadata retained |

### 6.2 `IF-PRIV-001.v1` — privacy posture gate

**Purpose and preconditions:** Gate an already identified artifact for its
exact digest, source version, cohort, join, artifact context, audience/use, and
expiry. It is a posture interface, never a carrier or substitute for domain
values. Its exact logical consumers are `ARCH-SCN-001`, `ARCH-ADQ-001`,
`ARCH-SRV-001`, `ARCH-EMP-001`, `ARCH-PAY-001`, `ARCH-ACC-001`,
`ARCH-CND-001`, `ARCH-ADP-001`, `ARCH-DEL-001`, `ARCH-HND-001`, and
`ARCH-REV-001`; no shorthand, co-location, review participation, or gate use
adds a consumer. HND requires this privacy gate whenever its candidate,
mapping, rejection metadata, or handoff context makes privacy applicable.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Exact reviewed artifact/source/cohort/join/context identity bonds; direct, small-cell, rare-combination, differencing, composition, linkage, reconstruction, expiry, and re-review posture. All operative values remain held by `TBD-PRIV-001`. |
| conditional | Suppression/broadening provenance exactly when an admitted transformation suppresses or broadens content; minimum non-reconstructive failure metadata exactly for `held`/`rejected` posture or `superseded` posture caused by stale invalidation and only when independently accepted. |
| prohibited | Source/domain values, unsafe joins/cells, reconstructive detail, inherited posture after content/context change, or release permission. `null` and N/A cannot replace a required privacy decision. |

**Identity, state, and failure:** A passing posture is a gate `result`, not a
domain result. Absent or unresolved is `held`; stale, failed, unsafe, expired,
or mismatched is `rejected`. Any content, join, cohort, audience/use, or context
change creates a successor review and invalidates downstream use.

**Governance and harm:** Privacy & Identity Minimization assurance owner is
accountable and independent. Citation, scope, cohort/distribution, affected
stakeholder, and methodology lenses test linkage, differencing, composition,
reconstruction, expiry, and context loss.

**Compatibility:** A posture is compatible only with the exact reviewed bond.
Threat class, aggregation control, expiry, join/cohort/use context, or posture
meaning changes are breaking.

**Planned fixture matrix — unexecuted (`VER-IF-PRIV-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| positive / round-trip | Exact digest/source/cohort/join/use/expiry gate and permitted posture metadata round-trip | gate `result`; no domain value carried |
| adversarial composition | Small-cell, rare-combination, differencing, linkage, or reconstruction risk | `rejected`; no unsafe retention or flow |
| stale / context mismatch | Expired posture or changed content, cohort, join, audience, use, or HND context | `rejected`; every bound dependent invalidated |
| bypass | Privacy posture used as domain value, release permission, or omitted at an enumerated consumer | `rejected`; no flow |

### 6.3 `IF-XREL-001.v1` — dormant cross-release placeholder

**Purpose and preconditions:** Preserve a semantic placeholder only. There is
no active producer, consumer, review bond, artifact, outbound edge, approval,
emission, or current release authority.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Dormant identity/version and no-flow posture only. |
| conditional | None while dormant. `TBD-PRIV-001` would remain necessary but never sufficient under separately authorized future release requirements. |
| prohibited | Every product/domain value, release artifact, producer/consumer route, approval, emission, inherited privacy pass, and result/null/N/A/held/rejected payload. |

**Identity, state, and failure:** Only `dormant` is valid. Any attempted
producer, consumer, content, round-trip, or emission is rejected and creates no
retained release artifact. Activation requires separate release authority,
requirements and specification fixed points, architecture/package/interface
change control, and fresh independent privacy, citation, scope, stakeholder,
and methodology review.

**Governance and harm:** Privacy & Identity Minimization assurance owner is
dormant custodian, not producer. Citation and Scope Keeper review cannot
activate release, and stakeholder approval cannot grant authority.

**Compatibility:** Any activation or change in source, cohort, join,
suppression, artifact, audience, release context, or digest is breaking and
requires a new authorized chain.

**Planned fixture matrix — unexecuted (`VER-IF-XREL-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| dormant inspection | Controlled identity/custodian/no-flow posture only | dormant posture; no active envelope or artifact |
| changed release / differencing / linkage | Changed artifact, composition, audience, join, suppression, or release context | attempted activation `rejected`; no output |
| route creation | Any producer, consumer, review bond, or emission attempt | `rejected`; no retained release artifact |
| authority bypass | Prior privacy/review pass treated as release permission | `rejected`; separately authorized chain required |

### 6.4 `IF-SCN-001.v1` — scenario and projection envelope

**Purpose and preconditions:** Carry compatible version-`n` rules, scenario
components, horizon roles, uncertainty/downside, cited-baseline reconciliation,
residual, probability posture, and evidence state after source/privacy gates.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Rule/scenario component identities and versions; near/medium/long horizon roles; uncertainty method/posture; downside; baseline/reconciliation/residual; period/cohort/unit/price-year/PV compatibility. Held by `TBD-SCN-001`, `TBD-SRC-001`, and `TBD-ACC-001`. |
| conditional | Evidence-supported probability or reasoned independently reviewed N/A; predecessor/successor for changed assumptions and custody-mediated accounting feedback. |
| prohibited | Unsupported probability, implicit horizon/method/default, incompatible basis combination, or same-version ACC-to-SCN feedback. |

**Identity, state, and failure:** Result/null/reviewed N/A retain component and
method identities. Missing method/evidence/downside/reconciliation/compatibility
holds. Changed assumptions create a successor; ACC reconciliation from `n`
returns through custody only to SCN `n+1`, never in-place.

**Governance and harm:** Rule and scenario steward with Retirement-system
actuary for actuarial/horizon meaning; neither changes the other's meaning
unilaterally. Citation, numeracy, public-finance, future-beneficiary/taxpayer,
and methodology review test assumptions, reconciliation, tails, and false
precision.

**Compatibility:** Component kinds, horizon roles, method identity, probability
posture, residual/tolerance meaning, discount/PV basis, and supersession are
breaking surfaces.

**Planned fixture matrix — unexecuted (`VER-IF-SCN-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| manifest / reproduction | Complete versioned components and three horizons reproduce deterministically against cited baseline | `result`; same semantic result and reconciliation posture |
| missing / unsupported | Missing component, method, evidence, downside, or unsupported probability | `held`; no downstream projection flow |
| N/A | Reasoned independently reviewed N/A versus missing evidence disguised as N/A | reviewed N/A preserved; disguised missing `held` |
| incompatible basis | Period, cohort, unit, price-year, PV, horizon, or reconciliation basis conflict | `held`; no comparison or aggregation |
| stale / bypass | Stale baseline or same-version ACC-to-SCN feedback | `held`; custody-mediated successor required |

### 6.5 `IF-ADQ-001.v1` — six-facet adequacy envelope

**Purpose and preconditions:** Carry six independent adequacy facet postures
after source/privacy/scenario gates without composite substitution or
cross-facet inference.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Poverty, replacement, housing, caregiving, health-interaction, and longevity-risk identities; for each: definition/method, source, cohort, denominator, unit, horizon, distribution/tail, uncertainty, procedure, and review. Held by `TBD-ADQ-001`. |
| conditional | Per-facet `result`, valid `null`, or reasoned reviewed N/A under the accepted method version. |
| prohibited | Composite replacement score, omitted facet, another facet supplying missing meaning, cross-facet inference, or person-level conclusion. |

**Identity, state, and failure:** Each facet has a separate identity and state.
Missing facet, definition, procedure, source, tail, or review holds the whole
adequacy/candidate promotion; a rejected unsafe facet cannot be inferred from
another. Supersession preserves all prior facet postures.

**Governance and harm:** Cohort and adequacy analyst accountable. Aging &
Adequacy, privacy, distribution/rights, retiree, disabled-claimant,
future-beneficiary/taxpayer, and numeracy lenses test omissions, tails, and
harmful composites.

**Compatibility:** Facet identity, definition/procedure, measure, tail rule,
floor, method version, or N/A semantics change is breaking.

**Planned fixture matrix — unexecuted (`VER-IF-ADQ-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| six-facet / round-trip | All six independent facet states, including valid null/reviewed N/A, survive round-trip | six separate postures preserved |
| omission | Each facet, source, tail, or review omitted in turn | whole adequacy/candidate promotion `held` |
| missing definition | A facet lacks its accepted definition/method | `held`; no cross-facet inference |
| missing procedure | A facet lacks its accepted decision procedure | `held`; no default procedure |
| composite / inference | Composite substitutes for facets or one facet supplies another | `rejected`; no promotion flow |

### 6.6 `IF-SRV-001.v1` — service, rights, and appeal paths

**Purpose and preconditions:** Convey distinct aggregate retirement and
disability service paths, dimensions, floors, stages/outcomes, degraded
posture, and concurrence. The two paths never share identity or support
cross-path inference.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Separate retirement/disability path and version identities; each stage identity, accountable stage owner, entry/exit denominator, wait, transition, handoff, drop-off, and outcome; access, burden, timing, accommodation, notice, continuity, correction, review, appeal, understandability, predictability, payment accuracy, and channel-access dimensions; sources, horizons, tails, floors, degraded posture, and restoration. Held by `TBD-SRV-001`, `TBD-DIS-001`, `TBD-PAY-001`, and for operational/degraded content `TBD-OPS-001`. |
| conditional | Result/null/reviewed N/A only where the accepted path/dimension procedure permits; surge, outage, rule/source change, and restoration posture. |
| prohibited | Person trajectory, path merge, cross-path inference, missing/failed floor treated as N/A, approval-count proxy for integrity, or fiscal override of rights. |

**Identity, state, and failure:** Path, stage, outcome, denominator, and floor
versions remain separate. Missing dimension/concurrence holds; failed
non-waivable floor rejects candidate promotion under the accepted procedure;
broken handoff is contained to its path. A successor never rewrites the other
path or prior version.

**Governance and harm:** Benefits operations and Disability access analysts
retain their accountable meanings; Payment-integrity reviewer concurrence is
required for outcome, error, recovery, and appeal taxonomy. Distribution/
Disability Rights & Appeals assurance plus retiree, disabled-claimant,
frontline-worker, worker/caregiver, privacy, and methodology lenses test access,
contestability, burden, and floors.

**Compatibility:** Stage/outcome/error taxonomy, path identity, measure,
denominator, floor, accommodation, notice, continuity, appeal, degraded rule,
or required concurrence change is breaking.

**Planned fixture matrix — unexecuted (`VER-IF-SRV-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| conservation / round-trip | Retirement and disability stages, owners, waits, drop-offs, handoffs, dimensions, and outcomes remain separate | both paths preserved without inference |
| dimension / floor | Missing dimension or non-waivable floor; failed floor | missing `held`; failed floor `rejected` under accepted TBD procedure; no promotion |
| degraded / restoration | Outage, surge, degraded service, and restoration with missing readiness or restoration evidence | affected path `held`; no healthy-path substitution |
| held versus rejected | Same incomplete and unsafe cases evaluated under the future accepted procedure | exact future procedure decides; no default while TBD open |
| taxonomy / concurrence | Stale taxonomy or missing Payment-integrity concurrence | `held`; no downstream flow |
| path bypass | Merge or retirement-to-disability inference | `rejected`; identities remain separate |

### 6.7 `IF-EMP-001.v1` — employer and incidence envelope

**Purpose and preconditions:** Convey only aggregate employer, worker,
caregiver, program, intergovernmental, and other-lane handoff/incidence effects
after source/privacy gates.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Aggregate segment identities and explicit employer, payroll, covered-work, contribution, record, correction, caregiving, and benefit-service handoff boundaries; separated incidence, burden, delay, behavioral uncertainty, unit/denominator, distribution, and tail groups for each boundary. Held by `TBD-EMP-001` and accounting compatibility under `TBD-ACC-001`. |
| conditional | Reviewed null/N/A for genuinely unsupported or inapplicable aggregate effects with reason and evidence. |
| prohibited | Person linkage, employee/claimant record, cost shift relabelled as efficiency, hidden tail, or silent cross-lane netting. |

**Identity, state, and failure:** Result/null/N/A remain segment-specific.
Person-linkable input rejects; missing incidence boundary, unit, denominator,
uncertainty, or tail holds; unresolved cost shift blocks efficiency/net-pressure
use. Changed segments/methods create successors and invalidate downstream
accounting with an explicit stale reason.

**Governance and harm:** Employer and labor analyst accountable. Labor &
Employer Economist, employer/payroll, worker/caregiver, privacy, distribution,
and numeracy lenses test linkage, incidence, tail harm, and cost shifting.

**Compatibility:** Segment, handoff, incidence class, burden/labor method, unit,
denominator, tail, or privacy boundary changes are breaking.

**Planned fixture matrix — unexecuted (`VER-IF-EMP-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| round-trip | All aggregate boundary, incidence, party, uncertainty, and tail groups survive | `result`; separated meaning preserved |
| no-linkage | Person or employee/claimant record linkage attempted | `rejected`; no unsafe retention |
| reconciliation | Employer/payroll/covered-work/contribution/record/correction/caregiving/service handoff mismatch | `held`; no accounting flow |
| tail / cost shift | Missing tail or burden shifted/relabelled as efficiency | `held`/`rejected`; no efficiency claim |
| stale / netting bypass | Stale segment/method or silent cross-lane netting | `held`; downstream accounting invalidated |

### 6.8 `IF-PAY-001.v1` — payment-integrity and realization bridge

**Purpose and preconditions:** Preserve distinct error, prevention, correction,
recovery, hardship, notice, appeal, unresolved, and gross-to-realization
quantities without premature netting or rights erosion.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Error/state taxonomy and transitions; due-process/rights-floor posture; gross exposure, preventable, correctable, legally recoverable, practically realizable, collected, reversed, and net-public-effect groups; cost, timing, uncertainty/downside, reconciliation, and double-count posture. Held by `TBD-PAY-001` and `TBD-ACC-001`. |
| conditional | Result/null/reviewed N/A under accepted taxonomy; recovery posture only with notice, appeal, hardship, cost, and timing intact. |
| prohibited | Gross exposure as savings, denial/abandonment/unresolved exit as integrity gain, weakened appeal/access, claimant burden or shifted workload as savings, or silent netting. |

**Identity, state, and failure:** State/taxonomy and bridge versions are pinned.
Missing taxonomy, transition, cost, timing, uncertainty, right, appeal,
reconciliation, or concurrence holds integrity/savings claims. Rejected rights-
failing branches remain distinct; a successor preserves earlier state history.

**Governance and harm:** Payment-integrity and due-process reviewer accountable;
Fiscal and economics analyst concurrence required for bridge/accounting meaning.
Distribution/rights, disabled-claimant, retiree, frontline-worker,
worker/caregiver, public-finance, and numeracy lenses test hardship, false
savings, recovery, and burden.

**Compatibility:** Taxonomy/state, realization bridge, recovery/hardship,
notice/appeal, cost/timing, double-count/accounting meaning, rights floor, or
required concurrence change is breaking.

**Planned fixture matrix — unexecuted (`VER-IF-PAY-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| state / arithmetic / round-trip | Complete state transitions and separated bridge quantities reconcile and round-trip | `result`; quantities remain distinct |
| prohibited savings | Gross exposure, denial, abandonment, burden, or shifted work treated as savings | `rejected`; no savings flow |
| recovery / rights | Missing hardship, notice, appeal, recovery authority, cost, or timing | `held`; rights failure `rejected` |
| accounting / double count | Bridge fails reconciliation or duplicates an ACC/ADP effect | `held`; comparison, aggregation, and handoff blocked |
| concurrence | Required Fiscal/economics concurrence absent or stale | `held`; no downstream accounting meaning |

### 6.9 `IF-ACC-001.v1` — accounting and reconciliation envelope

**Purpose and preconditions:** Convey reconciled trust/account stocks and flows,
dimensional metadata, separated ledgers, residuals, cohorts, horizons,
distribution, and compatible null/N/A after all upstream gates.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Opening/inflow/outflow/interest-or-valuation/transfer/closing identities; depletion and exhaustion identities/postures; cited aggregate and exact reconciliation bond; financing authority and transition posture; unit, denominator, account/budget basis, nominal/real basis, price year, horizon, PV reference, residual, cohort/distribution; separate gross need, realizable savings, external benefit, contributions/lawful receipts, collection/financing/transition/risk cost, transfers, and net-public-pressure ledgers. Held by `TBD-ACC-001`, `TBD-DST-001`, and `TBD-SCN-001`. |
| conditional | Explicit alternative financing boundary and reviewed N/A for a non-trust program; compatible null; predecessor-linked reconciliation feedback for SCN `n+1`. |
| prohibited | Incompatible merge, false netting, hidden residual/tail, external benefit/private revenue as public receipt without authority, same-version ACC-to-SCN mutation, or fiscal override of privacy/rights. |

**Identity, state, and failure:** Every quantity binds dimensions and ledger
identity. Broken identity, incompatible basis, unresolved residual, missing
alternative boundary, absent actuarial concurrence, stale feedback, or in-place
SCN mutation holds. ACC `n` feedback enters custody and creates SCN `n+1`;
prior accounting remains immutable.

**Governance and harm:** Public Finance & Solvency Steward accountable;
Retirement-system actuary concurrence required for cohort, horizon, and
distribution semantics. Numeracy, citation, future-beneficiary/taxpayer,
employer/payroll, worker/caregiver, and methodology lenses test identities,
incidence, tails, residuals, and false netting.

**Compatibility:** Accounting identity, ledger class, dimensions/bases,
residual, distribution, cohort/horizon, N/A, stock-flow, or concurrence change
is breaking.

**Planned fixture matrix — unexecuted (`VER-IF-ACC-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| identity / round-trip | Stock-flow, cited aggregate, depletion/exhaustion, separated ledgers, cohorts, and horizons reconcile and round-trip | `result`; identities and residual preserved |
| incompatibility / false netting | Dimension/basis conflict, unauthorized receipt, ledger merge, or double count | `held`; no comparison, aggregation, or handoff |
| residual | Unresolved or hidden residual | `held`; downstream artifacts invalidated |
| N/A | Valid reviewed non-trust N/A with alternative financing boundary versus missing boundary | N/A preserved; missing boundary `held` |
| actuarial concurrence | Cohort/horizon/distribution concurrence missing, stale, or self-supplied | `held`; no downstream flow |
| feedback | Stale predecessor or same-version ACC-to-SCN mutation | `held`; only custody-mediated SCN successor allowed |

### 6.10 `IF-ADP-001.v1` — adaptive pathway envelope

**Purpose and preconditions:** Carry six separate non-additive pathways,
diagnostic peer comparison, lifecycle and valid-null custody after compatible
domain/accounting inputs and required gates.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Pathway class and identity; mechanism/baseline; peer comparator functional match, institutional/rule differences, cohort normalization, coverage/benefit basis, financing basis, price-year/PPP treatment where applicable, vintage, uncertainty, and non-comparable portion; near/medium/long horizons; uncertainty/downside; transition/implementation cost; floors/distribution; overlap; observation/reopen control; lifecycle/disposition; applicable concurrence. Held by `TBD-ADP-001`, `TBD-SCN-001`, `TBD-ACC-001`, `TBD-SRV-001`, `TBD-OBS-001`, `TBD-CND-001`, and `TBD-OPS-001`. |
| conditional | Realization owner/schedule for non-null; observation/custody owner for null; reviewed N/A only for genuinely inapplicable null realization fields; predecessor/successor for preserve/revise/hold/retire/replace. |
| prohibited | Pathway auto-combination, peer-to-target/savings/rate conversion, fabricated owner/schedule/cadence/value, null omission, stale lifecycle, or fiscal/Taxlane authority. |

**Identity, state, and failure:** Each pathway and null has its own immutable
version. Missing completeness/concurrence holds. `result`, `null`, reviewed N/A,
held, rejected, and superseded remain distinct. Observation/disposition returns
through custody for a successor; no same-version feedback or in-place edit.

**Governance and harm:** Fiscal and economics analyst accountable. Required
concurrence: Retirement-system actuary and Scope Keeper for comparator/
authority; Role review steward for realization/null/lifecycle; ANCHOR maintainer
for cadence/reopen; Fiscal and economics analyst for pathway/accounting. All
affected role lenses test peer misuse, floors, distribution, overlap,
non-additivity, realization, and staleness.

**Compatibility:** Pathway/accounting class, comparator/authority, horizon,
realization/null, overlap, cadence/reopen, lifecycle, disposition, or
concurrence allocation changes are breaking.

**Planned fixture matrix — unexecuted (`VER-IF-ADP-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| non-additivity / conversion | Pairwise and multi-path combination or peer-gap conversion to savings/target/allocation/rate | `rejected`; pathways remain separate |
| comparator | Missing functional match, institutional/rule difference, cohort normalization, coverage/benefit, financing, price-year/PPP, vintage, uncertainty, or non-comparable portion | `held`; no comparator-derived promotion |
| authority | Peer result used as authority or Taxlane instruction | `rejected`; diagnostic only |
| completeness / null custody | Complete non-null and valid-null branches; missing baseline/horizon/cost/floor/distribution/overlap; fabricated null owner/value | complete branch preserved; incomplete/fabricated branch `held`/`rejected` |
| cadence / reopen | Missed observation, material trigger, ignored trigger, or stale cadence | `held`; custody-mediated successor required |
| lifecycle | Preserve/revise/hold/retire/replace loses history, evidence, dissent, or reason | `rejected`; prior version retained |
| concurrence allocation | Each named comparator, realization/null/lifecycle, cadence/reopen, and pathway/accounting concurrence omitted or reassigned | `held`; no unilateral semantic change |

### 6.11 `IF-DEL-001.v1` — delivery and realization posture

**Purpose and preconditions:** Carry a delivery-testable, held, or rejected
posture for every candidate/pathway/domain-floor/null/research-hypothesis branch
before realization, adaptation, or handoff.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Candidate identity and version; proposed mechanism and outcome; affected cohort/service boundary; eligibility and exclusion rules; cited baseline and explicit counterfactual; non-goals; valid-null posture; pathway/floor identity; authority and owner; resources/dependencies; readiness/capacity; milestone/measurement; non-waivable floors and distribution; stop/rollback; transition/risk; realization schedule; evidence and overlap. Held by `TBD-CND-001`, `TBD-OPS-001`, and `TBD-SRV-001`, plus every held upstream input. |
| conditional | Held research-hypothesis posture when later authority/capacity is absent; observation/action and successor request; reasoned N/A only where the owning specification permits it. |
| prohibited | Missing delivery record, fabricated owner/schedule, floor waiver, burden shift, activity as realized savings, same-version DEL-to-ADP feedback, or in-place mutation. |

**Identity, state, and failure:** Delivery-testable `result`, held hypothesis,
rejected condition, null-branch posture, reviewed N/A, and superseded history
remain distinct. Missing required content or fresh custody/version step holds
realization. DEL `n` observation returns through custody only to ADP `n+1`.

**Governance and harm:** Delivery owner accountable; all applicable upstream
semantic concurrences remain required. Benefits operations, frontline-worker,
retiree, disabled-claimant, employer/payroll, worker/caregiver, rights,
privacy, and methodology lenses test ownership, capacity, burden, degraded
delivery, stop, and rollback.

**Compatibility:** Owner/authority, readiness/capacity, resource/dependency,
milestone, measurement, realization, floor, transition/risk, stop/rollback,
observation, or version-feedback semantics change is breaking.

**Planned fixture matrix — unexecuted (`VER-IF-DEL-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| candidate boundary | Mechanism/outcome/cohort-service/eligibility-exclusion/baseline/counterfactual/non-goals/overlap/valid-null complete versus each omitted | complete posture proceeds; omission `held`; no realization flow |
| readiness / capacity | Missing authority, owner, resource, dependency, readiness, capacity, milestone, or measurement | `held` research hypothesis; no handoff |
| floor / rollback | Missing or failed floor, stop, rollback, transition, risk, schedule, or evidence | missing `held`; unsafe/failed `rejected`; no realization |
| degraded / restoration | Degraded delivery lacks restoration owner, measure, capacity, or evidence | `held`; no normal-state inference |
| null | Valid null retains observation/custody and delivery posture; missing disguised as null | valid null preserved; disguised missing `held` |
| feedback / double count | Stale observation, same-version ADP bypass, realized-savings shortcut, or duplicated effect | `held`/`rejected`; successor and reconciliation required |

### 6.12 `IF-REV-001.v1` — review and convergence record

**Purpose and preconditions:** Return digest-bound findings, defers, evidence
pointers, independence, dissent, closure conditions, gate disposition, and
fixed-point state for a frozen subject that already has current source/privacy
posture. Review is a non-mutating sidecar, not a value shortcut.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Frozen subject identity/digest/context; role and independence; finding severity and affected claim; evidence pointers; disposition; owner/destination/closure for a defer; concurrence/gate states; dissent; review version and supersession. No direct interface-shape TBD closes here; every named TBD governing the reviewed subject remains blocking. |
| conditional | Fixed-point state only after all applicable role decisions and evidence; successor review after subject or evidence change. |
| prohibited | Domain value, missing-method substitution, self-approval, erased dissent/finding, ownerless defer, stale pass, review implementation dependency in a producer, or authority/release decision. Null/N/A cannot replace a required role decision. |

**Identity, state, and failure:** A review `result` is pass/finding/defer/hold/
reject posture, never product truth. Current critical/major finding, failed
assurance, missing role, incomplete defer, conflict, or mismatch blocks
promotion. Changed subject/evidence invalidates the review and requires a
successor; prior findings remain append-preserved.

**Governance and harm:** Role review steward accountable. Every applicable
independent role decision and both assurance gates where applicable are
required. The complete role corpus tests evidence, independence, severity,
dissent, closure, self-approval, and omitted harms.

**Compatibility:** Role lane, severity, finding/defer semantics, fixed-point
criterion, independence, evidence binding, dissent, closure, or disposition
change is breaking.

**Planned fixture matrix — unexecuted (`VER-IF-REV-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| schema / round-trip | Complete digest-bound findings, defers, evidence, independence, dissent, closure, and history | review posture preserved; no domain value |
| stale / digest | Changed or mismatched subject identity/digest/context | attempted promotion `held` or `rejected`; prior review `superseded` when a successor is accepted; stale-digest reason retained |
| failed gate / self-approval | Failed assurance, conflicted reviewer, owner approval, or missing applicable role | `held`; no promotion |
| defer / finding | Ownerless or incomplete defer; unresolved critical/major finding | `held`; named closure required |
| bypass | Review treated as domain value, release, or Taxlane authority | `rejected`; no authority flow |

### 6.13 `IF-HND-001.v1` — held external handoff

**Purpose and preconditions:** After a future jointly accepted mapping only,
preserve an immutable held LaneEvidencePack candidate or privacy-reviewed
minimum non-reconstructive rejection posture for the external Taxlane admission
boundary. Handoff never grants admission.

| Classification | Interface-specific semantic payload group and blocker |
|---|---|
| required | Future accepted mapping identity; exact admitted source/artifact identities/digests; rules/scenarios/horizons; null/N/A; separated ledgers/pathways; uncertainty/downside; floors/rights/distribution; overlap; final ADP and matching DEL; reviews/dissent; source/privacy postures; held state; semantic-owner concurrences. Direct blockers: `TBD-HND-001`, `TBD-ACC-001`, `TBD-PRIV-001`; every other applicable upstream TBD remains conjunctively blocking. |
| conditional | Privacy-reviewed minimum non-reconstructive rejection metadata after an unsafe/incompatible attempt; supersession after any input/mapping change. |
| prohibited | Any pack while `TBD-HND-001` is open; admitted/combined/allocated/rebalanced/rate state; missing/defaulted field; converted null/risk/owner meaning; unsafe rejected content; release/publication behavior. |

**Identity, state, and failure:** Current valid behavior is no emission and held
posture. After future mapping acceptance, only a matching immutable held pack or
permitted rejection receipt can exist; there is no admitted result. Stale,
incomplete, unsafe, unsupported, unreconciled, unowned, double-counted,
floor-failing, distributionally unresolved, or incompatible input holds or
rejects and invalidates the external attempt. Any content/mapping change creates
a successor and requires fresh custody/privacy/review. For identical accepted
semantic inputs, identical accepted mapping, and identical interface version,
the semantic transformation is deterministic: it yields the identical semantic
artifact identity, semantic digest, and posture. This controls meaning, not
bytes, and does not select a representation or algorithm.

**Governance and harm:** ANCHOR Taxlane adapter steward accountable for mapping
and held/rejection posture. Future joint ANCHOR/Taxlane acceptance is required
for mapping only; Taxlane admission stays external. All semantic owners,
citation, numeracy, scope, privacy, rights, affected stakeholders, and
methodology test category loss, out-of-date posture with a stale reason, unsafe
content, false netting,
overlap, floors, and false admission.

**Compatibility:** Every mapping field/group, null/N/A behavior,
accounting/overlap mapping, digest/context bond, semantic owner/concurrence,
held/rejection semantics, or external authority boundary change is breaking.

**Planned fixture matrix — unexecuted (`VER-IF-HND-001`):**

| Branch | Planned case | Expected semantic result |
|---|---|---|
| no contract | Mapping absent or `TBD-HND-001` open | no pack; held posture only |
| deterministic golden / regeneration | Identical accepted semantic inputs, accepted mapping, and interface version evaluated repeatedly | identical semantic artifact identity, semantic digest, and posture; byte identity is not asserted |
| rejection | Each stale, incomplete, unsafe, unsupported, unreconciled, unowned, double-counted, floor-failing, distributionally unresolved, or incompatible case | `held`/`rejected`; no pack or Taxlane state |
| semantic round-trip | Null/N/A, ledgers, pathways, uncertainty, floors, overlap, delivery, reviews, and provenance traverse the future mapping | semantic equivalence preserved without category loss |
| compatibility / stale | Input, mapping, version, digest, owner, or context changes | attempted reuse `held` or `rejected`; prior result `superseded` after successor acceptance; stale reason, successor, and fresh review required |
| forbidden authority / backflow | Admission/allocation/rate inference, domain shortcut, or Taxlane backflow | `rejected`; external authority unchanged |

The future regeneration check uses planned golden semantic equivalence and is
encoding-neutral: it compares semantic identity, semantic digest, posture, and
preserved meaning under the accepted mapping/version. It selects no byte
encoding, serializer, field name, file, command, or generator.

## 7. Exact held-unknown propagation

All 15 controls remain open, non-defaulted, and governed by their upstream
dependent sets. This table records interface impact without closing or
narrowing any hold.

| Specification unknown / TBD | Direct or propagated interface impact |
|---|---|
| `SPEC-UNK-PRIV-001` / `TBD-PRIV-001` | `IF-SRC-001.v1`, `IF-PRIV-001.v1`, dormant `IF-XREL-001.v1`, `IF-HND-001.v1`, and every privacy-dependent crossing |
| `SPEC-UNK-SRV-001` / `TBD-SRV-001` | `IF-SRV-001.v1`, `IF-ADP-001.v1`, `IF-DEL-001.v1`, and dependent HND use |
| `SPEC-UNK-DIS-001` / `TBD-DIS-001` | disability identity/taxonomy within `IF-SRV-001.v1`; dependent PAY/DEL/HND use remains held |
| `SPEC-UNK-EMP-001` / `TBD-EMP-001` | `IF-EMP-001.v1`; dependent ACC/ADP/HND efficiency and incidence claims remain held |
| `SPEC-UNK-PAY-001` / `TBD-PAY-001` | `IF-SRV-001.v1`, `IF-PAY-001.v1`; dependent ACC/ADP/DEL/HND use remains held |
| `SPEC-UNK-OPS-001` / `TBD-OPS-001` | degraded/operational `IF-SRV-001.v1`, `IF-ADP-001.v1`, `IF-DEL-001.v1`, and dependent HND realization |
| `SPEC-UNK-DST-001` / `TBD-DST-001` | `IF-ACC-001.v1`; dependent ADP/DEL/HND distribution claims remain held |
| `SPEC-UNK-ADQ-001` / `TBD-ADQ-001` | `IF-ADQ-001.v1`; dependent candidate/ADP/DEL/HND use remains held |
| `SPEC-UNK-SCN-001` / `TBD-SCN-001` | `IF-SCN-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`; dependent downstream use remains held |
| `SPEC-UNK-SRC-001` / `TBD-SRC-001` | baseline/reconciliation semantics in `IF-SCN-001.v1`; dependent downstream use remains held |
| `SPEC-UNK-CND-001` / `TBD-CND-001` | candidate semantics consumed through domain/accounting crossings plus `IF-ADP-001.v1` and `IF-DEL-001.v1`; dependent HND use remains held |
| `SPEC-UNK-ADP-001` / `TBD-ADP-001` | comparator semantics in `IF-ADP-001.v1`; fiscal derivation and dependent HND use remain held |
| `SPEC-UNK-OBS-001` / `TBD-OBS-001` | lifecycle/cadence in `IF-ADP-001.v1` and feedback via `IF-DEL-001.v1`; stale promotion blocked |
| `SPEC-UNK-HND-001` / `TBD-HND-001` | `IF-HND-001.v1`; no pack is emitted |
| `SPEC-UNK-ACC-001` / `TBD-ACC-001` | `IF-SCN-001.v1`, `IF-EMP-001.v1`, `IF-PAY-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-HND-001.v1`; dependent DEL/HND use remains held |

## 8. Compatibility and change control

An interface is semantically compatible within `v1` only when all of the
following remain true:

- producer, physical custodian, and authorized-consumer set are unchanged;
- required and prohibited semantic groups retain identical meaning;
- posture, null/N/A/held/rejected/superseded, identity/digest/context,
  predecessor/successor, failure, and downstream-invalidation meanings do not
  weaken;
- accountable owner, concurrence, independent-review, privacy, rights/floor,
  harm, Taxlane, and dormant-release controls remain intact; and
- any additive optional non-domain metadata can be ignored by every existing
  semantic consumer without changing interpretation, gate behavior,
  determinism, or evidence.

An additive domain field is not presumed compatible. Any producer, consumer,
required/prohibited group, state meaning, identity/digest bond, version order,
error behavior, owner/concurrence, privacy/rights/floor gate, HND mapping,
Taxlane authority, or XREL dormancy change is breaking. It requires a successor
interface version and digest-bound review. A normative semantic, hold,
owner/concurrence, or consumer change reopens SPECIFICATION_BASELINE and
ARCHITECTURE before INTERFACES; a physical edge/custodian change also reopens
PACKAGE_BOUNDARIES.

A successor invalidates or requires explicit reconciliation of downstream
design, verification, work packages, implementation, generated artifacts,
reviews, handoffs, and release records. No encoding migration policy is chosen
because no encoding exists.

## 9. Role-record coverage

The interface records normatively incorporate the complete owner,
concurrence, candidate/promotion, harm, and reviewer-routing matrix fixed by
ARCHITECTURE, including every applicable role at every promotion surface. The
table below is a non-exhaustive navigation index of primary interface review
surfaces; it does not narrow that fixed matrix or omit a role merely because a
candidate/promotion relationship is not repeated here. This audit distinguishes
one governance manifest plus 19 substantive role files. Review, assurance,
concurrence, or harm participation never makes a role or reviewer an interface
consumer and never changes the exact consumer sets in section 5.

| Role record | Primary interface review surfaces |
|---|---|
| `.roles/ROLE.md` | all 13; routing, independence, dissent, and no self-approval |
| `.roles/parliament/aging-adequacy-advocate.md` | `IF-ADQ-001.v1`, `IF-ADP-001.v1`, `IF-REV-001.v1` |
| `.roles/parliament/benefits-operations.md` | `IF-SRV-001.v1`, `IF-DEL-001.v1`, `IF-ADP-001.v1`, `IF-REV-001.v1` |
| `.roles/parliament/disability-policy-access.md` | `IF-SRV-001.v1`, `IF-PAY-001.v1`, `IF-DEL-001.v1`, `IF-REV-001.v1` |
| `.roles/parliament/labor-employer-economist.md` | `IF-EMP-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-REV-001.v1` |
| `.roles/parliament/payment-integrity-due-process.md` | `IF-SRV-001.v1`, `IF-PAY-001.v1`, `IF-ACC-001.v1`, `IF-REV-001.v1` |
| `.roles/parliament/public-finance-solvency.md` | `IF-SCN-001.v1`, `IF-PAY-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-HND-001.v1`, `IF-REV-001.v1` |
| `.roles/parliament/retirement-system-actuary.md` | `IF-SCN-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-REV-001.v1` |
| `.roles/stakeholders/retiree.md` | `IF-ADQ-001.v1`, `IF-SRV-001.v1`, `IF-PAY-001.v1`, `IF-ADP-001.v1`, `IF-REV-001.v1` |
| `.roles/stakeholders/disabled-claimant.md` | `IF-SRV-001.v1`, `IF-PAY-001.v1`, `IF-DEL-001.v1`, `IF-REV-001.v1` |
| `.roles/stakeholders/worker-caregiver.md` | `IF-EMP-001.v1`, `IF-SRV-001.v1`, `IF-ADQ-001.v1`, `IF-ADP-001.v1`, `IF-REV-001.v1` |
| `.roles/stakeholders/employer-payroll.md` | `IF-EMP-001.v1`, `IF-PAY-001.v1`, `IF-ACC-001.v1`, `IF-DEL-001.v1`, `IF-REV-001.v1` |
| `.roles/stakeholders/frontline-benefits-worker.md` | `IF-SRV-001.v1`, `IF-DEL-001.v1`, `IF-ADP-001.v1`, `IF-REV-001.v1` |
| `.roles/stakeholders/future-beneficiary-taxpayer.md` | `IF-ADQ-001.v1`, `IF-SCN-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-HND-001.v1`, `IF-REV-001.v1` |
| `.roles/editorial/citation-auditor.md` | `IF-SRC-001.v1`, `IF-SCN-001.v1`, `IF-REV-001.v1`, `IF-HND-001.v1` |
| `.roles/editorial/numeracy-checker.md` | `IF-SCN-001.v1`, `IF-PAY-001.v1`, `IF-ACC-001.v1`, `IF-ADP-001.v1`, `IF-HND-001.v1`, `IF-REV-001.v1` |
| `.roles/editorial/scope-keeper.md` | `IF-SRC-001.v1`, `IF-PRIV-001.v1`, dormant `IF-XREL-001.v1`, `IF-SCN-001.v1`, `IF-ADP-001.v1`, `IF-HND-001.v1`, `IF-REV-001.v1` |
| `.roles/assurance/privacy-identity-minimization.md` | `IF-SRC-001.v1`, `IF-PRIV-001.v1`, dormant `IF-XREL-001.v1`, and every active analytic/handoff crossing |
| `.roles/assurance/cohort-distribution-disability-rights-appeals.md` | `IF-ADQ-001.v1`, `IF-SRV-001.v1`, `IF-PAY-001.v1`, `IF-ADP-001.v1`, `IF-DEL-001.v1`, `IF-REV-001.v1`, `IF-HND-001.v1` |
| `.roles/panel-reviewer/panel.md` | `IF-SCN-001.v1`, `IF-ADQ-001.v1`, `IF-ADP-001.v1`, `IF-REV-001.v1`, plus method review for every affected interface |

## 10. Planned verification posture

All fixtures named in section 6 are semantic plans only. No fixture file,
schema, test harness, Cargo target, generator, command, or evidence exists.
Every positive, negative, stale, bypass, and semantic round-trip fixture is
**unexecuted**. Expected results are review criteria, not observed results.

The per-interface matrices are conjunctive with the fixed verification
branches. Cross-interface fixtures additionally exercise duplicate-effect and
reconciliation failures across PAY, ACC, ADP, DEL, and HND: an unreconciled or
double-counted effect must hold comparison, aggregation, realization, and
handoff, invalidate every bound downstream artifact, and produce no Taxlane
state. They also exercise omission of every applicable candidate/promotion
role and concurrence from the fixed ARCHITECTURE harm matrix; the expected
result is held promotion with no reviewer treated as a consumer. These plans
remain unexecuted.

Later VERIFICATION must bind each fixture to its exact interface version,
producer/custodian, authorized consumer, source/input digests, context, open
holds, expected posture, and independent reviewer. Encoding round-trip,
backward/forward compatibility, performance, and transport tests remain
unavailable until later stages accept a representation.

## 11. Decisions, risks, and next-stage limits

### Decisions

- Control exactly 13 semantic interfaces and introduce no new public surface.
- Use a narrow non-domain common envelope for identity/custody/posture only.
- Preserve logical consumers inside grouped packages; physical co-location
  never grants access.
- Treat privacy and review as non-value sidecar gates.
- Preserve custody-mediated `n` to `n+1` feedback and immutable history.
- Keep XREL dormant, HND no-emission while held, and Taxlane external.

### Risks and reopen triggers

The principal risks are a common envelope absorbing domain semantics, an
encoding erasing null/N/A/held distinctions, a grouped crate widening access,
privacy/review posture being treated as a value, retirement/disability path
merger, accounting false-netting, successor feedback becoming an in-place
cycle, and a handoff implying Taxlane admission or release. Any inability to
preserve these controls in later design reopens this baseline and its owning
upstream artifact rather than weakening the rule.

### Review posture

This document is review-ready and not fixed. All 15 holds remain open. It
authorizes no DESIGN, work package, implementation, package/Cargo change,
Taxlane action, release, commit, push, remote, integration, or public action.
