# COVENANT

**Veterans 2.0 — expose where an authorized service fails to become continuous
care, benefits, or opportunity.**

COVENANT follows an aggregate cohort through successive service
handoffs. It measures realization loss, finds the largest handoff loss, reports
the longest wait, and tests rural-access, continuity, appeal, and clinical
safety floors independently.

COVENANT now carries that first screen through a complete bounded semantic
program. Thirteen executable features cover continuity, official program
scale, the H.R. 2137 candidate and current comparison baseline, scenarios,
claims realization, transition-inclusive accounting, alternatives, incidence,
delivery feasibility, adaptive successors, normalized illustrative comparison,
and an integrated held handoff.

Its first official run reconciles all six program categories in the VA FY2025
Annual Benefits Report to the published **$225.541 billion** total. Compensation
is **$199.720 billion (88.55%)** and the other five categories total **$25.821
billion**. This establishes portfolio scale and concentration—not overfunding,
service quality, continuity, or savings.

Its first candidate-capable run evaluates the official CBO score for H.R. 2137.
The bill's claims, appeals, IT, study, and court changes cost **$173 million**
over FY2026-FY2035. A separate **$145 million pension/Medicaid offset** makes
the combined score a **$28 million net cost**. COVENANT keeps those components
separate: the offset is not claims-processing efficiency, and the reported but
unenacted bill remains held until enactment, appropriation, implementation,
outcome, and service-floor evidence exist.

The Level 2 evidence pass now establishes the current system floors against
which any future implementation must be evaluated. As of July 27, 2026, VBA
reported **600,878** pending rating claims, including **69,481** older than 125
days, and **83.62%** three-month claim-level accuracy. Board AMA appeals
averaged **212 days pending for Direct Review, 260 for Evidence Submission, and
870 for Hearing** through March 2026. These are materially different service
paths, so a throughput average cannot erase the 658-day hearing/direct gap.

H.R. 2137 was formally **reported in the House on May 4, 2026**, but it has not
passed either chamber or become law. Its effects therefore remain unobserved.
The **3 million rural and highly rural VHA enrollees** establish an
important population scale, but not a matched VBA claims cohort. COVENANT has
completed the Level 2 baseline gate—not Level 2 admission—and keeps the
candidate held until matched post-enactment outcomes, rights, rural incidence,
appropriation, and delivery evidence exist.

The fictional Cedar cohort begins with 10,000 referred veterans and reaches
6,800 completed outcomes. Its largest loss occurs at intake, while the rural
access floor falls to 72%. Faster processing alone therefore cannot be called
a successful efficiency.

## Try it

```powershell
cargo run --quiet -- analyze fixtures/cedar-veteran-continuity.tsv
cargo run --quiet -- held-pack fixtures/cedar-veteran-continuity.tsv
cargo run --quiet -- official-baseline fixtures/official/va-vba-abr-2025-program-scale.tsv
cargo run --quiet -- official-held-pack fixtures/official/va-vba-abr-2025-program-scale.tsv
cargo run --quiet -- candidate-baseline fixtures/official/cbo-hr2137-2025-cost-estimate.tsv
cargo run --quiet -- candidate-held-pack fixtures/official/cbo-hr2137-2025-cost-estimate.tsv
cargo run --quiet -- level2-baseline fixtures/official/va-claims-appeals-floors-2026-07-27.tsv
cargo run --quiet -- level2-held-pack fixtures/official/va-claims-appeals-floors-2026-07-27.tsv
cargo run --quiet -- program-scenarios fixtures/synthetic/claims-semantic-program.tsv
cargo run --quiet -- program-realization fixtures/synthetic/claims-semantic-program.tsv
cargo run --quiet -- program-accounting fixtures/synthetic/claims-semantic-program.tsv
cargo run --quiet -- program-alternatives fixtures/synthetic/claims-semantic-program.tsv
cargo run --quiet -- program-incidence fixtures/synthetic/claims-semantic-program.tsv
cargo run --quiet -- program-delivery fixtures/synthetic/claims-semantic-program.tsv
cargo run --quiet -- program-adaptive fixtures/synthetic/claims-semantic-program.tsv
cargo run --quiet -- program-peers fixtures/synthetic/claims-semantic-program.tsv
cargo run --quiet -- program-held-pack fixtures/synthetic/claims-semantic-program.tsv
```

Fixture transitions remain synthetic and do not represent VA performance. The
official baseline is a compact page-7 derivation from the VA FY2025 Annual
Benefits Report and covers VBA, not all of VA.

## Complete semantic-program demonstration

The synthetic program makes the remaining system constraints executable. An
accuracy stress path moves from 83.62% to 78.00% and then recovers to 85.00%
without rewriting either predecessor. A 100,000-claim illustrative chain
reaches 78,000 decisions, 76,000 delivered notices, and 60,000 durable
outcomes. The largest handoff loss occurs after notice; it is not savings.

Accounting combines H.R. 2137's $173M service component and -$145M statutory
pension/Medicaid interaction with $20M of explicitly synthetic transition work.
The resulting $48M demonstration proves that transition costs cannot disappear
from implementation accounting. It does not revise CBO's official $28M score
or enter Taxlane.

Three alternatives expose wait, accuracy, rights, and cost simultaneously. Two
clear the declared synthetic screen, but COVENANT selects neither. Five-group
incidence reconciles to zero points and shows veterans as the largest burden
carrier. Only five of eight delivery gates pass: enactment, appropriation, and
capacity remain false. The observed synthetic 870-day wait triggers immutable
successor version 2 without changing benefits or claims automatically.

The definition-matched 365-day comparison is illustrative, not an official
international peer or target. A custodied public comparator remains future
corpus work.

## What this proves

- Funded or referred service is distinct from completed continuity.
- Official program totals can be reconciled without treating portfolio share as
  evidence of need, waste, or performance.
- Rural access, wait time, appeals, and clinical safety cannot be averaged away.
- A bottleneck can be identified without choosing a clinical or policy remedy.
- A scored bill can be componentized into service investment and a distinct
  statutory offset without manufacturing an efficiency claim.
- A candidate can be cost-ready while outcome, floor, delivery, enactment, and
  Taxlane-admission gates remain closed.
- Claims inventory, backlog, accuracy, and docket-specific appeal waits now
  provide a reproducible preimplementation comparison surface.
- Rural VHA enrollment cannot be substituted for rural VBA claims incidence.
- Formal House reporting advances legislative custody but cannot be treated as
  enactment, appropriation, implementation, or an observed effect.
- A current-system improvement cannot be attributed to an unenacted bill.
- Taxlane can receive a held VET candidate without inheriting domain authority.

## Validate

```powershell
cargo fmt --check
cargo test --all-targets
cargo test --workspace --all-targets
cargo run --quiet -- analyze fixtures/cedar-veteran-continuity.tsv
cargo run --quiet -- official-baseline fixtures/official/va-vba-abr-2025-program-scale.tsv
cargo run --quiet -- candidate-baseline fixtures/official/cbo-hr2137-2025-cost-estimate.tsv
cargo run --quiet -- level2-baseline fixtures/official/va-claims-appeals-floors-2026-07-27.tsv
cargo run --quiet -- program-held-pack fixtures/synthetic/claims-semantic-program.tsv
```

Official anchor: [VA FY2025 Annual Benefits Report](https://www.benefits.va.gov/REPORTS/abr/docs/2025-abr.pdf).

Candidate sources: [CBO cost estimate for H.R. 2137](https://www.cbo.gov/publication/61852)
and [GovInfo reported bill](https://www.govinfo.gov/app/details/BILLS-119hr2137rh).

Level 2 baseline sources: [VBA detailed claims data](https://www.benefits.va.gov/reports/detailed_claims_data.asp),
[Board docket wait times](https://department.va.gov/board-of-veterans-appeals/decision-wait-times/veteran-choices-for-type-of-board-appeal-influences-wait-times/),
[VHA rural-veteran demographics](https://www.ruralhealth.va.gov/aboutus/rural-veterans.asp),
and [Congress.gov actions](https://www.congress.gov/bill/119th-congress/house-bill/2137/all-actions).

## Boundary

COVENANT uses public aggregate or explicit synthetic evidence. It is not a
clinical tool, claims decision, benefit determination, official score, savings
claim, allocation, rate instruction, or release authorization.
