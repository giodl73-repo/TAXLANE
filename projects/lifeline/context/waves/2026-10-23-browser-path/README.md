# Browser benefit-path explorer

Accepted scope: expose the existing synthetic aggregate earnings-path task in
a worker, using the same Rust parse/analyze library as the native CLI. Keep
seven numeric/boolean columns, annual dollar units, rights and access separate.
No personal records, individual eligibility, statutory benefit rules, fiscal
admission, savings or policy recommendation. Original official/program commands
and held-pack contracts retain native ownership.

Role scope review (AI-simulated repo lenses, not external endorsements):

- Household economist / numeracy: accepted with native/browser parity, sorted
  unique earnings, checked integer arithmetic and explicit per-step resources.
  Take-up, administrative hours and rights are separate from resource cliffs.
- Adequacy/rights: accepted; lower benefits/participation never become savings,
  and improving the cliff cannot clear a failed notice/appeal floor.
- Privacy/scope: accepted for bounded synthetic aggregate rows only. No names,
  identities or individual program rules are introduced. Computation stays in
  a worker, with no remote upload or saved personal state.
- Household reader: accept a working example, readable results/table, errors
  with recovery, reset, independent source/result download and mobile use.

Gate: all native tests and README example, release WASM, actual-WASM browser
checks under `/LIFELINE/`, keyboard/mobile, invalid input/rights/error recovery,
native parity and bundle budget. Record outcomes and release status below.

Local result: complete. 34 native tests and the unchanged Cedar CLI result pass;
strict workspace clippy and formatting pass; the release WASM/site is 73,914
bytes. Four actual-WASM browser checks pass under `/LIFELINE/`, including error
and download recovery, hypothetical edits, independent rights holds and mobile
width. Desktop/mobile screenshots inspected. Detailed commands, limits and
timing observations are in `docs/browser-explorer.md`.

The original pure computation now lives in the root Rust library; the CLI
imports it. The browser uses that same library via a Rust-owned buffer ABI,
with no unsafe Rust or JavaScript reimplementation. Integer conversion/sum and
participation multiplication are checked/widened. One pre-existing clippy
owned-string comparison was repaired for the strict CI gate.

## First public release

Owner continuation authorized merging and publishing the separately scoped
browser task. [PR #1](https://github.com/giodl73-repo/LIFELINE/pull/1) merged at
`c31d1c8ddf62b01380d8d127ca130d0490375272`.
[Exact-main run 40042844311](https://github.com/giodl73-repo/LIFELINE/actions/runs/40042844311)
passed build, native/browser validation and deployment after workflow-based
Pages hosting was enabled. The repository homepage points to the explorer.

Live Windows Chromium 1243 verified the $2,000 Cedar cliff, 75% minimum share,
an edited path with no resource cliff but an independent rights hold, keyboard
execution, result JSON download, reset and 390px mobile width. WASM and LICENSE
returned HTTP 200; no page JavaScript errors. Hosted desktop/mobile screenshots
were inspected. The Linux site is 73,913 bytes and WASM is 55,874 bytes.

This release publishes only the synthetic aggregate browser task. Native
official/program evidence and held-pack authority flags are unchanged. A
documentation-only follow-up adds the live route; exact subsequent default-head
deployment and the portfolio snapshot are recorded separately by TRACKER.
