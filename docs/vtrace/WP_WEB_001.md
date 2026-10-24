# WP-WEB-001 — Synthetic service and adequacy browser comparison

Status: `implemented; local exit evidence recorded; publication pending`, 2026-10-23.

Owner direction: “go”, following the proposed ANCHOR synthetic browser task.
This package extends the delivery surface of accepted WP-SEM-001 and
WP-SEM-002; it advances none of the held canonical source-spine packages.

## Contract

Use exactly `fixtures/synthetic/cohort-service-path.fixture` and
`fixtures/synthetic/cohort-adequacy-distribution.fixture` as the reset examples.
Let a reader edit those aggregate examples, compare baseline and service-only
alternative, and inspect/download the canonical results. Both existing Rust
parsers, assessors, and serializers execute unchanged inside a Web Worker.
The two demonstrations share a fictional total population but are distinct
examples, not linked records or a reconciled national model.

Preserve all eleven service facets, six adequacy facets, three cohort tails,
thresholds, source labels, units, scenario and horizon. Missing/stale observations
remain held; null remains null. Show concern and held population separately.
Never combine these into a favorable composite. Changing adequacy in a
service-only comparator must fail through the existing core contract.

Inputs are synthetic aggregate text, at most 64 KiB each, never person data.
No upload, storage, analytics, network computation, or individual estimator.
This demo has no policy, savings, fiscal projection, benefit, admission, rate,
allocation, or official release authority. A Pages publication is only software
delivery of this synthetic demonstration.

## Implementation surface

Add `crates/anchor-web` to the workspace, inheriting the edition and all lints;
pin wasm-bindgen 0.2.127 for its safe string ABI. Keep `unsafe_code=forbid`.
Expose two bounded functions returning the native canonical JSON or an error.
No new assessment arithmetic or changes to the existing semantic libraries.
Add `web/`, `tests/browser/`, `tools/build-pages.py`, locked npm test dependencies,
toolchain WASM target, Pages workflow, README/product boundary clarification,
and a wave/release receipt. Build output stays below 5 MB and includes fixtures,
WASM, license, source links and commit/toolchain provenance.

## Acceptance review

Role-lens review by the implementing agent; no independent panel claimed.
All role files in `.roles/ROLE.md` were read. Actuary, finance and labor lenses:
pass for bounded display only; solvency/incidence analysis deferred to existing
SEM-006/008 and a future separately accepted browser package. Disability,
operations, integrity and aging lenses: pass conditional on keeping every facet,
appeal/accommodation and cohort tail visible. Citation, numeracy and scope:
pass with synthetic labels, explicit separate examples and no invented vintage.
Privacy and rights assurance: pass with closed native parsing, size bounds,
local worker, held/null preservation and accessible controls. Stakeholder lenses
retain retiree/disability/worker-caregiver tails; employer, frontline capacity
and future-taxpayer claims defer to SEM-008/009 and future browser packages.
No critical or major actionable finding remains in this contract. Implementation
must repeat this review against evidence before promotion.

## Exit and rollback

Require workspace format/check/clippy/tests/docs, native-to-executing-WASM
canonical byte parity for both fixtures, and browser checks for edits, holds,
invalid input, stale-result clearing, reset, downloads, loading/worker failure,
keyboard, narrow screen and `/ANCHOR/` prefix. Build/deploy from main only after
PR checks. Verify live files against the exact hosted build artifact. Record a
separate publication receipt and child SHA before any TRACKER gitlink change.
Rollback is a revert of this browser feature and previous Pages artifact;
canonical research holds and semantic core contracts remain untouched.

## Implementation review and local exit

All 45 workspace tests pass. Format, locked workspace check, strict Clippy,
documentation and WASM-target Clippy pass on Rust 1.95.0. Six Chromium browser
checks execute real WASM: exact native byte parity for both fixtures; all 11
service and 18 cohort/facet observations; missing/stale/null plus downloaded
held population; edited service evidence; service-only adequacy invariance;
size/parse failures; result invalidation/reset; loading/failure; keyboard,
390px viewport and project-prefix artifact links. Local Chromium revision
1243 is used by explicit executable override; CI installs the pinned test
package's own browser. The built surface is approximately 151 KB, below 5 MB.

Implementing-agent role-lens review found and resolved three presentation/release
issues: separate examples now explicitly forbid population linkage; the existing
combined content/software LICENSE is shipped without invented license paths;
small-screen tables now have a scroll instruction and keyboard-focusable regions.
All Parliament, editorial, assurance and stakeholder lenses retain the dispositions
and named defers above. There is no critical/major actionable finding in this
bounded surface. No independent panel, official research release, source-spine
completion, fiscal admission or public-policy validation is claimed. Publication
and exact-artifact verification remain a separate next deliverable.
