# Follow a LIFELINE SNAP comparison into fiscal review

Use the [LIFELINE workbench](https://giodl73-repo.github.io/TAXLANE/workbenches/lifeline/)
to compare the frozen USDA national totals for fiscal years 2024 and 2025.
This task uses a historical comparison for the income-security track, ISF.

1. In the official SNAP comparison, select **2024** as the start year and
   **2025** as the end year. Select **Compare official years**, then **Download official result JSON**.
2. Open `lifeline-snap-2024-2025.json`. The source ID is
   `USDA-FNS-SNAP-ANNUAL-2025`, frozen as of July 10, 2026 and subject to revision.
   The average monthly participation change is **673,000 people**.
   The average monthly benefit per participant rises from **$186.76 to $188.33**.
3. In the export, `comparison.total_cost_change_thousand_dollars` is
   **2,509,570**, or **$2.50957 billion** in nominal dollars. Check the
   `other_costs_basis` field before interpreting the total. That category
   includes the federal share of state administration and other federal
   program costs. The [acceptance record](../../projects/acceptance/lifeline.md)
   documents the route, comparison export, recovery, and release provenance.

| Review field | ISF disposition |
| --- | --- |
| Producer and scope | LIFELINE's frozen USDA Food and Nutrition Service national aggregate. USDA FNS is the federal program source. |
| Household effects | The average benefit is per person per month. The export leaves household adequacy, access, notice, appeals, and take-up unassessed. It gives no individual benefit decision. |
| Payer and year basis | Federal SNAP benefits and the identified other federal costs, in nominal amounts for each federal fiscal year. Keep state-funded expenditure outside this comparison. |
| Admission decision | **Context.** The federal spending difference is an observed aggregate. The export leaves causal effects, savings, and TAXLANE admission unassessed or false. |
| Next evidence request | For a defined change, obtain the eligible-population denominator, an attribution design or official score, a federal and state cost split including implementation, and household evidence for access, continuity, and appeals. Review overlap before fiscal admission. |

The Source Custodian can verify the vintage and units in the export. The
Budget Accountant can reconcile the federal categories and fiscal years.
The Program Beneficiary and Reform Skeptic can use the unassessed fields to
identify household and causal evidence still needed.
