# ANCHOR

**Retirement and Disability 2.0 — measure whether earned benefits are adequate,
accessible, dependable, and financially sustainable.**

An earned benefit is not genuinely available if a person cannot understand,
claim, receive, correct, appeal, or rely on it when needed. ANCHOR treats
retirement and disability as a complete public service and solvency system—not
merely a benefit table or annual account balance.

## Baseline summary

| Area | Established baseline |
|---|---|
| Public question | Can aggregate cohorts obtain adequate benefits through understandable, timely, accurate, appealable service paths while the system remains solvent? |
| Evidence boundary | Public aggregate or clearly synthetic evidence only; no person records or individual determinations. |
| Systems baseline | Mission, CONOPS, requirements, specification, architecture, interfaces, design, package boundaries, verification, validation, and code-rigor controls are defined and traceable. |
| Working Rust | `anchor-review`, a deterministic, dependency-free review kernel that validates identities, evidence state, findings, role decisions, history, and acceptance posture. |
| Verified checkpoint | The accepted review substrate passes 12 Rust tests covering complete, held, rejected, stale, adversarial, history, determinism, self-approval, static-surface, and no-authority cases. |
| Parked next gate | `codex/wp-tst-001-r26` contains the accepted and entered R26 test-harness contract. Its implementation remains the next step. |
| Product status | Twelve bounded semantic slices are executable, spanning service and adequacy through admitted public aggregates, scenarios, realization, accounting, alternatives, distribution, delivery, adaptation, peers, and a held Taxlane candidate. |

## Features available now

ANCHOR now has twelve retirement/disability features in addition to its review
kernel. The `anchor assess` command reads a closed, aggregate-only cohort
fixture, evaluates eleven separately visible retirement and disability
service facets, and compares the baseline with one bounded administrative
alternative. Missing or stale observations are held rather than treated as
zero or converted into a favorable composite score.

In the included fictional 100,000-person Cedar cohort, the baseline exposes
ten service concerns. The alternative resolves nine administrative concerns,
leaving retirement income replacement as the one remaining concern. This
means the feature can distinguish a service-path improvement from a benefit
adequacy problem; it does not imply that the fictional program is adequate.

The `anchor-adequacy compare` command then keeps six adequacy facets separate
across three fictional cohorts. In the included 100,000-person distribution,
income replacement and housing affordability concern all 100,000 people;
poverty and health-cost protection concern 60,000; longevity resilience
concerns 40,000; and caregiving support concerns 25,000. A service-only
comparator changes none of these adequacy observations.

## Retirement and disability feature scorecard

| User-visible capability | Status |
|---|---|
| Load a source-labelled public aggregate retirement/disability mini-corpus | **Built in SEM-003** |
| Define safe-synthetic aggregate cohorts and bounded comparators | **Built across two slices** |
| Measure six separate fictional adequacy facets and affected populations | **Built in second slice** |
| Assess retirement notice, claim, decision, payment-accuracy, and appeal facets | **Built in first slice** |
| Assess disability notice, accommodation, decision, payment-continuity, and appeal facets | **Built in first slice** |
| Preserve current, stale, missing, and not-applicable evidence states | **Built in first slice** |
| Trace payment realization and reconcile separated program accounting | **Built in SEM-005–006** |
| Compare constrained alternatives, distribution, and delivery feasibility | **Built in SEM-007–009** |
| Run adaptive successor cycles and normalized international comparisons | **Built in SEM-010–011** |
| Produce a held, non-admitted TAXLANE evidence candidate | **Built in SEM-012** |

**Bottom line:** ANCHOR has completed exactly twelve bounded semantic slices. It
can show where a fictional aggregate cohort's service path creates pain and
which adequacy problems persist across fictional cohorts after service-only
improvement. It cannot generalize those results to a real population or set
benefits, policy, spending, savings, or tax rates.

## First feature milestone achieved

The safe-synthetic cohort and service-path assessment now:

- ingest a fictional aggregate cohort with no names, accounts, earnings
  records, medical records, or other person-level data;
- represent a versioned retirement scenario and a separate disability
  scenario rather than allowing one path to inherit the other's assumptions;
- measure distinct adequacy, access, timeliness, accuracy, administrative
  burden, payment-continuity, review, and appeal facets;
- preserve missing, stale, incompatible, and non-composable evidence instead
  of manufacturing a single favorable score;
- trace a synthetic service path from understandable notice through claim,
  decision, payment, correction, review, and appeal;
- compare the baseline with one bounded administrative alternative, such as a
  clearer notice or shorter verified handoff, without changing eligibility or
  benefit rules; and
- emit a source-labelled assessment showing measured results, held results,
  blockers, cohort distribution, and the limits of any fiscal interpretation.

A user can run:

```powershell
cargo +1.95.0 run --locked --offline -q -p anchor-service-slice --bin anchor -- assess fixtures/synthetic/cohort-service-path.fixture
```

and receive a deterministic JSON artifact answering: **Which parts of this
fictional cohort's benefit promise appear adequate and accessible, which parts
are held for missing evidence, and where does the service path create pain?**

It does not calculate an individual's benefit, decide eligibility, interpret
medical evidence, recommend a tax rate, or claim program-wide savings.

## Second feature milestone achieved

The safe-synthetic adequacy distribution:

- evaluates three aggregate cohorts totaling 100,000 fictional people;
- retains poverty, income, housing, health-cost, caregiving, and longevity
  facets independently;
- reports the population affected or held under each facet rather than a
  composite score;
- rejects person-shaped and unknown inputs;
- holds missing or stale evidence without converting it to zero; and
- rejects any service-only comparator that changes adequacy evidence.

Replay it with:

```powershell
cargo +1.95.0 run --locked --offline -q -p anchor-adequacy-slice --bin anchor-adequacy -- compare fixtures/synthetic/cohort-adequacy-distribution.fixture
```

The result demonstrates a product distinction: better service can improve
access, but it does not by itself change whether aggregate benefits address
income, housing, health, caregiving, or longevity needs.

## SEM-003 through SEM-012 achieved

| Slice | Executed feature achievement |
|---|---|
| SEM-003 | Admits SSA's 2025 Statistical Supplement aggregate record and reconciles 68.5 million beneficiaries, $1.4714 trillion in 2024 benefits, and $7.4 billion in administration without inferring cohort adequacy. |
| SEM-004 | Compares immutable baseline, stress, and recovery demographic/economic/service scenarios over ten years without assigning probabilities. |
| SEM-005 | Keeps retirement and disability realization separate: the fixture realizes 89% and 68%, respectively, and never treats unrealized benefits as savings. |
| SEM-006 | Reconciles fictional OASI and DI stock-flow ledgers independently, then combines them with zero residual. |
| SEM-007 | Compares no-change, service-only, targeted-relief, and balanced-adjustment hypotheses across adequacy, annual balance, transition cost, delivery, and rights—without selecting one. |
| SEM-008 | Maps benefit, burden, and cost incidence across six stakeholder groups and rejects any incidence that does not net to zero. |
| SEM-009 | Requires owner, capacity, milestones, measures, cadence, transition cost, rights floor, stop, and rollback before a hypothesis becomes delivery-testable research. |
| SEM-010 | Converts observed adequacy and balance triggers into exactly one immutable successor; current state is never mutated or retried in place. |
| SEM-011 | Compares US and OECD-38 mandatory-public replacement rates under the same definition and keeps voluntary-pension assumptions separate. |
| SEM-012 | Builds a complete held LaneEvidencePack candidate with ranges, delivery, rights, distribution, uncertainty, overlap, dissent, and holds; it cannot admit or emit itself. |

Run any program slice with:

```powershell
cargo +1.95.0 run --locked --offline -q -p anchor-program --bin anchor-program -- sem-012 fixtures/synthetic/held-taxlane-pack.fixture
```

Replace `sem-012` and the fixture with the exact command recorded in
`docs/vtrace/WP_SEM_003.md` through `WP_SEM_012.md`.

## What the finished system is intended to show

Once the semantic packages and aggregate corpus are implemented, ANCHOR is
designed to support questions such as:

- Which cohorts face inadequate replacement income or unusually high access
  burdens?
- Where do disability applications, evidence requirements, accommodations,
  decisions, payments, corrections, reviews, or appeals break down?
- Which administrative reforms improve timeliness and accuracy without
  weakening due process or shifting burden to claimants and employers?
- Which financing or delivery alternatives remain adequate across explicit
  demographic, economic, and service scenarios?

These are intended examples, not current findings.

## Verify the working baseline

The repository pins Rust 1.95.0 and has no third-party Rust dependencies.

```powershell
cargo +1.95.0 test --locked --offline --workspace --all-targets
```

Expected result on this branch: **43 passed, 0 failed**—12 review-kernel tests,
5 tests for each of the first two slices, and 21 program tests for SEM-003
through SEM-012.

## Repository map

- [Product plan](PRODUCT_PLAN.md) — thesis, intended product shape, and current boundary.
- [Mission](docs/vtrace/MISSION.md) — purpose, outcomes, exclusions, and authority.
- [Implementation plan](docs/vtrace/IMPLEMENTATION_PLAN.md) — package order and entry/exit gates.
- [Work packages](docs/vtrace/WORK_PACKAGES.md) — exact ownership and dependency allocation.
- [Verification](docs/vtrace/VERIFICATION.md) and [validation](docs/vtrace/VALIDATION.md) — required proof and outcome checks.
- [Role panel](.roles/ROLE.md) — actuarial, disability, operations, finance, labor, privacy, rights, editorial, and stakeholder review.

## Relationship to TAXLANE

ANCHOR is the retirement/disability evidence owner. It may eventually prepare a
held, source-labelled handoff describing verified needs, tradeoffs, delivery
confidence, and fiscal effects. It does not admit that evidence, allocate a
budget, or set a tax rate; those decisions remain outside this repository.

## Boundary

ANCHOR is a bounded semantic research and tooling repository. It is not an
official plan, benefit calculator, actuarial certification, legal advice,
individual eligibility decision, savings claim, rate instruction, or public
release. Its achieved public evidence is a deliberately small aggregate
mini-corpus; its scenarios, accounting, alternatives, delivery, and handoff
examples remain safe-synthetic. A general corpus, actuarial certification,
official policy model, admitted Taxlane handoff, and flagship real-world
scenario remain future work.
