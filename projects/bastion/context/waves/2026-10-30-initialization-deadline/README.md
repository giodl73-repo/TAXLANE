# Preserve engine loading deadline through edits

The previous live control/edit audit and new committed regression reproduce a
stalled engine whose loading deadline is canceled by an enabled editor's input
handler. Retry then remains hidden. Keep loading deadlines through edits, while
canceling obsolete calculation timers once ready. Explicit fatal/restart clears
old timers. Preserve draft/reset behavior and independent official-source retry.

The test suppresses only main-worker ready replies and shortens only that stalled
attempt to two seconds; actual WASM retry keeps the production fifteen seconds.
Require timeout, disabled comparison/stale output/export, keyboard Retry,
preserved draft and whole native result parity. ANCHOR covers both editors;
whitespace edits retain the baseline native result and do not link its models.

No Rust/core/worker, fixture/source bytes, units, rules, authority, dependency,
license, access or publication file-list changes. Implementing-agent scope and
both repo assurance lenses read/applied: pass for this lifecycle correction;
no domain promotion or independent panel. ANCHOR/BASTION parliament lenses also
pass unchanged domain semantics; existing source/semantic dispositions remain.
No critical/major actionable finding remains within this interface contract.
Native all-target/README, strict checks, source verifier, full local/hosted/live
browser and exact artifact/TAXLANE checks precede the portfolio snapshot.

Local gates pass: 52 native tests, README example, formatting, locked
check, strict native/WASM Clippy, source verification, actual WASM build and all
18 browser cases without retries. The added regression fails before and passes
after the correction without weakening timeout or native parity assertions.
