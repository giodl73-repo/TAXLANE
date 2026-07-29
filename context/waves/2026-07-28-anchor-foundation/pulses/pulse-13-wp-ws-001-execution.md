# Pulse 13 — WP-WS-001 entry and execution record

Date: 2026-07-29

Status: `accepted; active; implementation not yet authored`

## Entry decision

The ANCHOR maintainer enters only accepted `WP-WS-001` revision SHA-256
`48cf5582e4f1a0d8fbbf48ce9cc0734c763a27d670696b1744b1cf32bc675474`.
Acceptance Pulse 12 SHA-256 is
`52a2a6f8abaa8baa04e512387cdf74945de626e69a7db6b7f6b273806d53b354`.

The clean isolated branch is `codex/wp-ws-001-bootstrap`, based on acceptance
commit `5fd98be707d5fa8baf40c71adacc6d5167a4f855`. The worktree contained no
change at entry. Rust/Cargo 1.95.0, rustfmt, clippy, and PowerShell 7.6.4 are
available. The accepted 60-second, 1-GiB, and 10-MiB bounds and exact evidence
destinations apply.

## Entry scope

Implementation may change only `Cargo.toml`, `Cargo.lock`,
`rust-toolchain.toml`, and `tools/ws_policy_gate.ps1`. This pulse and the exact
accepted evidence/trace paths are control records, not implementation paths.
No TRACKER file or other WP may change.

## Present evidence state

Every command and case is `planned; not run`. `EVID-WP-WS-001` and
`TRACE-WP-WS-001` are absent. Entry is not implementation, evidence, exit,
hold closure, downstream-WP acceptance, or authority.
