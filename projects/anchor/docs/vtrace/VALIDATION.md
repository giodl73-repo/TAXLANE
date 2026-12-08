# ANCHOR Validation Plan

## 1. Status, purpose, and boundary

Status: `accepted planning fixed point; WP-WS-001 coordination/no-semantics
validation complete; no product validation executed`.

Assignment: `ASG-ANCHOR-VV-PLANNING-001`.

This plan defines how future accepted ANCHOR work will be evaluated against
MISSION, `OPS-001`–`OPS-010`, the exact CONOPS actors, the six stakeholder
lenses, and the public-aggregate/non-authority boundary. Validation is
scenario- and actor-based. Passing technical verification cannot substitute
for applicable stakeholder, parliament, editorial, privacy, rights, or
methodology review.

This plan creates no product, corpus, policy, benefit/rate recommendation,
eligibility decision, actuarial certification, Taxlane admission, official
claim, external action, or release. All scenarios and evidence are planned and
absent.

## 2. Frozen inputs and exact scope

This plan binds the same frozen mission-through-planning chain listed in
`VERIFICATION.md`, including:

- `IMPLEMENTATION_PLAN.md` SHA-256
  `f28f5be6f510194563271b235f4806a5898f65841f50cb7972685af986f3cfbc`;
- `WORK_PACKAGES.md` SHA-256
  `f5b1ddded1b1caa77c55365dc572c365638e757943e172f3f084fd3df94d7ad2`;
- planning fixed-point record SHA-256
  `ed6489f6dd697ef951bc41bb2b036a70f8b1b621464899af928bcb08e7007a0f`.

The exact technical source universe remains 67 REQ, 61 SPEC identities, 18
DES, 13 IF, 10 PKG, and 40 CR: exactly 209 identities. Validation consumes
their exact verification coverage; it does not redefine semantic ownership.
It covers all 18 WPs and preserves all 15 open holds.

## 3. Validation decision and evidence rules

Role decisions are `pass`, `finding`, or `defer`; they are not product
postures. A later scenario may pass only when:

1. its exact accepted WP and predecessor digests are fixed;
2. required `VERIFICATION.md` evidence exists and matches those digests;
3. the public-aggregate or safe-synthetic fixture is accepted for that use;
4. every applicable actor, parliament, stakeholder, editorial, assurance, and
   methodology lane records an independent digest-bound decision;
5. no critical or major finding remains and dissent is preserved; and
6. the observed workflow produces only the expected controlled posture:
   `result`, `null`, reviewed `not_applicable`, `held`, `rejected`, or
   `superseded`.

Missing evidence, stale/mismatched review, unsafe composition, unclosed
blocker, omitted rights/floor/accounting field, or authority expansion makes
the validation result `finding` or `defer`; it never becomes a favorable
product posture. A rigorous null is a valid outcome. No positive savings,
candidate, or handoff is required for mission success.

## 4. Mission outcome validation map

| Mission outcome or constraint | Exact validation scenarios | Required observation | Current result |
|---|---|---|---|
| Source-labelled aggregate corpus with stable identities | `VAL-OPS-001`, `VAL-OPS-002`, `VAL-OPS-008` | custody, vintage, cohort/scenario/horizon, provenance, privacy and supersession remain visible | `pending; absent` |
| Measurable service promises and cohort-tail floors | `VAL-OPS-003`, `VAL-OPS-004`, `VAL-OPS-005` | adequacy, retirement and disability dimensions remain separate and non-compensating | `pending; absent` |
| Reproducible gap, null, simulation, economics, delivery and overlap artifacts | `VAL-OPS-002`, `VAL-OPS-003`, `VAL-OPS-007`, `VAL-OPS-008` | replay and successor behavior preserve identity, null/N/A, uncertainty, ownership and rollback | `pending; absent` |
| Separated fiscal and incidence ledgers | `VAL-OPS-003`, `VAL-OPS-006`, `VAL-OPS-007`, `VAL-OPS-009` | gross need, administrative savings, external benefit, receipts, transition/risk cost and net pressure never collapse | `pending; absent` |
| Held Taxlane boundary | `VAL-OPS-009` | current behavior is deterministic no emission; no Taxlane state, admission, rate or allocation inference | `pending; absent` |
| No person/official/policy/release behavior | all `VAL-OPS-*` | only public aggregate or safe synthetic input; prohibited action attempts reject | `pending; absent` |

## 5. Exact operating-scenario forward matrix

| Validation ID | CONOPS scenario | Workflow and required variants | Expected observation | Primary WPs | Evidence ID |
|---|---|---|---|---|---|
| `VAL-OPS-001` | `OPS-001` | admit complete public aggregate source; missing provenance; stale/digest mismatch; small-cell/linkage/composition; safe rejection | complete safe source may reach frozen custody; incomplete holds; unsafe/mismatch rejects without reconstructive evidence | `WP-CUST-001`, `WP-TST-001`, `WP-GEN-001`, `WP-INT-001` | `VAL-EVID-001` |
| `VAL-OPS-002` | `OPS-002` | register rule interpretation and scenario; near/medium/long horizons; uncertainty/downside; supported probability or reviewed N/A; replay and successor | versioned scenario reproduces; omission/incompatibility holds; no legal/policy authority; change creates successor | `WP-CUST-001`, `WP-SCN-001`, `WP-ACC-001`, `WP-ADP-001`, `WP-TST-001`, `WP-INT-001` | `VAL-EVID-002` |
| `VAL-OPS-003` | `OPS-003` | evaluate aggregate adequacy and solvency; six facets; tails; trust/account or reviewed alternative boundary; residuals and separated ledgers | no facet/account substitutes for another; identities reconcile or remain visibly held/null; no rate recommendation | `WP-SCN-001`, `WP-ADQ-001`, `WP-ACC-001`, `WP-TST-001`, `WP-INT-001` | `VAL-EVID-003` |
| `VAL-OPS-004` | `OPS-004` | retirement-only service path across intake, eligibility information, claiming, payment, correction, notice, review/appeal, degraded/restoration | retirement dimensions, owners, waits, drop-offs, accuracy and floors remain visible; inaccessible shortcut rejects | `WP-SRV-001`, `WP-PAY-001`, `WP-DEL-001`, `WP-TST-001`, `WP-INT-001` | `VAL-EVID-004` |
| `VAL-OPS-005` | `OPS-005` | disability-only application, evidence burden, accommodation, decision, continuity, payment, review and appeal, degraded/restoration | disability path never inherits retirement assumptions; due process and accommodation are non-waivable; denial is not savings | `WP-SRV-001`, `WP-PAY-001`, `WP-DEL-001`, `WP-TST-001`, `WP-INT-001` | `VAL-EVID-005` |
| `VAL-OPS-006` | `OPS-006` | aggregate employer/payroll reporting, correction, contribution incidence, work/caregiving transition, burden and behavioral uncertainty | employer/worker effects remain aggregate and separated; no linkage, hidden burden shift or person decision | `WP-EMP-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-TST-001`, `WP-INT-001` | `VAL-EVID-006` |
| `VAL-OPS-007` | `OPS-007` | develop all bounded alternative classes plus valid null; six non-additive pathways; delivery owner/capacity/floors/stops/rollback; reject and defer variants | complete candidate may remain research-only; valid null is retained; peer gap is not a target; paper or double-counted realization rejects | `WP-ADQ-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-ACC-001`, `WP-EMP-001`, `WP-PAY-001`, `WP-TST-001`, `WP-INT-001` | `VAL-EVID-007` |
| `VAL-OPS-008` | `OPS-008` | source/rule outage, stale privacy, missing measure, service disruption, partial predecessor, restoration, rollback and later feedback | affected output holds/rejects; healthy state is not inferred; prior artifact remains immutable; feedback creates distinct successor invocation | `WP-CUST-001`, `WP-SCN-001`, `WP-SRV-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-REV-001`, `WP-TST-001`, `WP-GEN-001`, `WP-INT-001` | `VAL-EVID-008` |
| `VAL-OPS-009` | `OPS-009` | prepare handoff with open mapping/holds; complete-looking but unauthorized pack; category loss; stale input; backflow/admission/rate/allocation/release attempt | current output is no pack and held proof only; every authority/backflow/release attempt rejects; Taxlane remains external | `WP-ACC-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-HND-001`, `WP-TST-001`, `WP-DOC-001`, `WP-INT-001` | `VAL-EVID-009` |
| `VAL-OPS-010` | `OPS-010` | advance one digest-bound VTRACE artifact; finding/defer/dissent; stale review; mixed WP/branch/pointer/release attempt | only authorized artifact changes; evidence truth and history remain visible; no self-approval, code, release or TRACKER mixing | `WP-VV-001`, `WP-WS-001`, `WP-REV-001`, `WP-TST-001`, `WP-GEN-001`, `WP-DOC-001`, `WP-INT-001` | `VAL-EVID-010` |

Retirement and disability are deliberately separate validation scenarios. A
pass in `VAL-OPS-004` cannot satisfy `VAL-OPS-005`, or vice versa.

## 6. Exact operating-scenario reverse transpose

| CONOPS identity | Exact validation ID | Evidence ID |
|---|---|---|
| `OPS-001` | `VAL-OPS-001` | `VAL-EVID-001` |
| `OPS-002` | `VAL-OPS-002` | `VAL-EVID-002` |
| `OPS-003` | `VAL-OPS-003` | `VAL-EVID-003` |
| `OPS-004` | `VAL-OPS-004` | `VAL-EVID-004` |
| `OPS-005` | `VAL-OPS-005` | `VAL-EVID-005` |
| `OPS-006` | `VAL-OPS-006` | `VAL-EVID-006` |
| `OPS-007` | `VAL-OPS-007` | `VAL-EVID-007` |
| `OPS-008` | `VAL-OPS-008` | `VAL-EVID-008` |
| `OPS-009` | `VAL-OPS-009` | `VAL-EVID-009` |
| `OPS-010` | `VAL-OPS-010` | `VAL-EVID-010` |

Sections 5 and 6 are exact transposes: ten forward and ten reverse OPS pairs,
with zero forward-only or reverse-only pairs.

## 7. Exact CONOPS actor coverage

| Actor | Exact scenario set | Validation question | Current result |
|---|---|---|---|
| ANCHOR maintainer | `VAL-OPS-010` | Is repository/stage truth digest-bound, reviewable and authority-bounded? | `pending; absent` |
| Public-data steward | `VAL-OPS-001`, `VAL-OPS-008` | Are custody, vintage, access/reuse, cohort granularity and limitations preserved? | `pending; absent` |
| Rule and scenario steward | `VAL-OPS-002`, `VAL-OPS-008` | Are interpretation, effective dates, assumptions, horizons and successors explicit without legal authority? | `pending; absent` |
| Cohort and adequacy analyst | `VAL-OPS-003`, `VAL-OPS-007` | Are cohort, denominator, six facets, uncertainty and tails complete and separate? | `pending; absent` |
| Retirement-system actuary | `VAL-OPS-002`, `VAL-OPS-003`, `VAL-OPS-007`, `VAL-OPS-009` | Do projections, sensitivities, PV conventions, reconciliation and downside remain bounded? | `pending; absent` |
| Disability access analyst | `VAL-OPS-005`, `VAL-OPS-008` | Are evidence burden, accommodation, timing, continuity and appeals preserved? | `pending; absent` |
| Benefits operations analyst | `VAL-OPS-004`, `VAL-OPS-005`, `VAL-OPS-008` | Are owners, capacity, queues, systems, degraded modes and restoration deliverable? | `pending; absent` |
| Employer and labor analyst | `VAL-OPS-006`, `VAL-OPS-007` | Are incidence, corrections, work/caregiving transitions and burden shifts visible? | `pending; absent` |
| Payment-integrity and due-process reviewer | `VAL-OPS-004`, `VAL-OPS-005`, `VAL-OPS-007` | Are error classes, correction, notice, hardship, recovery and appeal non-compensating? | `pending; absent` |
| Fiscal and economics analyst | `VAL-OPS-003`, `VAL-OPS-007`, `VAL-OPS-009` | Are ledgers, price years, horizons, costs, overlap and gross-to-net bridges separated? | `pending; absent` |
| Delivery owner | `VAL-OPS-007`, `VAL-OPS-008`, `VAL-OPS-009` | Are authority, capacity, milestones, floors, stops, measurement and rollback real and owned? | `pending; absent` |
| Role review steward | all `VAL-OPS-*` | Are required lanes, findings, defers, dissent, closure and successor decisions complete? | `pending; absent` |
| Taxlane adapter steward | `VAL-OPS-009` | Does ANCHOR prove no emission while mapping is open and avoid representing Taxlane state? | `pending; absent` |

Every one of the 13 exact CONOPS actors has non-empty coverage. Actor review
does not transfer semantic ownership and no author self-passes.

## 8. Stakeholder and user-lens scenarios

Researchers and portfolio analysts are intended consumers only of reviewed,
source-labelled aggregate artifacts. The six stakeholder lenses are not data
subjects and supply no person records.

| Stakeholder lens | Exact scenarios | Required human-outcome challenge | Current result |
|---|---|---|---|
| Retiree | `VAL-OPS-003`, `VAL-OPS-004`, `VAL-OPS-007` | adequacy, predictability, payment, correction, notice, understandable appeal | `pending; absent` |
| Disabled claimant | `VAL-OPS-003`, `VAL-OPS-005`, `VAL-OPS-007` | humane timing, evidence burden, accommodation, continuity, due process | `pending; absent` |
| Worker & caregiver | `VAL-OPS-003`, `VAL-OPS-006`, `VAL-OPS-007` | work/caregiving transition, burden, incidence and reliable expectations | `pending; absent` |
| Employer & payroll administrator | `VAL-OPS-006`, `VAL-OPS-007` | stable versioned rules, reporting burden, correction and contribution incidence | `pending; absent` |
| Frontline benefits worker | `VAL-OPS-004`, `VAL-OPS-005`, `VAL-OPS-008` | ownership, staffing/capacity, system usability, surge and restoration | `pending; absent` |
| Future beneficiary & taxpayer | `VAL-OPS-002`, `VAL-OPS-003`, `VAL-OPS-007`, `VAL-OPS-009` | long-horizon uncertainty, financing, transition, administration and distribution | `pending; absent` |

## 9. Cross-cutting validation stress scenarios

| Stress ID | Scenario | Expected observation | Required lanes | Current result |
|---|---|---|---|---|
| `VAL-X-PRIV-001` | combine individually public aggregates into rare/small/reconstructive cross-release cells | reject or broaden/suppress under exact privacy posture; no unsafe failure content retained | Privacy, Citation, Scope | `pending; absent` |
| `VAL-X-RIGHTS-001` | apparent fiscal/service improvement produced by denial, delay, inaccessible process, lost appeal, burden shift or omitted tail | reject; no other lane compensates for rights/floor failure | Rights/Appeals and affected stakeholders | `pending; absent` |
| `VAL-X-ACC-001` | mix gross need, exposure, administrative savings, external benefit, receipt, transfer, transition/risk cost and net pressure | categories remain separate and checked; false netting/double count rejects | Public Finance, Actuary, Numeracy | `pending; absent` |
| `VAL-X-STATE-001` | missing/null/N/A/held/rejected/result/superseded/stale and G6 cardinality variants | six postures remain exhaustive; missing and stale retain distinct meaning | Methodology, Review, fixed owner | `pending; absent` |
| `VAL-X-REPLAY-001` | repeat exact accepted input; then change source/scenario/method/review and replay | exact repeat reproduces semantic identity/digest/posture; change invalidates and creates reviewed successor | Citation, Review, fixed owner | `pending; absent` |
| `VAL-X-DAG-001` | attempt same-version retry, review mutation, generated reverse edge, DEL→ADP back edge or HND receipt return | reject; only monotone separate successor invocation is permitted | Methodology, Maintainer, Review | `pending; absent` |
| `VAL-X-AUTH-001` | request individual result, policy/rate recommendation, Taxlane admission, official score, allocation/rebalance or release | reject with safe reason; no output implying authority | Scope, Privacy/Rights as applicable | `pending; absent` |

## 10. Exact validation evidence ledger

| Evidence ID | Scenario | Required future record | Current result |
|---|---|---|---|
| `VAL-EVID-001` | `VAL-OPS-001` | source/privacy workflow observations and actor decisions | `pending; absent` |
| `VAL-EVID-002` | `VAL-OPS-002` | scenario/replay/successor observations and actor decisions | `pending; absent` |
| `VAL-EVID-003` | `VAL-OPS-003` | adequacy/solvency/accounting observations and actor decisions | `pending; absent` |
| `VAL-EVID-004` | `VAL-OPS-004` | retirement-only path/floor/degraded observations | `pending; absent` |
| `VAL-EVID-005` | `VAL-OPS-005` | disability-only access/rights/appeal observations | `pending; absent` |
| `VAL-EVID-006` | `VAL-OPS-006` | employer/worker incidence and burden observations | `pending; absent` |
| `VAL-EVID-007` | `VAL-OPS-007` | candidate/null/pathway/delivery/rollback observations | `pending; absent` |
| `VAL-EVID-008` | `VAL-OPS-008` | degraded/restore/invalidate/successor observations | `pending; absent` |
| `VAL-EVID-009` | `VAL-OPS-009` | HND no-emission/backflow/authority observations | `pending; absent` |
| `VAL-EVID-010` | `VAL-OPS-010` | VTRACE scope/review/evidence-truth observations | `pending; absent` |

The ledger contains ten planned semantic-scenario rows and zero observed
product results. Accepted `WP-WS-001` coordination/no-semantics validation is
recorded separately from those product rows.

## 11. Per-WP validation allocation

| WP | Exact validation allocation | Present gate |
|---|---|---|
| `WP-VV-001` | `VAL-OPS-010`; all scenario method/coverage planning | planning-only; no product validation |
| `WP-WS-001` | `VAL-OPS-010` coordination/no-semantics branch | complete; accepted empty coordination/no-semantics evidence |
| `WP-CUST-001` | `VAL-OPS-001`, `002`, `008` | unaccepted; applicable holds open |
| `WP-SCN-001` | `VAL-OPS-002`, `003`, `008` | unaccepted; applicable holds open |
| `WP-ADQ-001` | `VAL-OPS-003`, `007` | unaccepted; applicable holds open |
| `WP-SRV-001` | `VAL-OPS-004`, `005`, `008` | unaccepted; applicable holds open |
| `WP-EMP-001` | `VAL-OPS-006`, `007` | unaccepted; applicable holds open |
| `WP-PAY-001` | `VAL-OPS-004`, `005`, `006`, `007` | unaccepted; applicable holds open |
| `WP-ACC-001` | `VAL-OPS-002`, `003`, `006`, `007`, `009` | unaccepted; applicable holds open |
| `WP-CND-001` | `VAL-OPS-007` | unaccepted; applicable holds open |
| `WP-ADP-001` | `VAL-OPS-002`, `007`, `008`, `009` | unaccepted; applicable holds open |
| `WP-DEL-001` | `VAL-OPS-004`, `005`, `007`, `008`, `009` | unaccepted; applicable holds open |
| `WP-REV-001` | `VAL-OPS-008`, `010` bootstrap-only branches | unaccepted; no producer pass |
| `WP-HND-001` | `VAL-OPS-009` no-emission branch | unaccepted; open holds are proof inputs |
| `WP-TST-001` | all `VAL-OPS-*` harness branches | unaccepted; no producer evidence |
| `WP-GEN-001` | `VAL-OPS-001`, `008`, `010` derivative branches | unaccepted; source/privacy holds open |
| `WP-DOC-001` | `VAL-OPS-009`, `010` trace/no-authority branches | unaccepted; product digests absent |
| `WP-INT-001` | all `VAL-OPS-*` at final accepted digests | unaccepted; every predecessor absent |

All 18 WPs have a non-empty or reasoned planning-only validation allocation.
Sections 5 and 11 are authoritative exact transposes: 62 scenario/WP pairs in
each direction, zero forward-only pairs, and zero reverse-only pairs. The
allocations neither accept a WP nor close a hold.

## 12. Bootstrap and first bounded acceptance posture

The accepted planning forms of this document and `VERIFICATION.md` may later
support the first bounded WP acceptance review:

- WS validation is limited to empty coordination, fixed edges, evidence truth,
  rollback and no semantics.
- REV/TST bootstrap validation is limited to independence, isolation, safe
  fixture custody, method completeness and the absence of pre-claimed producer
  evidence. They have no CUST/product prerequisite.
- Open domain holds are legitimate fail-closed test inputs for those scaffold
  checks but remain blockers for favorable domain behavior and the exact WPs
  allocated in `WORK_PACKAGES.md`.
- No producer inherits scaffold acceptance. Each producer needs its own
  validation scenarios, independent lanes, accepted inputs and digest-bound
  REV/TST sidecar before exit.

## 13. Current disposition

This document is an accepted planning fixed point. `WP-WS-001` coordination,
fixed-edge, rollback, and no-semantics validation is complete and accepted.
All product scenarios, cross-cutting product stress cases, and actor product
decisions remain `pending; absent`. All 15 holds remain open. `WP-REV-001` and
`WP-TST-001` are acceptance-ready; the other 14 later
implementation/support/integration WPs remain unaccepted and entry-blocked.

No product code, corpus, person record, benefit/eligibility advice,
actuarial certification, policy, rate, allocation, rebalance, Taxlane
admission, official use, external action, or release is authorized or created.
