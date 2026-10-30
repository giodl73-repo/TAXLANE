# ENVOY

**International Affairs 2.0 — money moved is not an outcome delivered.**

ENVOY is an assistance-realization laboratory. It follows public aggregate
portfolios from obligation through disbursement, verified output, and durable
outcome while keeping local ownership, diversion, and do-no-harm review as
independent constraints. Its portable principle is simple: **every handoff
must earn its label**.

That rule catches a common analytical failure. ENVOY's official FY2024 regional
replay finds two regions where same-year disbursements exceed obligations.
Those public totals are not matched cohorts, so their difference cannot be
called an unspent balance and their ratio cannot be called delivery. In the
synthetic Cedar portfolio, $120 million is disbursed but only 56.35% reaches the
weighted durable-outcome measure.

The stakes are practical: without explicit handoffs, a budget can be mistaken
for delivery, delivery for benefit, and lower spending for success. ENVOY
keeps those claims separate so researchers can identify the next evidence
needed without issuing an award, diplomatic instruction, or country ranking.

## Frozen FY2024 regional financial explorer

[Explore the regional source evidence](https://giodl73-repo.github.io/ENVOY/#regional-source).
Select any subset of seven source buckets in either the historical July 30,
2026 derivation or the verified October 26, 2026 capture. Shared Rust computes
selected/complement totals, signed differences and truncated same-year ratios.
World is a source bucket, not a global subtotal. Two buckets have disbursements
above obligations; these transactions are not matched obligation cohorts.
Differences are not unspent balances and ratios are not delivery or outcomes.

The new raw CSV is preserved unchanged, checked offline with standard-library
Decimal and available as an optional Pages download. FY2024 Sub-Saharan Africa
disbursements are one dollar below the historical derivation; the cause is not
established. Historical original bytes were not recovered, so their recorded
checksum is not presented as a reproduced capture. See
[custody](data/foreign-assistance/custody.json) and
[publisher/data notice](data/foreign-assistance/NOTICE.txt).

No outcome, local incidence, partnership, diversion, safeguards, do-no-harm or
savings measure is inferred. No country ranking, diplomatic, operational, award,
allocation, rate or TAXLANE admission authority follows. The fictional task below
remains independent. ENVOY's repository is private; source links require existing
authorized access. The public browser and its public source data need no login.

```powershell
python tools/verify-regional-source.py
cargo run --quiet -- regional-browser <query-file.txt>
```

Query file: `regional-source:captured:world,south_and_central_asia`.
Use `historical` for the older derivation; an empty final field selects no regions.
The CLI and WASM worker call the same official parser and assessment; no new
Rust or JavaScript runtime dependency. [WP-WEB-002](docs/vtrace/WP_WEB_002.md)
records the accepted capture, selection, reconciliation and publication boundary.

## Browser comparison

[Open the editable synthetic workbench](https://giodl73-repo.github.io/ENVOY/).
Compare a fictional assistance portfolio from obligation through disbursement, verified output and durable outcome. Keep local ownership, diversion and do-no-harm constraints separate.
All computation runs locally in a worker using the same Rust parser and
assessment as the CLI. Inputs are neither uploaded nor stored. Try an adverse
constraint, compare with the reset example, and download the results.
Retry a failed synthetic download or engine in place without losing the current
draft, including an empty draft. Regional restart independently retains capture
and region choices. Stale results/downloads stay unavailable until a fresh Rust
result succeeds. Drafts remain session-local and are lost on a full page reload.
No country ranking, award decision, diplomatic instruction, operational plan or official outcome claim.

Build: `python tools/build-pages.py` (Rust 1.95.0 with the WASM target).
Verify: `cargo test --locked --workspace --all-targets`, strict Clippy,
`npm ci`, `npx playwright install chromium`, `npm test`.
See [WP-WEB-001](docs/vtrace/WP_WEB_001.md) for the accepted boundary.


## Start here

Run the synthetic realization screen first, then compare it with the official
regional baseline:

```powershell
cargo run --quiet -- analyze fixtures/cedar-assistance-realization.tsv
cargo run --quiet -- held-pack fixtures/cedar-assistance-realization.tsv
cargo run --quiet -- official-baseline fixtures/official/foreignassistance-fy2024-regions.tsv
```

The first command reports the Cedar handoffs. The second emits the held pack,
showing which constraints block promotion. The third demonstrates why
same-year official totals are not a realization cohort. Cedar remains
synthetic; the official baseline is a checksum-custodied derivation of the
public ForeignAssistance.gov country file. Neither fixture contains award,
source, or operational detail.

Next:

- Read the [semantic-program map](docs/program/SEMANTIC_PROGRAM.md) for the
  complete eighteen-feature evidence chain.
- Follow the Nepal evidence through the
  [safeguard and grievance](docs/nepal-safeguard-grievance-readiness.md),
  [outcome-reference](docs/nepal-outcome-reference.md), and
  [result-chain audit](docs/nepal-result-chain-audit.md) notes.
- Run `candidate-baseline`, `level2-baseline`, or `program-held-pack` to
  inspect the candidate, quarterly comparison, or complete bounded handoff.

## Nepal Compact delivery candidate

ENVOY now follows one active, non-sensitive program: the Millennium Challenge
Corporation's Nepal Compact. The official envelope combines a **$550M U.S.
compact** with a separately preserved **$197M Government of Nepal
contribution**, for **$747M** of public commitment.

MCC's FY2025 report divides the U.S. amount into $24M of compact-facilitation
funding and $526M of program assistance. Reported expenditures are $24M and
$91.8M respectively:

| FY2025 reported position | Amount | ENVOY treatment |
|---|---:|---|
| U.S. obligations | $550.0M | compact funding envelope |
| U.S. expenditures | $115.8M | financial execution, not outcome |
| Unexpended U.S. obligations | $434.2M | scheduled capacity, not savings |
| Nepal contribution | $197.0M | partner cofunding, not a U.S. offset |

Delivery is real but unfinished. Contracts cover **297 km of transmission
lines**, and contractors mobilized for **three substations**. Those are contract
and mobilization milestones—not completed outputs. Projected beneficiaries,
economic returns, reliable-electricity gains, road quality, local incidence,
safeguards, and durable outcomes remain held until verified.

### Level 2 quarterly comparison baseline

MCC's July 2026 KPI table supplies the first current implementation comparison
surface. Through quarter 11, the compact reports **76 of 130 road-design
kilometers**, published as 58% of target, and **52 people trained** in road
technology: 9 women and 43 men. It separately reports 13 power-regulation
trainees, but no target for that indicator.

This is partial delivery evidence, not completed infrastructure or durable
benefit. Temporary employment, 17 targeted power transformers, and 99 targeted
municipal partnership wards remain `Pending`. Completed works, service quality,
local benefit and burden incidence, grievances, safeguards, diversion, and
durable outcomes are not reported in the KPI table.

The KPI header also retains the original **$500M** compact budget while the
amended program envelope is **$550M**. ENVOY preserves that source-version
mismatch rather than silently reconciling it. The comparison-baseline gate is
complete; candidate admission remains held.

### Evaluation readiness—not yet an effect

MCC's FY2026 midyear business forecast makes the next boundary concrete. The
planned **Nepal Road Maintenance Project Evaluation** (`26-DPE-2373`) has a
solicitation issued in a **$350K–$999K** value band. The planned **Nepal
Electricity Transmission Project Evaluation** (`26-DPE-2372`) is listed as
cancelled, in a **$1.0M–$4.999M** value band.

That is useful readiness evidence, but it is not an evaluation result. The
forecast does not establish the design, baseline cohort, data sources,
independent evaluator, exposure-aligned final collection, subgroup incidence,
or linkage to safeguards and grievances. ENVOY therefore keeps projected
beneficiaries and projected economic rates of return out of observed effects.
The exact reopening path is now machine-readable instead of an open-ended
request for “more evidence.”

### Safeguard and grievance readiness

MCA-Nepal's publisher report establishes a real grievance mechanism with
in-person and remote intake, three review tiers, and preserved legal recourse.
Its July 2024 aggregate snapshot records **123 grievances**, including **44
closed**—a 35.77% arithmetic share of registered grievances. The published
status bullets account for only 118 grievances: 44 closed, 45 awaiting signoff,
8 not accepted at tier one, and 21 newly under discussion. ENVOY leaves the
remaining **5** explicitly unreconciled rather than silently assigning them.

MCC's May 2026 forecast separately shows three visible Nepal support actions:
environmental/social support awarded, transportation advisory support in
progress, and technical support in progress. These establish mechanism and
support capacity—not current resolution timeliness, satisfaction, subgroup
incidence, safeguard compliance, completed works, or a compact effect. The
grievance and safeguard floor therefore remains held, now for precise reasons.

### Outcome reference—movement is not attribution

MCC's official open-data indicator table supplies national-system outcome
context through compact quarter 4. Export revenue rises from **$78.6M to
$128.316M**, electricity supply from **12.369M to 13.966M MWh**, exports from
**1.346M to 1.946M MWh**, and generation capacity from **3,103 to 3,906 MW**;
technical transmission losses fall from **4.49% to 4.43%**.

Those movements are real observations, but none of the seven selected rows is
compact-specific and none has a ready compact target. The cross-border-line
subrows are empty, construction was incomplete, and there is no counterfactual,
matched exposure, local-incidence result, or independent evaluation. ENVOY
therefore makes the outcome reference executable while keeping the compact's
bounded marginal effect null. National progress is neither credited to the
compact nor monetized as U.S. savings.

### Complete result-chain readiness

The full MCC open-data Nepal corpus contains **186 indicators**: 73 outcomes,
59 outputs, 39 processes, and 15 risks or assumptions. Although 98 rows have a
baseline, 26 have an end target, and 27 have an observation, only **one** row
has all three. It is the process indicator “kilometers of roads under design.”
Zero outcome rows have a complete baseline-target-observation join, and none
of the three explicitly MCC-cross-border rows has an observation.

The one joined process measure is still useful. The older open-data snapshot
reported 40 of 130 design kilometers; the current quarter-11 table reports 76,
an additional **36 km** and 58.46% of target. ENVOY preserves this as delivery
trajectory—not completed road works, service quality, local benefit, durable
outcome, causal effect, or savings. The complete corpus audit turns the next
request from “find more data” into a precise demand for a compact-specific
outcome row with baseline, target, observation, attribution, incidence,
safeguards, and matched costs.

## Complete semantic-program demonstration

The synthetic program makes the entire delivery chain executable without
claiming an observed Nepal effect. Delivery falls from 58.46% to 45.00% under
stress and recovers to 65.00% in a separate immutable version. An illustrative
100,000-unit funding chain reaches 70,000 completed-service units, 60,000 units
received locally, and 50,000 durable-outcome units. The largest handoff loss is
completion; unrealized assistance is never savings.

Accounting preserves the $550M U.S. compact and $197M Nepal contribution, then
adds $30M of synthetic transition and $40M of synthetic maintenance. The $817M
demonstration proves that lifecycle resources cannot disappear and partner
funding cannot become U.S. savings. It does not revise official compact costs
or enter Taxlane.

Two of three alternatives clear declared synthetic durability, local-incidence,
and do-no-harm floors, but ENVOY selects neither. Five-group incidence
reconciles to zero and shows the local community carrying the largest burden.
Only four of eight delivery gates pass: transmission evaluation, completed
works, safeguards, and grievances remain false. The program preserves the live
road/cancelled transmission evaluation asymmetry and creates immutable
successor version 2 without diplomatic, partner, or award action.

The definition-matched 70% durability comparison is illustrative, not an
official compact peer or target. A custodied public comparator remains corpus
work.

## What this proves

- Obligations, disbursements, outputs, and durable outcomes remain distinct.
- Same-year aggregate payments and obligations cannot be treated as a matched
  program cohort when regional payments can exceed obligations.
- Unexpended obligations and partner contributions are not U.S. savings.
- Lower spending is not efficiency when delivery or local ownership collapses.
- Diversion and do-no-harm gates can block promotion independently of spend.
- Taxlane can receive a held INT finding without policy or diplomatic authority.

## Validate

```powershell
cargo fmt --check
cargo test --workspace --all-targets
cargo run --quiet -- analyze fixtures/cedar-assistance-realization.tsv
cargo run --quiet -- official-baseline fixtures/official/foreignassistance-fy2024-regions.tsv
cargo run --quiet -- level2-baseline fixtures/official/mcc-nepal-kpi-2026-q11.tsv
cargo run --quiet -- evaluation-readiness fixtures/official/mcc-nepal-evaluation-readiness-2026.tsv
cargo run --quiet -- safeguard-baseline fixtures/official/mca-nepal-safeguard-grievance-readiness-2026.tsv
cargo run --quiet -- outcome-reference fixtures/official/mcc-nepal-outcome-reference-2025.tsv
cargo run --quiet -- result-chain-audit fixtures/official/mcc-nepal-result-chain-audit-2025-2026.tsv
cargo run --quiet -- program-held-pack fixtures/synthetic/assistance-semantic-program.tsv
```

Official anchors: [State 4 FAM 080](https://fam.state.gov/fam/04fam/04fam0080.html) and [State 18 FAM 301.4](https://fam.state.gov/fam/18fam/18fam030104.html).

Candidate sources: [MCC FY2025 Annual Report](https://www.mcc.gov/resources/doc/annual-report-2025/)
and [MCC Nepal Compact](https://www.mcc.gov/where-we-work/program/nepal-compact/).

Level 2 source: [Nepal Compact Table of Key Performance Indicators](https://www.mcc.gov/resources/doc/nepal-compact-kpi/).

Evaluation anchors: [MCC FY2026 Business Forecast](https://www.mcc.gov/resources/doc/report-business-forecast/)
and [MCC Monitoring and Evaluation Policy](https://www.mcc.gov/resources/doc/policy-for-monitoring-and-evaluation/).

Safeguard readiness anchors: [MCA-Nepal FY2023/24 Annual Report public archive](https://nepalindata.com/media/resources/items/0/bAnnual_Report_English.pdf)
and [MCC FY2026 Business Forecast](https://www.mcc.gov/resources/doc/report-business-forecast/).

Outcome-reference anchor: [MCC Open Data Catalog](https://data.mcc.gov/).

## Reuse boundary

ENVOY is intentionally a specialist aggregate research lab, not a shared
policy engine or portfolio library. Its delivery-chain, safeguard, attribution,
authority, and diplomatic-boundary types remain domain-owned. Other
repositories may reuse the evidence-gating method and consume bounded findings,
but should not depend on ENVOY crates or treat its schema as a generic policy
contract. Reconsider extraction only when a named downstream adopter requires
the same stable schema across at least two policy domains.

## Boundary

ENVOY is public-aggregate research software. It performs no operational
planning, partner selection, award action, country ranking, diplomatic advice,
official scoring, savings claim, allocation, rate instruction, or release authorization.

## License

[MIT](LICENSE) — © 2026 Gio Della-Libera.

Editing a draft during engine initialization keeps its fifteen-second loading
deadline active, so a stalled engine still exposes Retry. See
[WP-WEB-003](docs/vtrace/WP_WEB_003.md) for the bounded recovery contract.
