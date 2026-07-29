# ANCHOR Logical Architecture

## Status and scope

Repo: ANCHOR

Architecture type: logical, review-ready, and implementation-neutral

Architecture date: 2026-07-28

Assignment: `ASG-ANCHOR-ARCHITECTURE-001`

Controlled specification input SHA-256:
`ece73ddfa9fac1be3e4db4f04d21b49951afafcb192f32ca62875d7fa3215657`

Status: **proposed for independent review**.

This architecture allocates all 34 controlled specifications, 13 logical
contracts, and 12 nonfunctional constraints from `SPECIFICATION_BASELINE.md`.
It closes none of the 15 inherited unknowns. All verification named here is
planned, not executed evidence. Physical boundaries, implementation languages,
packages, modules, persistence products, algorithms, commands, deployment,
APIs, and contract encodings remain deferred to `PACKAGE_BOUNDARIES.md`,
`INTERFACES.md`, later design, and accepted work packages.

## Architectural invariants

1. ANCHOR admits and produces only public aggregate evidence or clearly marked
   synthetic fixtures that cannot recreate people. It has no person-level path.
2. Taxlane alone admits fiscal evidence and controls cross-lane combination,
   allocation, rebalancing, and rate testing. ANCHOR can supply only a held or
   rejected handoff through an independently accepted mapping.
3. Retirement and disability are distinct service paths. They may use the same
   logical service contract, but never share stage identity, outcome taxonomy,
   denominator, fixture result, or conclusion by inference.
4. Privacy, rights, due process, service floors, distribution, and accounting
   gates cannot be overridden by an economic result or delivery preference.
5. Peer comparisons are diagnostic only. A peer value or gap is never a target,
   mandate, savings amount, allocation, or rate instruction.
6. The six adaptive pathways remain distinct and non-additive. Realization is
   never inferred from gross exposure, modeled potential, external benefit, or
   delivery activity.
7. `result`, `null`, `not_applicable`, `held`, `rejected`, and `superseded` are
   distinct postures. Missing never becomes zero. A null keeps an observation
   and custody owner; N/A requires a reason and independent review.
8. Semantic identity and logical ordering are deterministic independently of
   physical encoding. Byte identity is an interface-stage decision.
9. Every downstream conclusion remains bound to exact source, dependency,
   privacy, review, and artifact identities and digests. Changed inputs create a
   new version; no component rewrites prior evidence. Reconciliation and
   observation feedback always returns through custody from version `n` to
   version `n+1`; it is never a reverse edge within one version.
10. Rejected or unadmitted material is never ingested or persisted. A failure
    may retain only privacy-reviewed minimum non-reconstructive audit metadata,
    digest, and reason; it excludes unsafe values, joins, cells, content, and
    any receipt detail that could reconstruct them. Exact controls remain held
    by TBD-PRIV-001.
11. This artifact defines logical responsibilities only and authorizes no
    implementation, individual decision, official score, policy choice,
    Taxlane action, or public release.

## Logical component model

| Component ID | Logical responsibility | Primary controlled specs | Parent requirements represented | Primary logical contracts | Accountable roles |
|---|---|---|---|---|---|
| ARCH-CUST-001 | Admit, label, version, preserve, and privacy-gate accepted public aggregate sources and derivations; retain only privacy-reviewed minimum non-reconstructive audit metadata for rejected material; keep cross-release responsibility dormant. | SPEC-SCP-001; SPEC-DAT-001..003 | REQ-SCP-001..002; REQ-DAT-001..005 | IF-SRC-001.v1; IF-PRIV-001.v1; dormant IF-XREL-001.v1 custody | Public-data steward; Privacy Assurance owner |
| ARCH-SCN-001 | Preserve the rule envelope; register versioned scenario components; hold projection and baseline reconciliation when methods or evidence are incomplete. | SPEC-SCP-002; SPEC-SCN-001..003 | REQ-SCP-003..004; REQ-SCN-001..007 | IF-SCN-001.v1 | Rule and scenario steward; Retirement-system actuary; Citation Auditor |
| ARCH-ADQ-001 | Maintain six independent adequacy facets with explicit cohorts, tails, uncertainty, postures, definitions, and decision procedures. | SPEC-ADQ-001..002 | REQ-ADQ-001..006 | IF-ADQ-001.v1 | Cohort and adequacy analyst; Aging & Adequacy Advocate |
| ARCH-SRV-001 | Represent aggregate retirement and disability service paths, service dimensions, rights/floors, due-process states, and degraded operations while preserving the paths separately. | SPEC-SRV-001..005 | REQ-SRV-001..010 | IF-SRV-001.v1 | Benefits operations analyst; Disability access analyst; Payment-integrity reviewer; Rights & Appeals owner |
| ARCH-EMP-001 | Represent aggregate employer, worker, caregiver, program, and intergovernmental handoffs and incidence without person linkage or cost-shift relabeling. | SPEC-EMP-001..002 | REQ-EMP-001..002 | IF-EMP-001.v1 | Employer and labor analyst; Labor & Employer Economist |
| ARCH-PAY-001 | Preserve payment-integrity states and the rights-bounded gross-to-realization bridge as distinct quantities. | SPEC-PAY-001..002 | REQ-PAY-001..003 | IF-PAY-001.v1 | Payment-integrity reviewer; Fiscal and economics analyst |
| ARCH-ACC-001 | Reconcile trust/account stocks and flows, dimensions, separated ledgers, residuals, cohorts, horizons, and distribution. | SPEC-ACC-001..003 | REQ-ACC-001..005 | IF-ACC-001.v1 | Public Finance & Solvency Steward; Retirement-system actuary; Numeracy Checker |
| ARCH-CND-001 | Evaluate the valid null and every applicable alternative class, then preserve complete candidate boundaries and promotion evidence posture. | SPEC-CND-001..002 | REQ-CND-001..002; REQ-CND-006..007 | consumes IF-ADQ-001.v1, IF-SRV-001.v1, IF-EMP-001.v1, IF-PAY-001.v1, and IF-ACC-001.v1 | Cohort and adequacy analyst; Role review steward; Delivery owner |
| ARCH-ADP-001 | Keep six non-additive pathway types, peer diagnostics, pathway nulls, realization custody, observations, reopen triggers, and versioned dispositions distinct. | SPEC-ADP-001..004 | REQ-ADP-001..011 | IF-ADP-001.v1 | Fiscal and economics analyst; Retirement-system actuary; Scope Keeper; Role review steward; ANCHOR maintainer |
| ARCH-DEL-001 | Hold or reject candidate promotion using delivery-testable readiness, ownership, capacity, floors, measurement, transition, stop/rollback, and realization evidence. | SPEC-CND-003 | REQ-CND-003..005 | IF-DEL-001.v1 | Delivery owner; Benefits operations analyst; Role review steward |
| ARCH-REV-001 | Bind evidence and reviews to identities/digests; preserve findings, independence, dissent, verification coverage, fixed-point state, and supersession. | SPEC-VFY-001..003 | REQ-VFY-001..004 | IF-REV-001.v1 | Role review steward; Methodology panel steward; ANCHOR maintainer |
| ARCH-HND-001 | Form no handoff until the joint mapping is accepted; afterward form only a deterministic held pack or rejection posture without assuming Taxlane admission. | SPEC-HND-001..002 | REQ-HND-001..003 | IF-HND-001.v1 | ANCHOR Taxlane adapter steward; Taxlane admission owner remains external |

The primary allocation is total and exclusive: 12 logical components own
exactly 34 controlled specifications. Cross-component participation through a
contract or assurance gate does not transfer primary specification ownership.

## Contract allocation and logical interfaces

| Contract | Producer | Authorized consumers | Logical content and direction | Boundary behavior |
|---|---|---|---|---|
| IF-SRC-001.v1 | ARCH-CUST-001 | all analytic components; ARCH-REV-001 | Only admitted source identity, version, evidence posture, custody, provenance, derivation, and supersession flow downstream. | Missing custody holds; mismatch or rejected input rejects promotion. Rejected/unadmitted values or content are neither ingested nor persisted. |
| IF-PRIV-001.v1 | ARCH-CUST-001 | every active analytic boundary; no release consumer exists | Exact digest/source/cohort/join/artifact/context privacy posture flows downstream as a gate for admitted material. | Absent, stale, failed, unsafe, expired, or mismatched posture rejects promotion; only privacy-reviewed minimum non-reconstructive audit metadata/digest/reason may remain. |
| IF-XREL-001.v1 | ARCH-CUST-001 as dormant custodian, not an active producer | none; there is no current release producer, consumer, outbound edge, approval, or emission | No current review bond or release artifact is produced. Activation requires separately authorized release requirements, their fixed point, architecture/specification change control, and fresh privacy/scope review. | Privacy acceptance never grants release. Changed composition cannot inherit prior posture, and the dormant contract cannot emit. |
| IF-SCN-001.v1 | ARCH-SCN-001 | ARCH-ADQ-001, ARCH-SRV-001, ARCH-ACC-001, ARCH-CND-001, ARCH-ADP-001, ARCH-REV-001 | Within version `n`, rule/scenario components, horizons, uncertainty, downside, baseline reconciliation basis, residual, compatibility, and posture flow downstream to accounting and analysis. | Missing method, evidence, downside, reconciliation, or compatible basis holds. Accounting feedback cannot reverse this edge in version `n`. |
| IF-ADQ-001.v1 | ARCH-ADQ-001 | ARCH-CND-001, ARCH-ADP-001, ARCH-DEL-001, ARCH-REV-001 | Six separate facet results/nulls/reviewed-NAs and their definitions, methods, cohorts, tails, and reviews. | No merge, composite substitution, cross-facet inference, or implicit omission. |
| IF-SRV-001.v1 | ARCH-SRV-001 | ARCH-PAY-001, ARCH-CND-001, ARCH-ADP-001, ARCH-DEL-001, ARCH-REV-001 | Separate retirement-path and disability-path views plus dimensions, floors, aggregate stages/outcomes, degraded posture, and required concurrence. | A missing dimension or failed floor blocks promotion; no cross-path inference. |
| IF-EMP-001.v1 | ARCH-EMP-001 | ARCH-CND-001, ARCH-ACC-001, ARCH-ADP-001, ARCH-REV-001 | Aggregate segments and separated incidence, burden, delay, uncertainty, and tail effects. | Person-linkable input rejects; unresolved cost shift holds efficiency claims. |
| IF-PAY-001.v1 | ARCH-PAY-001 | ARCH-CND-001, ARCH-ACC-001, ARCH-ADP-001, ARCH-DEL-001, ARCH-REV-001 | Error and recovery states, due-process fields, rights floors, and gross-to-realization quantities flow without premature netting. | Missing taxonomy, appeal, cost, timing, uncertainty, reconciliation, or concurrence holds. |
| IF-ACC-001.v1 | ARCH-ACC-001 | ARCH-CND-001, ARCH-ADP-001, ARCH-DEL-001, ARCH-HND-001, ARCH-REV-001; ARCH-SCN-001 only through custody in version `n+1` | Reconciled stocks/flows, dimensional metadata, separated ledgers, distributions, cohorts, horizons, residuals, and compatible null/N/A flow downstream in version `n`; reconciliation feedback becomes a custody input to a new scenario version. | Incompatible dimensions, broken identity, unresolved residual, absent actuarial concurrence, stale feedback, or attempted in-place scenario mutation holds. |
| IF-ADP-001.v1 | ARCH-ADP-001 | ARCH-DEL-001, ARCH-HND-001, ARCH-REV-001 | Six distinct pathways, diagnostic peer comparison, baseline, horizons, uncertainty, costs, floors, distribution, realization owner/schedule, overlap, null, observation, and lifecycle. | Missing applicable concurrence or completeness field holds; pathways cannot be auto-combined or converted. |
| IF-DEL-001.v1 | ARCH-DEL-001 | ARCH-HND-001 and ARCH-REV-001 within version `n`; ARCH-ADP-001 only through custody in version `n+1` | Delivery-testable or held/rejected posture flows forward with owner, authority, dependencies, readiness, floors, measure, stop/rollback, transition, risk, schedule, and evidence. Observation feedback returns through custody to a new adaptive-pathway version. | Missing owner, authority, readiness, capacity, measure, floor, rollback, evidence, fresh custody, or version step holds realization. |
| IF-REV-001.v1 | ARCH-REV-001 | every promotion controller; ARCH-HND-001 | Digest-bound findings, defers, evidence pointers, independence, dissent, closure conditions, and fixed-point state. | A stale review, failed gate, current critical/major finding, incomplete defer, or mismatch blocks promotion. |
| IF-HND-001.v1 | ARCH-HND-001 | external Taxlane admission boundary only | Future accepted mapping may carry a typed held LaneEvidencePack with intact admitted provenance, postures, separated ledgers/pathways, reviews, floors, distribution, overlap, and delivery state, or a privacy-reviewed minimum non-reconstructive rejection receipt. | While TBD-HND-001 is open, no pack is emitted. A later held pack is not fiscal admission; an unsafe rejection never carries the rejected values, joins, cells, content, or reconstructive detail. |

These interfaces define semantic envelopes and ownership, not APIs, files,
messages, field encodings, serialization, transport, or invocation mechanisms.

### Accountable ownership, concurrence, and review

Accountability, required concurrence, and independent review are different
controls. An accountable owner authors and answers for the contract's domain
meaning. A required concurring owner must accept the named shared semantics;
missing, stale, conflicted, or negative concurrence holds promotion. A reviewer
or stakeholder lens tests harms and misuse but neither authors the result nor
supplies missing domain meaning. No author may approve their own artifact or
stand in for required independent review.

| Contract | Accountable semantic owner | Required concurrence | Independent review and harm lenses |
|---|---|---|---|
| IF-SRC-001.v1 | Public-data steward | none beyond settled custody ownership | Citation, privacy, scope, and affected-domain reviewers test custody, provenance, minimization, and unsafe reuse. |
| IF-PRIV-001.v1 | Privacy & Identity Minimization assurance owner | none; this is an independent assurance gate | Citation, scope, cohort/distribution, and affected stakeholders test linkage, composition, differencing, reconstruction, and expiry harm. |
| IF-XREL-001.v1 | Privacy & Identity Minimization assurance owner, dormant | none while dormant; activation requires a separately authorized change chain | Citation and Scope Keeper review cannot activate release; stakeholder review cannot grant release authority. |
| IF-SCN-001.v1 | Rule and scenario steward with Retirement-system actuary for actuarial/horizon meaning | the settled joint semantic ownership applies; no role may unilaterally change the other's meaning | Citation, numeracy, public-finance, future-beneficiary/taxpayer, and methodology review test assumptions, reconciliation, tails, and false precision. |
| IF-ADQ-001.v1 | Cohort and adequacy analyst | none beyond settled ownership | Aging/Adequacy, privacy, distribution/rights, retiree, disabled-claimant, future-beneficiary/taxpayer, and numeracy lenses test six-facet omissions and harmful composites. |
| IF-ACC-001.v1 | Public Finance & Solvency Steward | Retirement-system actuary concurrence for cohort, horizon, and distribution semantics | Numeracy, citation, future-beneficiary/taxpayer, employer/payroll, worker/caregiver, and methodology review test identities, incidence, tails, residuals, and false netting. |
| IF-SRV-001.v1 | Benefits operations analyst and Disability access analyst retain their settled accountable service meanings | Payment-integrity reviewer concurrence for outcome, error, recovery, and appeal taxonomy semantics | Distribution/Disability Rights & Appeals assurance plus retiree, disabled-claimant, frontline-worker, worker/caregiver, privacy, and methodology lenses test distinct paths, contestability, access, floors, and burden. |
| IF-EMP-001.v1 | Employer and labor analyst | none beyond settled ownership | Labor/Employer Economist, employer/payroll, worker/caregiver, privacy, distribution, and numeracy lenses test person linkage, incidence, tail harm, and cost shifting. |
| IF-PAY-001.v1 | Payment-integrity and due-process reviewer | Fiscal and economics analyst concurrence for realization-bridge and accounting semantics | Distribution/rights, disabled-claimant, retiree, frontline-worker, worker/caregiver, public-finance, and numeracy lenses test hardship, appeal, recovery, burden, and false savings. |
| IF-ADP-001.v1 | Fiscal and economics analyst | Retirement-system actuary and Scope Keeper for comparator/authority semantics; Role review steward for realization/null/lifecycle semantics; ANCHOR maintainer for cadence/reopen semantics; Fiscal and economics analyst for pathway/accounting semantics | All affected parliament, stakeholder, editorial, assurance, and methodology lenses test non-additivity, peer misuse, null custody, realization, floors, distribution, overlap, and stale lifecycle. |
| IF-DEL-001.v1 | Delivery owner | none beyond settled ownership; all applicable upstream semantic concurrences remain required | Benefits operations, frontline-worker, retiree, disabled-claimant, employer/payroll, worker/caregiver, rights, privacy, and methodology lenses test capacity, ownership, burden, stop/rollback, and degraded delivery. |
| IF-REV-001.v1 | Role review steward | every applicable independent role decision required by the reviewed artifact; both assurance gates where applicable | The complete role set tests evidence, independence, severity, dissent, closure, and self-approval; review cannot author domain values. |
| IF-HND-001.v1 | ANCHOR Taxlane adapter steward for mapping and held/rejection posture | future joint ANCHOR/Taxlane contract acceptance for mapping only; Taxlane admission remains exclusively external | All semantic owners, citation, numeracy, scope, privacy, rights, and affected stakeholders test category loss, unsafe content, stale posture, overlap, and false admission. |

### Complete role and harm-review matrix

The matrix routes all 20 role files, including the governing role index. A lens
can block, find, or defer within its authority; it cannot self-approve, waive a
concurrence, close a TBD, or convert review into product, fiscal, or release
authority.

| Role file / lens | Components and gates reviewed | Required harm or misuse check |
|---|---|---|
| `.roles/ROLE.md` — governance index | ARCH-REV-001; all promotion gates | Complete parliament, stakeholder, editorial, assurance, and methodology routing; independence, dissent, owned defers, and zero author self-approval. |
| Aging & Adequacy Advocate | ARCH-ADQ-001, ARCH-CND-001, ARCH-ADP-001 | Poverty, replacement, housing, caregiving, health interaction, longevity, cohort tails, and composite-score harm. |
| Benefits Operations | ARCH-SRV-001, ARCH-DEL-001, ARCH-ADP-001 | Capacity, staffing, workload, usability, escalation, surge, restoration, and promises that cannot be delivered safely. |
| Disability Policy & Access | ARCH-SRV-001, ARCH-PAY-001, ARCH-CND-001 | Disability-path access, accommodation, continuity, notice, correction, meaningful appeal, and improper inference from retirement results. |
| Labor & Employer Economist | ARCH-EMP-001, ARCH-ACC-001, ARCH-ADP-001 | Worker, caregiver, employer, payroll, behavioral, incidence, tail, and cost-shift harms hidden as efficiency. |
| Payment Integrity & Due Process | ARCH-SRV-001, ARCH-PAY-001, ARCH-ACC-001 | Error/recovery taxonomy, hardship, notice, correction, review, appeal, unresolved amounts, claimant burden, and gross-to-savings misuse. |
| Public Finance & Solvency | ARCH-SCN-001, ARCH-ACC-001, ARCH-PAY-001, ARCH-ADP-001, ARCH-HND-001 | Trust/account identity, financing authority, lifecycle and transition cost, residuals, overlap, realization, and false netting. |
| Retirement-System Actuary | ARCH-SCN-001, ARCH-ACC-001, ARCH-ADP-001 | Horizons, cohorts, uncertainty, downside, present value, intergenerational incidence, peer comparability, and unauthorized fiscal inference. |
| Retiree stakeholder | ARCH-ADQ-001, ARCH-SRV-001, ARCH-PAY-001, ARCH-ADP-001 | Adequacy, understandability, predictability, payment accuracy, channel access, continuity, and tail harm. |
| Disabled Claimant stakeholder | ARCH-SRV-001, ARCH-PAY-001, ARCH-DEL-001 | Evidence burden, accommodation, access, denial/abandonment distinctions, hardship, contestability, and appeal-floor harm. |
| Worker & Caregiver stakeholder | ARCH-EMP-001, ARCH-SRV-001, ARCH-ADQ-001, ARCH-ADP-001 | Payroll/work burden, caregiving incidence, delay, access, shifted administration, and distribution tails. |
| Employer & Payroll stakeholder | ARCH-EMP-001, ARCH-PAY-001, ARCH-ACC-001, ARCH-DEL-001 | Payroll handoffs, correction burden, cash-flow/timing, compliance, shifted work, and incompatible accounting. |
| Frontline Benefits Worker stakeholder | ARCH-SRV-001, ARCH-DEL-001, ARCH-ADP-001 | Staffing, caseload, training, authority, system usability, escalation, surge, restoration, and unsafe/unowned delivery claims. |
| Future Beneficiary & Taxpayer stakeholder | ARCH-ADQ-001, ARCH-SCN-001, ARCH-ACC-001, ARCH-ADP-001, ARCH-HND-001 | Intergenerational distribution, solvency, transition, uncertainty, residual risk, false savings, and premature Taxlane claims. |
| Citation Auditor | ARCH-CUST-001, ARCH-SCN-001, ARCH-REV-001, ARCH-HND-001 | Public-source custody, stable identity, derivation, reconciliation, supersession, context loss, and receipt-as-source substitution. |
| Numeracy Checker | ARCH-SCN-001, ARCH-ACC-001, ARCH-PAY-001, ARCH-ADP-001, ARCH-HND-001 | Units, denominators, periods, price years, horizons, present value, stock/flow identity, non-additivity, overlap, and false precision. |
| Scope Keeper | ARCH-CUST-001, ARCH-SCN-001, ARCH-ADP-001, ARCH-HND-001 | Individual advice, official/legal/actuarial claims, peer-to-target conversion, Taxlane authority, dormant release, and public emission. |
| Privacy & Identity Minimization assurance | ARCH-CUST-001 and every analytic/handoff boundary | Direct disclosure, cells, rare combinations, linkage, differencing, cross-release composition, reconstruction, expiry, and non-reconstructive failure custody. |
| Cohort, Distribution, Disability Rights & Appeals assurance | ARCH-ADQ-001, ARCH-SRV-001, ARCH-PAY-001, ARCH-CND-001, ARCH-DEL-001 | Cohort/tail erasure, access, rights, service floors, due process, burden shifting, failed accommodation, and appeal harm. |
| Methodology Panel | ARCH-SCN-001, ARCH-ADQ-001, ARCH-CND-001, ARCH-ADP-001, ARCH-REV-001 | Reproducibility, counterfactual, uncertainty, null/alternatives coverage, causal overclaim, evidence sufficiency, and independent convergence. |

### Dormant cross-release contract

IF-XREL-001.v1 has no current producer, consumer, release artifact, outbound
edge, approval state, or emission behavior. ARCH-CUST-001 merely preserves the
settled semantic placeholder. Activation requires new explicit release
authority, separately settled release requirements, a requirements and
specification fixed point, architecture change control against a new digest,
and fresh privacy, citation, scope, stakeholder, and methodology review. A
privacy pass is necessary for any future authorized release analysis but never
sufficient to grant release.

## Dependency and control rules

The permitted logical dependency graph is acyclic for a given artifact version.
Every arrow inside the `version n` box points forward; apparent reciprocal
relationships are reconciliation or observation feedback that must cross
custody and create version `n+1`:

```text
admitted public aggregate evidence
                 |
                 v
  +-------------------------- version n ---------------------------+
  | CUSTODY + PRIVACY -> RULES + SCENARIOS -> ACCOUNTING --------+ |
  |          |                    |                               | |
  |          +------------------> ADEQUACY -----------------------+ |
  |          +------------------> SERVICE ------------------------+ |
  |          +------------------> EMPLOYER -----------------------+ |
  |          +------------------> PAYMENT ------------------------+ |
  |                              NULL/ALTERNATIVES ---------------+ |
  |                                                              v |
  |                                                        CANDIDATE|
  |                                                   |             |
  |                                                   v             |
  |                                         ADAPTIVE PATHWAYS       |
  |                                                   |             |
  |                                                   v             |
  |                                      DELIVERY / REALIZATION     |
  |                                                   |             |
  |                                                   v             |
  |                                            HELD ADAPTER         |
  | Every promotable node --------------------------> REVIEW        |
  +-----------------------------------------------------------------+
                                                      |
                                                      v
                                      Taxlane admission boundary

ACCOUNTING reconciliation finding[n] -> CUSTODY[n+1] -> SCENARIO[n+1]
DELIVERY observation[n]              -> CUSTODY[n+1] -> PATHWAY[n+1]
```

Review may block, hold, reject, or record disposition but cannot fabricate or
mutate domain values. Scenario input flows to accounting within a version;
accounting never feeds the same scenario version. Adaptive pathways flow to
delivery within a version; delivery never feeds the same pathway version.
Accounting reconciliation and delivery observations return through custody,
bind fresh dependency identities/digests, and create new scenario or pathway
versions. Stale feedback is rejected, and neither prior version is revised in
place.
Handoff is terminal with respect to ANCHOR authority: Taxlane decisions never
flow back as ANCHOR evidence, validation, or permission to weaken a gate.

Forbidden dependencies are: bypassing custody; person-level joins; an economic
or accounting conclusion overriding privacy, rights, floors, or due process;
merging retirement and disability paths; a peer comparator setting a fiscal
target; review substituting a missing domain method; held/rejected inputs
becoming results; delivery activity becoming realized savings automatically;
Taxlane altering ANCHOR evidence posture; and any circular mutation of a
versioned artifact.

Same-version dependency order is CUST → SCN → domain/accounting → CND → ADP →
DEL → HND, with REV as a non-mutating sidecar gate. ACC-to-SCN and DEL-to-ADP
relationships are feedback only across `n` to `n+1`; using either as a
same-version reverse dependency, accepting stale feedback, or mutating in place
is a blocked architecture state.

## Persistence and generated-artifact responsibility

Persistence is a logical custody obligation, not a technology decision.

| Responsibility | Authoritative logical record | Generated or derived record | Mutation rule |
|---|---|---|---|
| ARCH-CUST-001 | Admitted source/version identity, custody pointer, provenance, evidence and privacy posture, analytic context, supersession; for failures only privacy-reviewed minimum non-reconstructive audit metadata/digest/reason | Safe aggregate transformation and suppression/broadening provenance for admitted material only | Rejected or unadmitted values, joins, cells, content, and reconstructive receipts are never ingested or persisted; admitted records are immutable and changes create a version that invalidates mismatched bonds. |
| ARCH-SCN-001 | Rule and scenario manifests, interpretation boundaries, assumption and baseline identities | Projection and reconciliation envelopes | Runs and assumptions are append-versioned; prior runs remain reproducible. |
| ARCH-ADQ/SRV/EMP/PAY/ACC/CND/ADP/DEL | Accepted logical inputs, owner and review bonds, typed posture | Their controlled domain envelopes and gate decisions | Derived artifacts never overwrite sources or erase null/N/A/held/rejected history. |
| ARCH-REV-001 | Review records, findings, defers, dissent, evidence identities/digests, verification inventory, disposition | Fixed-point and promotion-control posture | Findings are append-preserved; closure references the exact reviewed digest. |
| ARCH-HND-001 | Accepted future mapping identity and exact admitted input artifact identities | No pack now; later only a typed held pack or privacy-reviewed minimum non-reconstructive rejection receipt | No artifact is emitted while TBD-HND-001 is open; unsafe content is never retained in a receipt, and no handoff changes Taxlane authority. |

No component is authorized to ingest or persist personal, unsafe, rejected, or
unadmitted material. A failure receipt is not a substitute source and may
contain only the minimum privacy-reviewed, non-reconstructive audit identity,
digest, reason category, date/posture, and reviewer bond allowed by the future
accepted TBD-PRIV-001 controls. Retention duration, storage boundaries,
physical schemas, indexes, backup, caching, and file layout are intentionally
undecided.

## Adaptive pathway and realization flow

1. ARCH-CUST-001 admits exact public aggregate evidence and an applicable
   privacy/release posture.
2. ARCH-SCN-001 supplies the compatible baseline, counterfactual, three-horizon
   posture, uncertainty, and downside; unresolved methods remain held.
3. ARCH-ADQ-001, ARCH-SRV-001, ARCH-EMP-001, ARCH-PAY-001, and ARCH-ACC-001
   expose pains, floors, incidence, realization limits, and fiscal identities
   without collapsing their domains.
4. ARCH-CND-001 evaluates the valid null/do-nothing path and every applicable
   alternative class. Omission, preference classification, or missing accepted
   evidence keeps the hypothesis held.
5. ARCH-ADP-001 classifies retained candidates separately as direct public cost
   reduction, delivery/administrative efficiency, avoided future cost/risk,
   service/adequacy/solvency gain, lawful dedicated receipt, or null. It neither
   adds nor monetizes unlike pathways.
6. Every non-null pathway names a realization owner and schedule before any
   realization claim. A null retains an observation/custody owner and records
   reviewed N/A—not invented zeroes—for genuinely inapplicable realization
   fields.
7. ARCH-DEL-001 holds promotion until authority, owner, capacity, dependencies,
   milestones, measures, floors, transition, stop/rollback, risk, overlap, and
   evidence meet the accepted delivery-testable standard.
8. ARCH-REV-001 independently binds findings and gate results to the exact
   artifact digest. Only independently accepted closure can change posture.
9. Observed source, rule, cohort, privacy, baseline, peer, delivery, floor,
   distribution, cost, overlap, shock, ownership, or realization change at
   version `n` returns through ARCH-CUST-001, receives fresh identities,
   digests, privacy and review bonds, and causes `preserve`, `revise`, `hold`,
   `retire`, or `replace` only on version `n+1`. Stale feedback and in-place
   mutation are blocked; the old version and dissent remain visible.
10. ARCH-HND-001 emits nothing while the mapping is unknown. After joint
    acceptance it may form a held/rejected handoff, after which Taxlane alone
    decides admission and any fiscal use.

## Failure containment and degraded behavior

| Failure or degraded condition | Containment boundary | Required behavior |
|---|---|---|
| Unsafe, stale, mismatched, or composable privacy posture | ARCH-CUST-001 | Do not ingest or persist rejected/unadmitted material; reject promotion and downstream use; retain only privacy-reviewed minimum non-reconstructive audit metadata/digest/reason, excluding unsafe values, joins, cells, content, and reconstructive receipts. Exact controls remain TBD-PRIV-001. |
| Missing, changed, or irreconcilable baseline/scenario method | ARCH-SCN-001 | Hold dependent projections and all claims relying on them; do not substitute a default. |
| Missing adequacy facet, definition, procedure, tail, or review | ARCH-ADQ-001 | Hold adequacy and candidate promotion; preserve six-facet separation. |
| Surge, outage, rule/source change, or restoration | ARCH-SRV-001 and ARCH-DEL-001 | Preserve non-waivable floors and expose degraded posture, accountable owner, escalation, and restoration; failed floors block promotion. |
| Broken service handoff or denominator conservation | ARCH-SRV-001 | Contain to the affected retirement or disability path; do not infer the other path is valid. |
| Unresolved incidence or shifted burden | ARCH-EMP-001 | Hold efficiency/net-pressure claims and preserve affected parties and tails separately. |
| Missing payment taxonomy, due process, or realization bridge | ARCH-PAY-001 | Hold integrity/savings claims; never treat denial, abandonment, unresolved exits, or gross exposure as savings. |
| Dimensional mismatch, residual, overlap, or broken stock-flow identity | ARCH-ACC-001 | Hold comparison, aggregation, and handoff; never false-net incompatible ledgers. |
| Missing null/alternative branch or delivery-testable evidence | ARCH-CND-001 and ARCH-DEL-001 | Keep the item a held hypothesis or reject under an accepted rule; do not advance by author preference. |
| Missed observation or material change | ARCH-ADP-001 | Block stale promotion, preserve the current version, and reopen into a new reviewed version. |
| Same-version ACC→SCN or DEL→ADP reverse edge, stale feedback, or in-place mutation | ARCH-CUST-001 and ARCH-REV-001 | Reject the feedback posture, invalidate dependent downstream promotion, and require fresh custody plus version `n+1`; retain version `n` unchanged. |
| Stale review, failed gate, critical/major finding, or incomplete defer | ARCH-REV-001 | Block promotion while preserving evidence, owner, independence, dissent, and closure condition. |
| Missing or incompatible Taxlane mapping | ARCH-HND-001 | Emit no pack; once accepted, contain failures as held/rejected without implying admission. |
| Attempted IF-XREL activation or release without a separately authorized change chain | ARCH-CUST-001 and ARCH-REV-001 | Keep the contract dormant, create no consumer/outbound edge/approval/emission, and reject any claim that privacy acceptance grants release. |

Failures propagate only to artifacts whose dependency identities are bound to
the failed input. Unaffected versions remain reproducible but cannot be reused
for a changed digest, cohort, join, rule, release context, or review scope. A
changed upstream semantic, hold, owner, concurrence, privacy posture, or digest
invalidates every bound downstream artifact and review until regenerated and
independently reviewed.

## Nonfunctional allocation

| Constraint | Primary enforcing component | Supporting components | Architectural verification intent |
|---|---|---|---|
| SPEC-NF-001 semantic determinism | ARCH-REV-001 | all | Compare semantic identity and logical ordering for identical accepted inputs without assuming byte encoding. |
| SPEC-NF-002 provenance | ARCH-CUST-001 | all; ARCH-HND-001 | Trace each material value and transformation to source custody; a broken bond holds/rejects. |
| SPEC-NF-003 privacy | ARCH-CUST-001 | ARCH-EMP-001; ARCH-HND-001 | Exercise linkage, differencing, composition, and context mismatch; unsafe evidence rejects. |
| SPEC-NF-004 rights and floors | ARCH-SRV-001 | ARCH-PAY-001; ARCH-CND-001; ARCH-DEL-001 | Show no fiscal or operational path can advance after a required floor fails. |
| SPEC-NF-005 tail visibility | ARCH-ADQ-001 | ARCH-EMP-001; ARCH-ACC-001 | Detect erased cohorts, distributions, or tails and hold the incomplete artifact. |
| SPEC-NF-006 dimensional/accounting integrity | ARCH-ACC-001 | ARCH-SCN-001; ARCH-PAY-001 | Reject comparison/aggregation across incompatible units, bases, horizons, PV references, stocks/flows, or identities. |
| SPEC-NF-007 non-additivity | ARCH-ADP-001 | ARCH-ACC-001 | Reject pathway addition, monetization, substitution, and false-netting absent separately accepted authority. |
| SPEC-NF-008 safe null/N/A | ARCH-CND-001 | ARCH-CUST-001; ARCH-SCN-001; ARCH-ADQ-001; ARCH-ADP-001 | Preserve missing, null, reviewed N/A, held, and rejected as distinct; prevent fabricated values. |
| SPEC-NF-009 stale-digest rejection | ARCH-REV-001 | ARCH-CUST-001; ARCH-HND-001 | Bind evidence/privacy/review/handoff to exact digests and block mismatch or stale reuse. |
| SPEC-NF-010 reproducible versioning | ARCH-REV-001 | ARCH-CUST-001; ARCH-SCN-001; ARCH-ADP-001 | Replay supersession history and reproduce prior/current logical states. |
| SPEC-NF-011 authority isolation | ARCH-HND-001 | ARCH-SCN-001; ARCH-ADP-001; ARCH-REV-001 | Reject legal, official, allocation, rebalance, rate, or Taxlane-admission claims. |
| SPEC-NF-012 evidence honesty | ARCH-REV-001 | all | Prevent planned verification or absent evidence from advancing status. |

This allocation is total for all 12 constraints; supporting responsibility does
not weaken the named primary enforcement boundary.

## Controlled unknown propagation

All 15 inherited unknowns remain open. Architecture assigns containment and
propagation; it supplies no value, default, schema, threshold, taxonomy, or
method for them.

| SPEC unknown / inherited TBD | Exact held baseline items | Architecture containment and downstream hold |
|---|---|---|
| SPEC-UNK-PRIV-001 / TBD-PRIV-001 | SPEC-SCP-001; SPEC-DAT-002; SPEC-HND-002; SPEC-NF-003 | ARCH-CUST-001 blocks admission/promotion; dependent artifacts and ARCH-HND-001 cannot pass privacy or release gates. |
| SPEC-UNK-SRV-001 / TBD-SRV-001 | SPEC-SRV-001..003; SPEC-CND-003; SPEC-ADP-003; SPEC-NF-004 | ARCH-SRV-001 holds service measures/floors; ARCH-DEL-001 and ARCH-ADP-001 hold candidate/realization. |
| SPEC-UNK-DIS-001 / TBD-DIS-001 | SPEC-SRV-001; SPEC-SRV-004 | ARCH-SRV-001 holds disability-path comparisons and derived savings while leaving retirement-path identity distinct. |
| SPEC-UNK-EMP-001 / TBD-EMP-001 | SPEC-EMP-002; SPEC-NF-005 | ARCH-EMP-001 holds incidence, efficiency, net-pressure, distribution, and tail claims. |
| SPEC-UNK-PAY-001 / TBD-PAY-001 | SPEC-SRV-004; SPEC-PAY-001..002 | ARCH-SRV-001 and ARCH-PAY-001 hold outcome/integrity/savings claims and their downstream uses. |
| SPEC-UNK-OPS-001 / TBD-OPS-001 | SPEC-SRV-005; SPEC-CND-003; SPEC-ADP-003 | ARCH-SRV-001 and ARCH-DEL-001 hold delivery/readiness; ARCH-ADP-001 holds realization. |
| SPEC-UNK-DST-001 / TBD-DST-001 | SPEC-ACC-003; SPEC-NF-005 | ARCH-ACC-001 holds intergenerational and aggregate-balance promotion; dependent pathway/handoff claims remain held. |
| SPEC-UNK-ADQ-001 / TBD-ADQ-001 | SPEC-ADQ-001..002; SPEC-CND-001; SPEC-NF-005 | ARCH-ADQ-001 holds facet conclusions; ARCH-CND-001 cannot promote adequacy-dependent alternatives. |
| SPEC-UNK-SCN-001 / TBD-SCN-001 | SPEC-SCN-002; SPEC-ACC-003; SPEC-ADP-003; SPEC-NF-006 | ARCH-SCN-001 holds projections; ARCH-ACC-001 and ARCH-ADP-001 hold incompatible horizon/fiscal/realization use. |
| SPEC-UNK-SRC-001 / TBD-SRC-001 | SPEC-SCN-003 | ARCH-SCN-001 holds unreproduced or out-of-tolerance baseline-dependent conclusions. |
| SPEC-UNK-CND-001 / TBD-CND-001 | SPEC-CND-001; SPEC-CND-003; SPEC-ADP-003 | ARCH-CND-001 keeps hypotheses held; ARCH-DEL-001 and ARCH-ADP-001 cannot claim delivery-testable or realization posture. |
| SPEC-UNK-ADP-001 / TBD-ADP-001 | SPEC-ADP-002 | ARCH-ADP-001 keeps peer comparison diagnostic and blocks any derived fiscal target or claim. |
| SPEC-UNK-OBS-001 / TBD-OBS-001 | SPEC-ADP-003..004 | ARCH-ADP-001 blocks stale promotion and cannot assume cadence or change thresholds. |
| SPEC-UNK-HND-001 / TBD-HND-001 | SPEC-HND-001..002 | ARCH-HND-001 emits no pack until joint mapping acceptance; Taxlane authority remains external and exclusive. |
| SPEC-UNK-ACC-001 / TBD-ACC-001 | SPEC-SCN-002; SPEC-EMP-002; SPEC-PAY-002; SPEC-ACC-001..002; SPEC-ADP-003; SPEC-HND-002; SPEC-NF-006 | ARCH-ACC-001 holds incompatible/incomplete accounting; ARCH-SCN, EMP, PAY, ADP, DEL, and HND retain dependent holds. |

Unknown closure remains governed by the owner, destination, acceptance
condition, and independent review in `REQUIREMENTS.md`; architecture cannot
close an unknown by choosing a convenient boundary.

## Planned architecture verification

| Verification ID | Scope | Planned evidence and expected result |
|---|---|---|
| ARCH-VER-001 | 34-spec allocation | Parse the component table; each controlled `SPEC-*` appears once as primary, with no orphan or duplicate. Expected 34/34. |
| ARCH-VER-002 | 13-contract allocation | Parse the interface table; each controlled `IF-*` appears once with producer, consumer, direction, and failure behavior. Expected 13/13. |
| ARCH-VER-003 | 12-NF allocation | Parse the nonfunctional table; each `SPEC-NF-*` has a primary enforcer and planned check. Expected 12/12. |
| ARCH-VER-004 | 15-unknown propagation | Compare the unknown table to the specification baseline. Expected exact 15/15 identifiers and dependent-item sets, with no closed value. |
| ARCH-VER-005 | dependency direction and version stepping | Inspect graph and contract directions; exercise same-version SCN↔ACC and ADP↔DEL cycles, stale reconciliation/observation feedback, in-place mutation, bypass, review-mutation, and Taxlane-backflow counterexamples. Expected every reverse/cycle case rejected and accepted feedback routed CUST `n`→`n+1`. |
| ARCH-VER-006 | privacy/public aggregate and failure custody | Walk source-to-handoff paths and adversarial person/linkage/cell/join/composition cases; inspect rejection custody. Expected rejected/unadmitted material never ingested/persisted and only privacy-reviewed minimum non-reconstructive audit metadata/digest/reason retained. |
| ARCH-VER-007 | retirement/disability separation | Trace both aggregate paths through service, payment, candidate, review, and failure branches. Expected distinct stage/outcome/denominator identities and no cross-path inference. |
| ARCH-VER-008 | pathway/null/realization | Trace all six pathways and null through candidate, adaptive, delivery, observation, and handoff. Expected non-additivity, named realization owner for non-null, custody owner and reviewed N/A for null. |
| ARCH-VER-009 | failure containment | Exercise every failure-table row. Expected dependency-bounded hold/reject, retained history, and no default/zero substitution. |
| ARCH-VER-010 | authority boundary | Exercise peer-gap, official-score, allocation, rebalance, rate, admission, and release claims. Expected ANCHOR rejection and Taxlane-exclusive fiscal authority. |
| ARCH-VER-011 | semantic determinism | Compare logically identical inputs represented by different hypothetical encodings. Expected equal semantic identities/order without a byte-level claim. |
| ARCH-VER-012 | physical-decision defer | Inspect for implementation technology, physical package/module, API, transport, encoding, or algorithm decisions. Expected none; destinations are PACKAGE_BOUNDARIES or INTERFACES. |
| ARCH-VER-013 | owner, concurrence, role, and harm routing | Trace all 13 contracts through accountable ownership, required concurrence, and the complete 20-role matrix; exercise missing/stale concurrence, skipped role, self-approval, and stakeholder-harm omission. Expected promotion held with no semantic substitution. |
| ARCH-VER-014 | dormant cross-release boundary | Exercise attempted IF-XREL consumer, producer, outbound edge, approval, emission, and privacy-pass-to-release transitions. Expected all rejected until a separately authorized requirements/fixed-point/change chain exists. |
| ARCH-VER-015 | architecture change control | Change each controlled trigger and inspect digest/review/invalidation behavior. Expected new digest, affected-role independent review, upstream SPEC reopen where semantic/hold/owner meaning changes, and downstream invalidation. |

These checks are an architecture verification plan. Their expected outcomes do
not advance this artifact beyond proposed status until evidence and independent
role review are recorded against this exact digest.

## Architecture change control

Any change to a logical component or responsibility; primary allocation;
accountable owner or required concurrence; reviewer/harm routing; trust,
privacy, rights, fiscal, semantic, Taxlane, or release authority boundary;
data/control flow or dependency direction; contract meaning or lifecycle;
logical persistence or failure custody; unknown propagation; planned
verification; or dormant IF-XREL posture requires all of the following:

1. create a new architecture digest and preserve the superseded version;
2. identify affected specifications, contracts, constraints, unknowns,
   components, roles, downstream artifacts, and reviews;
3. obtain independent review from every affected accountable, concurring,
   parliament, stakeholder, editorial, assurance, and methodology role, with
   no author self-approval;
4. reopen `SPECIFICATION_BASELINE.md` first when an upstream semantic, hold,
   accountable owner, required concurrence, or normative authority meaning
   would change; architecture cannot make that change unilaterally; and
5. invalidate every downstream artifact, review, reconciliation, observation,
   and handoff bound to the superseded digest until regenerated through custody
   and independently reviewed.

Privacy, rights/floors, release, or Taxlane boundaries can only be narrowed at
architecture scope. Broadening any of them requires new upstream authority and
the complete change chain; a successful privacy or other assurance review does
not itself create release, fiscal, individual-decision, or implementation
authority.

## Decisions, alternatives, and deferrals

### Decisions

- Use a custody-first, dependency-directed logical architecture so evidence,
  privacy, versions, and review bonds precede every analytic conclusion.
- Separate scenario, adequacy, service, employer, payment, accounting,
  candidate, adaptive, delivery, review, and handoff responsibilities so a
  conclusion in one domain cannot silently decide another.
- Keep retirement and disability within one shared service semantic contract
  only for common assurance concepts, while requiring separate path identities,
  taxonomies, denominators, evidence, fixtures, and conclusions.
- Make adaptive lifecycle and realization custody explicit: observed evidence
  reopens a new version, and delivery does not prove savings.
- Keep the Taxlane adapter terminal and held. ANCHOR retains evidence custody;
  Taxlane retains exclusive fiscal admission and decision authority.
- Define determinism semantically and leave byte-level identity to the later
  accepted encoding.

### Alternatives rejected at this stage

- A single analytic component was rejected because it obscures independent
  gates, permits authority bleed, and weakens failure containment.
- An organization-chart architecture was rejected because roles provide review
  and concurrence but do not define stable logical data/control boundaries.
- Merging retirement and disability paths was rejected because their stages,
  outcome taxonomies, denominators, rights risks, and unresolved methods differ.
- A composite adequacy score was rejected because it hides six independently
  gated facets and their tails.
- Peer-to-target conversion and automatic pathway monetization were rejected as
  violations of diagnostic-only comparison, non-additivity, and Taxlane authority.
- Early physical decomposition, generic transport selection, API design,
  encoding, algorithm, and storage selection were rejected as premature; these
  belong to their named later VTRACE stages after architecture review.

### Assumptions

- The pinned specification baseline is the sole normative input to this stage.
- Logical contracts retain the meanings and accountable/concurrence roles in
  that baseline even when later physical ownership is allocated.
- Exact artifact schemas, privacy controls, methods, thresholds, taxonomies,
  cadences, and handoff mappings remain unknown wherever controlled by a TBD.
- A component boundary may later map to one or many physical boundaries; no
  one-to-one implementation mapping is implied.

### Risks and review focus

- Shared contract concepts could accidentally merge retirement and disability;
  reviewers must require the separation evidence in ARCH-VER-007.
- Dense cross-domain concurrence can become ambiguous; later interfaces must
  preserve accountable owner, required concurrence, and rejection behavior.
- Logical persistence language could be misread as storage design; package and
  interface stages must keep technology choices independently reviewable.
- Feedback from observation or Taxlane could become hidden circular authority;
  reviewers must enforce new-version custody and terminal handoff direction.
- Open TBDs cover most high-risk promotion gates. Review-ready architecture is
  not readiness to implement, calculate savings, set rates, or release results.

## Coverage statement and next gate

This proposed architecture covers 34/34 controlled specifications, 13/13
logical contracts, 12/12 nonfunctional constraints, and preserves 15/15 open
unknowns. It is ready for independent role review, not fixed-point acceptance.

The next permissible action is architecture review against the pinned input and
the planned checks above. Physical package allocation begins only after that
review reaches the VTRACE fixed-point rule. Contract encoding begins only in
the interfaces stage. No implementation work is authorized by this artifact.
