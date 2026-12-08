# WP-WEB-003: Preserve drafts through independent retry

Accepted UI scope: keep Reset Cedar as an explicit destructive reset; add separate
retry for fixture/engine failure preserving edited/empty drafts. Bound initial
fixture fetch to 10 seconds. Seed only untouched input after first successful
download. Abort obsolete fetches, terminate old workers, guard all callbacks,
clear stale output/export and expose honest loading/failure states. Draft rows
remain locally editable/downloadable while the engine is unavailable.
Editing during initialization must not cancel its loading deadline. Input edits
cancel stale calculation timers only after the engine is ready; restart/fatal
paths explicitly clear obsolete initialization timers.

SNAP restart preserves selected years and stays independent. Guard constructor,
obsolete callback and render failure. No automatic retry loop or substitute
calculation. Existing invalid-input correction and Reset recovery remain.

No Rust/worker calculation, row/parser rules, fixture/source bytes, source
rounding/time-base, dependency, license, private/public file-list or authority
change. No person data, eligibility inference, benefit determination, participation
reduction as savings, upload or storage. Add native build references for browser
recovery assertions only; do not change computational output or public fixtures.

Implementing-agent Scope Keeper and both Privacy/Identity Minimization and
Adequacy/Rights Protection lenses read/applied: pass this bounded aggregate UI
contract. Existing source/semantic promotion is out of scope and not advanced.
No new domain defer, critical/major actionable finding or independent panel.

Exit: all native/source/WASM gates and existing ten browser cases; fixture 503/
deadline, edited/empty draft retention, explicit reset, WASM/constructor failure,
obsolete callbacks, year-pair retention, independent restart, keyboard/mobile,
native parity and exact hosted artifact/TAXLANE verification.
