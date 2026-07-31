# COVENANT

**Veterans 2.0 — expose where an authorized service fails to become continuous
care, benefits, or opportunity.**

COVENANT follows an aggregate cohort through successive service
handoffs. It measures realization loss, finds the largest handoff loss, reports
the longest wait, and tests rural-access, continuity, appeal, and clinical
safety floors independently.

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
```

Fixture transitions remain synthetic and do not represent VA performance. The
official baseline is a compact page-7 derivation from the VA FY2025 Annual
Benefits Report and covers VBA, not all of VA.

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
- Taxlane can receive a held VET candidate without inheriting domain authority.

## Validate

```powershell
cargo fmt --check
cargo test --all-targets
cargo test --workspace --all-targets
cargo run --quiet -- analyze fixtures/cedar-veteran-continuity.tsv
cargo run --quiet -- official-baseline fixtures/official/va-vba-abr-2025-program-scale.tsv
cargo run --quiet -- candidate-baseline fixtures/official/cbo-hr2137-2025-cost-estimate.tsv
```

Official anchor: [VA FY2025 Annual Benefits Report](https://www.benefits.va.gov/REPORTS/abr/docs/2025-abr.pdf).

Candidate sources: [CBO cost estimate for H.R. 2137](https://www.cbo.gov/publication/61852)
and [GovInfo reported bill](https://www.govinfo.gov/app/details/BILLS-119hr2137rh).

## Boundary

COVENANT uses public aggregate or explicit synthetic evidence. It is not a
clinical tool, claims decision, benefit determination, official score, savings
claim, allocation, rate instruction, or release authorization.
