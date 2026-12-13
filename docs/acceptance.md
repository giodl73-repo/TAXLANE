# Budget explorer acceptance

The [public budget explorer](https://giodl73-repo.github.io/TAXLANE/) compares
a hypothetical scenario with a dated baseline. The receipts control changes
an assumption about total receipts. The [owning wave](../context/waves/2026-11-06-self-service-custody/WAVE.md)
records source custody and publication gates.

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Open the route through NETWORK and standalone at mobile width. Increase receipts by one keyboard step. | The gap changes and the comparison download matches the visible native JSON. | Passed at +1% receipts. The download matched byte for byte. |
| One failure and recovery | Stop the explorer, then choose Retry by keyboard. | Stop invalidates the stale comparison. Retry retains +1% receipts and recreates the original comparison. | Passed. The recovered download matched the pre-stop bytes. |
| Native validation | Run `cargo test --locked -p taxlane-core -p taxlane-scenario`. | The locked native suites pass. | 156 tests passed. |

Tested revision: TAXLANE `29593197701a3ffe8e25a503658ffa3eb4ffc1a8`. The
[published manifest](https://giodl73-repo.github.io/TAXLANE/BUILD-MANIFEST.json)
reports the same revision and source tree `8e1d4a939e22ba3f2ea85979b352e536c4661a7b`.

Environment and tool versions: Chromium through Playwright 1.63.0 at 390 by
844 CSS pixels. Public build uses Rust 1.95.0 and wasm-bindgen 0.2.127.
Run TRACKER's `node scripts/check-workbench-ux.cjs <path-to-playwright>`.

Reviewer and review date: Automated portfolio check, 2026-12-13.
Decision and open evidence: The fixture, recovery, and comparison export
passed within the hypothetical accounting scope.
