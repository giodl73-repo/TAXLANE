# Follow a transportation budget change

Use the FY2025 budget explorer to see how a transportation funding assumption
changes the annual financing gap. Then review two scenarios from NETWORK to see
what evidence a real intervention would need.

## Run and export the budget comparison

1. [Open the transportation example](https://giodl73-repo.github.io/TAXLANE/#transportation-example).
   Select **Reset to baseline** if you already have a scenario open. The
   baseline gap is **$1,774.684 billion**.
2. Select **Try +10% transportation, 10% for transit**. Transportation rises
   from **$145.320 billion** to **$159.852 billion**. With receipts held at
   baseline, the annual financing gap rises by **$14.532 billion** to
   **$1,789.216 billion**.
3. Check the bus operating-cost equivalent. The example allocates an
   illustrative **$1,453.2 million** within the increase. Dividing that amount
   by the FTA's 2024 reference of **$160.84 per vehicle revenue hour** produces
   approximately **9.04 million vehicle revenue hours** as a historical
   cost comparison. Change **Share of the increment** and watch the hours
   change while the financing gap holds steady.
4. Restore the example with the same button. Select **Download comparison**
   to save `taxlane-comparison.json`. Check `fiscal_year` for 2025,
   `deficit_change_musd` for 14532, and the `transportation` row inside
   `lanes`. The `transit` record carries the historical price year, source,
   allocation and unrounded hours. Use **Download scenario** for the input
   assumptions or **Copy scenario link** to reopen them.

The operating-cost comparison uses 2024 dollars without an inflation adjustment.
It expresses a funding increment in units of historical operating costs. A
service forecast would require marginal costs, a service plan, and capacity
evidence. See the [explorer method](budget-explorer.md#transportation-operating-cost-equivalents)
and [2024 FTA operating-cost reference](https://www.transit.dot.gov/sites/fta.dot.gov/files/2026-04/2024%20National%20Transit%20Summaries%20and%20Trends_1.2.pdf#page=164).

For a real transportation proposal with a separate cost estimate, follow the
[FAA digital certificate intake](research/trn-faa-certificate-intake.md).

## Review operational evidence

Both scenarios enter the [network evidence intake](research/network-evidence-intake-contract.md)
as **Context**. The receipt fields carry across both cases. Their measures retain
their own units and scopes.

| Receipt field | ROUTE | GAUGE |
| --- | --- | --- |
| Corridor and intervention | I-80, New York to Los Angeles. Solo driving compared with relay staffing. | Chicago to Emeryville. One compared with sixteen hypothetical daily round trips. |
| Modeled result | Commitment window falls from 87 to 58 hours. | Frequency score rises from 0.6 to 10.0 against a provisional threshold of 7.0. |
| Evidence still needed | Current corridor observations and validated relay station availability. | Dated frequencies and operating days, plus departure spacing, track capacity, reliability, reach, and equity. |
| Fiscal disposition | Unscored. Identify the program and payer, year basis, implementation and operating costs, applicable service floor, and overlap. | Unscored. Establish the same fiscal fields for a defined rail intervention and review its service floor. |

See the [worked ROUTE intake](research/trn-route-handoff-example.md) and
[NETWORK's pinned pilot receipts](https://github.com/giodl73-repo/NETWORK/blob/4782553bfb2c6c36b375b1d3e59fbb748148dab4/context/waves/2026-12-08-foundation/transport-pilot-receipts.md)
for fixture and replay details. A proposal can advance through the
[transportation baseline path](reading/transportation-pilot-baseline-path-contract.md)
when its evidence supports a specific fiscal effect. The explorer comparison
answers what the hypothetical change would do to the FY2025 budget. The intake
records what reviewers still need to evaluate an intervention.
