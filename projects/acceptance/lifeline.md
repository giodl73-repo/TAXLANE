# LIFELINE membership and acceptance

This host-owned record points to the [project verification basis](../lifeline/docs/vtrace/README.md).
The project panel owns its runtime and readiness decisions.

| Requirement | Fixture and steps | Observed outcome |
|---|---|---|
| One useful task | Open the [public workbench](https://giodl73-repo.github.io/TAXLANE/workbenches/lifeline/) and inspect the frozen national comparison for 2024 to 2025. Download the canonical source comparison. | The workbench showed the selected years and dollar units for average monthly benefit per person. The download was 2,300 bytes. |
| One failure and recovery | Run 2025 to 2024. Activate Stop and Retry by keyboard, then restore 2024 to 2025 and compare again. | Stop hid the result and disabled export. Retry retained the reversed selections and restored the exact 2,308-byte export. Restoring the original selection reproduced its original bytes. |

Tested revision: TAXLANE `40f9541606ef381454a066c719cbbb090a319d86`.
The [live provenance](https://giodl73-repo.github.io/TAXLANE/workbenches/lifeline/provenance.json)
names staged commit `24bbd16b9dd260638452b54c7c7935c5c3808eb7` and matches
current project tree `ccb87a8083134ca5ffb9e4d648f9a025d275aa06`.

Reviewer and date: Automated portfolio replay, 2026-12-15, Chromium at
390 by 844 CSS pixels. The workbench fit the mobile viewport without
horizontal page overflow. The check covers the frozen source comparison.
