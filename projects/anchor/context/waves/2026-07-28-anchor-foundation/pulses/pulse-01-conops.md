# Pulse 01 — CONOPS fixed point

Date: 2026-07-28
Assignment: `ASG-ANCHOR-CONOPS-001`
Writer lease: exclusive to the ANCHOR CONOPS author for this pulse

Remediation assignment: `ASG-ANCHOR-CONOPS-REMEDIATION-001`
Remediation input SHA-256:
`cd576881de7c53d52aee7f14cd13dcfc8fa6aea8c1cc828a599848d5728cdda9`

Second remediation assignment: `ASG-ANCHOR-CONOPS-REMEDIATION-002`
Second remediation input SHA-256:
`c456fb483b98e038d839f832c6804cbe3e3b54b9af72c970ea6530e3b9d00914`

## Objective

Translate the fixed-point mission into a concrete concept of operations without
opening requirements, architecture, work packages, corpus construction, Rust
implementation, Taxlane admission, or public action.

## Inputs read

- `AGENTS.md`, `README.md`, `PRODUCT_PLAN.md`, and `CLAUDE.md`
- `.roles/ROLE.md` and every parliament, stakeholder, editorial, assurance, and
  methodology-panel role file
- `docs/vtrace/MISSION.md`
- the foundation-wave ledger

## Outputs

- Created `docs/vtrace/CONOPS.md` as a review-ready draft.
- Defined actors and accountable handoffs.
- Defined normal and degraded paths for source admission, rule/scenario
  custody, adequacy/solvency analysis, retirement service, disability access
  and appeal, employer/payroll correction, 2.0 candidate development,
  disruption, held Taxlane handoff, and VTRACE advancement.
- Defined scenario/horizon, privacy/identity, and claims/authority boundaries.
- Recorded preliminary author checks and ten open questions for independent
  review.

## Remediation finding dispositions

| Finding | Remediation | Disposition |
|---|---|---|
| Promoted projections could bypass horizon, uncertainty range, cited-baseline reconciliation, downside, or probability treatment through analyst discretion. | Added a conjunctive projection gate. Every field is mandatory; a truly inapplicable field requires explicit independent review, and unsupported probability must be reviewed N/A. | remediated; pending independent editorial verification |
| Adequacy and candidate artifacts did not separately require poverty, replacement, housing, caregiving, health interaction, and longevity risk. | Added a conjunctive adequacy-facets gate with separate evidence and separate result/null/reviewed-N/A treatment; composite substitution is prohibited. | remediated; pending independent editorial verification |
| Trust-fund/account analysis lacked a complete mandatory stock-flow and authority bridge. | Added a conjunctive gate for opening stock, inflows, outflows, interest/valuation convention, transfers, closing stock, depletion/exhaustion semantics, financing authority, transition effects, and reconciliation to cited aggregates. Reviewed N/A is limited to non-trust-fund programs with an alternative financing boundary. | remediated; pending independent editorial verification |

The CONOPS now also records `DEF-CONOPS-001` through `DEF-CONOPS-007` for
privacy/linkage and suppression controls; measurable appeal/access/service
floors; disability operations; employer incidence and worker/caregiver burden;
payment integrity; frontline readiness; and intergenerational distribution.
Each defer names a destination and closure condition. None is represented as
resolved.

### Deferral traceability repair

Finding `ANCHOR-CONOPS-DEFERRAL-TRACE-001` identified incomplete traceability
from open questions and explicitly deferred methods/details to full deferral
records.

The CONOPS now:

- adds `DEF-CONOPS-008` through `DEF-CONOPS-013` for adequacy measures,
  projection/horizon/PV methods, cited baseline corpus and reconciliation,
  delivery-testable evidence threshold, LaneEvidencePack ownership, and exact
  accounting/interface schemas;
- maps every `OQ-001` through `OQ-010` row to one or more complete DEF records;
  and
- adds inline DEF references to each explicit “remains open” or “remains
  deferred” detail in the operating text and preliminary role notes.

Disposition: **remediated; pending independent editorial traceability recheck**.
No future method, value, threshold, schema, or ownership choice was selected,
and no deferral was closed.

## Preliminary author check

The draft explicitly preserves cohort-tail adequacy, disability access and
appeal, operational feasibility, employer/worker incidence, uncertainty,
long-horizon solvency, separated fiscal ledgers, small-cell privacy, and valid
null results. These are author checks only; no role is recorded as having
passed the draft.

## Scope and safety posture

- Public aggregate and synthetic evidence only.
- No person records, linkage, individual benefit advice, eligibility decision,
  actuarial certification, legal authority, official score, policy adoption,
  allocation, rate change, or public release.
- No requirements, Cargo workspace, Rust code, or accepted work package.
- Taxlane handoffs remain held and Taxlane-controlled.

## Review handoff

The draft is ready for independent read-only review by:

1. all seven parliament roles;
2. all six stakeholder lenses;
3. citation, scope, and numeracy editorial roles;
4. both assurance roles; and
5. the five-archetype methodology panel.

Reviewers should classify findings by severity, cite the affected section,
preserve dissent, and give every defer a destination and closure condition.
The principal open questions are listed in `docs/vtrace/CONOPS.md` as
`OQ-001` through `OQ-010`.

## Fixed-point review sequence

| Stage | Decision | Result |
|---|---|---|
| Independent parliament substance review | finding | Three major findings. |
| Independent stakeholder and assurance review | pass_with_risk | Explicit promotion-gating deferrals required. |
| Bounded substantive remediation | remediated | Three mandatory gates added. |
| Independent editorial traceability review | finding | `ANCHOR-CONOPS-DEFERRAL-TRACE-001`. |
| Bounded traceability remediation | remediated | All open questions and explicit deferred details mapped to complete DEF records. |
| Independent editorial recheck | pass_with_risk | Decision, gate, deferral, mapping, and scope consistency passed. |

Current-CONOPS unresolved findings: **zero critical; zero major**.

## Decision

CONOPS status: **pass_with_risk; fixed point reached**.
Residual risk: the 13 explicit open later-stage `DEF-CONOPS-*` records remain
promotion-gating and confer no implementation, Taxlane admission, allocation,
rate-setting, official-use, or release authority.

Next eligible deliverable: `REQUIREMENTS.md`, under a new assignment.
Implementation remains blocked until a relevant work package is accepted.
