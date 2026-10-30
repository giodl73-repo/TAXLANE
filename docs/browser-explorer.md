# Household resource path explorer

Open the [live explorer](https://giodl73-repo.github.io/LIFELINE/).

The browser task uses the same Rust `parse`/`analyze` library as `lifeline
analyze`, compiled as a WASM module and run in a worker. The UI plots annual
earnings, benefits and combined resources at the supplied steps, then reports
resource cliffs, minimum served/eligible share, maximum administration hours
and notice/appeal protection independently. There is no interpolation of actual
program rules, individual eligibility or fiscal-admission calculation.

Inputs are hypothetical aggregate TSV rows, limited to 64 KiB and 100 unique
earnings steps. Amounts and eligible counts are capped at one billion, annual
administrative hours at 8760, served cannot exceed eligible, and all numbers
must be nonnegative integers. Earnings steps sort before comparison. The native
parser also now rejects signed-integer overflow and computes share multiplication
in `u128`, preserving ordinary native outputs while rejecting unsafe extremes.

The first version has no upload, browser storage, network data submission or
share URL. Results are invalidated as soon as inputs change. Row and result
downloads are independent. No eligible households means take-up is unassessed,
not an observed zero. All browser paths retain synthetic/hypothetical status;
source-looking comments cannot promote a user scenario into official evidence.

WP-WEB-003 adds draft-preserving Retry separately from Reset Cedar. Initial
fixture loading has a ten-second deadline; a failed load never seeds over edited
or empty input. Row download is independent of engine readiness. SNAP restart
retains its year pair, and obsolete workers cannot restore stale results. This
adds no storage, network submission, rule or source/eligibility interpretation.
Editing a draft while the engine loads keeps the initialization deadline active;
only stale computation timers are canceled by edits after the engine is ready.

## Reproduce

Rust 1.95.0, `wasm32-unknown-unknown`, Node 22 and Python 3.12+ are the build
baseline. No WASM binding generator is required: a small buffer ABI exposes the
shared Rust function without unsafe Rust or an alternate JavaScript algorithm.
Rust owns and reuses the request/response buffers; one worker owns each module.

```powershell
cargo fmt --all --check
cargo test --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo run --locked --quiet --bin lifeline -- analyze fixtures/cedar-benefit-path.tsv
python tools/build-pages.py
npm ci
npx playwright install chromium
npm test
```

If reusing an installed browser, set `LIFELINE_BROWSER_PATH`. Serve `dist/`
and open `/LIFELINE/`; the test configuration runs this under the project prefix.
The build enforces a 5 MB budget. CI validates PRs and deploys the tested artifact
only on `main`. A new Pages site still needs repository hosting enabled before
its first deployment; a successful local build is not a live-release receipt.

## Local evidence — 2026-10-23

- 34 native tests passed; the original README example remains one $2,000 cliff,
  7500 basis-point minimum served/eligible share and an 18-hour maximum burden.
- Strict workspace clippy and formatting passed. One pre-existing owned-string
  comparison warning was repaired without changing its date comparison.
- Release WASM and full site: **73,914 bytes** on Windows, below the budget.
- Four real-WASM Chromium tests passed: native fixture values/result export;
  own edits plus independent rights hold; invalid/oversized input, stale-result
  clearing/reset/mobile; failed WASM download and retry.
- Windows Chromium revision 1243 desktop and 390px screenshots inspected; no
  horizontal page overflow. Table/textarea scrolling stays within its container.
- Five-row local HTTP observation: 126 ms navigation-to-result; one already-loaded
  worker calculation about 0.20 ms. These are environment-specific observations,
  not production performance claims.

The first exact-main build/deploy and live-browser receipts are recorded in
the [local wave](../context/waves/2026-10-23-browser-path/README.md).

## Frozen official comparison follow-through

WP-WEB-002 adds a separate national SNAP comparison. Its four closed year pairs
use the existing official native parser and analysis in shared Rust. Build-time
`python tools/snap_source.py` verifies the original July 10, 2026 PDF hash and
FY2024/FY2025 rows using pinned pypdf 6.11.0 (layout extraction, exact Decimal
conversion). No PDF parser is shipped to the browser. Install with
`python -m pip install --require-hashes --only-binary=:all: -r tools/requirements-source.txt`.
The existing synthetic path's behavior and original four browser cases remain.
Monthly participation/benefit averages and annual nominal costs are not a
household resource path, eligibility rule, service outcome or savings estimate.
