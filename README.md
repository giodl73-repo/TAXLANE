# TAXLANE

What would you fund differently, and what would that actually change in the
budget? TAXLANE gives you two ways into that question. Use the budget explorer
to see how a hypothetical choice changes spending, receipts, and the financing
gap. Read the research to see what evidence a proposed saving has to clear before
it can change the fiscal model.

- [Try a budget scenario](#try-a-budget-scenario) to see how an assumption changes the annual financing gap.
- [Inspect a fiscal workbench](projects/README.md) to explore a domain model and its acceptance evidence.
- [Read the fiscal research](#read-the-fiscal-research) to see what evidence a proposal needs to change the fiscal model.

## Try a budget scenario

<a href="https://giodl73-repo.github.io/TAXLANE/?scenario=%7B%22lane_change_bps%22%3A%7B%22health%22%3A-1000%7D%2C%22receipts_change_bps%22%3A0%2C%22transit_share_bps%22%3A0%2C%22transit_area%22%3A0%7D"><img src="docs/images/budget-explorer-scorecard.png" alt="TAXLANE budget explorer scorecard for a hypothetical 10 percent reduction in non-Medicare health funding, showing a financing gap of 1,676.833 billion dollars" width="489"></a>

This example lowers non-Medicare health funding by 10% against the dated FY2025
baseline. The modeled annual financing gap falls by **$97.851 billion** with
receipts held at baseline. The explorer shows the arithmetic. Determining
whether a particular policy could deliver that reduction requires evidence
about implementation, costs, and service effects.

Select the scorecard to open that scenario, or [start from the baseline](https://giodl73-repo.github.io/TAXLANE/).
Change a spending lane or receipts assumption and compare the result. You can
share the scenario or download the comparison. The explorer runs the Rust
accounting core in the browser. Follow the [transportation walkthrough](docs/transportation-walkthrough.md)
from a budget change to a comparison export and the evidence needed to assess a
real intervention. See the [build and validation guide](docs/budget-explorer.md).

## Read the fiscal research

The separate FY2026 study admitted **$0.000 billion** in primary spending
reductions across fifteen tracks. Its [final briefing bundle](docs/explanation/final/briefing-bundle-index.md)
shows how that result flows into the scoped financing target, the modeled tax
schedule, and the contingency cases. The figures are internal analytical
results. The underlying assumptions and release boundaries are documented there.

Explore [ANCHOR, LIFELINE, COVENANT, BASTION, ENVOY, TRIBUNAL, and RATIFY](projects/README.md)
for the project catalogs and workbenches. The [common project contract](PROJECT_INTEGRATION.md),
[review roles](.roles/ROLE.md), and [license](LICENSE) explain how the work is organized.

## Elevator pitch

Budget debates often begin with a desired tax rate or a headline savings claim.
TAXLANE reverses the order. It asks what public services cost, tests whether
specific spending reductions survive source, accounting, beneficiary,
implementation, distribution, and overlap gates, and only then models the rate
needed for the remaining scoped target.

Across fifteen tracks, no tested FY2026 primary spending reduction cleared
every gate. TAXLANE therefore admitted **$0.000 billion** in savings instead of
inventing a haircut, retained a scoped **$813.727 billion** ordinary-income
target, and selected **21/23/33/35/43/46/48** as its preferred internal
analytical marginal bracket schedule. The breakthrough is the method: spending,
payment integrity, debt cost, dedicated solvency, and revenue cannot be mixed or
double-counted, and every simplified claim routes back to evidence.

## The result

| Question | TAXLANE result |
|---|---|
| How many tracks were examined? | 15 |
| How many reached reviewed zero admission? | 10 |
| What FY2026 primary spending reduction was admitted? | **$0.000B** |
| What scoped ordinary-income target remained? | **$813.727B** |
| What is the preferred internal analytical schedule? | **21/23/33/35/43/46/48** |
| What is the behavior-contingency schedule? | **22/24/34/36/44/47/49** |
| What is the severe internal stress ceiling? | **22.6/24.6/34.6/36.6/44.6/47.6/49.6** |

These are **marginal model bracket rates**: each percentage applies only to
income inside its bracket. They are not effective rates, rates on all income,
enacted rates, personal advice, or an official score.

Start with the [final briefing bundle](docs/explanation/final/briefing-bundle-index.md)
or open the [repository-local website](docs/explanation/site/index.html).

### First lane-owner evidence intake

Taxlane also replayed the completed ANCHOR retirement/disability and BASTION
defense SEM-012 candidates. Their common evidence envelope is useful, but both
packs remain synthetic, held, non-emitted, and non-authoritative. Neither
triggers the existing OAS or DEF reopening rule, so admitted savings remain
**$0.000B**, the scoped target remains **$813.727B**, and the analytical
schedule remains **21/23/33/35/43/46/48**. The
[paired intake disposition](docs/reading/anchor-bastion-sem012-intake-disposition.md)
names the exact evidence each owner must supply next. Taxlane deliberately did
not build an adapter with no admissible consumer.

## Portfolio jurisdiction

TAXLANE coordinates public-purpose funding lanes without owning the service,
rights, operational, engineering, election, or policy semantics behind them.
The [jurisdiction map](docs/jurisdiction-map.md) links all 17 active lanes to
their bounded domain owners or to an explicit ownership gap, defines admissible
evidence handoffs, and protects RATIFY, RCOUNT, RPLAN, and external tax-model
authority.

## How TAXLANE solved the system

“Solved” means the internal analytical system closes under explicit evidence,
accounting, review, and model rules. It does not mean uncertainty or democratic
choice disappeared.

### 1. Public purposes became explicit tracks

TAXLANE separates transportation, health, education, old-age security, income
security, veterans, agriculture, defense, disasters, justice, science/energy/
environment, international affairs, payment integrity, revenue, and net
interest. Each track preserves its public purpose instead of treating spending
size as proof of waste.

### 2. Evidence gates replaced headline arithmetic

A candidate must identify the right fiscal object, use a current source, net
implementation and overlap, and protect beneficiaries, service continuity,
distribution, legal commitments, and compliance burden. A failed or incomplete
gate produces a typed zero—not a guessed savings percentage.

### 3. Different accounting objects stopped masquerading as savings

| Rail | Rule |
|---|---|
| **Program owners** | Book only supported net primary effects. |
| **PAY** | Measures payment integrity but stays non-additive; owners book any admitted effect. |
| **NET** | Follows an admitted annual debt path; no invented interest savings. |
| **OAS** | Remains a separate dedicated solvency and adequacy overlay. |
| **TRN** | Can produce a conditional cost note without becoming savings. |
| **REV** | Models the remaining scoped financing requirement. |

This PAY–NET–REV separation prevents double counting and keeps a trust-fund
question, an error estimate, a debt effect, and a spending reduction from being
collapsed into one misleading total.

### 4. The rate followed the evidence

The model used Tax-Calculator 6.5.1, the bundled CPS tax-unit input, and tax
year 2026. It tested fourteen uniform-uplift candidates across three
taxable-income response cases—42 behavior cases—then kept central,
behavior-contingency, and severe-stress results on separate rails.

### 5. Every conclusion became reopenable

Zero is a conclusion under current evidence, not a permanent ban on reform.
New enacted text, current scores, owner-attributed net effects, closed
beneficiary and continuity gates, an admitted annual debt path, changed model
inputs, or a changed policy objective can reopen the relevant track. Reopening
starts review again; it does not guarantee admission.

### 6. One source spine now serves every audience

Citizens, educators, policy readers, and technical auditors see different
levels of detail without receiving different facts. Claims and numbers have
canonical ledgers; guides, papers, slides, PDFs, and HTML are checked against
the same result and caveat boundary.

## Explore the result

### Fastest paths

1. [One-page result](docs/explanation/guides/one-page-result.md)
2. [Local website](docs/explanation/site/index.html)
3. [Five-minute overview](docs/explanation/presentations/5-minute-overview.md)
4. [Final briefing bundle](docs/explanation/final/briefing-bundle-index.md)
5. [Cross-format consistency report](docs/explanation/final/cross-format-consistency-report.md)

### Learn and teach

- [Citizen guide](docs/explanation/guides/citizen-guide.md)
- [Fifteen-track guide](docs/explanation/guides/fifteen-track-guide.md)
- [FAQ](docs/explanation/guides/frequently-asked-questions.md)
- [Glossary](docs/explanation/guides/glossary.md)
- [Educator discussion guide](docs/explanation/guides/educator-discussion-guide.md)

### Present

- [Five-minute overview](docs/explanation/presentations/5-minute-overview.md)
- [Twenty-minute civic briefing](docs/explanation/presentations/20-minute-civic-briefing.md)
- [Forty-five-minute technical walkthrough](docs/explanation/presentations/45-minute-technical-walkthrough.md)
- Local HTML previews live under `docs/explanation/presentations/previews/`.

### Audit

- [Canonical result statement](docs/explanation/foundation/canonical-result-statement.md)
- [Claim ledger](docs/explanation/foundation/claim-ledger.md)
- [Number ledger](docs/explanation/foundation/number-ledger.md)
- [Fifteen-track terminal disposition](docs/reading/fifteen-track-terminal-disposition.md)
- [Explanation-program closure](docs/reading/expl-f-integrated-repository-readiness-closure.md)

## Research papers

The ten canonical Markdown papers have repository-contained PDF convenience
renders under [`docs/papers/`](docs/papers/README.md). Reviews use AI-simulated
public-finance lenses defined in `research/REVIEWERS.md`; they are quality-control
evidence, not real people or institutional endorsements.

### Final-result series

1. [The Taxlane Result](research/publications/the-taxlane-result/paper.md)
2. [Why Zero Is a Result](research/publications/why-zero-is-a-result/paper.md)
3. [Fifteen Tracks, One Accounting Spine](research/publications/fifteen-tracks-one-accounting-spine/paper.md)
4. [From Spending Evidence to an Adaptive Rate](research/publications/spending-evidence-to-adaptive-rate/paper.md)

### Foundation series

1. *Legible Federal Funding*
2. *The American Health Funding Premium*
3. *The Old-Age Tax and the Cap*
4. *The Defense Tax in Allied Perspective*
5. *The Thin Safety Net*
6. *A Low-Tax Country with a Borrowing Habit*

## Website and visual system

The repository includes a static, responsive, accessible six-page explanation:

- result overview;
- fifteen-track explorer;
- rate and uncertainty explainer;
- accounting method;
- evidence routes; and
- glossary and FAQ.

It uses semantic landmarks, skip links, visible keyboard focus, responsive
tables, and reduced-motion behavior. It has no remote assets, analytics,
tracking, forms, JavaScript dependency, hosting configuration, or deployment
credential. Open [`docs/explanation/site/index.html`](docs/explanation/site/index.html)
locally in a browser.

The shared visual grammar distinguishes facts, model results, recommendations,
uncertainties, and blocked claims. The next visual layer can add repository-only
SVG charts and diagrams generated from the canonical number and claim ledgers;
those visuals must remain convenience views rather than new factual authorities.

## Review and validation

EXPL-A through EXPL-F produced 21 canonical deliverables. Every wave completed
two rounds across eight `.roles` lenses, applied all P1/P2 feedback before
advancing, and ended with zero open P1/P2 findings. The paper wave also passed
the relevant publication-panel gates.

Validation currently covers:

- 152 `taxlane-core` tests;
- 236 `taxlane-tools` tests;
- 388 workspace tests total;
- closure contracts for all six explanation waves;
- headline and accounting-boundary parity;
- nonempty PDF and presentation renders;
- local HTML links, accessibility markers, and remote-asset exclusions; and
- the derived-artifact manifest.

Active maintenance owner: `@giodl73-repo`. The validation and publication
commands are consolidated into one maintained block:

```powershell
cargo test --workspace
cargo run -p taxlane-tools -- income-tax-outlay validate
cargo run -p taxlane-tools -- income-tax-outlay manifest --check
pwsh docs/papers/build.ps1
git diff --check
```

## What TAXLANE does not claim

TAXLANE does not provide:

- an official legislative or budget score;
- enacted statutory language or automatic legal rate adjustment;
- formal proof of annual or long-run federal balance;
- a ten-year debt-sustainability or trust-fund solvency certification;
- a complete household distribution or incidence analysis;
- a complete taxpayer filing or compliance-burden model;
- proof that every government program is efficient; or
- permission to release, deploy, submit, contact government, or claim
  endorsement.

The analysis is designed to be updated when those missing inputs become
available. Its strongest claim is disciplined traceability: no savings without
evidence, no financing conclusion without accounting boundaries, and no public
story that outruns the source record.

## Repository map

- `docs/explanation/` — foundation, guides, presentations, local site, and final bundle
- `research/publications/` — canonical research papers
- `docs/papers/` — repository-contained PDF renders
- `data/derived/breadth_benchmark_matrix/` — terminal, program, and closure records
- `context/waves/` — implementation history and pulses
- `.roles/` — taxpayer, accounting, custody, public-purpose, beneficiary,
  burden, sustainability, and skeptic review lenses
- `tools/taxlane/` — Rust artifact and corpus validation
- `docs/reading/` — reader-facing evidence and closure packets

For earlier receipt, funding-lane, accountability, and source-custody work, use
the broader [showcase](SHOWCASE.md) and [reading index](docs/reading/README.md).
The bounded payment-integrity examples remain available at
[docs/reading/payment-integrity-bounded-factual-examples.md](docs/reading/payment-integrity-bounded-factual-examples.md).
The current accountability handoff is
[docs/reading/accountability-public-brief.md](docs/reading/accountability-public-brief.md).
For the shortest public handoff—a concrete taxpayer example showing what is ready, what is blocked, and safe public language—read [SHOWCASE.md](SHOWCASE.md).

## License

TAXLANE uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
Source data and derived data artifacts carry no blanket license and
retain their source-specific rights.
See [LICENSE](./LICENSE) for the complete notice.

## Transportation cost-equivalent example

The [budget explorer](https://giodl73-repo.github.io/TAXLANE/#transportation-example) now lets you allocate a share of a positive transportation spending increment to illustrative bus operations. Rust divides that allocation by a selected FTA2024 average operating cost, preserving the original federal budget total. The result is a historical cost-equivalent, not predicted service delivered. [Source and acceptance](reviews/2026-10-05-transit-cost-equivalents.md).
