# TRIBUNAL membership and acceptance

This host-owned record points to the [project verification basis](../tribunal/docs/vtrace/README.md).
The project panel owns its runtime and readiness decisions.

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Open the [public workbench](https://giodl73-repo.github.io/TAXLANE/workbenches/tribunal/) at mobile width and download the reset comparison. | The compiled engine marks the report synthetic and returns identical current and baseline objects. | Passed. |
| One failure and recovery | Edit the synthetic TSV to an invalid value, compare by keyboard, then choose Reset example. | The error disables stale export. Reset recreates the original report. | Passed. The recovered JSON matched the original bytes. |
| Native validation | From `projects/tribunal`, run `cargo test --locked --all-targets` and `cargo run --locked --quiet -- analyze fixtures/cedar-caseflow.tsv`. | The tests pass and the example emits an aggregate caseflow report. | Thirteen tests passed and the example returned the structured accounting and rights-floor fields. |

Tested revision: TAXLANE `29593197701a3ffe8e25a503658ffa3eb4ffc1a8` for local
native checks. The [public build receipt](https://giodl73-repo.github.io/TAXLANE/workbenches/tribunal/provenance.json)
identifies live runtime commit `044b87133f7f76aacacad5ce05b26f705733c673`.

Reviewer and review date: Automated portfolio check, 2026-12-13.
Environment and tool versions: Chromium with Playwright 1.63.0 at 390 by 844
CSS pixels. Reproduce from TRACKER with `node scripts/check-workbench-ux.cjs <path-to-playwright>`.
Decision and open evidence: Synthetic caseflow comparison and invalid-input
recovery passed. The independent official-source retry remains unexercised
in this record.

## Published runtime replay

The [runtime receipt](https://giodl73-repo.github.io/TAXLANE/workbenches/tribunal-runtime.json) identifies TAXLANE `bf710db886fed3153722351c5f7631b8de55bc80` and the exact project tree. On December 16, 2026 UTC, the live entry page and WASM files matched the receipt's lengths and SHA-256 digests. TRACKER's `scripts/check-workbench-ux.cjs` passed the fixture and recovery at 390 × 844 and 1280 × 900 CSS pixels.
