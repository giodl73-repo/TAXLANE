# WASM recovery-test route cleanup

Accepted test-only maintenance, 2026-10-29, under the existing WP-WEB-002 versioned regional explorer.
Owner continuation authorizes the fixture correction and gated release.
No Rust implementation, new semantic work package, source/corpus promotion,
research/public-action authority, dependency, public artifact scope or repository
visibility change. Existing private source and authorized public portable demo
boundaries remain unchanged.

The sixteen-satellite stocktake found Route is already handled in the delayed
WASM-failure callback. Removing its route while another worker's asynchronous
handler is still running races handler completion. Await
page.unrouteAll({behavior:'wait'}) before restarting the source worker. This
waits rather than using ignoreErrors, catching exceptions or removing assertions.
Keep loading, failed-engine, hidden-result, disabled-control and successful
restart checks, the 400 ms simulated delay and the same failure response.

Scope: tests/browser/regional.spec.js and this local assurance note only. The
stocktake retains the original failures, unchanged isolated replay and successful
diagnostic awaited-cleanup replay. No application defect or service outcome is
inferred from this fixture race. Product semantics, source bytes and all held
claims remain untouched.

Implementing-agent review, not an independent panel: Scope Keeper passes this
existing-test correction; V&V/software assurance passes retained failure/recovery
coverage and explicit callback completion; privacy/source-protection and rights/
do-no-harm lenses pass no new inputs, data or authority. Original domain and
stakeholder questions remain deferred to their accepted research/source work.
No critical/major actionable finding for this correction.

Exit: pinned native fmt/check/tests/strict native and WASM Clippy, README replays,
offline source verification, full real-WASM browser suite and repeated targeted
recovery cases. Hosted PR/default gates, exact artifact/live bytes and canonical
source/legacy comparisons, private default reachability and the TAXLANE lane
roundtrip precede a scoped TRACKER snapshot. Rollback: revert this test/note;
no production runtime or corpus rollback is required.

## Local exit

Pinned 1.95.0 fmt/check, 49 native workspace/all-target tests, strict native
and WASM Clippy, offline source verification and README/native replays pass.
Full actual-WASM suite: 11 cases, plus 5 repeated targeted recovery cases,
all without retries or ignored errors. ANCHOR also builds workspace documentation;
ENVOY replays all nine README commands. No new test assertions or cases were
introduced; all prior loading/failure/hidden/disabled/restart assertions remain.
The only test change is awaited route removal. Existing product/source/rights/
fiscal holds and repository access remain unchanged. Hosted and exact live
release verification precedes the portfolio snapshot.
