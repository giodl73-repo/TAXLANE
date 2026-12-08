# WP-SEM-002 — Safe-synthetic cohort adequacy distribution

Status: `implemented; bounded exit evidence recorded`

Date: 2026-07-30

## Single semantic scope

This work package authorizes exactly one semantic vertical slice: ingest one
closed safe-synthetic fixture containing several aggregate cohorts, assess six
separate adequacy facets for each cohort, preserve the population distribution
of every concern or hold, and prove that a service-only comparator does not
alter adequacy observations.

It does not authorize a public corpus, person record, eligibility or benefit
calculation, actuarial projection, accounting or solvency engine, policy
alternative, optimization, savings claim, handoff, Taxlane action, rate, or
release.

## Exact implementation paths

- `Cargo.toml`
- `Cargo.lock`
- `crates/anchor-adequacy-slice/Cargo.toml`
- `crates/anchor-adequacy-slice/src/lib.rs`
- `crates/anchor-adequacy-slice/src/main.rs`
- `fixtures/synthetic/cohort-adequacy-distribution.fixture`
- `PRODUCT_PLAN.md`
- `docs/vtrace/IMPLEMENTATION_PLAN.md`
- `docs/vtrace/WORK_PACKAGES.md`
- `README.md`
- this work-package record

## Required behavior

- Closed, bounded, dependency-free parsing rejects unknown and person-shaped
  fields and requires unique aggregate cohort identifiers.
- Poverty protection, income replacement, housing affordability, health-cost
  protection, caregiving support, and longevity resilience remain separate.
- Current values may pass or identify concern; missing and stale evidence hold
  and never become zero, pass, or an omitted population.
- Each facet reports affected aggregate population; no composite cohort score
  or average may hide a concern or held tail.
- A service-only comparator must preserve every adequacy observation exactly.
- Output is deterministic JSON with explicit no individual, policy, fiscal,
  Taxlane, or release authority.

## Verification and exit

Run format, workspace compilation, Clippy with warnings denied, all tests,
documentation, and the exact CLI example. Exit requires a replayable fixture
to expose different pain across at least three cohorts, retain all six facets,
prove service-only adequacy invariance, exercise held evidence and privacy
closure, and emit no composite or unauthorized recommendation.

Rollback is a revert of the single implementation commit. No TRACKER pointer
change belongs in that commit.

## Exit evidence — 2026-07-30

- Workspace format, compilation, Clippy with warnings denied, tests, and
  documentation completed successfully with Rust 1.95.0 offline and locked.
- Tests: 22 passed, 0 failed (12 review-kernel; 5 service-slice; 5
  adequacy-distribution-slice).
- The replayable 100,000-person fictional distribution reports income and
  housing concerns affecting 100,000; poverty and health-cost concerns
  affecting 60,000; longevity concerns affecting 40,000; and caregiving
  concerns affecting 25,000.
- The three cohorts retain distinct concern counts of 3, 4, and 5; no
  composite score is emitted.
- Negative tests prove service-only adequacy invariance, held population
  retention, closed parsing, deterministic replay, and explicit zero
  individual, benefit, policy, fiscal, Taxlane, or release authority.
