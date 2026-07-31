# Pulse 02 — official VBA program-scale baseline

Added a replayable FY2025 VBA obligation baseline that reconciles six published
program categories to the report total and exposes concentration without
calling it overfunding, performance, continuity, or savings. The accompanying
Taxlane pack has no candidate and keeps every fiscal decision held.

Validation:

```powershell
cargo fmt --check
cargo test --all-targets
cargo run --quiet -- official-baseline fixtures/official/va-vba-abr-2025-program-scale.tsv
cargo run --quiet -- official-held-pack fixtures/official/va-vba-abr-2025-program-scale.tsv
```
