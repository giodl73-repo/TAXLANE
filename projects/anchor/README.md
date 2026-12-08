# ANCHOR

Source access: this repository is private; GitHub source/archive/research links
require authorized access. The [public WASM demo](https://giodl73-repo.github.io/ANCHOR/)
and its site-local downloads need no account. Owner, portable subset and review
triggers: [access record](context/waves/2026-10-29-private-source-access/README.md).

**A benefit promise is only real when people can use it.**

ANCHOR is Retirement and Disability 2.0: a way to test whether an earned
benefit actually reaches people, remains adequate, and can be sustained.

Retirement and disability systems are usually described with benefit formulas
and trust-fund totals. Those numbers matter, but they do not answer the whole
question. A benefit is not fully real if people cannot understand it, claim it,
receive it accurately, correct an error, appeal a decision, or rely on it
through disability and old age.

ANCHOR turns that larger promise into a replayable evidence chain. It keeps
service, adequacy, payment realization, program accounting, distribution,
delivery feasibility, and long-run adaptation visible at the same time. The
result is not a policy answer. It is a disciplined way to determine which
answers are supported, which burdens would move, and which claims must remain
held.

## The story in one view

```mermaid
flowchart LR
    A[Public promise] --> B[Can people use it?]
    B --> C[Is it adequate?]
    C --> D[Is it actually paid?]
    D --> E[Do the accounts reconcile?]
    E --> F[Who gains or carries burden?]
    F --> G[Can an alternative be delivered?]
    G --> H[Observe and adapt]
    H --> I[Held Taxlane evidence pack]
```

ANCHOR prevents a shortcut across this chain. Faster service does not prove
adequacy. Lower participation is not savings. A balanced ledger does not show
who bears the adjustment. A peer-country number is context, not a target. A
research result cannot allocate spending or set a tax rate.

The transferable principle is simple: never let one healthy aggregate stand in
for the public promise it cannot prove.

## Inspect the official scale

[Open the frozen SSA explorer](https://giodl73-repo.github.io/ANCHOR/#ssa-source).
Select December 2024 beneficiaries, annual 2024 payments/administration, or
December average monthly benefits. Shared native Rust replays the admitted
SEM-003 mini-corpus without turning national scale into cohort adequacy,
service quality, solvency, individual benefits or savings. Source rounding,
derived administration ratio and distinct time bases stay visible.

Original SSA HTML response bytes (plain-text download), SHA-256 custody, source
notice and the existing admitted fixture ship with Pages. The offline
`python tools/ssa_source.py` verifier checks eight quantities and period labels.
The page certification date is April 1, 2026; the legacy fixture's March 30
publication date is not independently verified by this page. Native `current`
means admitted, not current-day freshness. See [WP-WEB-002](docs/vtrace/WP_WEB_002.md).

## What works today

[Open the synthetic browser comparison](https://giodl73-repo.github.io/ANCHOR/)
to compare all eleven service facets and six adequacy facets across three
fictional cohorts. Edit aggregate examples, try missing evidence, and download
the results. The same Rust cores execute locally as WebAssembly in a worker;
inputs are neither uploaded nor stored. The two examples are distinct synthetic
demonstrations, not linked records or individual benefit estimates.
Retry a failed fixture download or engine without reloading. Service and adequacy
drafts, including empty drafts, survive independently; SSA restart retains its
selected view. Stale outputs/downloads stay unavailable until fresh Rust results
succeed. Drafts remain session-local and are lost on a full page reload.

Browser verification requires Python 3.12+, Rust 1.95.0 with its WASM target,
native linker/standard library, `wasm-bindgen-cli` **0.2.127**, Node 22 and the
locked browser test packages. The workflow uses a checksum-pinned upstream
binding-generator binary. With a clean committed checkout or verified complete
private source, build into new input/home/private-artifact folders:

```powershell
python tools/build-pages.py --inputs ../anchor-inputs --cargo-home ../anchor-cargo-home --target ../anchor-target --source-output ../anchor-private-source-artifacts
npm ci
npx playwright install chromium
npm test
```

The builder restores all original locked Rust sources and builds offline. It
acquires no tools and preserves existing output folders. The default runtime is
`dist/ANCHOR`; complete source/receiver artifacts stay outside source and dist.
Use new input/home/source-output/runtime destinations for another build; an
explicit compiled target may be reused. See the [self-service recipe](docs/self-service.md)
and the [public noJS guide](https://giodl73-repo.github.io/ANCHOR/build.html) for
revision-specific hashes and existing authorized private source access.
Native verification remains `cargo fmt --all --check`,
`cargo test --locked --workspace --all-targets`, and
`cargo clippy --locked --workspace --all-targets -- -D warnings` with dependencies
available. `tools/check-native.py` uses the verified owned folders for all
original native/README gates. See [WP-WEB-001](docs/vtrace/WP_WEB_001.md) and
[WP-WEB-004](docs/vtrace/WP_WEB_004.md) for scope and verification contracts.

ANCHOR now provides twelve executable, bounded semantic features:

- a fictional cohort service-path assessment covering notice, claims,
  decisions, payment, correction, review, accommodation, and appeal;
- a separate cohort adequacy assessment covering poverty, income replacement,
  housing, health costs, caregiving, and longevity;
- an admitted, source-labelled public aggregate mini-corpus;
- explicit baseline, stress, and recovery scenarios;
- separate retirement and disability payment-realization measures;
- independently reconciled retirement and disability program ledgers;
- constrained alternatives that expose adequacy, balance, transition, delivery,
  and rights tradeoffs without selecting a winner;
- stakeholder incidence showing where benefit, cost, and administrative burden
  land;
- a delivery gate requiring ownership, capacity, milestones, measures, stop
  conditions, and rollback;
- an adaptive cycle that creates a new immutable successor when observed pain
  crosses declared triggers;
- definition-normalized international comparison; and
- a complete but held Taxlane evidence-pack candidate that cannot admit,
  allocate, price, or release itself.

These features are deterministic Rust programs with closed input contracts.
They use public aggregate evidence or clearly labelled synthetic examples—never
person records.

## What the demonstrations reveal

The included examples make several important distinctions concrete.

### Better administration is valuable, but it is not benefit adequacy

In a fictional 100,000-person Cedar cohort, the first service-path assessment
finds ten concerns. A bounded administrative alternative resolves nine of
them, leaving retirement income replacement unresolved. A second assessment
then shows that the service-only improvement changes none of the six adequacy
observations.

That is the core ANCHOR insight: fixing access friction and fixing the benefit
promise are related, but different, jobs.

### Retirement and disability cannot be collapsed into one average

The realization demonstration reports 89% for its fictional retirement path
and 68% for its disability path. It preserves the gap rather than averaging it
away, and it never labels an unrealized benefit as savings.

### Fiscal balance, human adequacy, and delivery are simultaneous constraints

The accounting demonstration reconciles fictional OASI and DI ledgers
separately and then combines them with zero residual. The alternative
comparison evaluates no-change, service-only, targeted-relief, and
balanced-adjustment hypotheses without choosing one. The delivery gate then
holds any hypothesis that lacks accountable ownership, operational capacity,
measurement, transition funding, rights protection, stop conditions, or
rollback.

### Peer evidence becomes comparable without becoming prescriptive

The peer slice compares US and OECD-38 mandatory-public pension replacement
rates under the same definition. Voluntary pension context remains separate,
so unlike measures are not silently combined and a peer average cannot become
an automatic US target.

## From question to evidence

| Stage | Question ANCHOR can answer | Demonstrated feature |
|---|---|---|
| SEM-001 | Where does a fictional retirement or disability service path create pain? | Eleven visible service facets and a bounded administrative comparison |
| SEM-002 | Which adequacy problems affect which fictional cohorts? | Six non-composite adequacy facets across 100,000 fictional people |
| SEM-003 | What official aggregate baseline is admitted? | SSA 2025 Statistical Supplement highlights covering 2024 activity |
| SEM-004 | Does a finding persist under explicit stress and recovery assumptions? | Immutable ten-year scenario comparison |
| SEM-005 | How much of an authorized promise becomes delivered payment? | Separate retirement and disability realization |
| SEM-006 | Do program stocks and flows reconcile? | Separate OASI/DI ledgers and combined zero-residual accounting |
| SEM-007 | What does each bounded alternative improve, worsen, or leave unresolved? | Four alternatives; no automatic selection |
| SEM-008 | Who receives benefit and who carries cost or burden? | Six-group, zero-net incidence map |
| SEM-009 | Is the idea deliverable enough to test? | Owner, capacity, milestones, measures, rights, stop, and rollback gate |
| SEM-010 | How does the model learn without rewriting history? | Triggered immutable successor |
| SEM-011 | How does the US compare on a like-for-like basis? | Definition-normalized OECD comparison |
| SEM-012 | Is the evidence complete enough for external review? | Held, non-admitted LaneEvidencePack candidate |

The admitted public aggregate example uses the
[Social Security Administration's 2025 Annual Statistical Supplement highlights](https://www.ssa.gov/policy/docs/statcomps/supplement/2025/highlights.html).
It reconciles 68.5 million beneficiaries, $1.4714 trillion in 2024 benefits,
and $7.4 billion in administration. Those aggregates establish scale; they do
not establish cohort adequacy.

## Start here

Install the pinned Rust 1.95.0 toolchain, then run one bounded example before
reading the full program record. The first command tests access and service;
the second keeps adequacy separate; the third shows the held external handoff.

Assess the fictional service path:

```powershell
cargo +1.95.0 run --locked --offline -q -p anchor-service-slice --bin anchor -- assess fixtures/synthetic/cohort-service-path.fixture
```

Compare its separate adequacy distribution:

```powershell
cargo +1.95.0 run --locked --offline -q -p anchor-adequacy-slice --bin anchor-adequacy -- compare fixtures/synthetic/cohort-adequacy-distribution.fixture
```

Replay the culminating held handoff:

```powershell
cargo +1.95.0 run --locked --offline -q -p anchor-program --bin anchor-program -- sem-012 fixtures/synthetic/held-taxlane-pack.fixture
```

Each command emits deterministic JSON with its evidence state, measured result,
limits, holds, and explicit no-authority fields. Exact commands for SEM-003
through SEM-012 are recorded in
[the VTRACE work packages](docs/vtrace/WORK_PACKAGES.md).

## Why the Taxlane handoff is held

ANCHOR owns retirement and disability evidence; it does not own the national
allocation or rate decision. Its SEM-012 artifact packages:

- need and outcome ranges;
- program accounting and transition effects;
- cohort and stakeholder distribution;
- delivery confidence and controls;
- rights floors;
- uncertainty, overlap, dissent, and unresolved holds; and
- explicit proof that the pack cannot admit or emit itself.

This gives Taxlane better evidence without allowing ANCHOR to turn research
into policy by itself. Savings are not realized until delivery evidence proves
them, and any future budget adjustment must be reconsidered as outcomes and
pain change.

## Reuse boundary

ANCHOR is intentionally a specialist retirement-and-disability evidence
product, not a general benefits, actuarial, eligibility, or policy library. Its
crates, fixtures, cohort semantics, adequacy thresholds, and held
`LaneEvidencePack` candidate remain product-owned. The Taxlane handoff is
explicitly non-admitted, so it is not a downstream adoption record; no external
manifest or consumer-owned compatibility test protects an ANCHOR contract.

Reuse the evidence discipline and no-authority pattern by adaptation, not by
embedding ANCHOR's domain models. A direct contract should graduate only after
a named external admission process pins a versioned aggregate schema and proves
privacy, rights, actuarial, migration, and rollback boundaries in the consumer
repository.

## Trust and validation

ANCHOR is governed by VTRACE and reviewed through actuarial, disability-access,
benefits-operations, labor, adequacy, public-finance, due-process, privacy,
rights, numeracy, citation, editorial, and stakeholder roles. Missing or stale
evidence is held, never converted to zero. Dissent and null results remain
visible.

The repository pins Rust 1.95.0. Native assessment crates use no third-party
Rust dependencies; the browser adapter uses pinned wasm-bindgen 0.2.127.

```powershell
cargo +1.95.0 test --locked --offline --workspace --all-targets
```

Expected result on this branch: **48 passed, 0 failed**—12 review-kernel tests,
5 tests for each of the first two product slices, 23 tests for SEM-003 through
SEM-012 including source queries, and 3 browser-adapter tests.

## What remains

The current achievement is a complete bounded semantic program, not a complete
national model. The next substantive work is to widen and independently review
the public aggregate corpus, add certified actuarial evidence, test a
representative real-world aggregate scenario, and submit a handoff to an
external admission process. None of those steps requires person-level data.

## Repository guide

- [Product plan](PRODUCT_PLAN.md) — thesis, product shape, and current boundary.
- [Program completion record](docs/program/SEMANTIC_DELIVERIES_003_012.md) —
  feature sequence and final audit evidence.
- [Mission](docs/vtrace/MISSION.md) — purpose, outcomes, exclusions, and authority.
- [Implementation plan](docs/vtrace/IMPLEMENTATION_PLAN.md) — package order and gates.
- [Work packages](docs/vtrace/WORK_PACKAGES.md) — exact feature contracts.
- [Verification](docs/vtrace/VERIFICATION.md) and
  [validation](docs/vtrace/VALIDATION.md) — proof and outcome checks.
- [Role panel](.roles/ROLE.md) — substantive, editorial, assurance, and stakeholder review.

## Boundary

ANCHOR is a research and tooling repository. It is not an official plan,
benefit calculator, actuarial certification, legal opinion, individual
eligibility decision, savings claim, rate instruction, or public release. Its
public evidence corpus is deliberately small; its cohort, scenario,
accounting, alternative, delivery, and handoff demonstrations are synthetic.

## License

ANCHOR uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.

Editing a draft during engine initialization keeps its fifteen-second loading
deadline active, so a stalled engine still exposes Retry. See
[WP-WEB-003](docs/vtrace/WP_WEB_003.md) for the bounded recovery contract.
