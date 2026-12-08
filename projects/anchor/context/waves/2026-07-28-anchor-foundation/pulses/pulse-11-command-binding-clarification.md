# Pulse 11 — command-binding clarification

Date: 2026-07-29

Assignment: `ASG-ANCHOR-CHANGE-CONTROL-001`

## Objective

Resolve the single command-binding timing contradiction identified after the
V&V fixed point without changing any controlled technical allocation or
accepting an implementation work package.

## Author result

`CHG-AN-CMD-BIND-001` distinguishes the symbolic command registry fixed by
document-only `WP-VV-001` from the concrete commands that each separately
accepted implementation WP must bind before entry. It preserves the WS-first
bootstrap, all fixed V&V methods, every open hold, and every no-authority
boundary.

## Independent review

The independent BASTION-author review bound `CHANGE_CONTROL.md` SHA-256
`f6dc38962d9eb8d721a3e325d2144344b1ca89ac994f15d89735de493fa395d2`.
It confirmed all five controlled-input digests against current bytes and found
zero critical, major, or actionable minor issue. The review found the change
strictly limited to reconciling stale pre-V&V command-timing wording with the
later authoritative V&V fixed point: `WP-VV-001` fixes symbolic identities,
allocation, and the binding schema; a later exact accepted implementation WP
binds tool, version, target, invocation, finite bounds, and evidence path
before entry.

The review confirmed zero change to a requirement, specification, hold,
design decision, interface, package or CR allocation, WP predecessor, evidence
result, or V&V method. All 15 holds remain open and `WP-WS-001` remains
unaccepted and unentered. Recommended disposition: independent digest-bound
`pass` for only `CHG-AN-CMD-BIND-001` at the digest above.

## Stage-controller decision

The ANCHOR maintainer/stage controller accepts `CHG-AN-CMD-BIND-001` at
SHA-256 `f6dc38962d9eb8d721a3e325d2144344b1ca89ac994f15d89735de493fa395d2`.
The clarification is effective only for command-binding timing and does not
change the fixed source documents' bytes or digests. Any broader change
requires a controlled successor and fresh independent review.

Disposition: **governance-only `pass`; clarification accepted**.

No WP is accepted or entered. No code, Cargo state, command run, evidence,
hold closure, HND emission, Taxlane action, policy/rate/allocation decision,
push, external action, or release is created or authorized.
