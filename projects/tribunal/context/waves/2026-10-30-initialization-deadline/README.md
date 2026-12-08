# Preserve startup deadlines through edits

The recovery workbench kept its editor enabled while loading, but its input
invalidation canceled the shared loading timer. A stalled engine could therefore
remain unavailable with Retry hidden. The targeted browser regression fails on
the previous release at the required timeout message after an edit.

Keep the fifteen-second initialization deadline through edits. Continue canceling
stale calculation timers once ready; fatal failure/restart explicitly clear old
timers. Preserve edited/empty drafts, independent official explorer, and existing
reset/adverse behavior. The new test uses a one-second injected synthetic init
deadline, requires timeout, keyboard Retry, and actual WASM/native edited parity.

No Rust/worker, source data, aggregate rules, case/defendant units, rights, judicial
or fiscal authority, dependency, licensing or access change. Implementing-agent
Scope Keeper, Privacy/Evidence/Contestability and Constitutional Rights lenses
pass this bounded lifecycle correction; no independent panel or legal review.
Native all-target tests and README example precede commit; full browser and hosted
PR/default/live artifact gates precede the TRACKER snapshot.

Local validation passes: 32 native tests, README analyze example, formatting,
locked check, strict native/WASM Clippy, AOUSC custody (four segments / sixteen
cells), actual WASM build, and all sixteen browser cases without retries. Three
synthetic and four official native references regenerated. The new regression
fails before the fix and passes after it without changing result assertions.

The one-second injected deadline applies only to the deliberately stalled first
attempt. Retry uses the normal fifteen-second deadline for real WASM loading,
so network latency does not impose an artificial one-second recovery requirement.
The before/after timeout and native result assertions are unchanged.
