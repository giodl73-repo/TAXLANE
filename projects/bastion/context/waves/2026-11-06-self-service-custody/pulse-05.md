# Pulse05 — Complete local replay and hosted delivery gates

Implementation `2585bd3aa256e0cd7a0126ddcce21dc6c3932a5a` passes52 original
native tests,65 custody/publication controls,24 browser cases and722 full
native/direct-WASM/actual-HTTP-worker response comparisons. Full received source
rebuilds all35 public files and8 private artifacts byte-for-byte in new input,
Cargo-home and target directories. Public runtime is4,801,031 bytes, including
the unchanged optional4,185,609-byte PDF; primary work does not fetch that PDF.
Raw receipts and commands are preserved in `validation/pulse-05/` with hashes.

The subsequent workflow change checks exact PR heads, installs explicit pinned
tool prerequisites, builds with owned Rust/Python inputs offline, runs original
native and full browser/response gates, and independently replays complete source.
Default deployment requires private source publication with authenticated full
asset readback and anonymous access denial before Pages permission is granted.

This is local implementation evidence, not qualification of the later workflow
commit. Actual hosted PR/default artifacts, publication and live delivery remain
separate gates. Original Rust/data/research/authority holds remain unchanged.
