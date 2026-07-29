# ANCHOR Mission

## Purpose

ANCHOR develops an evidence-bounded Retirement and Disability 2.0 research and
tooling system for comparing how public aggregate cohorts experience adequacy,
access, timeliness, accuracy, disability pathways, administration, appeals,
employer handoffs, financing, and long-horizon solvency.

## Users and decisions

Researchers and portfolio analysts may use ANCHOR to identify bounded cohort
or service-path gaps, test null alternatives, and prepare held evidence for
Taxlane. It does not calculate an individual's benefit, decide eligibility,
certify an actuarial projection, enact policy, or recommend a rate.

## Mission outcomes

- A source-labelled aggregate corpus with stable program, cohort, rule, and
  scenario identities.
- Measurable service promises and cohort-tail floors.
- Reproducible gap, null, simulation, economics, delivery, and overlap artifacts.
- Separation of gross need, public administrative savings, external benefit,
  contributions/receipts, transition/risk cost, and net public pressure.
- A held LaneEvidencePack boundary controlled by Taxlane admission.

## Constraints and non-goals

- No person records, individual advice, eligibility decisions, legal advice,
  official scoring, enacted-policy inference, or public release.
- Missing evidence remains held/null.
- Reduced participation is not savings without eligibility and outcome proof.
- Adequacy, disability access, due process, distribution, and solvency cannot be
  optimized away.
- Rust implementation awaits accepted work packages.

## Success condition

ANCHOR succeeds when a bounded public aggregate cohort or service-path artifact
can be regenerated, reviewed, rejected or held, and handed to Taxlane without
hidden inference or individual exposure. Success does not require a policy
change or positive saving.

## Role Review Notes

| Role | Finding or tension | Disposition |
|---|---|---|
| Retirement-System Actuary | Mission must require scenarios, horizons, uncertainty, and downside reconciliation. | pass; explicit |
| Disability Policy & Access | Disability access and accommodation cannot be reduced to approval counts. | pass; explicit |
| Benefits Operations | Operational ownership and delivery evidence must precede realization claims. | defer implementation detail to CONOPS/requirements |
| Labor & Employer Economist | Employer and labor incidence must remain inside the system boundary. | pass; explicit |
| Aging & Adequacy Advocate | Aggregate solvency cannot erase cohort-tail adequacy. | pass; explicit |
| Public Finance & Solvency | Fiscal ledgers and transition/risk costs must remain separate. | pass; explicit |
| Payment Integrity & Due Process | Gross error cannot become savings; notice and appeals are floors. | pass; explicit |
| Editorial and assurance | Aggregate-only scope, source custody, units, privacy, distribution, rights, and release boundaries are stated. | pass |

Fixed-point decision: **pass_with_risk**. No critical or major actionable
finding remains at mission scope. CONOPS must define actors, normal/degraded
flows, appeals, employer handoffs, scenario custody, and delivery ownership.
