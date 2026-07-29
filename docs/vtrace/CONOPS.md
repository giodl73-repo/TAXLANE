# ANCHOR Concept of Operations

## Status and scope

This document reached a role-panel fixed point with a **pass_with_risk**
decision after independent review, bounded remediation, and editorial recheck.
It translates `MISSION.md` into observable operating scenarios for a future
Retirement and Disability 2.0 research and tooling system. It defines how
public aggregate evidence would enter, move through, and leave ANCHOR before
requirements or implementation are accepted.

The scenarios authorize no person-level processing, benefit calculation,
eligibility decision, actuarial certification, legal advice, official score,
policy recommendation, Taxlane admission, allocation, rate change, or public
release. No Rust implementation is authorized by this CONOPS.

## Operating principles

1. Treat retirement, disability, employer reporting, administration, appeals,
   financing, and solvency as connected service paths rather than isolated
   account totals.
2. Model public aggregate cohorts and synthetic test cases only; never ingest,
   reconstruct, or emit person records.
3. Preserve source, vintage, jurisdiction, program/rule version, cohort,
   scenario, horizon, unit, price year, evidence label, and derivation for every
   material input and output.
4. Keep adequacy, access, timeliness, accuracy, disability rights, due process,
   cohort distribution, administrative feasibility, and solvency as
   simultaneous constraints.
5. Hold missing, incompatible, small-cell, or unresolved evidence as null; do
   not silently impute it or interpret it as zero.
6. Separate gross need, public administrative savings, external benefit,
   contributions or dedicated receipts, transition cost, risk cost, and net
   public fiscal pressure.
7. Do not call reduced participation, delayed payment, denied access, shifted
   burden, lower service, or gross improper-payment exposure a saving.
8. Permit rigorous null results and rejected candidates.

## Actors and responsibilities

| Actor | Responsibility | Required handoff information |
|---|---|---|
| ANCHOR maintainer | Owns repository truth, active VTRACE stage, artifact versions, and promotion posture. | Artifact identity, scope, evidence posture, validation result, role disposition, and next owner. |
| Public-data steward | Acquires and inventories public aggregate sources and rule materials. | Source identity, publisher, URL or custody location, vintage, access date, license/reuse posture, update cadence, geography, cohort granularity, and known limitations. |
| Rule and scenario steward | Versions program-rule interpretations and the scenario/horizon registry without asserting legal authority. | Rule source, effective dates, jurisdiction, interpretation status, scenario assumptions, horizon, and supersession relation. |
| Cohort and adequacy analyst | Defines reviewable aggregate cohorts and evaluates distributional adequacy under declared measures. | Cohort definition, denominator, measure, threshold source, unit, horizon, uncertainty, and tail results. |
| Retirement-system actuary | Challenges projection methods, longevity/mortality assumptions, financing paths, reconciliation, and downside cases. | Methods, assumptions, ranges, sensitivities, present-value conventions where used, and reconciliation to cited published aggregates. |
| Disability access analyst | Examines application, evidence, accommodation, adjudication, review, and appeal paths at aggregate level. | Path stage, aggregate population, time measure, outcome taxonomy, accessibility evidence, and unresolved rights risks. |
| Benefits operations analyst | Models intake, adjudication, payment, correction, appeal, staffing, systems, ownership, and surge feasibility. | Process owner, capacity basis, queue/latency measures, failure modes, dependencies, delivery cost, and realization evidence. |
| Employer and labor analyst | Examines covered work, payroll reporting, contribution incidence, corrections, transitions, and behavioral uncertainty. | Employer/worker segment, reporting boundary, burden measure, labor assumption, incidence treatment, and externalized-cost check. |
| Payment-integrity and due-process reviewer | Distinguishes error types and tests notice, correction, hardship, recovery, and appeal protections. | Error taxonomy, evidence basis, gross exposure, realizable amount, realization cost, timing, due-process floor, and uncertainty. |
| Fiscal and economics analyst | Builds separated fiscal ledgers and tests candidates without double counting. | Baseline, counterfactual, authority, price year, horizon, gross-to-net bridge, transition/risk cost, distribution, and overlap. |
| Delivery owner | Accepts or rejects responsibility for a bounded operational candidate and its measurement plan. | Named owner, dependencies, resources, milestones, service floors, stop conditions, evaluation design, and rollback path. |
| Role review steward | Runs parliament, stakeholder, editorial, assurance, and methodology review and preserves dissent. | Finding severity, affected claim, required change, disposition, deferred destination, closure condition, and reviewer lane. |
| Taxlane adapter steward | Converts only admitted ANCHOR evidence into the shared handoff contract. | Candidate identity, separated ledgers, uncertainty, overlap, delivery readiness, service-floor result, admission state, and provenance digest. |

Researchers and portfolio analysts are the intended consumers. Claimants,
retirees, workers, caregivers, employers, and frontline staff are stakeholder
lenses, not subjects whose records are processed by the repository.

## Scenario and horizon custody

Every projection or comparison selects a registered scenario and horizon. A
scenario is an assumption set, not a forecast or preferred policy. Every
projection proposed for promotion must contain all of the following fields:

1. a defined horizon;
2. an uncertainty range and its method;
3. reconciliation to a cited published baseline, including explained residuals;
4. a downside case; and
5. a probability only when evidence supports one.

A field that truly does not apply must carry an explicit, reasoned, and
independently reviewed `not_applicable` disposition. Missing, blank, implicit,
or author-waived fields fail promotion. Unsupported probability is prohibited;
the probability field must instead carry reviewed `not_applicable`.

| Scenario class | Purpose | Minimum treatment |
|---|---|---|
| Published baseline | Reproduce or compare with a cited public projection. | Preserve the publisher's assumptions, vintage, units, and limitations; reconcile differences. |
| Current-rules analytic baseline | Hold a versioned rules interpretation constant for a bounded comparison. | Name effective dates, authority boundary, unresolved interpretations, and supersession rules. |
| Sensitivity | Vary one or more material assumptions to expose dependence. | State changed assumptions and preserve the unchanged baseline. |
| Downside or stress | Test adverse demographic, economic, operational, or financing conditions. | Name stress construction and avoid assigning probability without evidence. |
| Candidate counterfactual | Compare a bounded intervention with its declared baseline. | Include transition, behavior, delivery, distribution, risk, and overlap; keep unsupported effects null. |

Horizons are selected to match the question and cited source. ANCHOR must be
able to distinguish near-term service operations, medium-term transition and
cohort effects, and long-horizon financing/solvency effects. Requirements must
define the exact horizon representation; this draft does not prescribe year
counts or discount conventions (`DEF-CONOPS-009`).

Cross-scenario totals are not combined unless their assumptions, cohorts,
price years, units, and horizons are reconciled explicitly.

## Mandatory promotion gates

These gates are conjunctive. Passing one does not compensate for failing or
omitting another.

### Projection gate

Every promoted projection carries the horizon, uncertainty range, cited-
baseline reconciliation, downside case, and evidence-supported probability or
reviewed `not_applicable` required above. Analyst discretion may choose methods
within later accepted requirements (`DEF-CONOPS-009`), but it may not omit a
gate field.

### Adequacy-facets gate

Every promoted adequacy or candidate artifact separately considers:

1. poverty;
2. replacement;
3. housing;
4. caregiving;
5. health interaction; and
6. longevity risk.

Each facet has its own evidence reference and its own `result`, `null`, or
independently reviewed `not_applicable` disposition. Facets may not be collapsed
into a composite score, inferred from one another, or silently bypassed.

### Trust-fund/account gate

Every promoted trust-fund or program-account analysis separately records:

1. opening stock;
2. inflows;
3. outflows;
4. interest and valuation convention;
5. transfers;
6. closing stock;
7. depletion and exhaustion semantics;
8. financing authority;
9. transition effects; and
10. reconciliation to cited published aggregates, including residuals.

The accounting identity and period must be explicit. A non-trust-fund program
may use an independently reviewed `not_applicable` disposition for the gate,
with the reason and applicable alternative financing boundary recorded.
Individual fields may not be waived merely because evidence is inconvenient or
the result is uncertain; unresolved fields hold the analysis from promotion.

## Operating scenarios

### OPS-001: Admit a public aggregate source

**Trigger:** a data steward proposes a public aggregate dataset, published
table, administrative report, statute/regulation/rule source, projection, or
methodological reference.

**Inputs:** source material; publisher and custody metadata; vintage and access
date; geography; program and rule applicability; aggregation level; units;
known revisions, suppression, and limitations.

**Normal path:**

1. Assign stable source and source-version identities.
2. Record custody, applicability, update cadence, evidence label, and known
   uncertainty or bias.
3. Inspect tables for small cells, quasi-identifiers, linkage potential,
   incompatible denominators, and person-level content.
4. Map admissible aggregate fields to a declared cohort, service-path,
   financing, operations, or scenario concept without changing the source.
5. Validate units, totals, suppression handling, and any derivation.
6. Submit the bounded source record for editorial and assurance review.

**Degraded or failure path:** reject person records and unnecessary identity
fields; quarantine small-cell or linkage-risk material; hold inaccessible,
uncited, stale, incompatible, or unexplained values. A rejected source may
remain in an inventory with the rejection reason but may not populate an
analytic artifact.

**Outputs:** versioned source record, field mapping, admissibility posture,
limitations, and validation record.

**Handoff:** public-data steward to rule/scenario, cohort, operations, or fiscal
analyst; privacy and citation reviewers receive any changed admissibility
posture.

### OPS-002: Register a rule interpretation and analytic scenario

**Trigger:** an analysis requires a program rule, effective-date assumption,
published projection, sensitivity, stress case, or intervention counterfactual.

**Inputs:** admitted public rule sources; published assumptions; scenario
definition; cohort, jurisdiction, effective period, horizon, units, and
supersession context.

**Normal path:**

1. Assign stable rule-version and scenario identities.
2. Separate verbatim source facts, ANCHOR interpretations, and analytic
   assumptions.
3. Record effective dates, jurisdiction, unresolved ambiguity, horizon, and
   relationship to published baselines.
4. Require a baseline and reconciliation method before registering a
   counterfactual.
5. Populate the mandatory projection-gate fields for every projection and
   route unsupported probability to reviewed `not_applicable`.
6. Route material legal or actuarial ambiguity to a hold rather than resolving
   it through software behavior.

**Degraded or failure path:** if authority, effective date, interpretation, or
assumption custody is unclear, register the unresolved question but block
dependent quantitative claims. Superseded rules remain reproducible and may
not silently change historical runs.

**Outputs:** versioned rule interpretation, scenario manifest, horizon, and
assumption/ambiguity record.

**Handoff:** rule and scenario steward to analysts and reviewers; every later
artifact cites these exact versions.

### OPS-003: Evaluate aggregate cohort adequacy and solvency together

**Trigger:** an analyst asks whether a defined cohort and service promise are
adequate and supportable under one or more registered scenarios.

**Inputs:** admitted aggregate evidence; cohort definition and denominator;
benefit/adequacy measure; financing and administrative aggregates; registered
rules, scenarios, horizons, and uncertainty methods.

**Normal path:**

1. Define mutually intelligible cohort boundaries without constructing person
   histories or exposing small cells.
2. Reproduce cited baseline aggregates before calculating ANCHOR-derived
   measures.
3. Evaluate average and cohort-tail adequacy, access, and continuity alongside
   financing and solvency measures.
4. Evaluate poverty, replacement, housing, caregiving, health interaction, and
   longevity risk separately under the adequacy-facets gate.
5. Run sensitivity and the mandatory downside case appropriate to the question.
6. For trust-fund or account analysis, populate every trust-fund/account gate
   field; for a non-trust-fund program, record reviewed `not_applicable` and its
   alternative financing boundary.
7. Reconcile flows, stocks, denominators, dollars, price years, horizons, and
   any present values to cited published aggregates.
8. Preserve conflicting outcomes—for example, improved aggregate balance with
   worsened adequacy for a vulnerable cohort—as a finding, not a netted score.

**Degraded or failure path:** suppress or broaden unsafe cohorts; hold measures
whose denominators, thresholds, assumptions, or source reconciliation fail;
emit a bounded null result when evidence cannot distinguish a gap.

**Outputs:** reproducible cohort-scenario artifact containing separate
adequacy, distribution, access, administration, financing, and solvency views,
with uncertainty and reconciliation.

**Handoff:** cohort analyst to actuary, adequacy, disability, public-finance,
numeracy, and assurance review lanes.

### OPS-004: Trace a retirement service path

**Trigger:** public aggregate evidence indicates a possible breakdown between
covered work or earned records and retirement information, claiming, payment,
correction, or appeal.

**Inputs:** aggregate service volumes and outcomes; versioned rules; employer
reporting context; channel, staffing, queue, timeliness, accuracy, correction,
and appeal evidence; declared cohort and period.

**Normal path:**

1. Define the bounded path stages and responsible organizations.
2. Record aggregate entries, exits, waits, corrections, outcomes, and known
   drop-offs with compatible denominators.
3. Test understandability, channel access, record continuity, timeliness,
   payment accuracy, notice, correction, and appeal—not only benefit amount.
4. Identify operational dependencies, capacity constraints, and ownership.
5. Compare the observed path with a versioned service promise once such a
   promise is accepted (`DEF-CONOPS-002`, `DEF-CONOPS-003`).

**Degraded or failure path:** if stages cannot be joined safely or denominators
do not reconcile, show them as separate aggregates and hold conversion or
attrition claims. Never infer that a missing participant was ineligible or
that non-use represents successful administration.

**Outputs:** aggregate retirement-path map, stage metrics, evidence gaps,
ownership gaps, and any bounded service-gap or null finding.

**Handoff:** operations analyst to cohort, employer/labor, adequacy,
payment-integrity, and delivery reviewers.

### OPS-005: Trace a disability access, decision, and appeal path

**Trigger:** public aggregate evidence indicates a possible access, evidence,
timeliness, accommodation, adjudication, review, payment-continuity, or appeal
problem in a disability pathway.

**Inputs:** aggregate path-stage evidence; versioned definitions and rules;
channel and accommodation evidence; processing-time distributions; decision,
correction, review, appeal, and continuity measures; staffing/capacity context.

**Normal path:**

1. Define stages and accountable owners from initial access through final
   resolution, including accommodation, notice, review, and appeal.
2. Preserve distinct error and outcome categories; do not collapse denial,
   abandonment, withdrawal, missing evidence, and ineligibility.
3. Measure burden, timing, continuity, accessibility, correction, and
   contestability using public aggregates and distributional evidence.
4. Test whether apparent integrity or throughput gains depend on exclusion,
   inaccessible process, delay, or shifted evidentiary burden.
5. Record operational capacity, surge behavior, and unresolved rights risks.

**Degraded or failure path:** if accessible-process evidence, stage taxonomy,
or compatible denominators are missing, hold comparative conclusions. Any
candidate that weakens notice, accommodation, continuity, or meaningful appeal
fails the service-floor gate regardless of modeled fiscal effect.

**Outputs:** aggregate disability-path map, access and due-process floor result,
stage metrics, evidence/ownership gaps, and bounded gap or null finding.

**Handoff:** disability and operations analysts to rights/appeals assurance,
payment-integrity, claimant stakeholder, and delivery review lanes.

### OPS-006: Trace employer, payroll, and record correction handoffs

**Trigger:** an analysis concerns covered work, contributions, employer
reporting, record mismatches, correction, caregiving/work transitions, or
incidence.

**Inputs:** public aggregate reporting/correction evidence; versioned rules;
employer and worker segments; contribution and covered-work aggregates; burden,
timeliness, error, and labor-market assumptions.

**Normal path:**

1. Map organizational handoffs and distinguish reporting, contribution,
   records, corrections, and benefit-service consequences.
2. Measure burden and errors with compatible employer/worker denominators.
3. Trace who bears cost, delay, risk, and correction work.
4. Test labor, caregiving, and employer behavioral assumptions across declared
   scenarios rather than treating them as certain.
5. Preserve federal, state, employer, worker, and other-program effects in
   separate ledgers.

**Degraded or failure path:** do not join employer and beneficiary records;
hold causality or incidence claims when evidence is correlational,
non-comparable, or externalized. A lower ANCHOR administrative cost is not an
efficiency if equivalent or greater burden is shifted to workers or employers.

**Outputs:** aggregate handoff map, burden/incidence view, correction-path
finding, evidence gaps, and bounded candidate or null result.

**Handoff:** employer/labor analyst to operations, cohort, public-finance,
worker/caregiver, employer/payroll, and future-beneficiary review lanes.

### OPS-007: Develop and test a bounded 2.0 candidate

**Trigger:** a reviewed gap or operational finding suggests a change to
service delivery, organization, technology, process, supply/vendor structure,
records, payment integrity, financing, or another bounded system component.

**Inputs:** reviewed gap; baseline and candidate scenario; affected cohorts and
paths; authority boundary; service floors; delivery owner; evidence and
uncertainty; fiscal and non-fiscal effects; overlap map.

**Normal path:**

1. State the intervention, mechanism, owner, authority, affected path, and
   counterfactual.
2. Test operational/process improvement before technology, organizational, or
   financing change; technology does not substitute for a viable service path.
3. Measure adequacy, access, timeliness, accuracy, disability rights, appeals,
   distribution, employer/labor incidence, and solvency constraints.
4. Apply the adequacy-facets gate, giving poverty, replacement, housing,
   caregiving, health interaction, and longevity risk separate evidence and
   separate `result`, `null`, or reviewed `not_applicable` dispositions.
5. Apply the projection gate to every projected effect and the trust-fund/
   account gate wherever the candidate affects a trust fund or program account.
6. Build separate ledgers for gross need, public administrative savings,
   external benefit, dedicated receipts/contributions, transition cost, risk
   cost, and net public pressure.
7. Apply realization haircuts only from evidence; preserve unsupported values
   as null and show timing and uncertainty.
8. Identify other-lane, intergovernmental, household, employer, vendor, and
   cohort transfers and remove double counts.
9. Require a delivery plan, measurement design, stop conditions, and rollback
   path before any realization claim.

**Degraded or failure path:** reject or hold candidates that depend on lower
participation, inaccessible service, weakened appeal, denial/delay, burden
shift, gross error exposure, optimistic behavior, double counting, missing
ownership, or unpriced transition/risk. A null or negative result is retained.

**Outputs:** bounded candidate record, alternatives/null comparison, constraint
results, separated economics, delivery-readiness posture, and role findings.

**Handoff:** candidate owner to the full role panel; only a reviewed candidate
may proceed toward later delivery evidence or a held Taxlane handoff.

### OPS-008: Operate through disruption or degraded evidence

**Trigger:** a source revision, economic/demographic shock, workload surge,
system outage, rule change, vendor failure, missing series, or material model
reconciliation failure affects an active artifact.

**Inputs:** affected artifact and dependencies; incident/revision notice;
available aggregate operational evidence; registered stress scenario; service
floors and continuity responsibilities.

**Normal path:**

1. Identify affected sources, rule versions, scenarios, cohorts, runs, and
   downstream claims.
2. Freeze promotion and mark impacted artifacts stale, held, or superseded.
3. Preserve accessible service, payment continuity, notice, correction, and
   appeals as explicit floors in operational stress analysis.
4. Re-run only after custody and compatibility are restored; compare revisions
   and retain provenance.
5. Record whether the disruption changes candidate feasibility, economics,
   distribution, or delivery risk.

**Degraded or failure path:** when timely evidence is unavailable, publish no
new conclusion inside the repo; retain the last valid artifact with its vintage
and a prominent hold. Do not extrapolate through an unbounded break.

**Outputs:** impact inventory, hold/supersession record, stress-path artifact,
and restoration or unresolved-risk decision.

**Handoff:** maintainer and data steward to all affected owners and review
lanes; no downstream adapter may use a held artifact as admitted evidence.

### OPS-009: Prepare a held Taxlane evidence handoff

**Trigger:** an ANCHOR candidate has reproducible evidence, completed role
dispositions, separated economics, overlap review, and a delivery posture.

**Inputs:** versioned source and scenario manifests; gap/candidate identity;
constraint results; economics ledgers; uncertainty; distribution; delivery
evidence; provenance digests; all review findings and deferrals.

**Normal path:**

1. Generate a deterministic LaneEvidencePack using the accepted shared
   contract.
2. Preserve nulls, uncertainty, scenario/horizon, price year, units, timing,
   realization, overlap, delivery, service-floor, and dissent fields.
3. Verify that public savings, receipts, benefits, transfers, transition cost,
   risk cost, and net public pressure remain distinct.
4. Mark the pack held; Taxlane alone controls admission and fiscal use.

**Degraded or failure path:** missing provenance, unresolved major finding,
failed service floor, unsafe distribution, absent owner, unreconciled overlap,
or unsupported fiscal value keeps the pack held or prevents generation.

**Outputs:** deterministic held LaneEvidencePack and verification record, or a
recorded refusal/null handoff.

**Handoff:** ANCHOR adapter steward to Taxlane admission review. The handoff
does not authorize allocation, rate setting, official use, or publication.

### OPS-010: Advance one VTRACE deliverable

**Trigger:** the maintainer authorizes the next planning deliverable.

**Inputs:** the prior fixed-point deliverable, `.roles`, active wave/pulse,
assignment lease, stage-specific questions, and repository status.

**Normal path:**

1. Give one author exclusive write ownership of the named deliverable.
2. Draft only that deliverable and its wave record.
3. Fan out independent read-only role review, preserving dissent and severity.
4. Remediate actionable findings and record dispositions and deferrals.
5. Declare fixed point only when no critical or major actionable finding
   remains and every defer has a destination and closure condition.
6. Keep implementation blocked until a relevant work package is accepted.

**Degraded or failure path:** stop on ownership conflict, scope expansion,
missing parent fixed point, unresolved major finding, or unauthorized artifact.
Do not use reviewer consensus to erase dissent.

**Outputs:** one reviewed VTRACE artifact, role-review record, validation
evidence, and explicit next-stage posture.

**Handoff:** author to review steward, then maintainer. Child repository work
remains separate from TRACKER portfolio-pointer updates.

## Privacy and identity boundary

Permitted inputs are public aggregate data, public rules and reports, and
clearly marked synthetic fixtures that cannot be mistaken for real people.
ANCHOR must not ingest names, identifiers, claim files, earnings histories,
medical evidence, employer employee-level records, contact details, or linked
person histories.

Aggregate status alone is insufficient. Source intake must assess small-cell
exposure, rare combinations, geographic/cohort granularity, differencing across
releases, and linkage risk. Unsafe cells are suppressed, broadened, or rejected
while retaining source and transformation provenance plus a reason. An absent,
stale, or failed privacy posture rejects the source or derived artifact from
promotion. Synthetic fixtures must not be derived from or fitted to identifiable
records in a way that recreates them.

ANCHOR outputs describe cohorts and system paths. They must not be usable to
infer an individual's eligibility, benefit, disability status, earnings,
identity, or recommended action.

## Claims and authority boundary

ANCHOR may claim only what a reproduced, source-labelled, scenario-bounded
artifact supports. It may describe aggregate observations, model sensitivities,
bounded gaps, null results, candidate counterfactuals, and delivery/economics
postures with their uncertainty.

It may not claim that:

- an individual is eligible, ineligible, correctly paid, disabled, or advised
  to take an action;
- a rule interpretation is legally authoritative;
- a projection is an actuarial certification or certain forecast;
- gross improper-payment exposure is recoverable savings;
- lower participation, denial, delay, exclusion, burden shift, or benefit
  reduction is an efficiency;
- an administrative saving is realized without delivery ownership and evidence;
- an external economic benefit, private saving, contribution, or receipt is a
  reduction in public spending;
- a candidate is official, enacted, funded, endorsed, Taxlane-admitted, or
  suitable for rate setting; or
- a role review represents external expert approval.

## Preliminary Role Review Notes (pre-review record)

These were the author's pre-review checks. They are retained as a historical
record and do not substitute for the independent review sequence below.

| Role or lens | Draft response | Preliminary disposition |
|---|---|---|
| Retirement-System Actuary | The projection gate now makes horizon, uncertainty range, cited-baseline reconciliation, downside case, and evidence-supported probability or reviewed N/A mandatory; exact methods remain deferred under `DEF-CONOPS-009`. | blocker remediated; independent verification required |
| Disability Policy & Access Lead | OPS-005 makes accommodation, burden, accessible process, continuity, and appeal explicit floors and rejects approval-count shortcuts. | review required |
| Benefits Operations Administrator | OPS-004/005/008 name stage owners, capacity, surge, correction, continuity, and degraded paths; required operational measures remain open under `DEF-CONOPS-003` and `DEF-CONOPS-006`. | review required |
| Labor & Employer Economist | OPS-006 traces payroll, reporting, correction, burden, incidence, caregiving/work transitions, and behavioral uncertainty. | review required |
| Aging & Adequacy Advocate | The adequacy-facets gate separately requires poverty, replacement, housing, caregiving, health interaction, and longevity risk with evidence/result/null/reviewed N/A; exact measures remain deferred under `DEF-CONOPS-008`. | blocker remediated; independent verification required |
| Public Finance & Solvency Steward | The trust-fund/account gate requires opening stock, flows, convention, transfers, closing stock, depletion/exhaustion semantics, authority, transition, and cited reconciliation; exact interfaces remain deferred under `DEF-CONOPS-013`. | blocker remediated; independent verification required |
| Payment Integrity & Due Process Realist | OPS-005/007 distinguish error categories and block gross-error-to-savings conversion, inaccessible process, and weakened appeal. | review required |
| Retiree | OPS-004 covers understandability, predictability, payment, correction, notice, and appeal; acceptable service promises remain open under `DEF-CONOPS-002` and `DEF-CONOPS-003`. | review required |
| Disabled claimant | OPS-005 covers evidence burden, humane timing, accommodation, continuity, notice, and meaningful appeal. | review required |
| Worker & caregiver | OPS-006 includes covered work, caregiving transitions, burden, incidence, and reliable expectations. | review required |
| Employer & payroll administrator | OPS-006 includes stable rule versions, reporting, burden, correction, and contribution incidence. | review required |
| Frontline benefits worker | OPS-004/005/008 require stage ownership, capacity, staffing context, surge behavior, and restoration paths. | review required |
| Future beneficiary & taxpayer | OPS-002/003/007 preserve long-horizon uncertainty, intergenerational effects, financing, and administration. | review required |
| Citation Auditor | OPS-001/002 require source and assumption custody and distinguish facts, interpretations, and assumptions. | review required |
| Scope Keeper | Status, privacy, claims, Taxlane, implementation, official-use, and release boundaries are explicit. | review required |
| Numeracy Checker | Units, denominators, price years, horizons, present-value conventions, distributions, and gross-to-net reconciliation are required; exact schemas remain open under `DEF-CONOPS-009` and `DEF-CONOPS-013`. | review required |
| Privacy & Identity Minimization | Aggregate-only is strengthened with small-cell, differencing, linkage, and synthetic-fixture protections. | review required |
| Distribution, Disability Rights & Appeals | Constraint floors and cohort-tail review are present in OPS-003/005/007/008. | review required |
| Methodology panel | Actuarial, economic, disability-policy, operations, and distribution methods each have an explicit review surface; panel review has not occurred. | review required |

## Fixed-point review record

| Review stage | Decision | Recorded result |
|---|---|---|
| Independent parliament substance review | finding | Three major current-CONOPS findings required mandatory projection, adequacy-facet, and trust-fund/account gates. |
| Independent stakeholder and assurance review | pass_with_risk | Risks were accepted only as explicit later-stage deferrals with promotion holds and closure conditions. |
| Bounded substantive remediation | remediated | The three major findings were encoded as conjunctive, non-bypassable gates; no future methods or values were selected. |
| Independent editorial review | finding | `ANCHOR-CONOPS-DEFERRAL-TRACE-001` required complete traceability from every open question and explicitly deferred detail. |
| Bounded traceability remediation | remediated | Every open question and explicit deferred detail was mapped to a complete DEF record. |
| Independent editorial recheck | pass_with_risk | Gate, deferral, mapping, scope, and decision consistency passed with residual later-stage risks preserved. |

Current-CONOPS unresolved findings: **zero critical; zero major**.

## Traceable deferrals

These deferrals preserve unresolved design work. None is a pass, fixed-point
claim, or permission to omit the applicable CONOPS gate.

| ID | Deferred work | Destination | Closure condition | Current posture |
|---|---|---|---|---|
| DEF-CONOPS-001 | Cross-release/differencing and linkage privacy assessment; suppression provenance; safe-cohort rules; rejection behavior for stale, absent, or failed privacy posture. | `REQUIREMENTS.md`, privacy/interface specification, and evidence-pack contract. | Testable requirements and interface fields exist; fixtures demonstrate suppression provenance and rejection for absent/stale posture; privacy assurance independently passes them. | open; promotion remains blocked where posture is absent, stale, or failed |
| DEF-CONOPS-002 | Measurable appeal, access, timing, continuity, accommodation, denominator, and cohort-tail floors, including non-waivable failure criteria. | `REQUIREMENTS.md` and promise/service-floor specification. | Measures, denominators, tail treatment, thresholds or decision rules, evidence labels, and non-waivable failure behavior are accepted by disability/rights, operations, numeracy, and stakeholder review. | open; affected candidate promotion remains held |
| DEF-CONOPS-003 | Disability-path measures and operational service floors. | `REQUIREMENTS.md`, promise specification, and `VERIFICATION.md`. | Aggregate measures, degraded paths, fixtures, and pass/fail evidence are accepted by disability, operations, rights/appeals, and methodology review. | open |
| DEF-CONOPS-004 | Employer/worker incidence and worker/caregiver burden measures. | `REQUIREMENTS.md`, economics specification, and `VERIFICATION.md`. | Incidence boundaries, burden units, behavioral uncertainty, fixtures, and cost-shift tests are accepted by labor/employer, worker/caregiver, numeracy, and methodology review. | open |
| DEF-CONOPS-005 | Payment-integrity taxonomy, correction/recovery/appeal treatment, realization rules, and fixtures. | `REQUIREMENTS.md`, economics specification, and `VERIFICATION.md`. | Mutually intelligible error categories, due-process floors, gross-to-realizable bridge, costs, timing, uncertainty, and fixtures are accepted by payment-integrity, public-finance, rights/appeals, and numeracy review. | open |
| DEF-CONOPS-006 | Frontline readiness, capacity, staffing, training, escalation, system usability, surge, and restoration measures. | `REQUIREMENTS.md`, delivery specification, and `VERIFICATION.md`. | Named measures, owner evidence, degraded-mode fixtures, stop conditions, and pass/fail criteria are accepted by benefits operations and frontline stakeholder review. | open |
| DEF-CONOPS-007 | Intergenerational distribution and future-beneficiary/taxpayer treatment across horizons. | `REQUIREMENTS.md`, economics/solvency specification, and `VERIFICATION.md`. | Cohorts, horizons, financing/transition treatment, uncertainty, distribution outputs, and reconciliation tests are accepted by actuarial, public-finance, adequacy, future-beneficiary, and numeracy review. | open |
| DEF-CONOPS-008 | Exact evidence sources, measures, thresholds, tail treatment, and reviewed-N/A rules for poverty, replacement, housing, caregiving, health interaction, and longevity risk; compatible aggregate cohort taxonomy. | `REQUIREMENTS.md`, adequacy/promise specification, and `VERIFICATION.md`. | Each mandatory facet has accepted definitions, evidence labels, units/denominators, cohort/tail treatment, result/null/N/A rules, fixtures, and independent adequacy, distribution, numeracy, and privacy review. | open; the six-facet gate remains mandatory |
| DEF-CONOPS-009 | Projection methodology, exact near/medium/long horizon representation, uncertainty method, downside construction, present-value and discount conventions, and probability-support rules. | `REQUIREMENTS.md`, projection/solvency specification, and `VERIFICATION.md`. | Versioned methods and conventions, required inputs/outputs, reconciliation behavior, fixtures, and acceptance tests pass actuarial, public-finance, citation, and numeracy review. | open; projection fields may not be omitted |
| DEF-CONOPS-010 | Required cited published baseline corpus, source vintages, reproduction procedure, residual taxonomy, and reconciliation tolerances. | Corpus plan and source registry, `REQUIREMENTS.md`, reconciliation specification, and `VERIFICATION.md`. | Baselines and vintages are accepted, reproducible fixtures exist, tolerances and residual dispositions are testable, and citation, actuarial, methodology, and numeracy reviewers pass the evidence. | open; unreconciled projections remain held |
| DEF-CONOPS-011 | Evidence threshold for moving a 2.0 hypothesis to a delivery-testable candidate while retaining null/rejection paths. | `REQUIREMENTS.md`, delivery and evidence specification, `WORK_PACKAGES.md`, and `VERIFICATION.md`. | Accepted criteria cover mechanism evidence, service floors, distribution, fiscal ledgers, uncertainty, owner readiness, measurement design, stop/rollback conditions, and null/rejection fixtures; the full panel has no unresolved critical or major finding. | open; no candidate is delivery-testable by default |
| DEF-CONOPS-012 | Mandatory ANCHOR held-LaneEvidencePack fields, provenance, null/N/A encoding, and the boundary between ANCHOR export responsibility and Taxlane admission/ownership. | `REQUIREMENTS.md`, ANCHOR adapter/interface specification, shared LaneEvidencePack contract, and `VERIFICATION.md`. | Field-level mapping and ownership are accepted, deterministic held-pack fixtures pass contract and provenance tests, and ANCHOR and Taxlane interface reviewers confirm Taxlane retains admission and fiscal-use authority. | open; all ANCHOR packs remain held |
| DEF-CONOPS-013 | Exact artifact schemas and accounting interfaces for units, denominators, price years, horizon/PV references, trust-fund/account stock-flow fields, residuals, distributions, and gross-to-net bridges. | `REQUIREMENTS.md`, accounting/interface specification, and `VERIFICATION.md`. | Versioned schemas, accounting identities, compatibility/rejection rules, and fixtures pass public-finance, actuarial, interface, citation, and numeracy review. | open; incomplete accounting interfaces fail promotion |

## Open review questions

| ID | Question | DEF mapping | Proposed destination |
|---|---|---|---|
| OQ-001 | Which aggregate cohort taxonomy is analytically useful without enabling small-cell or linkage risk? | `DEF-CONOPS-001`, `DEF-CONOPS-008` | Role review, then `REQUIREMENTS.md` and specification baseline. |
| OQ-002 | Which adequacy measures and cohort-tail floors can be compared without presenting value judgments as settled facts? | `DEF-CONOPS-002`, `DEF-CONOPS-008` | Role review, then requirements and promise specification. |
| OQ-003 | What exact near-, medium-, and long-horizon representation and present-value conventions are required? | `DEF-CONOPS-009` | Actuarial/numeracy review, then requirements. |
| OQ-004 | Which published baselines must be reproduced before ANCHOR-derived scenarios are promotable, and what reconciliation tolerance is acceptable? | `DEF-CONOPS-010` | Methodology/citation review, then corpus and verification planning. |
| OQ-005 | What aggregate measures demonstrate accessible disability process, accommodation, meaningful appeal, and payment continuity? | `DEF-CONOPS-002`, `DEF-CONOPS-003` | Disability/rights/operations review, then requirements. |
| OQ-006 | What service promises and degraded-mode floors apply to retirement, disability, employer correction, and appeals? | `DEF-CONOPS-002`, `DEF-CONOPS-003`, `DEF-CONOPS-006` | Stakeholder/operations review, then promise requirements. |
| OQ-007 | How should administrative error categories map to correction, prevention, recovery, hardship, and realizable savings without double counting? | `DEF-CONOPS-005` | Payment-integrity/public-finance review, then economics requirements. |
| OQ-008 | Which employer/worker incidence and administrative-burden measures prevent cost shifting from being labelled efficiency? | `DEF-CONOPS-004` | Labor/employer review, then economics requirements. |
| OQ-009 | What evidence threshold moves a 2.0 candidate from hypothesis to delivery-testable while preserving a valid null path? | `DEF-CONOPS-011` | Full panel, then work-package and verification planning. |
| OQ-010 | Which fields are mandatory in ANCHOR's future held LaneEvidencePack adapter, and which remain controlled by Taxlane? | `DEF-CONOPS-012` | Interface review after requirements; shared contract remains authoritative. |

Fixed-point decision: **pass_with_risk**. The residual risks are the 13 explicit
open `DEF-CONOPS-*` records. They remain later-stage, promotion-gating work and
confer no implementation, Taxlane admission, allocation, rate-setting,
official-use, or release authority.

The next eligible VTRACE deliverable is `REQUIREMENTS.md`, which requires a new
assignment. Implementation remains blocked until a relevant work package is
accepted.
