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
- Taxlane can receive a held VET candidate without inheriting domain authority.

## Validate

```powershell
cargo fmt --check
cargo test --all-targets
cargo run --quiet -- analyze fixtures/cedar-veteran-continuity.tsv
cargo run --quiet -- official-baseline fixtures/official/va-vba-abr-2025-program-scale.tsv
```

Official anchor: [VA FY2025 Annual Benefits Report](https://www.benefits.va.gov/REPORTS/abr/docs/2025-abr.pdf).

## Boundary

COVENANT uses public aggregate or explicit synthetic evidence. It is not a
clinical tool, claims decision, benefit determination, official score, savings
claim, allocation, rate instruction, or release authorization.
