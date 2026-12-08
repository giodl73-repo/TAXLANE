# WP-SEM-001 — Safe-synthetic cohort service-path slice

Status: `implemented; bounded exit evidence recorded`

Date: 2026-07-30

## Single semantic scope

This work package authorizes exactly one semantic vertical slice: ingest one
closed safe-synthetic aggregate cohort fixture, assess separate retirement and
disability service-path facets for a baseline and one administrative
alternative, and emit one deterministic research-only artifact.

The slice may implement scenario, adequacy, and service-path meaning only to
the minimum needed for this one end-to-end assessment. It does not authorize a
general corpus, individual record, eligibility rule, benefit calculator,
medical interpretation, accounting/solvency engine, optimization, delivery
plan, handoff, Taxlane action, rate, savings claim, or release.

## Exact implementation paths

- `Cargo.toml`
- `Cargo.lock`
- `crates/anchor-service-slice/Cargo.toml`
- `crates/anchor-service-slice/src/lib.rs`
- `crates/anchor-service-slice/src/main.rs`
- `fixtures/synthetic/cohort-service-path.fixture`
- `README.md`
- this work-package record

## Required behavior

- Closed, dependency-free parsing rejects unknown or person-shaped fields.
- Retirement and disability facets remain separate.
- Current values may pass or identify concern; missing and stale values hold
  and never become zero.
- No composite favorable score hides a failing or held facet.
- The bounded alternative changes administrative facets only and preserves
  unchanged benefit meaning.
- Output is deterministic JSON with explicit no-authority fields.

## Verification and exit

Run format, workspace compilation, Clippy with warnings denied, all tests,
documentation, and the exact CLI example. Exit requires the synthetic fixture
to show baseline pain, bounded improvement, one deliberately unresolved
adequacy concern, deterministic replay, privacy closure, and zero individual,
policy, fiscal, Taxlane, or release authority.

Rollback is a revert of the single implementation commit. No TRACKER pointer
change belongs in that commit.

## Exit evidence — 2026-07-30

- Workspace format, compilation, Clippy with warnings denied, tests, and
  documentation completed successfully with Rust 1.95.0 offline and locked.
- Tests: 17 passed, 0 failed (12 review-kernel; 5 semantic-slice).
- The replayable fixture reports 10 baseline concerns, 1 baseline pass, 9
  improved administrative facets, and 1 deliberately unresolved retirement
  replacement concern in the alternative.
- Parser and negative-state tests prove person-shaped fields are rejected and
  missing or stale evidence is held rather than converted to zero.
- Canonical-output tests prove deterministic replay and explicit false values
  for individual decision, benefit calculation, policy recommendation,
  and Taxlane action authority.
