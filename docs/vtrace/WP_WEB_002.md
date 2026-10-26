# WP-WEB-002 — Frozen NATO expenditure context explorer

Status: accepted before Rust implementation, 2026-10-26. Owner continuation of
the TAXLANE satellite Rust/WASM program. BASTION remains private; only the
existing public portable subset and public publisher-source downloads expand.

Reader task: select one of five frozen SEM-011 comparison entries (France,
United Kingdom, Canada, NATO Europe and Canada, NATO total) against the United
States, or select none. Native SEM-011 owns the signed basis-point gap and all
four US spending-category shares/rounding. No edited shares, monetary conversion,
ranked table, average, target, group sum, real-force or operational data input.
Closed query `nato-source:<known-id|none>`, max 64 KiB. Reject unknown, duplicate,
unsafe, extra and oversized query fields. Empty choice is a user selection,
not missing source data; selected entry null while all six source rows persist.
Preserve native SEM-011 command/JSON and all six synthetic remedy browser cases.
Use one shared native implementation and safe wasm-bindgen delivery; no new
third-party Rust or browser runtime dependency. Domain types stay in BASTION.

Freeze the original 17-page NATO PDF (4,185,609 bytes), SHA-256
701525731cae28cccc329e18116382d592feb4aa40a1264978f526d1fe0afede.
A pinned build-only pypdf verifier checks all six 2025 GDP shares in Table 3
(page 9), four US category shares in Tables 8a/8b (pages 14/15), estimate label,
3 June 2025 information cut-off, denominators and category qualifications offline.
Original bytes unedited. Preserve the historical fixture, whose table shorthand
omits 8b; explain that limit rather than rewrite historical evidence. The fixture
publication date 2025-08-28 is not independently established by the PDF and is
not the information cutoff. Do not promote it as verified publication metadata.

GDP shares are percentages of GDP; category shares are percentages of US defence
expenditure. Categories sum to 99.99%, residual -1 basis point versus 100%:
preserve published rounding, do not normalize. Equipment includes related major-
equipment R&D; personnel includes military/civilian spending and pensions;
infrastructure includes national construction and common NATO infrastructure;
other includes operations/maintenance, other R&D and unallocated categories.
Country entries and overlapping aggregates are not additive; NATO total includes
the US. NATO's reporting definition can differ from national budget definitions.
2025 estimates are frozen report context, not current readiness or measured effects.

Eight readiness/safety/supplier/personnel/delivery/lifecycle/effect/savings
observations stay null; spending-target, procurement, force-employment,
operational-plan, country-ranking, savings, allocation, rate and TAXLANE admission
authorities stay false. The independent synthetic support model and safety,
readiness, rights, workforce and alliance floors remain unchanged. No source-
spine, GAO corpus, remedy, procurement, candidate or fiscal gate advances.

Ship public original PDF, frozen fixture, custody and publisher notice in Pages
under the existing 5 MB total artifact budget. The PDF is optional, never fetched
by the primary task. Private repository/source links require authorized access;
no visibility/credential changes. Preserve MIT software, CC BY-NC original-content
scope and publisher third-party rights separately. No PDF authoring/editing.

Contract role fixed point: implementing-agent lenses, no independent panel.
Parliament reviewed in full: civilian strategy/readiness defer real-force validity;
acquisition/logistics preserve no measured supplier/maintenance claims; comptroller
passes separate denominators, signed gaps and no money/savings conversion;
family/workforce and alliance pass unknown burden/safety and overlapping groups;
independent oversight passes exact frozen-source verification and null effects.
Editorial subsequently passes conditional on custody, cutoff/estimate/8b/date
limits and rounding. Both assurance roles pass only for these public aggregate
financial cells and no action/operational inference. All stakeholder lenses pass
this narrow observation task; actual family, mission, depot, supplier, community,
ally and taxpayer outcomes defer to accepted source-spine/program work packages.
No critical/major actionable contract finding remains. Repeat after implementation.

Exit: offline source verifier; native fmt/check/test/strict all+pedantic Clippy,
docs and target Clippy; native SEM-011 and README examples; six selectors match
executing WASM/native canonical bytes; denominator/rounding/estimate/null/authority
and non-additive group checks; invalid/oversize query recovery, stale clearing,
selection/download/reset, loading/failure/restart, keyboard/mobile/prefix and all
six original browser cases. TAXLANE changes only DEF provider description/caveat
and regression assertions; preserve financing and research accounting/rates.
Hosted PR gates before main deployment, exact artifact/live files, clean provenance,
anonymous original hash, and DEF keyboard roundtrip before TRACKER pointer update.
Rollback via child revert/redeployment followed by a separate pointer snapshot.

## Implementation exit review

Implemented; 52 native tests on pinned 1.95.0, strict native/target Clippy, docs,
source verifier and 12 actual-WASM browser cases pass locally. The child wave
records implementing-agent fixed point and all retained defers. Full source is
optional and total Pages artifact remains below 5 MB. Hosted/live publication
remains separately gated before portfolio snapshot; no independent panel claimed.

Source qualification closure before release: Table 3 explicitly uses a 2021-price
basis. Preserve that basis in browser metadata, visible context, source custody
and verification; do not imply a current-price GDP ratio. The native historical
SEM-011 format remains unchanged. This is accepted source-context clarification,
with no monetary conversion or new readiness claim.

Live exit finding: two worker instances can have delayed intercepted WASM requests.
The failure/restart test unregistered its route after the first failure while a
second handler was still active, causing `Route is already handled`. Wait for all
active handlers with `unrouteAll({behavior: 'wait'})` before restart. This is an
implementing-agent test/oversight finding, not waived: repeat hosted and final
live gates and snapshot only their corrected commit. Source/application behavior
and accepted financial/authority boundaries are unchanged.
