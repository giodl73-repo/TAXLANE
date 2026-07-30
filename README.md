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
| Product status | No cohort model, benefit simulation, aggregate corpus, savings result, policy recommendation, or Taxlane handoff has been accepted yet. |

## Features available now

ANCHOR currently has one usable cross-cutting feature: a Rust library can
evaluate a fully constructed research-review packet and return one of three
non-authoritative outcomes—**pass recommended**, **hold**, or **reject**. It
preserves evidence state, findings, independent role decisions, dissent, and
accepted history while preventing self-approval.

That is a review feature. It is not yet a retirement or disability analysis
feature.

## Retirement and disability feature scorecard

| User-visible capability | Status |
|---|---|
| Load a public aggregate retirement/disability corpus | **Not built** |
| Define cohorts and versioned policy/economic scenarios | **Not built** |
| Measure benefit adequacy or replacement income | **Not built** |
| Model retirement claiming, payment, correction, review, and appeal paths | **Not built** |
| Model disability application, accommodation, decision, payment, and appeal paths | **Not built** |
| Measure administrative delay, burden, accuracy, or access | **Not built** |
| Model employer handoffs, payment integrity, accounting, or solvency | **Not built** |
| Compare constrained reforms, delivery plans, or fiscal effects | **Not built** |
| Produce a held TAXLANE evidence handoff | **Not built** |

**Bottom line:** ANCHOR has an accepted review feature and a detailed product
contract, but it has **zero completed retirement/disability semantic features**.
The README will claim those features only after they execute against aggregate
or safe-synthetic inputs and produce reproducible outputs.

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

Expected result at the accepted review baseline: **12 passed, 0 failed**.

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

ANCHOR is a foundation-stage research and tooling repository. It is not an
official plan, benefit calculator, actuarial certification, legal advice,
individual eligibility decision, savings claim, rate instruction, or public
release. The repository demonstrates a trustworthy foundation; the semantic
product and flagship aggregate scenario remain future work.
