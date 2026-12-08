# ANCHOR Change Control

## CHG-AN-CMD-BIND-001 — command-binding stage clarification

Status: `proposed; governance clarification; no implementation authority`

Date: 2026-07-29

### Controlled inputs

| Artifact | SHA-256 |
|---|---|
| Fixed `IMPLEMENTATION_PLAN.md` | `f28f5be6f510194563271b235f4806a5898f65841f50cb7972685af986f3cfbc` |
| Fixed `WORK_PACKAGES.md` | `f5b1ddded1b1caa77c55365dc572c365638e757943e172f3f084fd3df94d7ad2` |
| Fixed `VERIFICATION.md` | `bf193ada41b66518112b020ca6ff7e426ad3c32897ca174b435004729bb86020` |
| Fixed `VALIDATION.md` | `284c75bd5e6f6ced80edf3bbc94db59e3e36bc4a4b8396de167fac2ef02e8ba5` |
| V&V fixed-point Pulse 10 | `05ed1af188506193e4fa4be1ca2f4dc7b45448d60c0af96bc4709671e364a036` |

### Contradiction

The earlier `WORK_PACKAGES.md` planning candidate says both that `WP-VV-001`
fixes commands and that it exits with every command slot bound. The later
independently reviewed V&V fixed point deliberately fixes the command identity
registry and binding schema while leaving concrete tool invocations unbound
until an exact implementation WP is separately authored and accepted.

Reading the earlier wording as a requirement for concrete commands during
document-only `WP-VV-001` would contradict its product L0/L1/L2 `N/A` posture,
would require a workspace that `WP-VV-001` is forbidden to create, and would
make the explicitly approved WS-first bootstrap impossible.

### Exact clarification

If accepted, this change controls only the following three interpretations:

1. “`WP-VV-001` fixes proof methods and commands” means it fixes proof methods,
   symbolic command identities, and the mandatory concrete-binding fields.
2. “every command slot bound” in the `WP-VV-001` exit row means every slot is
   defined and allocated at planning resolution; it does not mean that a tool,
   version, target, invocation, bound, or evidence path already exists.
3. “commands are unavailable pending `WP-VV-001`” means commands remain
   unavailable until `WP-VV-001` is complete **and** the separately authored,
   independently accepted exact implementation WP binds its concrete commands
   before entry.

The later Pulse 10 V&V fixed-point decision remains authoritative for this
stage transition. A concrete command can be bound only in a fresh exact WP
revision; changing it later requires a successor revision and new acceptance.

### Invariants and non-effects

- No controlled requirement, specification, hold, design decision, interface,
  package allocation, code-rigor allocation, WP predecessor, evidence result,
  or V&V method changes.
- All 15 holds remain open. `WP-WS-001` remains unaccepted and not entered.
- No Cargo file, source, fixture, command run, evidence, hold closure, HND
  emission, Taxlane mutation, policy/rate/allocation decision, official action,
  external action, push, or release is authorized.

## Current successor status — 2026-07-29

The statements above are the immutable posture of the earlier clarification.
Subsequent accepted `WP-WS-001` execution created the empty coordination
workspace and closed only that WP at `42e294617ef235db89e574dccf48200992842ca9`.
`CHG-AN-WS-MEM-002` assigns each first Rust-package WP an explicit
configuration-only `PKG-WS-001` membership-integration touch. It creates no
semantic/runtime edge, hold closure, downstream WP acceptance, handoff,
release, rate, allocation, or public authority.
- Any broader interpretation is outside this change and requires a controlled
  successor with fresh impact analysis and independent review.

### Acceptance gate

This clarification becomes effective only when an independent digest-bound
review finds no unresolved critical or major issue and the ANCHOR
maintainer/stage controller records acceptance in the wave pulse. Authoring
this file alone changes no active gate.
