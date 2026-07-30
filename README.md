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
| Product status | One bounded semantic feature is executable: a safe-synthetic aggregate cohort can be assessed across separate retirement and disability service paths and compared with one administrative alternative. |

## Features available now

ANCHOR now has one retirement/disability feature in addition to its review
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

## Retirement and disability feature scorecard

| User-visible capability | Status |
|---|---|
| Load a public aggregate retirement/disability corpus | **Not built** |
| Define one safe-synthetic aggregate cohort and bounded alternative | **Built** |
| Measure fictional retirement replacement income against an explicit synthetic threshold | **Built in first slice** |
| Assess retirement notice, claim, decision, payment-accuracy, and appeal facets | **Built in first slice** |
| Assess disability notice, accommodation, decision, payment-continuity, and appeal facets | **Built in first slice** |
| Preserve current, stale, missing, and not-applicable evidence states | **Built in first slice** |
| Model employer handoffs, payment integrity, accounting, or solvency | **Not built** |
| Compare constrained reforms, delivery plans, or fiscal effects | **Not built** |
| Produce a held TAXLANE evidence handoff | **Not built** |

**Bottom line:** ANCHOR has completed exactly one bounded semantic slice. It can
show where a fictional aggregate cohort's retirement/disability service path
creates pain and whether a specified administrative alternative addresses it.
It cannot generalize that result to a real population or set benefits, policy,
spending, savings, or tax rates.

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

Expected result on this branch: **17 passed, 0 failed**—12 review-kernel tests
and 5 semantic-slice tests.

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

ANCHOR is an early semantic research and tooling repository. It is not an
official plan, benefit calculator, actuarial certification, legal advice,
individual eligibility decision, savings claim, rate instruction, or public
release. Its achieved result is limited to the included safe-synthetic cohort;
a public aggregate corpus, general model, fiscal analysis, and flagship real-
world scenario remain future work.
