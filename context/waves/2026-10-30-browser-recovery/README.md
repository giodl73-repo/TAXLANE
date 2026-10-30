# Independent draft-preserving recovery

WP-WEB-003 adds retry separate from Reset Cedar, bounded initial fixture loading,
editable/downloadable local drafts on failure, and guarded independent SNAP
restart. Implementation complete; hosted release verification pending.
Scope/privacy/adequacy-rights contract lenses
pass; no domain/source admission or authority changes, independent panel or new
domain defer. Native/README/source/WASM, full old/new browser, hosted/live artifact
and TAXLANE gates precede the separate TRACKER pointer record.

Local evidence: 37 native tests, README analyze example, fmt/check and strict
native/WASM Clippy pass. SNAP verifier checks original PDF hash, two years, ten
numeric cells, units and footnotes. Actual WASM builds and regenerates two private
synthetic native references plus four source year pairs. No new public data file.

All sixteen initial local cases pass: ten original plus six recovery cases. New coverage
includes fixture 503/deadline, edited/empty draft preservation, independent row
download, legacy explicit Reset, WASM/constructor failure, obsolete callbacks,
reverse-year retention and malformed current source response. Native exports,
separate rights floors, keyboard and mobile pass. Failure layout was inspected.
The old delayed source mock now awaits pending handlers before removal, retaining
all assertions. Scope/privacy/adequacy-rights implementation review passes this
bounded UI/build-reference slice; no domain promotion or independent panel.
Clean release provenance and exact published-file/TAXLANE checks remain gates.

## Initialization deadline regression

Final review after PR 6 found that shared input invalidation canceled the engine's
loading timer when a draft was edited during initialization. A new targeted test
reproduced this on PR 6's deployed tree: no loading-timeout error appeared. Fix:
edits clear stale computation timers only when ready; restart explicitly clears
an obsolete loading timer. The test stalls only the synthetic init, shortens its
test-only deadline to one second, edits the draft and requires honest timeout,
then retries actual WASM and checks the native result. Full final suite is now
seventeen cases; earlier sixteen-case receipts remain initial-release evidence.
The final seventeen-case suite passes once locally, alongside repeated 37 native
tests and the README example. Scope/privacy/adequacy-rights review passes this
deadline correction within the same accepted UI package. Source and Rust/worker
calculations remain unchanged; follow-up hosted/live verification is required.
