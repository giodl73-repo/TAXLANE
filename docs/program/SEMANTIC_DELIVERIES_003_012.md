# ANCHOR semantic deliveries 003–012

Status: `complete; repository audit recorded`

Each row is one executable vertical feature, one isolated commit, and one
named branch. All inputs are public aggregate or clearly synthetic. No row
authorizes person records, individual decisions, official policy, Taxlane
admission, allocation, rates, or release.

| Delivery | Feature result | Direct predecessor |
|---|---|---|
| SEM-003 | Admitted, cited public aggregate mini-corpus | SEM-002 |
| SEM-004 | Versioned demographic/economic/service scenarios | SEM-003 |
| SEM-005 | Benefit authorization-to-payment realization | SEM-004 |
| SEM-006 | Reconciled program and solvency accounting | SEM-005 |
| SEM-007 | Adequacy/solvency alternative comparison | SEM-006 |
| SEM-008 | Beneficiary/worker/caregiver/employer/taxpayer incidence | SEM-007 |
| SEM-009 | Delivery ownership, capacity, milestones, stop, rollback | SEM-008 |
| SEM-010 | Observed trigger to immutable successor cycle | SEM-009 |
| SEM-011 | Definition-normalized international peer comparison | SEM-010 |
| SEM-012 | Held, non-admitted Taxlane evidence pack | SEM-011 |

Every exit requires deterministic CLI output, closed parsing, explicit
missing/stale/incompatible behavior, adversarial rejection, feature-level
tests, README evidence, and explicit no-authority fields.

## Final audit evidence

On 2026-07-30, the locked and offline full workspace passed formatting,
`cargo check`, warnings-as-errors `cargo clippy`, all 43 tests, and
`cargo doc --no-deps`. The ten program slices account for 21 of those tests.
