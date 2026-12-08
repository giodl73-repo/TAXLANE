# WP-SEM-007 — Adequacy-solvency alternative comparison

Status: `implemented; bounded exit evidence recorded`

SEM-007 compares no-change, service-only, targeted-relief, and balanced
adjustment hypotheses across adequacy, annual balance, transition cost,
delivery, and rights floors. It exposes deltas and holds failed floors but
selects no alternative and claims no realizable savings.

Command: `cargo +1.95.0 run --locked --offline -q -p anchor-program --bin anchor-program -- sem-007 fixtures/synthetic/adequacy-solvency-alternatives.fixture`.
