# LIFELINE membership and acceptance

This host-owned record points to the [project verification basis](../lifeline/docs/vtrace/README.md).
The project panel owns its runtime and readiness decisions.

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Open the [public workbench](https://giodl73-repo.github.io/TAXLANE/workbenches/lifeline/) and inspect the frozen national comparison for 2024 to 2025. Download the canonical source comparison. | Show the selected years and the source units in the canonical report. | The workbench showed the selected years and dollar units for average monthly benefit per person. The download was 2,300 bytes. |
| One failure and recovery | Run 2025 to 2024. Activate Stop and Retry by keyboard, then restore 2024 to 2025 and compare again. | Stop disables export, Retry retains the reversed years, and the original selection restores the original report. | Stop hid the result and disabled export. Retry retained the reversed selections and restored the exact 2,308-byte export. Restoring the original selection reproduced its original bytes. |

Tested revision: TAXLANE `40f9541606ef381454a066c719cbbb090a319d86`.
The [live provenance](https://giodl73-repo.github.io/TAXLANE/workbenches/lifeline/provenance.json)
names staged commit `24bbd16b9dd260638452b54c7c7935c5c3808eb7` and matches
current project tree `ccb87a8083134ca5ffb9e4d648f9a025d275aa06`.

Reviewer and review date: Automated portfolio replay, 2026-12-15, Chromium at
390 by 844 CSS pixels. The workbench fit the mobile viewport without
horizontal page overflow. The check covers the frozen source comparison.

Decision and open evidence: The frozen source comparison and recovery passed. The source comparison covers the published data and reported units.

## Published runtime replay

The [runtime receipt](https://giodl73-repo.github.io/TAXLANE/workbenches/lifeline-runtime.json) identifies TAXLANE `bf710db886fed3153722351c5f7631b8de55bc80` and the exact project tree. On December 16, 2026 UTC, the live entry page and WASM files matched the receipt's lengths and SHA-256 digests. TRACKER's `scripts/check-workbench-ux.cjs` passed the fixture and recovery at 390 × 844 and 1280 × 900 CSS pixels.
