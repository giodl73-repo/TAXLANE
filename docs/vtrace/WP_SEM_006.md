# WP-SEM-006 — Reconciled program accounting

Status: `implemented; exit evidence pending final program audit`

SEM-006 maintains separate fictional OASI and DI stock-flow ledgers, checks
units and price basis, reconciles opening stock plus inflows minus benefits and
administration to reported closing stock, and rejects every residual.

Command: `cargo +1.95.0 run --locked --offline -q -p anchor-program --bin anchor-program -- sem-006 fixtures/synthetic/program-accounting.fixture`.

The fixture is illustrative accounting, not an actuarial projection. No
financing, benefit, policy, Taxlane, rate, or release authority is created.
