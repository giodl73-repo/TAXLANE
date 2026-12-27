# TAXLANE Product Plan

## Product thesis

TAXLANE helps people understand federal funding choices. Readers can change a
budget assumption, see what moves, and trace the evidence a real intervention
would need before it could change the fiscal model. The research also explains
income taxation and explores how program-linked funding could make public
finances easier to understand.

## Current entry points

- [Budget explorer](https://giodl73-repo.github.io/TAXLANE/) for hypothetical FY2025
  spending, receipts, and financing-gap comparisons with shareable inputs and
  downloadable results.
- [Project catalog](projects/README.md) for six fiscal workbenches and RATIFY's
  source workspace. Each project has a scoped acceptance record.
- [FY2026 research briefing](docs/explanation/final/briefing-bundle-index.md) for
  the fifteen-track study, its zero admitted primary spending reduction, and the
  internal analytical rate cases.

## Roadmap

1. Keep the README, this plan, and the project catalog aligned. Give each
   project one entry with its scope, starting point, and acceptance evidence.
2. Use [transportation](docs/budget-explorer.md#transportation-operating-cost-equivalents) as the reference
   walkthrough. A reader should be able to change funding, export and inspect
   the result, and trace which evidence gates remain open on live proposals.
3. Use the [network evidence intake contract](docs/research/network-evidence-intake-contract.md)
   to review future owner submissions. Revisit fiscal admission when a
   submission supplies a supported intervention, payer, implementation and
   recurring costs, year basis, service floors, and overlap disposition.

## Audience

- Citizens who want a plain-language map of funding choices.
- Researchers comparing general-revenue taxation with program-linked funding.
- Policy designers assessing implementation, service effects, and financing.
- Portfolio contributors supplying or reviewing domain evidence.

## Core model

The repo organizes the topic around four connected records:

1. **History record**: major legal, constitutional, political, and fiscal
   milestones in income-tax adoption and expansion.
2. **Current-system record**: taxable income, rates, deductions, credits,
   withholding, enforcement, Treasury receipts, appropriations, and debt.
3. **Public-purpose record**: what a tax is supposed to cover, including public
   goods, constitutional obligations, administration, insurance-like transfers,
   infrastructure, defense, courts, and debt service.
4. **Reform-design record**: options for program-linked taxes, earmarks,
   taxpayer receipts, budget transparency, and safeguards against misleading
   labels.

## Advocacy position

TAXLANE advocates taxpayer legibility: people should see the public-purpose
lanes their taxes support. The first lane taxonomy is documented in
`docs/research/2026-06-21-public-purpose-lane-taxonomy.md`. The advocacy claim is
not that current income-tax dollars are legally tagged to those lanes; it is that
citizens deserve a standard that distinguishes actual legal dedication,
proportional allocation, deficit-inclusive allocation, and proposed reform lanes.

## Required design gates

Before TAXLANE publishes taxpayer-facing receipts or program-linked tax lane
models, the repo must close these gates:

1. Source-version ledger for each IRS, OMB, Treasury, CBO, or USAspending source.
   The ledger starts at `docs/sources/source-version-ledger.md`.
2. Budget-accounting explainer with exact cited definitions for receipts,
   outlays, trust funds, federal funds, offsetting collections, borrowing,
   deficits, and debt service. The first explainer is
   `docs/research/2026-06-21-budget-accounting-explainer.md`.
3. Allocation-method label on every "what you paid for" claim.
4. Shortfall, surplus, reserve, appropriation override, and beneficiary-impact
   fields for every program-linked tax lane.
5. Taxpayer, employer, preparer, and administrator compliance-burden fields for
   every reform model.

## Design principles

- Separate descriptive claims from reform proposals.
- Cite primary sources before relying on summaries.
- Distinguish taxes, fees, fines, borrowing, premiums, and transfers.
- Show funding flows without pretending money is not fungible.
- Treat "one income tax vs many program taxes" as a design question with tradeoffs.
- Require every taxpayer-facing allocation claim to identify its method: legal
  dedication, proportional allocation, modeled marginal effect, or illustrative
  civic education.
- Include deficits and borrowing in public explanations so receipts do not make
  current spending look fully tax-funded when it is not.
- Make program-linked tax lanes auditable before treating them as reform
  proposals.
- Run role review before accepting taxpayer-facing receipts or program-linked
  tax lanes.

## Initial waves

| Wave | Purpose |
|---|---|
| Tax civics foundation | Establish repo docs, wave protocol, and first research agenda. |
| Source data dictionary | Define record families and extraction rules before raw source import. |
| Controlled source extraction | Define data custody paths and capture the first IRS/OMB source artifacts. |
| History and authority map | Build a cited timeline of income-tax authorization and expansion. |
| Current funding map | Explain how revenue and appropriations work today. |
| Program-linked reform model | Prototype a legible set of tax lanes and taxpayer-facing receipts. |

## Name decision

The first naming bakeoff is recorded in
`docs/research/2026-06-21-project-name-bakeoff.md`. TAXLANE is the selected
public repo name because the project is now centered on a tax legibility
standard and public-purpose lanes, not only an income-tax explainer.

## Non-goals

- Do not provide tax, legal, investment, or accounting advice.
- Do not calculate individual taxpayer liability in the foundation wave.
- Do not advocate a final tax rate schedule before the current system and history
  are sourced.
- Do not claim a program-linked tax fixes budget discipline by itself.
- Do not import partisan messaging as fact; record policy arguments as claims
  with sources.
- Do not publish a taxpayer receipt or program-linked lane until the role-review
  gates in this plan are satisfied.

## Dependency placement

Use the [public systems intake register](docs/research/2026-12-08-public-systems-intake.md) to map related fiscal studies to existing TAXLANE tracks and review evidence from network models.

TAXLANE starts as a Knowledge Systems research/explainer repo. It has no
runtime dependency on portfolio systems during the foundation wave. Later waves
should consider PROOF for markdown/source validation, CROP for corpus indexing,
PEBBLE for portable research packets, and FLETCH for fetchable source registries
after source custody is defined. ROLES is required now as a repo-local artifact
because tax allocation claims need explicit stakeholder and accounting review.

## Foundation validation

```powershell
git diff --check
```
