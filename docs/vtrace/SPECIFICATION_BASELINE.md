# ANCHOR Specification Baseline

## Status and scope

Repo: ANCHOR

Baseline type: mixed — settled requirements input, target logical behavior, and
explicitly unknown TBD-controlled values

Baseline date: 2026-07-28

Assignment: `ASG-ANCHOR-SPECIFICATION-001`

Requirements input SHA-256:
`e7a603024cc7be77a9ffc69b31005d2f639b76b369b31d76cc6f17cb03e102ec`

Status: **pass_with_risk; specification fixed point reached**.

This baseline bridges all 67 settled requirements to controlled logical
behavior. It does not close or choose any value governed by the 15 open TBDs.
`held` means that the target behavior is specified but promotion remains
blocked by every named `SPEC-UNK-*`; it never means zero, default, accepted,
implemented, verified, or validated. All verification evidence named here is
planned.

## Authority boundary

ANCHOR controls aggregate research-artifact behavior and logical cross-stage
contracts. Taxlane alone controls fiscal admission, cross-lane combination,
allocation, rebalancing, and rate testing. Physical crates, packages, modules,
languages, persistence, command surfaces, deployment, and implementation APIs
are deferred to later architecture, package-boundary, interface, design, and
accepted-work-package stages.

This artifact authorizes no implementation, person-level processing,
individual advice or decision, legal or actuarial authority, official score,
policy or benefit choice, Taxlane action, or public release.

## Specification sources

| Source | Evidence posture | Status | Use in this baseline |
|---|---|---|---|
| `MISSION.md` | role-settled planning artifact | current | Mission, users, constraints, and no-authority boundary. |
| `CONOPS.md` | role-settled planning artifact | current | Actors, ten operating scenarios, mandatory gates, failure paths, and deferrals. |
| `REQUIREMENTS.md` | SHA-256 pinned above; 67 requirements and 15 open TBDs | current | Sole normative parent set. |
| `.roles/` | complete ANCHOR role manifest | current | Required review lenses and fixed-point rule. |
| Tests, fixtures, corpus, implementation, released package, downstream use | no accepted evidence | unknown | May satisfy only future planned verification; supplies no present proof. |

## Posture and lifecycle rules

- `target` describes intended logical behavior, not existing software.
- `unknown` records an unresolved method, source, threshold, taxonomy, schema,
  interface, cadence, or value and cannot be interpreted as zero or a default.
- `proposed` is reviewable and not accepted.
- `held` is proposed behavior whose promotion is blocked by directly inherited
  `SPEC-UNK-*` controls.
- Typed artifact postures are `result`, `null`, `not_applicable`, `held`,
  `rejected`, and `superseded`; they are distinct and non-interchangeable.
- `not_applicable` requires a reason, applicable alternative boundary, and
  independent review wherever the parent requirement demands it.

## Controlled specification items

| Spec ID | Parent REQ IDs | Type | Posture | Specification statement | Verification method | Validation method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-SCP-001 | REQ-SCP-001; REQ-SCP-002 | product / assurance | target | Admission accepts only source-labelled public aggregate evidence or clearly marked synthetic fixtures that cannot recreate people; person records, individual histories, medical evidence, employee records, quasi-identifying cells, linkage, reconstruction, emission, and individual inference are rejected. | VER-SCP-001: manifest inspection and aggregate/synthetic admission plus person/linkage rejection fixtures | OPS-001 privacy and stakeholder review | Public-data steward; Privacy Assurance gate | high | held by SPEC-UNK-PRIV-001 |
| SPEC-SCP-002 | REQ-SCP-003; REQ-SCP-004 | boundary | target | Every rule-dependent artifact identifies program, jurisdiction, rule version, effective period, analytic authority, forbidden decisions, and unresolved interpretations, and cannot claim advice, eligibility, legal or actuarial authority, official scoring, enacted policy, allocation, rates, or release. | VER-SCP-002: rule-envelope inspection and ambiguity/prohibited-claim fixtures | OPS-002 and OPS-009 scope review | Rule and scenario steward; Scope Keeper | high | proposed |
| SPEC-DAT-001 | REQ-DAT-001; REQ-DAT-003 | data / custody | target | A stable source identity and immutable source-version identity bind publisher, custody pointer, access date, vintage, geography, cohort granularity, units, denominators, cadence, evidence label, derivation, limitations, supersession, and provenance for every suppression, broadening, rejection, and safe-cohort transformation. | VER-DAT-001: round-trip custody, provenance-chain, suppression, and supersession inspection | OPS-001 source-steward workflow | Public-data steward | high | proposed |
| SPEC-DAT-002 | REQ-DAT-002; REQ-DAT-004 | assurance / contract | target | A digest-bound privacy posture evaluates disclosure, small-cell, rare-combination, differencing, composition, linkage, and re-identification risk for its exact source version, cohort, join, artifact, and release context; absent, stale, failed, or mismatched posture rejects promotion. | VER-DAT-002: threat-model review and missing/stale/digest/join/cohort/release negative fixtures | OPS-001 and OPS-008 cross-release review | Privacy & Identity Minimization assurance owner | high | held by SPEC-UNK-PRIV-001 |
| SPEC-DAT-003 | REQ-DAT-005 | data / lifecycle | target | Evidence lifecycle preserves `result`, `null`, `not_applicable`, `held`, `rejected`, and `superseded` distinctly; absent or rejected values cannot become zero or propagate as results. | VER-DAT-003: state-transition matrix and rejected/null propagation fixtures | OPS-001 degraded path | Public-data steward | high | proposed |
| SPEC-SCN-001 | REQ-SCN-001 | product / data | target | A versioned scenario envelope separates source facts, rule interpretations, analytic assumptions, published baselines, sensitivities, downside/stress cases, and candidate counterfactuals and records supersession without rewriting prior runs. | VER-SCN-001: component-kind, version, and supersession fixtures | OPS-002 scenario registration | Rule and scenario steward | high | proposed |
| SPEC-SCN-002 | REQ-SCN-002; REQ-SCN-003; REQ-SCN-004; REQ-SCN-006; REQ-SCN-007 | product / assurance | target | A projection envelope contains explicit near/medium/long horizon treatment, uncertainty range and method, cited-baseline reconciliation and residuals, downside case, compatibility of period/cohort/unit/price-year/PV basis, and evidence-supported probability or reasoned independently reviewed `not_applicable`; any missing or incompatible field holds promotion. | VER-SCN-002: projection completeness, N/A, unsupported probability, omitted horizon, and compatibility fixtures | OPS-002/003 projection-gate review | Retirement-system actuary | high | held by SPEC-UNK-SCN-001 and SPEC-UNK-ACC-001 |
| SPEC-SCN-003 | REQ-SCN-005 | product / evidence | target | Promotion requires deterministic reproduction of an accepted cited baseline and reconciliation under an accepted residual taxonomy and tolerance; unreproduced or out-of-tolerance results remain held. | VER-SCN-003: baseline regeneration, residual reconciliation, and out-of-tolerance fixture | OPS-003 citation and methodology review | Citation Auditor | high | held by SPEC-UNK-SRC-001 |
| SPEC-ADQ-001 | REQ-ADQ-001; REQ-ADQ-002; REQ-ADQ-003; REQ-ADQ-004 | product / assurance | target | An adequacy envelope contains six independent facets—poverty, replacement, housing, caregiving, health interaction, and longevity risk—each with its own source, cohort, denominator, unit, horizon, distribution/tail treatment, uncertainty, and `result`, `null`, or reviewed `not_applicable`; no composite substitution or cross-facet inference is permitted. | VER-ADQ-001: six-facet completeness, schema, all-facet inference, composite, privacy, and tail fixtures | OPS-003/007 adequacy and stakeholder review | Cohort and adequacy analyst; Aging & Adequacy Advocate | high | held by SPEC-UNK-ADQ-001 |
| SPEC-ADQ-002 | REQ-ADQ-005; REQ-ADQ-006 | assurance | target | Adequacy and candidate promotion remain held until every applicable facet definition and decision procedure is independently accepted; neither author preference nor another facet can supply a missing definition or procedure. | VER-ADQ-002: pre-definition, pre-procedure, and missing-applicable-facet promotion fixtures | GATE-ADEQUACY independent review | Cohort and adequacy analyst | high | held by SPEC-UNK-ADQ-001 |
| SPEC-SRV-001 | REQ-SRV-001 | product / ops | target | Retirement and disability paths are versioned aggregate stage graphs with accountable stage owners, compatible entry/exit denominators, waits, outcomes, corrections, reviews, appeals, continuity, and visible drop-offs; no person trajectory is constructed. | VER-SRV-001: path-shape, denominator conservation, broken-handoff, and no-person-link fixtures | OPS-004/005 service-path walkthrough | Benefits operations analyst | high | held by SPEC-UNK-DIS-001 and SPEC-UNK-SRV-001 |
| SPEC-SRV-002 | REQ-SRV-002; REQ-SRV-007; REQ-SRV-008; REQ-SRV-009; REQ-SRV-010 | product / assurance | target | Access, evidence burden, timing, accommodation, notice, continuity, correction, review, appeal, understandability, predictability, payment accuracy, and channel access are separate promotion-gating dimensions, each carrying its accepted measure, source, cohort, denominator, horizon, distribution/tail treatment, evidence posture, and floor. | VER-SRV-002: dimension-completeness and separate missing/failed-dimension hold fixtures | OPS-004/005 claimant, retiree, operations, and rights review | Disability access analyst | high | held by SPEC-UNK-SRV-001 |
| SPEC-SRV-003 | REQ-SRV-003; REQ-SRV-005 | assurance / ops | target | Non-waivable access, accommodation, notice, continuity, correction, and meaningful-appeal floors survive surge, outage, rule change, source revision, and restoration; a failed, missing, or unreviewed floor holds the candidate. | VER-SRV-003: floor invariant and degraded-mode branch fixtures | OPS-005/008 assurance decision | Distribution, Disability Rights & Appeals assurance owner | high | held by SPEC-UNK-SRV-001 |
| SPEC-SRV-004 | REQ-SRV-004 | product / data | target | Application, missing evidence, abandonment, withdrawal, denial, ineligibility, approval, correction, review, appeal, hardship, recovery, and unresolved outcomes remain mutually distinguishable states; fewer approvals or unresolved exits cannot be classified as integrity gains. | VER-SRV-004: taxonomy disjointness/exhaustiveness and misclassification fixtures | OPS-005 due-process review | Payment-integrity and due-process reviewer | high | held by SPEC-UNK-DIS-001 and SPEC-UNK-PAY-001 |
| SPEC-SRV-005 | REQ-SRV-006 | ops | target | Each operational claim contains capacity basis, staffing, caseload/workload, training, usability, escalation, accountable owner, surge posture, restoration path, and evidence; an absent element holds delivery and realization. | VER-SRV-005: readiness record plus missing-owner/capacity/restoration fixtures | OPS-004/005/008 frontline workflow review | Benefits operations analyst | high | held by SPEC-UNK-OPS-001 |
| SPEC-EMP-001 | REQ-EMP-001 | product / privacy | target | Employer, payroll, covered-work, contribution, record, correction, caregiving, and benefit-service handoffs use aggregate boundaries and stable cohort/segment identities without joining employer and beneficiary person records. | VER-EMP-001: aggregate handoff inspection and person-linkage rejection fixture | OPS-006 employer/worker walkthrough | Employer and labor analyst | high | proposed |
| SPEC-EMP-002 | REQ-EMP-002 | product / accounting | target | Employer, worker, caregiver, program, intergovernmental, and other-lane incidence, burden, delay, behavioral uncertainty, and tail effects are separately reported and cannot be relabelled as efficiency through a cost shift. | VER-EMP-002: incidence reconciliation, distribution, and cost-shift fixtures | OPS-006/007 employer, worker, and numeracy review | Labor & Employer Economist | high | held by SPEC-UNK-EMP-001 and SPEC-UNK-ACC-001 |
| SPEC-PAY-001 | REQ-PAY-001 | product / data | target | The payment-integrity envelope preserves error, prevention, correction, recovery, hardship, notice, appeal, and unresolved quantities and states under an accepted taxonomy. | VER-PAY-001: taxonomy and state-transition fixtures | OPS-005/007 due-process walkthrough | Payment-integrity and due-process reviewer | high | held by SPEC-UNK-PAY-001 |
| SPEC-PAY-002 | REQ-PAY-002; REQ-PAY-003 | accounting / assurance | target | A gross-to-realization bridge separately reconciles gross exposure, preventable, correctable, legally recoverable, practically realizable, collected, reversed, and net public effects with cost, timing, uncertainty, downside, rights floors, and double-count controls; exclusion, delay, inaccessible process, weakened rights, claimant burden, or shifted workload cannot be savings. | VER-PAY-002: arithmetic bridge, adversarial recovery, prohibited-savings, and rights-floor fixtures | OPS-007 fiscal and rights review | Fiscal and economics analyst; Payment-integrity reviewer | high | held by SPEC-UNK-PAY-001 and SPEC-UNK-ACC-001 |
| SPEC-ACC-001 | REQ-ACC-001; REQ-ACC-002 | accounting / assurance | target | A trust/account reconciliation envelope records opening stock, inflows, outflows, interest/valuation convention, transfers, closing stock, depletion/exhaustion semantics, financing authority, transition effects, period, and cited-aggregate reconciliation; a non-trust program requires an explicit alternative financing boundary and independently reviewed `not_applicable`. | VER-ACC-001: stock-flow identity, reconciliation, missing-field, and reviewed-N/A fixtures | OPS-003 trust/account gate review | Public Finance & Solvency Steward | high | held by SPEC-UNK-ACC-001 |
| SPEC-ACC-002 | REQ-ACC-003; REQ-ACC-005 | accounting / contract | target | Every quantity preserves budget/account basis, unit, denominator, nominal/real basis, price year, horizon, PV reference, residual, distribution, and gross-to-net identity; gross need, realizable public savings, external benefit, contributions/lawful receipts, collection/financing cost, transition cost, risk cost, transfers, and net public pressure remain separate ledgers. | VER-ACC-002: dimensional, identity, incompatibility, overlap, and false-netting fixtures | OPS-003/007/009 numeracy and public-finance review | Public Finance & Solvency Steward; Numeracy Checker | high | held by SPEC-UNK-ACC-001 |
| SPEC-ACC-003 | REQ-ACC-004 | accounting / distribution | target | Intergenerational distribution, financing, transition, adequacy, and administrative effects are separately reported across declared cohorts and horizons; an aggregate balance cannot conceal who bears an effect or when. | VER-ACC-003: cohort-flow and tail/distribution fixtures | OPS-003/007 future-beneficiary review | Retirement-system actuary | high | held by SPEC-UNK-DST-001 and SPEC-UNK-SCN-001 |
| SPEC-CND-001 | REQ-CND-001; REQ-CND-006; REQ-CND-007 | product / assurance | target | Null/do-nothing, simplification, prevention, coordination, utilization, information, organizational, supply/vendor, maintenance, financing, and mixed alternatives each receive reviewed applicability and separate `result`, `null`, or reasoned reviewed `not_applicable`; every applicable class and the valid null are compared, and any omitted, implicit, or preference-classified class holds promotion. | VER-CND-001: branch-complete alternatives, omission, implicit preference, null, and N/A fixtures | OPS-007 methodology and stakeholder review | Cohort and adequacy analyst; Role review steward | high | held by SPEC-UNK-CND-001 and SPEC-UNK-ADQ-001 |
| SPEC-CND-002 | REQ-CND-002 | product | target | A candidate envelope identifies mechanism, public outcome, cohort/service boundary, eligibility/exclusions, baseline, counterfactual, authority, owner, horizon, non-goals, dependencies, overlap keys, and valid null path. | VER-CND-002: candidate-envelope completeness and boundary fixtures | OPS-007 candidate walkthrough | Delivery owner | high | proposed |
| SPEC-CND-003 | REQ-CND-003; REQ-CND-004; REQ-CND-005 | product / ops / assurance | target | A hypothesis remains held until accepted delivery-testable criteria are met; a delivery-testable candidate records authority/owner, resources, dependencies, milestones, realization schedule, measurement, floors, distribution, stop/rollback, transition, risk, and overlap, and is held or rejected for any unsafe, stale, missing, unowned, irreconcilable, double-counted, floor/rights-failing, distributionally unresolved, or burden-shifting condition. | VER-CND-003: threshold-state, readiness, owner/floor/rollback, and branch-complete hold/reject fixtures | OPS-007/008 delivery and assurance review | Role review steward; Delivery owner | high | held by SPEC-UNK-CND-001, SPEC-UNK-OPS-001, and SPEC-UNK-SRV-001 |
| SPEC-ADP-001 | REQ-ADP-001; REQ-ADP-002; REQ-ADP-008 | accounting / product | target | Direct public cost reduction, delivery/administrative efficiency, avoided future cost/risk, service/adequacy/solvency gain, lawful dedicated receipt, and null are six distinct pathways; values are never automatically added, monetized, substituted, or converted to current spending reduction. | VER-ADP-001: pathway classification, pairwise/multi-path non-additivity, substitution, and prohibited-conversion fixtures | OPS-007/009 fiscal review | Fiscal and economics analyst | high | proposed |
| SPEC-ADP-002 | REQ-ADP-003; REQ-ADP-011 | product / boundary | target | A peer comparator records functional match, institutional/rule differences, cohort normalization, coverage/benefit basis, financing basis, price-year/PPP treatment where applicable, vintage, uncertainty, and non-comparable portion; no peer gap becomes savings, funding target, mandate, allocation, or rate instruction. | VER-ADP-002: comparator completeness, non-comparability, and peer-gap conversion fixtures | OPS-007/009 actuarial, citation, and Taxlane-boundary review | Retirement-system actuary; Scope Keeper | high | held by SPEC-UNK-ADP-001 |
| SPEC-ADP-003 | REQ-ADP-004; REQ-ADP-010 | product / ops | target | Each adaptive pathway has its own baseline, three-horizon posture, uncertainty/downside, transition/implementation cost, realization owner/schedule, floors/distribution, overlap, observation/reopen control, and valid null; a null retains an observation/custody owner and uses reviewed N/A for genuinely inapplicable realization fields without fabricated values. | VER-ADP-003: pathway completeness and null-branch custody/N/A/fabrication fixtures | OPS-007/009 pathway review | Fiscal and economics analyst; Role review steward | high | held by SPEC-UNK-SCN-001, SPEC-UNK-ACC-001, SPEC-UNK-SRV-001, SPEC-UNK-OBS-001, SPEC-UNK-CND-001, and SPEC-UNK-OPS-001 |
| SPEC-ADP-004 | REQ-ADP-005; REQ-ADP-006; REQ-ADP-009 | ops / lifecycle | target | Retained pathways are observed at an accepted cadence and reopen on accepted material changes to sources, rules, cohorts, privacy, baseline, peer comparison, delivery, floors, distribution, costs, overlap, shocks, ownership, or realization; `preserve`, `revise`, `hold`, `retire`, and `replace` retain prior versions, evidence, dissent, and reasons. | VER-ADP-004: cadence, missed-observation, trigger-branch, ignored-trigger, history, and disposition fixtures | OPS-008 recurring review | ANCHOR maintainer; Role review steward | high | held by SPEC-UNK-OBS-001 |
| SPEC-HND-001 | REQ-HND-001 | interface / boundary | target | ANCHOR may produce only a deterministic, typed held LaneEvidencePack or rejection receipt conforming to an accepted cross-repo field mapping; absence of that accepted mapping means no pack emission. | VER-HND-001: deterministic golden, rejection, schema, and no-contract fixtures | OPS-009 joint ANCHOR/Taxlane interface review | Taxlane adapter steward | high | held by SPEC-UNK-HND-001 |
| SPEC-HND-002 | REQ-HND-002; REQ-HND-003 | interface / assurance | target | A held handoff preserves source/artifact digests and identities, rules, scenarios, horizons, nulls/NAs, separated ledgers/pathways, uncertainty/downside, floors, distribution, overlap, delivery posture, review/dissent, privacy posture, and held state; stale, incomplete, unsafe, unsupported, unreconciled, unowned, double-counted, floor-failing, distributionally unresolved, or contract-inconsistent handoffs are held or rejected. | VER-HND-002: field trace, round-trip compatibility, stale/incomplete/unsafe/accounting/floor negative fixtures | OPS-008/009 joint assurance and interface review | Taxlane adapter steward | high | held by SPEC-UNK-HND-001, SPEC-UNK-ACC-001, and SPEC-UNK-PRIV-001 |
| SPEC-VFY-001 | REQ-VFY-001 | verification / custody | target | Every promotable artifact, evidence manifest, derivation, gate result, review, and handoff binds stable identity, content digest, version, and supersession relation; mismatched or stale digests invalidate dependent posture. | VER-VFY-001: identity/digest determinism, mismatch, stale-review, and supersession fixtures | OPS-010 trace audit | Role review steward | high | proposed |
| SPEC-VFY-002 | REQ-VFY-002 | verification | target | The planned verification inventory covers applicable positive, null, negative, adversarial, stale, incompatible, privacy-rejected, rights/floor-failing, double-counted, unowned, and reconciliation-failing cases without treating planned fixtures as executed evidence. | VER-VFY-002: fixture-class coverage analysis and orphan check | OPS-008/010 methodology review | Methodology panel steward | high | proposed |
| SPEC-VFY-003 | REQ-VFY-003; REQ-VFY-004 | verification / governance | target | Review records preserve role, severity, affected claim/digest, evidence, disposition, owner, destination, closure condition, independence, and dissent; promotion is blocked by any current critical/major finding, failed assurance gate, stale required review, or incomplete defer. | VER-VFY-003: review-schema, ownerless-defer, stale-review, failed-assurance, and blocked-promotion fixtures | OPS-010 fixed-point review | Role review steward; ANCHOR maintainer | high | proposed |

## Logical public and cross-stage contracts

These are versioned logical descriptors, not implementation APIs or physical
schemas. Exact encodings remain deferred; `v1` denotes the first controlled
semantic envelope only.

| Contract ID | Spec IDs | Logical surface and owner | Compatibility rule | Missing/stale rejection behavior | Change-control trigger | Planned verification evidence |
|---|---|---|---|---|---|---|
| IF-SRC-001.v1 | SPEC-SCP-001; SPEC-DAT-001; SPEC-DAT-003; SPEC-VFY-001 | Source/evidence custody envelope; Public-data steward | Stable source/version identities and posture meanings are immutable; additive optional metadata cannot weaken custody. | Missing identity, digest, custody, provenance, or required metadata holds; digest mismatch or rejected input rejects promotion. | Identity semantics, required custody field, evidence posture, provenance, or supersession rule changes. | VER-IF-SRC-001 planned round-trip, omission, mismatch, and supersession fixtures. |
| IF-PRIV-001.v1 | SPEC-DAT-002 | Privacy posture envelope; Privacy Assurance owner | Posture is compatible only with the exact digest, source version, cohort, join, and release context reviewed. | Absent, stale, failed, unsafe, or context-mismatched posture rejects promotion. | Threat class, aggregation control, expiry, join/cohort/release context, or posture semantics change. | VER-IF-PRIV-001 planned adversarial composition and stale/context-mismatch fixtures; values held by SPEC-UNK-PRIV-001. |
| IF-XREL-001.v1 | SPEC-DAT-002; SPEC-VFY-001 | Cross-release review bond; Privacy Assurance owner | A prior review may be referenced but never transferred to a changed digest or composition without an accepted compatibility decision. | Missing release identity or changed composition without re-review rejects promotion. | Any source, cohort, join, suppression, artifact, audience, release, or digest change. | VER-IF-XREL-001 planned changed-release/differencing/linkage fixtures. |
| IF-SCN-001.v1 | SPEC-SCN-001; SPEC-SCN-002; SPEC-SCN-003 | Scenario/projection envelope; Rule and scenario steward with Actuary | Component kinds, versions, horizon roles, and evidence postures remain stable; changed assumptions create a new version. | Missing component custody, gate field, reconciliation, downside, compatibility, or supported probability posture holds. | Scenario component, horizon/method, probability, residual/tolerance, discount/PV, or supersession semantics change. | VER-IF-SCN-001 planned manifest, missing-field, N/A, incompatibility, and baseline-reproduction fixtures; method values held. |
| IF-ADQ-001.v1 | SPEC-ADQ-001; SPEC-ADQ-002 | Six-facet adequacy envelope; Cohort and adequacy analyst | Six named facets and independent postures cannot be removed, merged, substituted, or inferred; accepted method versions are pinned. | Missing facet, definition, procedure, source, tail treatment, or review holds adequacy and candidate promotion. | Facet identity, measure/definition/procedure, tail rule, floor, or N/A semantics change. | VER-IF-ADQ-001 planned six-facet, composite, inference, missing-definition, and missing-procedure fixtures; values held. |
| IF-ACC-001.v1 | SPEC-ACC-001; SPEC-ACC-002; SPEC-ACC-003 | Trust/account reconciliation envelope; accountable owner: Public Finance & Solvency Steward; Retirement-system actuary concurrence required for cohort, horizon, and distribution semantics | Stock-flow identity, dimensional metadata, ledger separation, cohorts, and horizons remain explicit; incompatible bases cannot be merged, and the accountable owner cannot change cohort, horizon, or distribution meaning unilaterally. | Missing or incompatible identity field, unresolved residual, broken reconciliation, absent alternative financing boundary, or missing required concurrence holds. | Accounting identity/schema, ledger class, unit/basis, residual, distribution, cohort, horizon, N/A rule, or required-concurrence changes. | VER-IF-ACC-001 planned identity, incompatibility, false-netting, residual, N/A, and concurrence fixtures; exact schema held. |
| IF-SRV-001.v1 | SPEC-SRV-001; SPEC-SRV-002; SPEC-SRV-003; SPEC-SRV-004 | Service/appeal path envelope; accountable owners: Benefits operations and Disability access analysts; Payment-integrity reviewer concurrence required for outcome, error, recovery, and appeal taxonomy semantics | Stage/outcome and service-dimension versions are pinned; floors and contestability cannot be weakened compatibly, and required taxonomy concurrence cannot be bypassed. | Missing denominator, stage, dimension, floor, continuity, notice, appeal posture, or required concurrence holds; a failed non-waivable floor rejects candidate promotion under the accepted TBD-controlled procedure. | Stage/outcome/error/recovery taxonomy, measure, denominator, floor, accommodation, notice, review/appeal, degraded-mode rule, or required-concurrence changes. | VER-IF-SRV-001 planned distinct retirement-path and disability-path conservation, dimension, floor, degraded-mode, taxonomy, held-branch, rejected-branch, and concurrence fixtures; held versus rejected outcomes remain governed by accepted TBD procedures. |
| IF-EMP-001.v1 | SPEC-EMP-001; SPEC-EMP-002 | Employer/incidence envelope; Employer and labor analyst | Aggregate segments and separate incidence classes remain stable; no person join or cost-shift reclassification is compatible. | Person-linkable input rejects; missing incidence boundary, unit, denominator, uncertainty, or tail treatment holds. | Segment, handoff, incidence class, burden/labor method, unit, denominator, or privacy boundary changes. | VER-IF-EMP-001 planned no-linkage, reconciliation, tail, and cost-shift fixtures; measures held. |
| IF-PAY-001.v1 | SPEC-PAY-001; SPEC-PAY-002 | Payment-integrity bridge; accountable owner: Payment-integrity reviewer; Fiscal and economics analyst concurrence required for realization-bridge and accounting semantics | Error/realization states and rights-floor fields remain distinct; gross exposure cannot migrate directly to savings, and bridge/accounting meaning cannot change unilaterally. | Missing taxonomy, transition, cost, timing, uncertainty, right, appeal, reconciliation, or required concurrence holds integrity and savings claims. | Taxonomy/state, realization bridge, recovery, hardship, notice/appeal, cost, timing, double-count rule, accounting meaning, or required-concurrence changes. | VER-IF-PAY-001 planned state, arithmetic, prohibited-savings, recovery, rights, accounting, and concurrence fixtures; taxonomy and bridge methods held. |
| IF-ADP-001.v1 | SPEC-ADP-001; SPEC-ADP-002; SPEC-ADP-003; SPEC-ADP-004 | Adaptive pathway envelope; accountable owner: Fiscal and economics analyst; required concurrence: Retirement-system actuary and Scope Keeper for comparator/authority semantics, Role review steward for realization/null/lifecycle semantics, ANCHOR maintainer for cadence/reopen semantics, and Fiscal and economics analyst for pathway/accounting semantics | Six pathway classes remain distinct/non-additive; prior versions persist; comparator, authority, realization, cadence, null, and lifecycle semantics cannot be weakened or changed without applicable concurrence. | Missing baseline, horizon, uncertainty, cost, owner, floor, distribution, overlap, cadence, trigger, null posture, or applicable concurrence holds. | Pathway/accounting class, comparator/authority, horizon, realization/null, overlap, cadence/reopen trigger, lifecycle, or concurrence-allocation changes. | VER-IF-ADP-001 planned non-additivity, conversion, comparator, authority, completeness, realization/null, cadence, reopen, lifecycle, and applicable-concurrence fixtures; governed values held. |
| IF-DEL-001.v1 | SPEC-SRV-005; SPEC-CND-002; SPEC-CND-003; SPEC-ADP-003 | Delivery/realization posture; Delivery owner | Ownership, dependencies, floors, measurement, stop/rollback, transition, risk, and realization fields remain explicit and version-pinned. | Missing owner/authority, capacity, dependency, measure, floor, stop/rollback, schedule, or evidence holds delivery and realization. | Owner/authority, readiness measure, resource/dependency, milestone, realization, measurement, stop/rollback, or floor changes. | VER-IF-DEL-001 planned incomplete-boundary, readiness, degraded, missing-owner/floor/rollback, and null fixtures; criteria held. |
| IF-REV-001.v1 | SPEC-VFY-001; SPEC-VFY-002; SPEC-VFY-003 | Review/convergence record; Role review steward | Findings and defers are append-preserved and digest-bound; severity, independence, dissent, and closure semantics cannot be erased. | Stale review, failed assurance, current critical/major, ownerless/incomplete defer, or digest mismatch blocks promotion. | Role lane, severity, finding/defer field, fixed-point criterion, independence, evidence binding, or disposition changes. | VER-IF-REV-001 planned schema, stale, digest, failed-gate, ownerless-defer, and blocked-promotion fixtures. |
| IF-HND-001.v1 | SPEC-HND-001; SPEC-HND-002 | Held LaneEvidencePack/rejection posture; ANCHOR Taxlane adapter steward; Taxlane owns admission | Compatibility requires the future jointly accepted exact mapping; held never means admitted and no fiscal class may be silently combined. | Until mapping acceptance, emit no pack; afterward stale, incomplete, unsafe, unsupported, unreconciled, unowned, double-counted, floor-failing, distributionally unresolved, or incompatible input is held/rejected. | Any field, null/N/A encoding, accounting/overlap mapping, digest, ownership, compatibility, or admission-boundary change. | VER-IF-HND-001 planned deterministic golden, rejection, round-trip, provenance, compatibility, and forbidden-authority fixtures; exact interface held. |

## Logical responsibility allocation

| Spec area | Logical owner | Responsibility | Explicitly deferred |
|---|---|---|---|
| Scope, custody, and privacy | Public-data steward; Privacy Assurance; Scope Keeper | Admission, provenance, privacy posture, and authority claims. | Physical storage, acquisition tooling, schemas, crates, modules, and languages. |
| Rules, scenarios, adequacy, and service | Rule/scenario, actuarial, adequacy, disability, operations, and payment-integrity owners | Versioned analytic envelopes, gates, aggregate paths, dimensions, floors, and Payment Integrity concurrence for outcome/error/recovery/appeal taxonomy. | Calculation engines, algorithms, thresholds, method implementations, UI, and APIs. |
| Employer, payment, accounting, candidate, and adaptive analysis | Labor, payment-integrity, fiscal/economics, actuarial, scope, delivery, review, and maintainer owners | Separated incidence and reconciliation; Fiscal/Economics concurrence for payment bridges and pathway/accounting semantics; Actuary/Scope concurrence for comparator/authority; Role Review concurrence for realization/null/lifecycle; Maintainer concurrence for cadence/reopen; Actuary concurrence for accounting cohort/horizon/distribution semantics. | Solver/model selection, runtime boundaries, persistence, deployment, and commands. |
| Review and held handoff | Role review steward; ANCHOR maintainer; Taxlane adapter steward | Digest-bound convergence, planned evidence, held/rejection semantics, and adapter ownership. | Exact LaneEvidencePack encoding and all Taxlane admission/allocation/rebalance/rate behavior. |

No physical package, crate, module, language, command, service, or implementation
API is allocated by this baseline. A later architecture/package stage must map
accepted `SPEC-*` items to physical ownership without changing their meaning.

## Nonfunctional constraints

| Constraint ID | Parent Spec IDs | Constraint | Rule | Planned verification | Status |
|---|---|---|---|---|---|
| SPEC-NF-001 | all controlled specs | Determinism | Identical accepted logical inputs, versions, and postures produce the same semantic identity and logical ordering independent of physical encoding; byte-level determinism is deferred to a later accepted interface encoding. | VER-NF-001: semantic-identity and logical-order comparison; expected equality without byte comparison. | proposed |
| SPEC-NF-002 | SPEC-DAT-001; SPEC-VFY-001; SPEC-HND-002 | Provenance | Every material value and transformation traces to versioned source custody and derivation without receipt-as-source substitution. | VER-NF-002: complete-chain and broken-bond fixtures; expected broken bond held/rejected. | proposed |
| SPEC-NF-003 | SPEC-SCP-001; SPEC-DAT-002; SPEC-EMP-001 | Privacy | Only safe public aggregate or marked synthetic evidence crosses an analytic boundary; no person inference path is permitted. | VER-NF-003: adversarial linkage/composition review; expected unsafe input rejected. | held by SPEC-UNK-PRIV-001 |
| SPEC-NF-004 | SPEC-SRV-002; SPEC-SRV-003; SPEC-PAY-002; SPEC-CND-003 | Rights and floors | Access, accommodation, notice, continuity, correction, appeal, and other accepted non-waivable floors cannot be traded for fiscal or operational gain. | VER-NF-004: floor-failure candidate fixtures; expected promotion blocked. | held by SPEC-UNK-SRV-001 |
| SPEC-NF-005 | SPEC-ADQ-001; SPEC-EMP-002; SPEC-ACC-003 | Tail visibility | Cohort-tail and distribution effects remain visible beside averages and aggregates. | VER-NF-005: erased-tail fixtures; expected incomplete artifact held. | held by SPEC-UNK-ADQ-001, SPEC-UNK-EMP-001, and SPEC-UNK-DST-001 |
| SPEC-NF-006 | SPEC-SCN-002; SPEC-ACC-001; SPEC-ACC-002; SPEC-PAY-002 | Dimensional/accounting integrity | Units, denominators, periods, price basis, horizons, PV references, stocks, flows, residuals, and gross-to-net identities must reconcile before comparison or aggregation. | VER-NF-006: dimension and identity mismatch fixtures; expected comparison held. | held by SPEC-UNK-SCN-001 and SPEC-UNK-ACC-001 |
| SPEC-NF-007 | SPEC-ADP-001; SPEC-ACC-002 | Non-additivity | Distinct adaptive pathways and differently authorized ledgers are not automatically added, monetized, netted, or substituted. | VER-NF-007: pairwise/multi-path algebra fixtures; expected prohibited combination rejected. | proposed |
| SPEC-NF-008 | SPEC-DAT-003; SPEC-SCN-002; SPEC-ADQ-001; SPEC-ADP-003 | Safe null/N/A | Missing is not zero; null is a valid result; N/A requires reason and review and cannot fabricate values. | VER-NF-008: null/N/A/missing/fabrication fixtures; expected typed separation. | proposed |
| SPEC-NF-009 | SPEC-DAT-002; SPEC-VFY-001; SPEC-VFY-003; SPEC-HND-002 | Stale-digest rejection | Review, privacy, evidence, and handoff postures apply only to their exact content and dependency digests. | VER-NF-009: stale/mismatched digest fixtures; expected promotion blocked. | proposed |
| SPEC-NF-010 | SPEC-DAT-001; SPEC-SCN-001; SPEC-ADP-004; SPEC-VFY-001 | Reproducible versioning | Stable identities, immutable versions, supersession, and retained prior evidence make every governed state reproducible. | VER-NF-010: history/supersession replay; expected prior and current states reproducible. | proposed |
| SPEC-NF-011 | SPEC-SCP-002; SPEC-ADP-002; SPEC-HND-001 | Authority isolation | ANCHOR cannot emit or imply legal, official, allocation, rebalance, rate, or Taxlane-admission decisions. | VER-NF-011: prohibited-authority fixtures; expected rejection. | proposed |
| SPEC-NF-012 | SPEC-VFY-002; SPEC-VFY-003 | Evidence honesty | Planned methods and fixtures are not executed proof; status cannot advance without recorded evidence and required independent review. | VER-NF-012: evidence-pointer and gate-state inspection; expected unexecuted item remains planned. | proposed |

## Assumptions and controlled unknowns

All 15 requirements TBDs remain open and are inherited directly. Their text is
not narrowed here. Closure requires the settled requirement's owner,
destination, acceptance condition, and independent review.

| SPEC-UNK ID | Inherited TBD | Unknown remains | Directly dependent held specs / constraints | Owner and disposition |
|---|---|---|---|---|
| SPEC-UNK-PRIV-001 | TBD-PRIV-001 | Safe cohort controls, cross-release/linkage threat model, suppression provenance, expiry, and re-review triggers. | SPEC-SCP-001; SPEC-DAT-002; SPEC-HND-002; SPEC-NF-003 | Privacy Assurance owner; block until independently accepted. |
| SPEC-UNK-SRV-001 | TBD-SRV-001 | Service measures, denominators, tails, procedures, and non-waivable floors. | SPEC-SRV-001..003; SPEC-CND-003; SPEC-ADP-003; SPEC-NF-004 | Disability access analyst; block affected service/candidate claims. |
| SPEC-UNK-DIS-001 | TBD-DIS-001 | Aggregate disability stages and outcome taxonomy. | SPEC-SRV-001; SPEC-SRV-004 | Disability access analyst; block disability comparisons and savings. |
| SPEC-UNK-EMP-001 | TBD-EMP-001 | Employer/worker/caregiver incidence, burden, response, and cost-shift measures. | SPEC-EMP-002; SPEC-NF-005 | Employer and labor analyst; block efficiency/net-pressure claims. |
| SPEC-UNK-PAY-001 | TBD-PAY-001 | Payment error taxonomy, state transitions, hardship/appeal treatment, realization bridge, and fixtures. | SPEC-SRV-004; SPEC-PAY-001..002 | Payment-integrity reviewer; block integrity/savings claims. |
| SPEC-UNK-OPS-001 | TBD-OPS-001 | Frontline capacity, staffing, workload, training, authority, usability, escalation, surge, restoration, and readiness measures. | SPEC-SRV-005; SPEC-CND-003; SPEC-ADP-003 | Benefits operations analyst; block delivery/realization claims. |
| SPEC-UNK-DST-001 | TBD-DST-001 | Intergenerational cohorts and distribution treatment across horizons. | SPEC-ACC-003; SPEC-NF-005 | Retirement-system actuary; block intergenerational/aggregate-balance promotion. |
| SPEC-UNK-ADQ-001 | TBD-ADQ-001 | Six-facet sources, definitions, measures, procedures, tails, and reviewed-N/A rules. | SPEC-ADQ-001..002; SPEC-CND-001; SPEC-NF-005 | Cohort and adequacy analyst; block adequacy/candidate promotion. |
| SPEC-UNK-SCN-001 | TBD-SCN-001 | Horizon representation, uncertainty, downside, probability support, discounting, and PV conventions. | SPEC-SCN-002; SPEC-ACC-003; SPEC-ADP-003; SPEC-NF-006 | Retirement-system actuary; block projections with unresolved methods. |
| SPEC-UNK-SRC-001 | TBD-SRC-001 | Required baselines/vintages, reproduction, residual taxonomy, and tolerances. | SPEC-SCN-003 | Public-data steward; block unreproduced/out-of-tolerance projections. |
| SPEC-UNK-CND-001 | TBD-CND-001 | Evidence threshold for delivery-testable status. | SPEC-CND-001; SPEC-CND-003; SPEC-ADP-003 | Role review steward; keep candidate a held hypothesis. |
| SPEC-UNK-ADP-001 | TBD-ADP-001 | Peer set, normalization, benefit/financing comparison, PPP, and non-comparability rules. | SPEC-ADP-002 | Retirement-system actuary; diagnostic-only peers and blocked fiscal derivation. |
| SPEC-UNK-OBS-001 | TBD-OBS-001 | Observation cadence and material-change thresholds. | SPEC-ADP-003..004 | ANCHOR maintainer; block stale promotion. |
| SPEC-UNK-HND-001 | TBD-HND-001 | Exact held pack fields, null/N/A encoding, ownership, and accounting/overlap mapping. | SPEC-HND-001..002 | Taxlane adapter steward; no pack until accepted mapping. |
| SPEC-UNK-ACC-001 | TBD-ACC-001 | Exact artifact/accounting schemas, identities, compatibility, and rejection rules. | SPEC-SCN-002; SPEC-EMP-002; SPEC-PAY-002; SPEC-ACC-001..002; SPEC-ADP-003; SPEC-HND-002; SPEC-NF-006 | Public Finance & Solvency Steward; hold incomplete/incompatible accounting artifacts. |

## Requirement-to-spec coverage

`held` is truthful coverage of specified behavior whose TBD-dependent promotion
cannot pass. It is not a missing mapping or a covered/accepted claim.

| Requirement ID | Spec IDs | Coverage status |
|---|---|---|
| REQ-SCP-001 | SPEC-SCP-001 | held: privacy controls open |
| REQ-SCP-002 | SPEC-SCP-001 | held: privacy controls open |
| REQ-SCP-003 | SPEC-SCP-002 | proposed |
| REQ-SCP-004 | SPEC-SCP-002 | proposed |
| REQ-DAT-001 | SPEC-DAT-001 | proposed |
| REQ-DAT-002 | SPEC-DAT-002 | held: privacy controls open |
| REQ-DAT-003 | SPEC-DAT-001 | proposed |
| REQ-DAT-004 | SPEC-DAT-002 | held: privacy controls open |
| REQ-DAT-005 | SPEC-DAT-003 | proposed |
| REQ-SCN-001 | SPEC-SCN-001 | proposed |
| REQ-SCN-002 | SPEC-SCN-002 | held: scenario methods open |
| REQ-SCN-003 | SPEC-SCN-002 | held: scenario/accounting methods open |
| REQ-SCN-004 | SPEC-SCN-002 | held: scenario methods open |
| REQ-SCN-005 | SPEC-SCN-003 | held: source baseline/tolerance open |
| REQ-SCN-006 | SPEC-SCN-002 | held: scenario/accounting methods open |
| REQ-SCN-007 | SPEC-SCN-002 | held: probability method open |
| REQ-ADQ-001 | SPEC-ADQ-001 | held: adequacy controls open |
| REQ-ADQ-002 | SPEC-ADQ-001 | held: adequacy controls open |
| REQ-ADQ-003 | SPEC-ADQ-001 | held: adequacy controls open |
| REQ-ADQ-004 | SPEC-ADQ-001 | held: adequacy controls open |
| REQ-ADQ-005 | SPEC-ADQ-002 | held: adequacy definitions open |
| REQ-ADQ-006 | SPEC-ADQ-002 | held: adequacy procedures open |
| REQ-SRV-001 | SPEC-SRV-001 | held: service/disability controls open |
| REQ-SRV-002 | SPEC-SRV-002 | held: service controls open |
| REQ-SRV-003 | SPEC-SRV-003 | held: service floors open |
| REQ-SRV-004 | SPEC-SRV-004 | held: disability/payment taxonomies open |
| REQ-SRV-005 | SPEC-SRV-003 | held: service floors open |
| REQ-SRV-006 | SPEC-SRV-005 | held: operations measures open |
| REQ-SRV-007 | SPEC-SRV-002 | held: service controls open |
| REQ-SRV-008 | SPEC-SRV-002 | held: service controls open |
| REQ-SRV-009 | SPEC-SRV-002 | held: service controls open |
| REQ-SRV-010 | SPEC-SRV-002 | held: service controls open |
| REQ-EMP-001 | SPEC-EMP-001 | proposed |
| REQ-EMP-002 | SPEC-EMP-002 | held: incidence/accounting controls open |
| REQ-PAY-001 | SPEC-PAY-001 | held: payment taxonomy open |
| REQ-PAY-002 | SPEC-PAY-002 | held: payment/accounting controls open |
| REQ-PAY-003 | SPEC-PAY-002 | held: payment controls open |
| REQ-ACC-001 | SPEC-ACC-001 | held: accounting schema open |
| REQ-ACC-002 | SPEC-ACC-001 | held: accounting/N/A schema open |
| REQ-ACC-003 | SPEC-ACC-002 | held: accounting schema open |
| REQ-ACC-004 | SPEC-ACC-003 | held: cohort/scenario controls open |
| REQ-ACC-005 | SPEC-ACC-002 | held: accounting schema open |
| REQ-CND-001 | SPEC-CND-001 | held: candidate/adequacy criteria open |
| REQ-CND-002 | SPEC-CND-002 | proposed |
| REQ-CND-003 | SPEC-CND-003 | held: delivery-testable threshold open |
| REQ-CND-004 | SPEC-CND-003 | held: operations/service controls open |
| REQ-CND-005 | SPEC-CND-003 | held: promotion criteria open |
| REQ-CND-006 | SPEC-CND-001 | held: alternative criteria open |
| REQ-CND-007 | SPEC-CND-001 | held: alternative criteria open |
| REQ-ADP-001 | SPEC-ADP-001 | proposed |
| REQ-ADP-002 | SPEC-ADP-001 | proposed |
| REQ-ADP-003 | SPEC-ADP-002 | held: peer method open |
| REQ-ADP-004 | SPEC-ADP-003 | held: scenario/accounting/service/observation controls open |
| REQ-ADP-005 | SPEC-ADP-004 | held: cadence open |
| REQ-ADP-006 | SPEC-ADP-004 | held: cadence/trigger controls open |
| REQ-ADP-007 | SPEC-SCP-002; SPEC-HND-001 | held: handoff mapping open; authority boundary specified |
| REQ-ADP-008 | SPEC-ADP-001 | proposed |
| REQ-ADP-009 | SPEC-ADP-004 | held: material-change triggers open |
| REQ-ADP-010 | SPEC-ADP-003 | held: pathway controls open |
| REQ-ADP-011 | SPEC-ADP-002 | held: peer method open |
| REQ-HND-001 | SPEC-HND-001 | held: exact handoff contract open |
| REQ-HND-002 | SPEC-HND-002 | held: handoff/accounting/privacy contracts open |
| REQ-HND-003 | SPEC-HND-002 | held: handoff contract open |
| REQ-VFY-001 | SPEC-VFY-001 | proposed |
| REQ-VFY-002 | SPEC-VFY-002 | proposed |
| REQ-VFY-003 | SPEC-VFY-003 | proposed |
| REQ-VFY-004 | SPEC-VFY-003 | proposed |

## Spec-to-verification coverage

No evidence pointer is populated because no verification has executed.

| Spec ID | Planned VER ID | Expected result | Evidence pointer | Status |
|---|---|---|---|---|
| SPEC-SCP-001 | VER-SCP-001 | Safe aggregate/synthetic inputs admitted; person/linkable inputs rejected. | none; planned | planned |
| SPEC-SCP-002 | VER-SCP-002 | Complete rule boundary accepted; prohibited claims rejected. | none; planned | planned |
| SPEC-DAT-001 | VER-DAT-001 | Custody/provenance round-trips with stable version identity. | none; planned | planned |
| SPEC-DAT-002 | VER-DAT-002 | Unsafe, stale, failed, or context-mismatched privacy posture rejects promotion. | none; planned | planned |
| SPEC-DAT-003 | VER-DAT-003 | Lifecycle postures remain distinct; missing/rejected never becomes zero. | none; planned | planned |
| SPEC-SCN-001 | VER-SCN-001 | Scenario component types and superseded versions remain distinct and reproducible. | none; planned | planned |
| SPEC-SCN-002 | VER-SCN-002 | Complete compatible envelope passes; every missing/incompatible branch holds. | none; planned | planned |
| SPEC-SCN-003 | VER-SCN-003 | Accepted baseline reproduces and reconciles; failure holds. | none; planned | planned |
| SPEC-ADQ-001 | VER-ADQ-001 | Six independent facets remain complete, non-composite, and non-inferred. | none; planned | planned |
| SPEC-ADQ-002 | VER-ADQ-002 | Missing definition or procedure blocks promotion. | none; planned | planned |
| SPEC-SRV-001 | VER-SRV-001 | Aggregate path conserves compatible denominators and exposes broken handoffs. | none; planned | planned |
| SPEC-SRV-002 | VER-SRV-002 | Every separate service dimension is present; missing/failed dimension holds. | none; planned | planned |
| SPEC-SRV-003 | VER-SRV-003 | Rights/service floors persist in every degraded branch. | none; planned | planned |
| SPEC-SRV-004 | VER-SRV-004 | Outcomes are distinguishable; misclassification is rejected. | none; planned | planned |
| SPEC-SRV-005 | VER-SRV-005 | Operational posture is complete; absent readiness evidence holds. | none; planned | planned |
| SPEC-EMP-001 | VER-EMP-001 | Aggregate handoff succeeds; person joining rejects. | none; planned | planned |
| SPEC-EMP-002 | VER-EMP-002 | Incidence stays separated and shifted burden is not efficiency. | none; planned | planned |
| SPEC-PAY-001 | VER-PAY-001 | Accepted error and due-process states remain distinct. | none; planned | planned |
| SPEC-PAY-002 | VER-PAY-002 | Gross-to-realization arithmetic reconciles and prohibited savings reject. | none; planned | planned |
| SPEC-ACC-001 | VER-ACC-001 | Stock-flow identity reconciles or uses reviewed alternative boundary. | none; planned | planned |
| SPEC-ACC-002 | VER-ACC-002 | Dimensions and separated ledgers reconcile without false netting. | none; planned | planned |
| SPEC-ACC-003 | VER-ACC-003 | Cohort/horizon distributions remain separately visible. | none; planned | planned |
| SPEC-CND-001 | VER-CND-001 | Every applicable alternative and null is reviewed; omission holds. | none; planned | planned |
| SPEC-CND-002 | VER-CND-002 | Candidate envelope is bounded and complete. | none; planned | planned |
| SPEC-CND-003 | VER-CND-003 | Only criteria-satisfying candidates advance; every unsafe branch holds/rejects. | none; planned | planned |
| SPEC-ADP-001 | VER-ADP-001 | Six pathways remain distinct/non-additive and prohibited conversions reject. | none; planned | planned |
| SPEC-ADP-002 | VER-ADP-002 | Comparable peers remain diagnostic; peer-gap fiscal conversions reject. | none; planned | planned |
| SPEC-ADP-003 | VER-ADP-003 | Pathway envelope is complete; null uses custody and reviewed N/A without fabrication. | none; planned | planned |
| SPEC-ADP-004 | VER-ADP-004 | Cadence/triggers reopen correctly and version history persists. | none; planned | planned |
| SPEC-HND-001 | VER-HND-001 | Accepted mapping regenerates deterministic held/rejection output; otherwise no pack. | none; planned | planned |
| SPEC-HND-002 | VER-HND-002 | Complete compatible held handoff round-trips; every failure branch holds/rejects. | none; planned | planned |
| SPEC-VFY-001 | VER-VFY-001 | Identity/digest bonds detect substitution and stale review. | none; planned | planned |
| SPEC-VFY-002 | VER-VFY-002 | Planned fixture inventory covers every applicable positive and failure class. | none; planned | planned |
| SPEC-VFY-003 | VER-VFY-003 | Incomplete/stale review and current blocking findings prevent promotion. | none; planned | planned |
| SPEC-NF-001..012 | VER-NF-001..012 | Each nonfunctional rule produces the expected pass or fail-safe hold/rejection stated above. | none; planned | planned |

## Remediation finding dispositions

These bounded author remediations answer the three grouped review findings but
do not record independent closure or settle the baseline.

| Grouped finding | Disposition | Residual review obligation |
|---|---|---|
| Adaptive pathway hold inheritance | remediated: SPEC-ADP-003 now directly inherits CND and OPS controls in addition to its SCN, ACC, SRV, and OBS controls; both unknown registers reciprocally name SPEC-ADP-003 | Independently verify both directions and confirm no TBD was solved. |
| Logical contract semantic ownership | remediated: IF-ACC, IF-SRV, IF-PAY, and IF-ADP retain accountable owners while requiring the applicable actuarial, payment-integrity, fiscal/economics, scope, role-review, and maintainer concurrence; responsibility allocation agrees | Independently test missing-concurrence holds and confirm no owner can change another role's controlled semantics unilaterally. |
| Encoding-independent determinism | remediated: SPEC-NF-001 controls semantic identity and logical ordering only; byte determinism is deferred to a later accepted interface encoding | Independently confirm no serialization, encoding, or interface value was chosen. |

Assurance advisory retained: future IF-SRV verification uses distinct retirement
and disability fixtures. Held-versus-rejected branches remain governed by
accepted TBD procedures; this baseline does not choose those procedures.

## Preliminary role review notes (historical author record)

These were the author's pre-review obligations. They remain a historical
record and do not substitute for the independent review sequence below.

| Review lane | Required focus | Author status |
|---|---|---|
| Retirement-System Actuary; Public Finance; Numeracy | Projection, compatibility, trust/account identity, distribution, peer comparison, separated ledgers. | pending independent review |
| Disability Policy; Benefits Operations; Payment Integrity | Service dimensions, taxonomies, degraded paths, rights floors, delivery posture, gross-to-realization bridge. | pending independent review |
| Labor/Employer; Aging/Adequacy | Incidence, burden shift, six-facet independence, cohort tails, candidate alternatives. | pending independent review |
| Six stakeholder lenses | Understandability, continuity, accommodation, employer burden, frontline feasibility, and intergenerational credibility. | pending independent review |
| Citation; Scope; Privacy; Rights/Appeals assurance | Custody, no-authority boundary, cross-release privacy, floors, N/A/null, and held handoff. | pending independent review |
| Five-archetype methodology panel | Coherent shared specs, exact REQ trace, credible planned verification, unknown inheritance, and negative branches. | pending independent review |

## Fixed-point review record

| Review stage | Decision | Recorded result |
|---|---|---|
| Initial author baseline | review-ready | A mixed target/current/unknown draft mapped 67 requirements to 34 controlled specs, 15 open unknowns, 13 logical contracts, 12 nonfunctional constraints, and planned verification. |
| Independent substance review | finding | Three grouped major findings required complete adaptive-pathway hold inheritance, cross-role semantic concurrence for shared contracts, and encoding-independent determinism. |
| Independent assurance review | pass_with_risk | Privacy, rights, retirement/disability fixture separation, held-versus-rejected procedure custody, and no-authority boundaries passed with the retained advisory. |
| Bounded remediation | remediated | CND/OPS holds were added reciprocally to SPEC-ADP-003; IF-ACC/IF-SRV/IF-PAY/IF-ADP concurrence was made explicit; SPEC-NF-001 was limited to semantic identity and logical ordering. No TBD value was selected. |
| Independent cross-convergence review | pass_with_risk | Protected counts, exact requirement and verification coverage, reciprocal holds, contract ownership/concurrence, semantic determinism, evidence posture, and authority boundaries passed. |

Current specification findings: **zero critical; zero major; zero minor**.

## Assumptions and explicit deferrals

- No accepted implementation, corpus, fixture, test, interface encoding, or
  downstream adoption exists.
- Logical contract version labels control semantics only; they do not select a
  serialization or implementation interface.
- Requirement owners remain logical accountability owners; later architecture
  may allocate physical responsibility only after review.
- All unknown numerical thresholds, measures, methods, sources, taxonomies,
  cadences, schemas, and interface fields remain unknown.
- Any future discovery output must return through change control and cannot
  silently become production behavior.

## Change control

Independent review may clarify this proposed baseline but must preserve parent
requirement meaning. A change to any `SPEC-*` statement or posture, logical
contract semantics/version/compatibility, `SPEC-UNK-*` dependency, expected
verification result, owner, accepted risk, no-authority boundary, or
requirement coverage requires a recorded specification change and fresh
digest-bound review. Closing a `SPEC-UNK-*` additionally requires the inherited
TBD acceptance condition; changing a requirement requires reopening the prior
requirements stage.

## Fixed-point decision and next eligibility

The fixed-point checks confirmed the frozen input digest, unique identities, all
67 requirements mapped, all 15 TBDs directly inherited, every controlled spec
assigned planned verification, complete logical contract controls, no physical
allocation or implementation leakage, complete role manifest, and clean
Markdown whitespace.

Gate decision: **pass_with_risk; specification fixed point reached**.

All 15 `SPEC-UNK-*` / `TBD-*` controls remain open, owned, and
promotion-gating. Their verification methods and fixtures are planned; none has
executed and none supplies evidence or closes an unknown.

The next eligible VTRACE stage is `ARCHITECTURE`, only under a new assignment.
This fixed point confers no corpus, interface encoding, architecture, design,
work-package, implementation, Taxlane admission or action, policy, allocation,
rate-setting, official-use, or public-release authority.

Implementation remains blocked until a relevant work package is accepted after
all required intervening VTRACE gates.
