# TRACE-WP-WS-001 — ANCHOR whole-command-bounded workspace-policy trace

Date: 2026-07-29

Accepted WP: `48cf5582e4f1a0d8fbbf48ce9cc0734c763a27d670696b1744b1cf32bc675474`. Entry: `70a204322e164ba7823e9bb8f019d4c870cb4faf`. Single implementation/revert target: `407687157e4b082b84960336640a8ad5eaec4482`.

Exactly four implementation paths changed: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, and `tools/ws_policy_gate.ps1`. Process-lifetime peak and elapsed accounting begin with the public PowerShell process; post-interop execution is additionally kernel-capped by a Job Object. Tool captures consume a live shared remaining budget, and total output reconciles tool, worker, and reserved final-record bytes. The graph remains empty; 71 negative cases run per mode; no authority or hold is created.
