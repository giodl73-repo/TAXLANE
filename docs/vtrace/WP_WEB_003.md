# WP-WEB-003: Retry both workbenches in place

Accepted implementation scope: explicit reader-triggered retry after example
download, WASM initialization or calculation timeout/worker failure. The reset
and adverse fixtures, Rust core and worker calculation retain their existing
contracts. The official-source explorer has its own independent retry, retaining
the selected court segment and the same frozen-source result/units.

Retry clears stale output/export, terminates the old worker, cancels old fixture
requests and ignores messages from superseded attempts. Keep the current editor
text, including an intentionally empty or invalid draft. First successful fixture
load seeds the editor only when the reader has not edited it. A successful retry
uses the same Rust baseline/current comparison. No automatic loop or hidden
fallback result, storage, upload, individual decision or authority promotion.

Expose each retry only after a fatal failure in its own workbench; disable it
while starting. Retrying one must not restart or invalidate the other. Keep
source, fixture, license and WASM routes usable during failure.
Keyboard activation and 390px width must remain practical. Existing failures and
canonical parity assertions remain. Add targeted recovery cases for HTTP 503,
WASM failure, preserved/empty drafts and stale worker messages.

Review: implementing-agent Scope Keeper and Privacy/Evidence/Contestability lenses
read and applied. Pass for this bounded interface change: no judicial or fiscal
claim, source data or aggregate assessment changes. No independent panel claimed.
Native all-target tests and README example are mandatory before commit; build,
browser and hosted release evidence belong in the child wave and TRACKER receipts.


Initialization deadline follow-up: editor input remains available while starting,
but must not cancel the fifteen-second engine-loading deadline. Only a ready
engine's obsolete calculation timer is canceled by edits. Fatal failure and
explicit restart cancel their own obsolete timer. A regression stalls only the
synthetic worker init, shortens its test deadline to one second, edits the draft,
requires visible timeout/Retry and then compares the preserved draft with actual
WASM and the same native reference. Production stays fifteen seconds.
