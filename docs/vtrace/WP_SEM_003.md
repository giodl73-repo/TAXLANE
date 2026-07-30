# WP-SEM-003 — Public aggregate mini-corpus

Status: `implemented; exit evidence pending final program audit`

Date: 2026-07-30

## Scope

Admit and replay one source-labelled SSA aggregate record, verify closed
provenance and basic arithmetic consistency, and emit a deterministic corpus
artifact without inferring cohort adequacy or individual state.

## Exit evidence

- Official source: SSA Annual Statistical Supplement 2025 highlights, program
  aggregates for 2024.
- Feature tests cover official admission, reconciliation, stale/domain/person
  rejection, determinism, and no authority.
- Exact command: `cargo +1.95.0 run --locked --offline -q -p anchor-program --bin anchor-program -- sem-003 fixtures/public/ssa-2025-highlights.fixture`.

No public-data acquisition, person record, adequacy inference, projection,
policy, Taxlane action, rate, or release follows from this work package.
