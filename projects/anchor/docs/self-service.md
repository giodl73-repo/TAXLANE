# Rebuild the existing workbenches

The public task runs locally without an account. Complete source and research
remain private; source releases require existing authorized GitHub access.
The public `build.html` guide names the exact source commit/tree, source archive,
trusted receiver and asset hashes for its deployed revision. Those identities
establish content integrity, not authorship, source freshness or policy authority.

## Receive authorized complete source

Download that revision's private source release using existing access. Verify
the trusted receiver ZIP SHA256 against the guide before extracting it into a
new trusted-receiver folder. The receiver uses Python standard library only;
it verifies the full source archive/tree/blob modes and bounded safe paths before
restoration. Reception does not install packages, acquire tools or execute Rust.
Use the guide's exact source archive SHA, never a hash supplied only by an
untrusted archive. Restore into a new separate source folder, then explicitly
execute the verified build. No Git checkout is required after reception.

## Installed tools and owned build inputs

Install Python 3.12+, Rust 1.95.0 with `wasm32-unknown-unknown`, native linker/
standard library and wasm-bindgen 0.2.127. Node 22, locked Playwright and its
Chromium are separate browser-test prerequisites. The builder does not install
these tools. All 12 original locked registry archives, 361 original files and
complete grants are in the private source-only `cargo-inputs` capsule. Python
verifies its trusted SHA, each Cargo checksum, inventory, modes and notices,
then restores new owned source/home folders. Cargo builds offline without a
prepopulated dependency cache. Original production Rust and Cargo.lock remain.

Run the README build command with new, separate input/home/private-output
destinations. The runtime must be below `dist`; private source artifacts must be
outside source and dist. Existing destinations are preserved. For a second build,
choose fresh destinations and an explicit `--output dist/another-build/ANCHOR`;
set `ANCHOR_DIST` to its parent directory when running the browser tests. The
compiled target may be reused explicitly, or left initially absent for a full
replay. Same-platform/toolchain byte equality does not imply equal compiler
bytes across operating systems or tool versions.

## Independent qualification

`tools/check-native.py` takes `--inputs`, `--cargo-home`, `--target`, a new
`--output` and the full `--expected-commit`. It verifies owned sources and runs
all original format/check/48 tests/Clippy/documentation/WASM/README gates.
`tools/check-controls.py` takes the same arguments plus `--site` and checks all
781 original complete native/WASM strings/errors and independent semantic
expectations. `tools/check-worker-local.py --site ... --matrix ... --output ...
--expected-commit ...` checks all781 responses through a fresh real HTTP worker.

`tools/check-source-replay.py --site ... --artifacts ... --output ...
--expected-commit ... --browser` receives complete source outside Git, builds
with fresh input/home/initially absent target, compares every runtime/private
artifact byte, and repeats all native, trust, browser and raw/worker controls.
Installed tools remain separate prerequisites. Raw failures and receipts are
retained in the new evidence directory. CI runs the same complete gates on the
exact PR head. Default-only private publication verifies full authenticated
asset bytes and anonymous repository/release/API/direct-download denial before
Pages may deploy the same source. Local success alone is not live qualification.

## Results and limits

Original combined synthetic and selected SSA pretty JSON exports are preserved.
Separate exact native service, adequacy and SSA JSON exports retain Rust's full
strings. Independent Stop/Retry keeps paired drafts/selected view and invalidates
stale exports. No upload, storage, analytics, new backend or person records.
All original facets, cohort tails, held/null evidence, SSA time bases/rounding,
legacy-date caveats, research/source-spine holds and no-authority flags remain.
Source-specific, software/content, helper, Cargo and Rust runtime grants remain
separate. Nothing here establishes individual eligibility, adequacy, savings,
solvency, actual delivery, fiscal admission or research/policy release authority.
