# WP-SEM-011 — Normalized international pension comparison

Status: `implemented; exit evidence pending final program audit`

SEM-011 compares United States and OECD-38 full-career gross replacement rates
at low, average, and high earnings using the same mandatory-public definition.
Voluntary-pension context is retained separately with its coverage assumption.
Peer gaps remain diagnostic and cannot become targets.

Official source: OECD, *Pensions at a Glance 2025*, Table 4.2.

Command: `cargo +1.95.0 run --locked --offline -q -p anchor-program --bin anchor-program -- sem-011 fixtures/public/oecd-pensions-2025.fixture`.
