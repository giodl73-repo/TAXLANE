# WP-SEM-004 — Versioned aggregate scenarios

Status: `implemented; exit evidence pending final program audit`

SEM-004 compares baseline, stress, and recovery demographic/economic/service
conditions over an explicit horizon. It requires a successor version, exposes
every assumption, assigns no probability, and labels its pressure index as
illustrative rather than actuarial.

Command: `cargo +1.95.0 run --locked --offline -q -p anchor-program --bin anchor-program -- sem-004 fixtures/synthetic/aggregate-scenarios.fixture`.

No benefit, policy, fiscal, Taxlane, rate, or release authority is created.
