# WP-WEB-002 — Frozen VBA obligation composition

Status: accepted before implementation, 2026-10-26. Owner continuation of the
TAXLANE satellite browser task; all role definitions read.

Freeze original VA FY2025 ABR PDF bytes matching the existing fixture hash.
Record capture URL/time/hash, page-7 scope, all six program amounts, total and
three footnotes. A pinned build-only parser verifies raw bytes, values and
qualifications offline. Preserve the historical fixture and native commands.
The 12.6 MB full report remains in public repository source; link it at the
exact build commit. Pages includes a separately hashed, labelled PNG rendering
of page 7, custody, source notice and fixture, below 5 MB. No report editing,
on-demand network extraction or PDF parser shipped to the browser.

Closed query `abr-source:<comma-separated program IDs>` selects zero to six
unique IDs from the frozen six-category fixture. No user counts, money edits,
records or personal data. Bound input at 64 KiB; reject duplicates, unknown IDs,
extra fields and unsafe labels. Empty selection is a user state, not missing or
zero source evidence. Return all source rows and their selected flags, selected
and unselected obligation totals, full source baseline/reconciliation, and
integer basis-point shares truncated down using the full published perimeter.
Selected plus unselected must equal the published total. Do not force truncated
shares to sum to 100.00% or interpret composition as need, waste or efficiency.

Move existing official parser/assessment/serializer into the shared library;
native baseline and browser use the same financial reconciliation. No new Rust
or browser runtime dependency. Retain FY2025 nominal million-dollar obligations,
distinct from cash outlays and total VA spending. This is the six-category VBA
benefit-program table, not VHA, NCA or a total administration/service budget.
Insurance includes only VI&I obligations; Home Loan Guaranty includes Housing,
Liquidating and NADL obligations. The table changed from outlays to obligations
in 2023. No cross-year comparison or annualization is provided.

Continuity, wait, accuracy, appeals, rural access, clinical safety, need,
caregiver burden and public savings stay null. Clinical decisions, claims
adjudication, eligibility, individual decisions, recommendations, savings,
allocation, rate changes and TAXLANE admission stay false. Keep the independent
synthetic continuity comparison and all existing floors. No candidate, bill
status, clinical or current-system performance gate advances.

Implementing-agent role-lens contract review, no independent panel: editorial
and numeracy pass conditional on seven source values, source footnotes, full
denominator, rounding and empty-state distinction. Parliament/stakeholder and
assurance pass with aggregate-only closed selection and unknown service/rights/
safety/need/caregiver outcomes; actual service, matched rural cohorts, delivery,
clinical/claims effects defer to existing semantic program and future accepted
source packages. No critical/major actionable contract finding remains. Repeat
role review against implementation evidence before publication.

Exit: source verifier, native workspace tests, README analyze/metadata proof and
official replay, fmt/check/strict native/WASM Clippy; executing-WASM canonical
parity for full/single/subset/empty selections, complementary reconciliation,
truncation/footnotes/nulls/authority, invalid/oversized queries, stale-result
clearing, reset/download, preview hash, source-link provenance, loading/failure/
restart, keyboard/mobile and all original cases. Hosted PR gates precede merge;
default Pages deploy and exact artifact/clean provenance, original full-report
SHA-256 at released source commit, and Veterans keyboard roundtrip precede the
separate TRACKER snapshot. Rollback: child revert/redeploy then pointer snapshot.

## Implementation review and local exit — 2026-10-26

36 native workspace tests pass, including the retained custody-metadata proof.
README analyze and official baseline execute; invalid metadata returns the
expected structured error and exit 2. Format, locked workspace check and strict
native/WASM Clippy pass. Eleven actual-WASM browser cases pass (six source and
five original synthetic), with four native canonical query references, subset/
complement/full/empty reconciliation, denominator/truncation, nulls/authorities,
duplicate/unknown/oversized rejection, stale clearing/recovery, downloads,
preview hash, source URL provenance, footnotes, failure/restart, keyboard/mobile.
Desktop and 390px mobile inspected; source values fit without page overflow.
Original PDF page 7 was rendered and visually inspected. Pinned offline verifier
checks both hashes, 246-page count, six amounts/total and all three footnotes.
The interactive artifact is below 650 KB; full 12.6 MB original stays in source.

Implementing-agent role-lens fixed point, no independent panel: editorial and
numeracy pass exact historical source hash, preserved values and obligations/
outlays/2023 change/insurance/home-loan qualifications. Financial perimeter,
nominal FY basis, full denominator and basis-point truncation are explicit;
empty user selection never becomes absent/zero source evidence. Parliament,
stakeholder and assurance pass bounded aggregate replay with nine unknown
outcome fields and nine false clinical/claims/eligibility/fiscal authorities.
Actual veteran continuity, clinical safety, access, matched rural claims cohorts,
caregiver burden, delivery and candidate effects retain the contract's defers.
No critical/major actionable finding remains for this surface. No candidate,
bill status, current performance or clinical gate advanced; original native
commands and synthetic continuity/floors remain independent.

Hosted PR/default deployment, exact live artifacts, original full-report hash
at released source commit, and Veterans keyboard roundtrip remain separate
release checks before TRACKER snapshot.
