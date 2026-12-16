# RATIFY membership and acceptance

This host-owned record points to the [project verification basis](../ratify/README.md).
The project panel owns its runtime and readiness decisions.

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Follow the documented funding rule in the research overview for a proposal. | The review can account for listed funding, offsets and borrowing assumptions. | In a disposable copy, `python experiments/package-closure-options/simulate.py` yielded nine synthetic rows. Three reported a positive gap and six met their modeled targets. Reported adjustments and gaps reconciled to the targets. |
| One failure and recovery | Inspect a proposal with an unexplained funding gap and review it after reconciling the inputs. | The reader can distinguish an unresolved funding gap from a documented balance. | Replacing one packet input path with a missing file caused `python review-packets/v1/validate.py` to fail. Restoring it validated two symmetric candidates and rebuilt the seven-source input lock. |

Tested revision: TAXLANE `40f9541606ef381454a066c719cbbb090a319d86`, project tree `821bfe2d2c2e6435f0c7776f1376c72f70e982c5`.
Reviewer and review date: Automated portfolio replay on Windows, 2026-12-15 and 2026-12-16 UTC.
Decision and open evidence: The simulated closures remain scenarios. The verified packet reports `ballot_ready: false`.

A fresh scratch replay at TAXLANE `bf710db8` reproduced the nine synthetic rows, refused the missing manifest input, and restored the seven-input lock. The project tree matched the tested tree above.
