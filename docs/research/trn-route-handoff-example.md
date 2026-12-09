# TRN example: ROUTE's I-80 relay scenario

The transportation maintenance and safety track receives this scenario as
**Context** under the [network evidence intake contract](network-evidence-intake-contract.md).

| Receipt field | Review record |
| --- | --- |
| Producer and revision | NETWORK owns ROUTE. Use its pinned [transport pilot receipt](https://github.com/giodl73-repo/NETWORK/blob/4782553bfb2c6c36b375b1d3e59fbb748148dab4/context/waves/2026-12-08-foundation/transport-pilot-receipts.md), which identifies the original project pin and tracks the input file. |
| Scope | I-80, New York to Los Angeles, annual-average model conditions, 10,000 seeded trips, seed 42. |
| Baseline and alternative | Solo driving versus relay staffing on general-purpose lanes. |
| Operational result | The modeled commitment window falls from 87 to 58 hours, a difference of 29 hours on the same corridor and scope. |
| Evidence status | NETWORK records two matching native runs. Corridor observations and station availability still need validation. The station price is a model input. |
| TAXLANE disposition | Keep the result as context for reliability. Keep the service floor, fiscal year, payer, implementation and recurring costs, and overlap review open. Fiscal effect remains unscored. |

From the pinned NETWORK checkout, change to the ROUTE project and run:

    cargo +1.95.0 run --locked -q -p route -- od ny-la --trips 10000 --seed 42

Compare the displayed commitment windows with the retained receipt. A later
submission can propose a service floor once it identifies the affected service
population, threshold, and evidence. The 29-hour difference stays in operational
units. The [transportation baseline path](../reading/transportation-pilot-baseline-path-contract.md)
continues to own fiscal inputs.
