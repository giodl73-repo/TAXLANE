# COVENANT

Source access: this repository is private; GitHub source/archive/research links
require authorized access. The [public WASM demo](https://giodl73-repo.github.io/COVENANT/)
and its site-local downloads need no account. Owner, portable subset and review
triggers: [access record](context/waves/2026-10-29-private-source-access/README.md).

**Veterans 2.0 — expose where an authorized service fails to become continuous
care, benefits, or opportunity.**

> Authorization is not continuity. A service counts only when the veteran can
> move through the handoffs that make it real.

COVENANT turns that principle into executable, aggregate research. Its Rust CLI
follows a cohort through referral, intake, claims, notice, appeal, and durable
outcomes while testing rural access, wait, rights, delivery, and clinical
safety independently. Repo-local review roles make the workflow AI-first:
repeated critique becomes replayable product behavior rather than a one-time
assessment.

## Inspect frozen VBA obligations

[Open the FY2025 source explorer](https://giodl73-repo.github.io/COVENANT/#abr-source).
Select any of six program categories and reconcile selected/unselected amounts
to $225,541 million. Shared Rust keeps the full source denominator, truncated
shares, empty-selection state and unknown service outcomes visible. These are
obligations, not cash outlays or total VA spending. Insurance and home loans
retain the source's footnotes. Original report SHA-256 matches the historical
fixture. Pages ships a labelled page-7 preview and the full public VA report as an
optional 12.6 MB content-addressed download. The repository remains private.
Interactive files stay below 5 MB; optional original and total artifact have
separate 15 MB and 20 MB caps. No clinical, claims, eligibility or
fiscal authority follows. See [WP-WEB-002](docs/vtrace/WP_WEB_002.md).

Install the hash-pinned build-only PDF verifier with
`python -m pip install --require-hashes --only-binary=:all: -r tools/requirements-source.txt`.
Run `python tools/abr_source.py` offline to verify original/preview hashes, six
amounts, total, FY/page and the three source footnotes.

## Browser comparison

[Open the editable synthetic workbench](https://giodl73-repo.github.io/COVENANT/).
Find where a fictional veteran cohort loses continuity between referral, intake, decision and handoff. Faster flow still has to preserve rural access, appeal and clinical safety.
All computation runs locally in a worker using the same Rust parser and
assessment as the CLI. Inputs are neither uploaded nor stored. Try an adverse
constraint, compare with the reset example, and download the results.
Retry a failed synthetic download or engine without reloading or losing the draft,
including an empty draft. Official-source restart independently retains program
selection. Stale results/downloads remain unavailable until a fresh Rust result
succeeds. Drafts stay session-local and are lost on a full page reload.
No VA performance claim, clinical advice, claims adjudication or eligibility decision.

Build: `python tools/build-pages.py` (Rust 1.95.0 with the WASM target).
Verify: `cargo test --locked --workspace --all-targets`, strict Clippy,
`npm ci`, `npx playwright install chromium`, `npm test`.
See [WP-WEB-001](docs/vtrace/WP_WEB_001.md) for the accepted boundary.


## Principle: follow handoffs; do not average them away

A funded program, completed referral, or faster average does not prove
continuity. COVENANT preserves the distinct path each veteran-facing service
must traverse and refuses to let throughput conceal a blocked appeal route,
rural access gap, safety floor, or transferred caregiver burden.

This matters because a system can improve its headline while leaving the
longest or hardest path untouched.

## Start here

Run the fictional Cedar cohort to see the core continuity screen:

```powershell
cargo run --quiet -- analyze fixtures/cedar-veteran-continuity.tsv
```

Retained proof:

```powershell
cargo test proof_rejects_fixture_without_custody_metadata
cargo run --quiet -- analyze fixtures\invalid-metadata.tsv
```

The Cedar fixture is the accepted result. The invalid fixture returns the
structured `fixture must declare source_id and evidence_label` failure, so
uncustodied evidence cannot enter analysis.

The aggregate fixture starts with 10,000 referred veterans and reaches 6,800
completed outcomes. Its largest loss occurs at intake, while rural access falls
to 72%. Faster processing alone therefore cannot be called a successful
efficiency.

The fixture is synthetic. It demonstrates the mechanics; it does not represent
VA performance or make a clinical, claims, or eligibility decision.

Next, inspect the machine-readable held handoff:

```powershell
cargo run --quiet -- held-pack fixtures/cedar-veteran-continuity.tsv
```

For the full executable sequence, see the
[semantic-program guide](docs/program/SEMANTIC_PROGRAM.md).

## How the evidence gate works

1. **Follow the cohort.** Measure where aggregate service realization is lost
   across successive handoffs.
2. **Keep unlike claims separate.** Inventory is not delay; a statutory offset
   is not claims-processing efficiency; enrollment is not matched incidence.
3. **Test independent floors.** Wait, accuracy, appeal, rural access, clinical
   safety, capacity, and rights can each hold promotion.
4. **Preserve authority boundaries.** COVENANT emits a held Taxlane VET evidence
   pack with clinical, claims, admission, allocation, savings, and rate
   authority still false.

## Evidence you can replay

| Surface | Concrete evidence | What it does not establish |
|---|---|---|
| Cedar continuity screen | 10,000 synthetic referrals become 6,800 outcomes | VA performance or individual need |
| VA program scale | FY2025 VBA program obligations reconcile to $225.541B across six categories | Service quality, continuity, or savings |
| H.R. 2137 candidate | $173M service cost plus a -$145M pension/Medicaid interaction produces a $28M official net cost | Enactment, implementation, or efficiency |
| Current claims and appeals baseline | 600,878 pending rating claims, 83.62% accuracy, and 212/260/870-day appeal paths | A bill effect or a matched rural cohort |
| Synthetic semantic program | Scenarios, realization, accounting, alternatives, incidence, delivery, adaptation, and a held handoff | Candidate selection or public authority |

The VA FY2025 Annual Benefits Report places compensation at $199.720B, or
88.55% of the reconciled total; the other five categories total $25.821B.
Those figures establish scale and concentration only.

## Candidate and current-system stress test

The official CBO score for H.R. 2137 makes the accounting boundary concrete.
Claims, appeals, IT, study, and court provisions cost $173 million over
FY2026-FY2035. A separate $145 million pension/Medicaid offset makes the
combined score a $28 million net cost. COVENANT keeps the components separate:
the offset is not claims-processing efficiency.

The bill was reported in the House on May 4, 2026, but had not passed either
chamber or become law at the recorded evidence date. Its effects therefore
remain unobserved and held pending enactment, appropriation, implementation,
outcomes, and service-floor evidence.

The current-system baseline also refuses false averages. Board AMA appeals
averaged 212 days pending for Direct Review, 260 for Evidence Submission, and
870 for Hearing through March 2026. A single throughput average would erase
the 658-day hearing/direct gap. Similarly, three million rural and highly rural
VHA enrollees establish population scale, not a matched VBA claims cohort.

Run the candidate and comparison surfaces directly:

```powershell
cargo run --quiet -- candidate-baseline fixtures/official/cbo-hr2137-2025-cost-estimate.tsv
cargo run --quiet -- level2-baseline fixtures/official/va-claims-appeals-floors-2026-07-27.tsv
```

## What the complete program demonstrates

The aggregate semantic program contains thirteen executable features. A
synthetic accuracy path moves from 83.62% to 78.00%, then recovers to 85.00%
without rewriting either predecessor. An illustrative 100,000-claim chain
reaches 78,000 decisions, 76,000 delivered notices, and 60,000 durable
outcomes. The largest loss after notice remains a continuity failure, not
savings.

Accounting combines the official $173M service component and -$145M statutory
interaction with $20M of explicitly synthetic transition work. The resulting
$48M demonstration makes transition cost visible without revising CBO's
official $28M score. Three alternatives expose wait, accuracy, rights, and cost;
two clear the declared synthetic screen, but COVENANT selects neither. Missing
enactment, appropriation, and capacity keep delivery held, while a declared
wait trigger creates immutable successor version 2 rather than rewriting
history.

The definition-matched 365-day comparison is illustrative—not an official
international peer or policy target. A custodied public comparator remains
future evidence work.

## What this enables

- Find the handoff where funded or referred service stops becoming continuity.
- Replay official totals without turning portfolio share into evidence of need,
  waste, quality, or savings.
- Keep rural access, waits, appeals, safety, transition cost, and caregiver
  burden visible before promotion.
- Hand bounded evidence to a fiscal system without transferring clinical,
  claims, or policy authority.
- State exactly what enactment and observed evidence would reopen a held
  candidate.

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

## Sources

- [VA FY2025 Annual Benefits Report](https://www.benefits.va.gov/REPORTS/abr/docs/2025-abr.pdf)
- [CBO cost estimate for H.R. 2137](https://www.cbo.gov/publication/61852)
- [GovInfo reported bill](https://www.govinfo.gov/app/details/BILLS-119hr2137rh)
- [VBA detailed claims data](https://www.benefits.va.gov/reports/detailed_claims_data.asp)
- [Board docket wait times](https://department.va.gov/board-of-veterans-appeals/decision-wait-times/veteran-choices-for-type-of-board-appeal-influences-wait-times/)
- [VHA rural-veteran demographics](https://www.ruralhealth.va.gov/aboutus/rural-veterans.asp)
- [Congress.gov actions](https://www.congress.gov/bill/119th-congress/house-bill/2137/all-actions)

## Reuse boundary

COVENANT is intentionally a specialist aggregate research lab, not a shared
policy engine or portfolio library. Its continuity, claims, authority, and
rights-floor types remain domain-owned. Other repositories may reuse the
evidence-gating method and consume bounded findings, but should not depend on
COVENANT crates or treat its schema as a generic policy contract. Reconsider
extraction only when a named downstream adopter requires the same stable schema
across at least two policy domains.

## Boundary

COVENANT uses public aggregate or explicitly synthetic evidence. It is research
software—not a clinical tool, claims decision, benefit determination,
eligibility engine, official score, savings claim, automated prioritization,
allocation, rate instruction, or release authorization. It does not use person
records.

## License

COVENANT uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.

Editing a draft during engine initialization keeps its fifteen-second loading
deadline active, so a stalled engine still exposes Retry. See
[WP-WEB-003](docs/vtrace/WP_WEB_003.md) for the bounded recovery contract.
