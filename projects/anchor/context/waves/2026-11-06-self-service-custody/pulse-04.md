# Pulse 04 — Independent complete rebuild and private publisher candidate

Exact implemented builder/interface source `480fb79e3987b30f2398f94ad7b2d64d9c561375`
(tree `e9e2a67acd0cef28310e3561b4dacb2b5bf19a0e`) builds a 33-file / 996,648-byte
public runtime and seven separate private assets. Full source: 202 files /
3,011,353 file bytes; source archive: 1,148,608 bytes, SHA256
`fccdc1a942b6292b9e63005f3f0a6fdd1f6ce06aa352c5187be0d27c95166404`.
Receiver: 22,264 bytes, SHA256
`8f2e672c504cd1dbf40c37b63f314ebdd67da103af2611eb3c2d36150df04943`.
The 480fb79 runtime manifest SHA256 is
`fd0ec69ce75a92223ebac2d5cd47d7bc401f5e0bd88984f315170ac22b440c06`.

All 25 managed browser cases pass: original 20 plus exact native/pretty exports,
independent Stop/Retry, duplicate readiness, complete public hashes/allowlist,
private-file absence and 390px noJS guide. Five local desktop/mobile/controls/
stopped/guide screenshots were manually inspected; no page errors or horizontal
page overflow. Source/canonical pointer and live website remain unchanged.

The trusted receiver bundle was independently compared byte-for-byte with the
source-bound expected bundle before execution. Reception runs with empty PATH,
PYTHONPATH removed and site packages disabled. The complete source is restored
outside Git. Git is absent from the rebuild PATH. New owned input/home folders
and an initially absent target reproduce every one of the 33 public runtime
files and every one of the seven private source artifacts byte-for-byte.
The received tree remains exact after rebuilding and testing. This is Windows/
Rust1.95.0/bindgen0.2.127 scoped proof, not cross-platform compiler-byte equality.

The received source passes 48 native tests, its 37 source/input adversarial
tests, all 25 browser cases and all 781 direct WASM and real HTTP worker controls.
Full success/error strings remain the original anchored 1,786,052-byte stream,
SHA256 `eaee3b2add0393ba7746d61d22a87105b4bcc2b988314ccd31c16f8f96e2db0e`.
The remapped Windows module is 141,994 bytes, SHA256
`f3197dd13028151ec2dff51826b76fa359137145616d8cd072071ae02a6a1bff`.
Module bytes differ from the unremapped original build; all original response
bytes and production Rust remain identical. No input/output normalization or
control exclusions are used.

Retained failures: the first builder candidate shadowed the source `package`
helper with a native-package loop variable. The next commit disambiguates the
helper; the corrected candidate passes. An initial observation script used
Python `-I`, which removes the trusted sibling module directory as well as site
packages, so reception did not start. The corrected observation uses `-S` with
PYTHONPATH removed and the fully verified trusted bundle; the original guide's
normal Python invocation was unchanged. Raw failures remain outside Git.

This checkpoint also adds source/runtime identity reconciliation and the private
publication state machine adapted from LIFELINE with original grants retained.
All 52 current input/source/publication trust tests pass (23+14+15); publication
tests use fake endpoints and do not publish a release. Local reconciliation
checks the actual seven separate private assets and all33 public files against
complete Git-bound source, generated index/guide, original grants/data/fixtures,
owned locked inputs and revision identities. It does not turn metadata into
native correctness or authorize public source disclosure.

Implementing-agent role fixed point: citation/numeracy/scope pass against the
original eight SSA values, date/period distinctions, 781 complete responses and
independent semantic expectations. Privacy/rights pass local-only aggregate/
synthetic computation and private-source/public-allowlist custody. Actuary,
finance, labor, aging, disability, integrity, operations and stakeholder lenses
retain all original adequacy, distribution, source-spine, real delivery and
authority holds and named SEM-006/008/009/future-source defers. No independent
panel, research release or policy/fiscal promotion is claimed.

These new verifier/publisher/evidence files make this checkpoint a later source
than the exact 480fb79 replay above. Hosted PR gates, complete current-head replay,
actual default private authenticated publication and anonymous denial, deployment
and live/navigation/export/visual checks are still required. Do not advance
TRACKER or call this a qualified delivery until those actual gates pass.
