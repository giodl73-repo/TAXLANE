# WP-SEM-010 — Adaptive budgeting successor cycle

Status: `implemented; exit evidence pending final program audit`

SEM-010 evaluates observed adequacy, annual-balance, and service-realization
triggers and creates exactly one immutable successor rank and action. It
forbids in-place mutation, silent retention after a trigger, and same-
invocation retry.

Command: `cargo +1.95.0 run --locked --offline -q -p anchor-program --bin anchor-program -- sem-010 fixtures/synthetic/adaptive-budget-cycle.fixture`.
