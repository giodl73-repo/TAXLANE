# ANCHOR membership and acceptance

The [project verification basis](../anchor/docs/vtrace/WP_WEB_001.md) defines
the synthetic comparison. The project panel owns runtime and readiness decisions.

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Open the [published workbench](https://giodl73-repo.github.io/TAXLANE/workbenches/anchor/) at 390 CSS pixels. Wait for **Comparison ready** and download the reports. | The native outputs match the published synthetic controls. | The synthetic sample showed nine service facets improved and zero adequacy observations changed. Both native JSON downloads matched the canonical strings in the [published native controls](https://giodl73-repo.github.io/TAXLANE/workbenches/anchor/native-examples.ndjson) byte for byte. The combined JSON download matched the two controls serialized under the synthetic result. |
| One failure and recovery | Open the inputs, replace the service input with the literal string `person_name=Example`, and run **Compare examples** by keyboard. Activate **Reset examples** by keyboard. | The malformed input disables export and reset restores the initial downloads. | The workbench reported **Cannot compare**, hid the results, and disabled all three downloads. The restored downloads matched the originals byte for byte. |
| Runtime provenance | Inspect the published manifest and receipt. | Asset hashes and source identity match the release records. | The [manifest](https://giodl73-repo.github.io/TAXLANE/workbenches/anchor/BUILD-MANIFEST.json) and [provenance receipt](https://giodl73-repo.github.io/TAXLANE/workbenches/anchor/provenance.json) identified staged revision `812ec2ea04a0fc7a869f4a9fd7e29328193aff98` and tree `cea9767d37a7cc332152e3970617198dd2a0fd94`. The tree matched `projects/anchor` in the tested TAXLANE revision. Seven published files, including the fixtures, native controls, worker, app, receipt, and executed WASM, matched their manifest lengths and hashes. |

Tested revision: TAXLANE `5d7854647451cf26b5e8327fb82bf0a58ad0deb8`.
Reviewer and review date: Automated portfolio check, 2026-12-15.
Environment: Chromium via Playwright, Rust 1.95.0, wasm-bindgen 0.2.127.
Executed WASM SHA-256: `23d876b027329ed15e7a544be106382e332f457dfe2122d8f5dbeb9dd84f3d76`.
Original and restored combined export SHA-256: `17ddbcc7fa8569babcf185685c2e5bfae7f80dca89ef7cd7ec2ffb0e11c3d393`.

From `projects/anchor`, all ten tests passed:

    cargo +1.95.0 test --locked -p anchor-service-slice -p anchor-adequacy-slice

Decision and open evidence: The replay covers the published synthetic examples and their recovery path.
The project verification basis defines the scope of the fiscal research claims.

## Published runtime replay

The [runtime receipt](https://giodl73-repo.github.io/TAXLANE/workbenches/anchor-runtime.json) identifies TAXLANE `bf710db886fed3153722351c5f7631b8de55bc80` and the exact project tree. On December 16, 2026 UTC, the live entry page and WASM files matched the receipt's lengths and SHA-256 digests. TRACKER's `scripts/check-workbench-ux.cjs` passed the fixture and recovery at 390 × 844 and 1280 × 900 CSS pixels.
