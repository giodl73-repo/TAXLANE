# WP-SEM-008 — Stakeholder distribution and incidence

Status: `implemented; exit evidence pending final program audit`

SEM-008 keeps retirees, disabled claimants, workers, caregivers, employers,
and future beneficiaries/taxpayers separate. It reports population, benefit
change, administrative burden, and reconciled cost incidence without a
composite priority score or hidden cost shift.

Command: `cargo +1.95.0 run --locked --offline -q -p anchor-program --bin anchor-program -- sem-008 fixtures/synthetic/stakeholder-incidence.fixture`.
