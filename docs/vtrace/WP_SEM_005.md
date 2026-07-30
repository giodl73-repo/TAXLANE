# WP-SEM-005 — Benefit realization paths

Status: `implemented; exit evidence pending final program audit`

SEM-005 traces aggregate retirement and disability from authorization through
notice, completed claim, decision, and realized payment, with payment-error,
correction, and appeal custody. Funnels conserve population and remain
separate; unrealized benefits never become savings.

Command: `cargo +1.95.0 run --locked --offline -q -p anchor-program --bin anchor-program -- sem-005 fixtures/synthetic/benefit-realization.fixture`.

No individual eligibility, payment action, policy, savings, Taxlane, rate, or
release authority is created.
