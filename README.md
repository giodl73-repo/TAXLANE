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

## Validated engineering evidence

These figures describe the accepted foundation, not retirement or disability
outcomes:

| Measure | Validated result | What it establishes |
|---|---:|---|
| Rust tests | **12 passed, 0 failed** | Complete, held, rejected, stale, adversarial, history, determinism, self-approval, static-surface, and no-authority behavior executes successfully. |
| Evidence lifecycle states | **10 explicit states** | Planned, absent, executed, passed, failed, stale, conflicted, held, rejected, and superseded evidence cannot be silently collapsed together. |
| Finding severities | **4 levels** | Critical, major, minor, and editorial findings receive distinct treatment. |
| Finding dispositions | **5 explicit outcomes** | Open, remediated, deferred, accepted-risk, and rejected history remains auditable. |
| Review votes | **3 outcomes** | Pass, hold, and reject remain distinct; a hold cannot be counted as partial approval. |
| Controlled systems baseline | **67 requirements, 61 specifications, 18 design decisions, 13 interfaces, 10 packages, 20 invariants, and 40 code-rigor constraints** | The future semantic system has explicit ownership and gates rather than an informal feature list. |
| Third-party Rust dependencies | **0** | The accepted review kernel is deterministic and dependency-free. |

The practical capability is narrow but important: ANCHOR can already determine
whether a digest-bound research package has sufficient current evidence,
independent decisions, resolved findings, and preserved history to recommend
external acceptance. It cannot calculate a benefit, determine eligibility, or
declare a policy successful.

## What ANCHOR has succeeded at

ANCHOR has converted a broad policy idea into an implementable, reviewable
systems contract. The controlled baseline allocates 67 requirements, 61
specification identities, 18 design decisions, 13 interfaces, 10 packages, 20
invariants, and 40 code-rigor constraints without silently granting policy or
benefit authority.

The working review kernel provides a concrete trust boundary:

- incomplete, stale, conflicting, or rejected evidence cannot be promoted;
- findings and dissent remain visible instead of being averaged away;
- authors cannot approve their own work;
- accepted history is immutable and successor-bound;
- review output cannot become an eligibility, benefit, rate, or release action.

This is foundational infrastructure, not just documentation. It establishes
the rules under which later adequacy, disability-access, service-path,
employer, payment, accounting, alternative, delivery, and handoff packages can
produce evidence that remains reproducible and auditable.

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
