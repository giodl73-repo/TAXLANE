# Pulse 01 — official claims-policy candidate

Added a product feature crate that parses and reconciles CBO's FY2026-FY2035
annual outlay path for H.R. 2137. The feature emits a compact baseline and a
held Taxlane pack.

The result distinguishes $173M of claims, appeals, IT, study, and court costs
from the -$145M pension/Medicaid interaction. The combined score is a $28M net
cost, not a savings result. H.R. 2137 is reported but not enacted, and the pack remains
blocked on enactment, appropriations, observed outcomes, reviewed service
floors, and implementation feasibility.

Validation:

```powershell
cargo fmt --check
cargo test --all-targets
cargo test --workspace --all-targets
cargo run --quiet -- candidate-baseline fixtures/official/cbo-hr2137-2025-cost-estimate.tsv
cargo run --quiet -- candidate-held-pack fixtures/official/cbo-hr2137-2025-cost-estimate.tsv
```
