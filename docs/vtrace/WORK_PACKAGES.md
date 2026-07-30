# ANCHOR Work Packages

## 1. Register status

This is an implementation-planning register, not implementation authority.
`WP-VV-001` planning and `WP-WS-001` execution are complete. The accepted
empty Rust workspace exists with digest-bound evidence. `WP-REV-001` and
`WP-TST-001` are acceptance-ready; the other 14 implementation WPs remain
`proposed; entry_blocked`. No semantic product, hold closure, handoff, release,
or public authority exists.

The common entry/exit gates, exact aliases, branch/change/rollback rules,
assurance lanes, integration order, source spine, and command-slot posture in
`IMPLEMENTATION_PLAN.md` are normative for every row here.

Owner-directed `WP-SEM-001` and `WP-SEM-002` are bounded safe-synthetic
demonstration overlays recorded in their own files. They are not members of
the canonical register or DAG and cannot be cited as completing, bypassing, or
unblocking any row below.

## 2. Work-package register

| WP | Exact boundary | Smallest coherent deliverable | Predecessors | Applicable assurance | Status |
|---|---|---|---|---|---|
| `WP-VV-001` | VTRACE documents only | Fixed verification and validation plans; exact command/evidence registry | frozen baseline | Privacy, Rights, Review, fixed semantic owners | `complete; accepted planning fixed point` |
| `WP-WS-001` | `PKG-WS-001` | Policy-only workspace skeleton; no semantics | `WP-VV-001` | Scope, Review | `complete; accepted` |
| `WP-CUST-001` | `PKG-CUST-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Aggregate admission, custody, privacy, dormant XREL | `WP-WS-001`, `WP-REV-001`, `WP-TST-001` | Privacy, Data, Scope, Review | `proposed; entry_blocked` |
| `WP-SCN-001` | SCN in `PKG-DOM-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Versioned scenario and successor input | `WP-CUST-001`, `WP-REV-001`, `WP-TST-001` | Methodology, Finance, Data, Review | `proposed; entry_blocked` |
| `WP-ADQ-001` | ADQ in `PKG-DOM-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Six separate adequacy facets | `WP-SCN-001` | Rights, Adequacy, Methodology, Review | `proposed; entry_blocked` |
| `WP-SRV-001` | SRV in `PKG-DOM-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Separate retirement/disability service paths | `WP-SCN-001` | Rights, Actuary, Disability, Operations, Review | `proposed; entry_blocked` |
| `WP-EMP-001` | EMP in `PKG-DOM-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Aggregate employer/labor incidence | `WP-CUST-001` | Privacy, Employer, Finance, Review | `proposed; entry_blocked` |
| `WP-PAY-001` | PAY in `PKG-DOM-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Integrity states and realization bridge | `WP-SRV-001` | Rights, Integrity, Finance, Review | `proposed; entry_blocked` |
| `WP-ACC-001` | `PKG-ACC-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Accounting identities and reconciliation | `WP-SCN-001`, `WP-EMP-001`, `WP-PAY-001` | Finance, Actuary, Numeracy, Review | `proposed; entry_blocked` |
| `WP-CND-001` | CND in `PKG-PATH-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Complete candidate/valid-null assembly | `WP-ADQ-001`, `WP-SRV-001`, `WP-EMP-001`, `WP-PAY-001`, `WP-ACC-001` | Rights, Delivery, Finance, Review | `proposed; entry_blocked` |
| `WP-ADP-001` | ADP in `PKG-PATH-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Bounded alternatives and lifecycle custody | `WP-SCN-001`, `WP-ADQ-001`, `WP-SRV-001`, `WP-EMP-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-CND-001` | Rights, Delivery, Methodology, Review | `proposed; entry_blocked` |
| `WP-DEL-001` | DEL in `PKG-PATH-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Delivery readiness, rollback, realization, successor request | `WP-ADQ-001`, `WP-SRV-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-ADP-001` | Rights, Delivery, Operations, Review | `proposed; entry_blocked` |
| `WP-REV-001` | `PKG-REV-001` plus `PKG-WS-001` membership integration | Pure review/dissent/evidence-state scaffolding only | `WP-WS-001`; no CUST/product predecessor | Privacy, Rights, Review | `proposed; acceptance_ready` |
| `WP-HND-001` | `PKG-HND-001` + exact `PKG-REV-001`/`PKG-TST-001` sidecar delta | Held/no-emission proof only | all current active product outputs and reviews | Privacy, Rights, Finance, Handoff, Scope, Review | `proposed; entry_blocked` |
| `WP-TST-001` | `PKG-TST-001` plus `PKG-WS-001` membership integration | Pure independent harness scaffolding only | `WP-WS-001`; no CUST/product predecessor | Privacy, Rights, Methodology, Review | `proposed; acceptance_ready` |
| `WP-GEN-001` | `PKG-GEN-001` | Reproducible derivative artifact custody | all completed in-scope product digests, including HND no-emission | Privacy, Data, Citation, Review | `proposed; entry_blocked` |
| `WP-DOC-001` | `PKG-DOC-001` | Contract and trace documentation | all completed in-scope product digests, including HND no-emission | Citation, Numeracy, Scope, Privacy, Rights, Review | `proposed; entry_blocked` |
| `WP-INT-001` | fixed ten-package graph | Final source spine, support isolation, forbidden-edge and hold-transpose evidence | exact direct predecessor set `WP-CURRENT-PRODUCT` + `WP-SUPPORT` (16 WPs); future emission excluded | Privacy, Rights, all fixed semantic owners, Review | `proposed; entry_blocked` |

### 2.1 Deferred future handoff-emission control

`FUT-HND-EMIT-001` is a change-control candidate, not a WP, package, interface,
dependency, or authority. It records only this future gate: all 15 applicable
holds and the shared mapping must be closed through their fixed owners; VTRACE
impact analysis must be accepted; a new exact future WP must be authored and
independently accepted; and fresh verification, validation, assurance, trace,
and external-boundary evidence must bind that future digest. No current WP,
including `WP-HND-001`, may implement or imply emission.

## 3. Exact source allocation

### 3.1 Requirements and functional specifications

Ranges are inclusive. Each controlled identity appears in exactly one primary
implementation WP; cross-cutting enforcement WPs do not change semantic
ownership.

| Exact source set | Count | Primary WP | Cross-cutting enforcement |
|---|---:|---|---|
| `REQ-SCP-001`–`004` | 4 | `WP-CUST-001` | producer-owned REV/TST delta within `WP-CUST-001`; `WP-INT-001` |
| `REQ-DAT-001`–`005` | 5 | `WP-CUST-001` | producer-owned REV/TST delta within `WP-CUST-001`; `WP-INT-001` |
| `REQ-SCN-001`–`007` | 7 | `WP-SCN-001` | `WP-ACC-001`; producer-owned sidecar within `WP-SCN-001`; `WP-INT-001` |
| `REQ-ADQ-001`–`006` | 6 | `WP-ADQ-001` | `WP-CND-001`; producer-owned sidecar within `WP-ADQ-001`; `WP-INT-001` |
| `REQ-SRV-001`–`010` | 10 | `WP-SRV-001` | `WP-CND-001`, `WP-DEL-001`; producer-owned sidecar within `WP-SRV-001`; `WP-INT-001` |
| `REQ-EMP-001`–`002` | 2 | `WP-EMP-001` | `WP-ACC-001`; producer-owned sidecar within `WP-EMP-001`; `WP-INT-001` |
| `REQ-PAY-001`–`003` | 3 | `WP-PAY-001` | `WP-ACC-001`; producer-owned sidecar within `WP-PAY-001`; `WP-INT-001` |
| `REQ-ACC-001`–`005` | 5 | `WP-ACC-001` | producer-owned sidecar within `WP-ACC-001`; `WP-INT-001` |
| `REQ-CND-001`–`007` | 7 | `WP-CND-001` | `WP-DEL-001`; producer-owned sidecar within `WP-CND-001`; `WP-INT-001` |
| `REQ-ADP-001`–`011` | 11 | `WP-ADP-001` | `WP-DEL-001`; producer-owned sidecar within `WP-ADP-001`; `WP-INT-001` |
| `REQ-HND-001`–`003` | 3 | `WP-HND-001` | producer-owned sidecar within `WP-HND-001`; `WP-INT-001`; future subset deferred to `FUT-HND-EMIT-001` |
| `REQ-VFY-001`–`004` | 4 | `WP-REV-001` | `WP-VV-001`, `WP-TST-001`, `WP-INT-001`, `WP-DOC-001` |
| **Requirements** | **67** | **zero orphan** | |
| `SPEC-SCP-001`–`002` | 2 | `WP-CUST-001` | producer-owned REV/TST delta within `WP-CUST-001`; `WP-INT-001` |
| `SPEC-DAT-001`–`003` | 3 | `WP-CUST-001` | producer-owned REV/TST delta within `WP-CUST-001`; `WP-INT-001` |
| `SPEC-SCN-001`–`003` | 3 | `WP-SCN-001` | `WP-ACC-001`; producer-owned sidecar within `WP-SCN-001`; `WP-INT-001` |
| `SPEC-ADQ-001`–`002` | 2 | `WP-ADQ-001` | `WP-CND-001`; producer-owned sidecar within `WP-ADQ-001`; `WP-INT-001` |
| `SPEC-SRV-001`–`005` | 5 | `WP-SRV-001` | `WP-CND-001`, `WP-DEL-001`; producer-owned sidecar within `WP-SRV-001`; `WP-INT-001` |
| `SPEC-EMP-001`–`002` | 2 | `WP-EMP-001` | `WP-ACC-001`; producer-owned sidecar within `WP-EMP-001`; `WP-INT-001` |
| `SPEC-PAY-001`–`002` | 2 | `WP-PAY-001` | `WP-ACC-001`; producer-owned sidecar within `WP-PAY-001`; `WP-INT-001` |
| `SPEC-ACC-001`–`003` | 3 | `WP-ACC-001` | producer-owned sidecar within `WP-ACC-001`; `WP-INT-001` |
| `SPEC-CND-001`–`003` | 3 | `WP-CND-001` | `WP-DEL-001`; producer-owned sidecar within `WP-CND-001`; `WP-INT-001` |
| `SPEC-ADP-001`–`004` | 4 | `WP-ADP-001` | `WP-DEL-001`; producer-owned sidecar within `WP-ADP-001`; `WP-INT-001` |
| `SPEC-HND-001`–`002` | 2 | `WP-HND-001` | producer-owned sidecar within `WP-HND-001`; `WP-INT-001`; future subset deferred to `FUT-HND-EMIT-001` |
| `SPEC-VFY-001`–`003` | 3 | `WP-REV-001` | `WP-VV-001`, `WP-TST-001`, `WP-INT-001`, `WP-DOC-001` |
| **Functional specifications** | **34** | **zero orphan** | |

### 3.2 Nonfunctional specifications

| Source | Exact implementation WPs |
|---|---|
| `SPEC-NF-001` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-002` | `WP-CUST-001`, `WP-REV-001`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-003` | `WP-CUST-001`, `WP-EMP-001`, `WP-REV-001`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-004` | `WP-SRV-001`, `WP-PAY-001`, `WP-CND-001`, `WP-DEL-001`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-005` | `WP-ADQ-001`, `WP-EMP-001`, `WP-ACC-001`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-006` | `WP-SCN-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-007` | `WP-ACC-001`, `WP-ADP-001`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-008` | `WP-CUST-001`, `WP-SCN-001`, `WP-ADQ-001`, `WP-ADP-001`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-009` | `WP-CUST-001`, `WP-REV-001`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-010` | `WP-CUST-001`, `WP-SCN-001`, `WP-ACC-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-REV-001`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-011` | `WP-SCN-001`, `WP-ADP-001`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `SPEC-NF-012` | `WP-REV-001`, `WP-TST-001`, `WP-DOC-001`, `WP-INT-001` |

### 3.3 Held specification identities and TBDs

Each row is an explicit `block`, not work permission. These 15 pairs remain
open and conjunctive.

In this table, “affected producer-owned REV/TST deltas” is not another WP: it
is an inseparable exit obligation of each producer WP already named in that
row. The `WP-REV-001` and `WP-TST-001` bootstraps are not semantically blocked
by a domain hold. `WP-HND-001` may prove no emission with holds open.
`FUT-HND-EMIT-001` is not a WP and remains deferred until all holds close and
a new future WP is independently accepted.
“Same affected sidecars” below means exactly the REV/TST delta owned by each
semantic blocker named in that row; it never means the REV/TST bootstrap WPs.

| Exact held pair | Exact current-WP blockers | Exact proof-input disposition | Future emission disposition |
|---|---|---|---|
| `SPEC-UNK-PRIV-001` / `TBD-PRIV-001` | `WP-CURRENT-SEMANTIC`, `WP-GEN-001`, `WP-INT-001` | `WP-HND-001`, affected producer sidecar deltas, `WP-TST-001`, `WP-INT-001` prove hold/no emission | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-SRV-001` / `TBD-SRV-001` | `WP-SRV-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-DIS-001` / `TBD-DIS-001` | `WP-SRV-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-EMP-001` / `TBD-EMP-001` | `WP-EMP-001`, `WP-ACC-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-PAY-001` / `TBD-PAY-001` | `WP-SRV-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-OPS-001` / `TBD-OPS-001` | `WP-SRV-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-DST-001` / `TBD-DST-001` | `WP-ACC-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-ADQ-001` / `TBD-ADQ-001` | `WP-ADQ-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-SCN-001` / `TBD-SCN-001` | `WP-SCN-001`, `WP-ADQ-001`, `WP-SRV-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-SRC-001` / `TBD-SRC-001` | `WP-SCN-001`, `WP-ADQ-001`, `WP-SRV-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-CND-001` / `TBD-CND-001` | `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-ADP-001` / `TBD-ADP-001` | `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-OBS-001` / `TBD-OBS-001` | `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |
| `SPEC-UNK-HND-001` / `TBD-HND-001` | none: no current WP may emit | `WP-HND-001`, its sidecar delta, `WP-TST-001`, `WP-INT-001` prove no emission | `FUT-HND-EMIT-001` deferred; new accepted WP required |
| `SPEC-UNK-ACC-001` / `TBD-ACC-001` | `WP-SCN-001`, `WP-ADQ-001`, `WP-SRV-001`, `WP-EMP-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-CND-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-INT-001` | same affected sidecars plus `WP-HND-001`/`WP-TST-001`/`WP-INT-001` | `FUT-HND-EMIT-001` deferred |

### 3.4 Design decisions, interfaces, and packages

| Source | Exact WP allocation |
|---|---|
| `DES-001` | `WP-CUST-001` including its sidecar delta, `WP-INT-001` |
| `DES-002` | `WP-CUST-001`, `WP-HND-001` including their sidecar deltas, `WP-INT-001` |
| `DES-003` | `WP-SCN-001` including its sidecar delta, `WP-INT-001` |
| `DES-004` | `WP-ADQ-001` including its sidecar delta, `WP-INT-001` |
| `DES-005` | `WP-SRV-001` including its sidecar delta, `WP-INT-001` |
| `DES-006` | `WP-EMP-001` including its sidecar delta, `WP-INT-001` |
| `DES-007` | `WP-PAY-001` including its sidecar delta, `WP-INT-001` |
| `DES-008` | `WP-ACC-001`, `WP-PAY-001`, `WP-EMP-001` including their sidecar deltas, `WP-INT-001` |
| `DES-009` | `WP-CND-001` including its sidecar delta, `WP-INT-001` |
| `DES-010` | `WP-ADP-001` including its sidecar delta, `WP-INT-001` |
| `DES-011` | `WP-SRV-001`, `WP-CND-001`, `WP-DEL-001` including their sidecar deltas, `WP-INT-001` |
| `DES-012` | `WP-CUST-001`, `WP-SCN-001`, `WP-ACC-001` including their sidecar deltas, `WP-INT-001` |
| `DES-013` | `WP-CUST-001`, `WP-ADP-001`, `WP-DEL-001` including their sidecar deltas, `WP-INT-001` |
| `DES-014` | `WP-REV-001`, `WP-TST-001`, `WP-DOC-001`, `WP-INT-001` |
| `DES-015` | `WP-HND-001` including its sidecar delta, `WP-INT-001`; future emission explicitly deferred to `FUT-HND-EMIT-001` |
| `DES-016` | `WP-CURRENT-PRODUCT` including producer-owned sidecar deltas, `WP-GEN-001`, `WP-INT-001` |
| `DES-017` | `WP-WS-001`, `WP-DOC-001`, `WP-TST-001`, `WP-GEN-001`, `WP-INT-001` |
| `DES-018` | `WP-REV-001`, `WP-TST-001`, `WP-VV-001`, `WP-INT-001` |
| `IF-SRC-001.v1`, `IF-PRIV-001.v1`, `IF-XREL-001.v1` | `WP-CUST-001` including its sidecar delta, `WP-INT-001`; XREL is dormant/no flow |
| `IF-SCN-001.v1` | `WP-SCN-001` including its sidecar delta, `WP-INT-001` |
| `IF-ADQ-001.v1` | `WP-ADQ-001` including its sidecar delta, `WP-INT-001` |
| `IF-SRV-001.v1` | `WP-SRV-001` including its sidecar delta, `WP-INT-001` |
| `IF-EMP-001.v1` | `WP-EMP-001` including its sidecar delta, `WP-INT-001` |
| `IF-PAY-001.v1` | `WP-PAY-001` including its sidecar delta, `WP-INT-001` |
| `IF-ACC-001.v1` | `WP-ACC-001` including its sidecar delta, `WP-INT-001` |
| `IF-ADP-001.v1` | `WP-ADP-001` including its sidecar delta, `WP-INT-001` |
| `IF-DEL-001.v1` | `WP-DEL-001` including its sidecar delta, `WP-INT-001` |
| `IF-REV-001.v1` | `WP-REV-001`, producer-owned sidecar deltas, `WP-INT-001` |
| `IF-HND-001.v1` | `WP-HND-001` including its sidecar delta, `WP-INT-001`; current behavior is no emission and future emission is `defer` under `FUT-HND-EMIT-001` |
### 3.4.1 Exact WP-to-package forward touch allocation

A touch is a primary slice, first-member workspace integration,
producer-owned REV/TST sidecar delta, or final integration custody. Reading a predecessor digest does not create a touch.
`PKG-ALL` is the exact ten-package set in the reverse table below.

| WP | Exact touched package set |
|---|---|
| `WP-VV-001` | `∅` |
| `WP-WS-001` | `{PKG-WS-001}` |
| `WP-CUST-001` | `{PKG-WS-001, PKG-CUST-001, PKG-REV-001, PKG-TST-001}` |
| `WP-SCN-001` | `{PKG-WS-001, PKG-DOM-001, PKG-REV-001, PKG-TST-001}` |
| `WP-ADQ-001` | `{PKG-DOM-001, PKG-REV-001, PKG-TST-001}` |
| `WP-SRV-001` | `{PKG-DOM-001, PKG-REV-001, PKG-TST-001}` |
| `WP-EMP-001` | `{PKG-DOM-001, PKG-REV-001, PKG-TST-001}` |
| `WP-PAY-001` | `{PKG-DOM-001, PKG-REV-001, PKG-TST-001}` |
| `WP-ACC-001` | `{PKG-WS-001, PKG-ACC-001, PKG-REV-001, PKG-TST-001}` |
| `WP-CND-001` | `{PKG-WS-001, PKG-PATH-001, PKG-REV-001, PKG-TST-001}` |
| `WP-ADP-001` | `{PKG-PATH-001, PKG-REV-001, PKG-TST-001}` |
| `WP-DEL-001` | `{PKG-PATH-001, PKG-REV-001, PKG-TST-001}` |
| `WP-REV-001` | `{PKG-WS-001, PKG-REV-001}` |
| `WP-HND-001` | `{PKG-WS-001, PKG-HND-001, PKG-REV-001, PKG-TST-001}` |
| `WP-TST-001` | `{PKG-WS-001, PKG-TST-001}` |
| `WP-GEN-001` | `{PKG-GEN-001}` |
| `WP-DOC-001` | `{PKG-DOC-001}` |
| `WP-INT-001` | `PKG-ALL` |

### 3.4.2 Package-to-WP reverse touch transpose

| Package | Exact touching WP set |
|---|---|
| `PKG-WS-001` | `{WP-WS-001, WP-CUST-001, WP-SCN-001, WP-ACC-001, WP-CND-001, WP-REV-001, WP-HND-001, WP-TST-001, WP-INT-001}` |
| `PKG-CUST-001` | `{WP-CUST-001, WP-INT-001}` |
| `PKG-DOM-001` | `WP-DOMAIN` + `{WP-INT-001}` |
| `PKG-ACC-001` | `{WP-ACC-001, WP-INT-001}` |
| `PKG-PATH-001` | `WP-PATH` + `{WP-INT-001}` |
| `PKG-REV-001` | `{WP-REV-001}` + `WP-SIDECAR-PRODUCERS` + `{WP-INT-001}` |
| `PKG-HND-001` | `{WP-HND-001, WP-INT-001}`; no future-emission WP exists |
| `PKG-DOC-001` | `{WP-DOC-001, WP-INT-001}` |
| `PKG-TST-001` | `{WP-TST-001}` + `WP-SIDECAR-PRODUCERS` + `{WP-INT-001}` |
| `PKG-GEN-001` | `{WP-GEN-001, WP-INT-001}` |

The 18 forward rows and ten reverse rows are exact transposes: 55 WP/package
touch pairs, zero forward-only pairs, and zero reverse-only pairs.

### 3.5 Code-rigor constraints

This table is the exact CR disposition. `WP-VV-001` fixes proof methods and
commands; listed implementation WPs later produce the evidence. Every row is
blocked from implementation now.

| CR set | Exact work-package allocation |
|---|---|
| `CR-001` | `WP-VV-001`, `WP-WS-001`, `WP-DOC-001` |
| `CR-002` | `WP-CURRENT-PRODUCT`, `WP-TST-001` |
| `CR-003` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `CR-004`–`CR-006` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `CR-007` | `WP-WS-001`, `WP-CURRENT-PRODUCT`, `WP-INT-001` |
| `CR-008`–`CR-010` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `CR-011` | `WP-CUST-001`, `WP-SCN-001`, `WP-ADQ-001`, `WP-ACC-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-REV-001`, `WP-HND-001`, `WP-TST-001`, `WP-GEN-001`, `WP-INT-001` |
| `CR-012` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `CR-013` | `WP-CUST-001`, `WP-SCN-001`, `WP-ACC-001`, `WP-ADP-001`, `WP-DEL-001`, `WP-REV-001`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-014` | `WP-IMPLEMENTATION` |
| `CR-015` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `CR-016` | `WP-CUST-001`, `WP-EMP-001`, `WP-REV-001`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-017` | `WP-CUST-001`, `WP-ADQ-001`, `WP-SRV-001`, `WP-PAY-001`, `WP-PATH`, `WP-REV-001`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-018` | `WP-DOMAIN`, `WP-ACC-001`, `WP-PATH`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-019` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `CR-020` | `WP-SCN-001`, `WP-ADQ-001`, `WP-EMP-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-PATH`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-021`, `CR-022` | `WP-PATH`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-023` | `WP-REV-001`, `WP-TST-001`, `WP-DOC-001`, `WP-INT-001` |
| `CR-024` | `WP-CUST-001`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-025`–`CR-027` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `CR-028` | `WP-CUST-001`, `WP-SCN-001`, `WP-PAY-001`, `WP-ACC-001`, `WP-PATH`, `WP-REV-001`, `WP-HND-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-029` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-GEN-001`, `WP-DOC-001`, `WP-INT-001` |
| `CR-030` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `CR-031` | `WP-CUST-001`, `WP-HND-001`, `WP-TST-001`, `WP-GEN-001`, `WP-INT-001`; parser branch remains conditional |
| `CR-032` | `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-GEN-001`, `WP-INT-001` |
| `CR-033` | `WP-IMPLEMENTATION` |
| `CR-034` | `WP-CURRENT-PRODUCT`, `WP-GEN-001`, `WP-DOC-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-035` | `WP-VV-001`, `WP-WS-001`, `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `CR-036` | `WP-VV-001`, `WP-WS-001`, `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-GEN-001`, `WP-INT-001` |
| `CR-037` | `WP-VV-001`, `WP-CURRENT-PRODUCT`, `WP-TST-001`, `WP-INT-001` |
| `CR-038` | `WP-VV-001`, `WP-WS-001`, `WP-REV-001`, `WP-DOC-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-039` | `WP-VV-001`, `WP-REV-001`, `WP-DOC-001`, `WP-TST-001`, `WP-INT-001` |
| `CR-040` | `WP-ALL` |

## 4. Per-WP V-closure matrix

For this section, `CR(WP)` is the explicit inverse of section 3.5 after exact
alias expansion; `EVID(WP)` selects the `CR-EVID-*` group for every member of
`CR(WP)` in CODE_RIGOR; `PKG(WP)` is the exact section 3.4.1 package-touch
set, mechanically equal to the inverse of section 3.4.2; and `TRACE(WP)` is
the exact union of the section 3.1 through 3.5 rows naming that WP, including
exactly `PKG(WP)`. The V-matrix implementation-surface cells are readable
renderings of `PKG(WP)`, not broader allocations. These are mechanical set
definitions, not open shorthand. `MISSION` has no controlled `NEED-*`
identities, so each Need cell says `N/A-ID` and cites the exact Mission clause
plus controlled CONOPS `OPS-*` identities rather than inventing a need ID.

`REQ-ALL` is the exact 67-ID family union in section 3.1. `SPEC-ALL` is the
exact 61-ID union of 34 functional, 12 NF, and 15 held identities in sections
3.1–3.3. `ARCH-ALL` is `{ARCH-CUST-001, ARCH-SCN-001, ARCH-ADQ-001,
ARCH-SRV-001, ARCH-EMP-001, ARCH-PAY-001, ARCH-ACC-001, ARCH-CND-001,
ARCH-ADP-001, ARCH-DEL-001, ARCH-REV-001, ARCH-HND-001}`. `IF-ALL` and
`DES-ALL` are the exact 13- and 18-member aliases fixed in CODE_RIGOR. For a
row saying “applicable NF/UNK,” the exact set is the NF/UNK subset of
`TRACE(WP)`; no identity may be inferred or omitted.

The planned validation slots are `VAL-SCOPE` (aggregate/non-authority fit),
`VAL-SEM` (fixed semantic-owner fitness), `VAL-ASSURANCE` (both applicable
independent lanes), `VAL-OUTCOME` (stakeholder pain/floor and non-compensation),
and `VAL-EXT` (external-handoff/no-release boundary). They are identities only;
their methods and commands remain pending the accepted VALIDATION plan.

| WP | Need / CONOPS IDs | REQ | SPEC | ARCH / IF | DES / CR | Implementation surfaces | Verification | Validation | Trace | Gate |
|---|---|---|---|---|---|---|---|---|---|---|
| `WP-VV-001` | `N/A-ID`: Mission success condition; `OPS-010` | `REQ-VFY-001`–`004` | `SPEC-VFY-001`–`003` | no logical ARCH/IF: VTRACE planning only | `DES-018`; `CR(WP-VV-001)` | VTRACE docs only; product surface `N/A` by authority | planning digest, 209-source transpose, contradiction and command registry; product L0/L1/L2 `N/A`; complete | all five `VAL-*`; planning fixed point complete | `TRACE(WP-VV-001)` plus both plan digests | complete; independent planning fixed point; no code |
| `WP-WS-001` | `N/A-ID`: Mission Rust/WP constraint; `OPS-010` | `N/A`: no allocated requirement | `N/A`: no allocated specification | no logical ARCH/IF: coordination-only `PKG-WS-001` | `DES-017`; `CR(WP-WS-001)` | `PKG-WS-001` only | accepted `EVID-WP-WS-001` plus fixed-edge/workspace policy | `VAL-SCOPE`; accepted | accepted `TRACE-WP-WS-001` + workspace digest | complete; exact accepted exit at `42e294617ef235db89e574dccf48200992842ca9` |
| `WP-CUST-001` | `N/A-ID`: source-labelled aggregate corpus/privacy; `OPS-001`, `OPS-008`, `OPS-010` | `REQ-SCP-001`–`004`, `REQ-DAT-001`–`005` | `SPEC-SCP-001`–`002`, `SPEC-DAT-001`–`003`; applicable NF/UNK | `ARCH-CUST-001`; `IF-SRC-001.v1`, `IF-PRIV-001.v1`, `IF-XREL-001.v1` | `DES-001`, `DES-002`, `DES-012`, `DES-013`, `DES-016`; `CR(WP-CUST-001)` | `PKG-CUST-001` + exact REV/TST sidecar delta | `EVID(WP-CUST-001)` + SRC/PRIV/XREL matrix; pending | `VAL-SCOPE`, `VAL-SEM`, `VAL-ASSURANCE`; pending | `TRACE(WP-CUST-001)` + producer/sidecar digests | common gate; privacy/source holds and WP pending |
| `WP-SCN-001` | `N/A-ID`: stable scenario identity/reproduction; `OPS-002`, `OPS-003`, `OPS-008` | `REQ-SCN-001`–`007` | `SPEC-SCN-001`–`003`; applicable NF/UNK | `ARCH-SCN-001`; `IF-SCN-001.v1` | `DES-003`, `DES-012`, `DES-016`; `CR(WP-SCN-001)` | SCN in `PKG-DOM-001` + exact REV/TST sidecar delta | `EVID(WP-SCN-001)` + successor model; pending | `VAL-SCOPE`, `VAL-SEM`, `VAL-ASSURANCE`, `VAL-OUTCOME`; pending | `TRACE(WP-SCN-001)` + predecessor/sidecar digests | common gate; SCN/SRC/ACC holds and WP pending |
| `WP-ADQ-001` | `N/A-ID`: adequacy/tail floors; `OPS-003` | `REQ-ADQ-001`–`006` | `SPEC-ADQ-001`–`002`; applicable NF/UNK | `ARCH-ADQ-001`; `IF-ADQ-001.v1` | `DES-004`, `DES-016`; `CR(WP-ADQ-001)` | ADQ in `PKG-DOM-001` + exact REV/TST sidecar delta | `EVID(WP-ADQ-001)` + six-facet conservation; pending | scope/semantic/assurance/outcome `VAL-*`; pending | `TRACE(WP-ADQ-001)` + predecessor/sidecar digests | common gate; ADQ/upstream holds and WP pending |
| `WP-SRV-001` | `N/A-ID`: retirement/disability access/path; `OPS-004`, `OPS-005`, `OPS-008` | `REQ-SRV-001`–`010` | `SPEC-SRV-001`–`005`; applicable NF/UNK | `ARCH-SRV-001`; `IF-SRV-001.v1` | `DES-005`, `DES-011`, `DES-016`; `CR(WP-SRV-001)` | SRV in `PKG-DOM-001` + exact REV/TST sidecar delta | `EVID(WP-SRV-001)` + separate-path/floor suite; pending | scope/semantic/assurance/outcome `VAL-*`; pending | `TRACE(WP-SRV-001)` + predecessor/sidecar digests | common gate; SRV/DIS/PAY/OPS/upstream holds and WP pending |
| `WP-EMP-001` | `N/A-ID`: employer/payroll handoffs; `OPS-006` | `REQ-EMP-001`–`002` | `SPEC-EMP-001`–`002`; applicable NF/UNK | `ARCH-EMP-001`; `IF-EMP-001.v1` | `DES-006`, `DES-008`, `DES-016`; `CR(WP-EMP-001)` | EMP in `PKG-DOM-001` + exact REV/TST sidecar delta | `EVID(WP-EMP-001)` + incidence/privacy suite; pending | scope/semantic/assurance/outcome `VAL-*`; pending | `TRACE(WP-EMP-001)` + predecessor/sidecar digests | common gate; EMP/ACC/privacy holds and WP pending |
| `WP-PAY-001` | `N/A-ID`: accuracy/appeals/no false savings; `OPS-004`, `OPS-005` | `REQ-PAY-001`–`003` | `SPEC-PAY-001`–`002`; applicable NF/UNK | `ARCH-PAY-001`; `IF-PAY-001.v1` | `DES-007`, `DES-008`, `DES-016`; `CR(WP-PAY-001)` | PAY in `PKG-DOM-001` + exact REV/TST sidecar delta | `EVID(WP-PAY-001)` + state/realization/non-netting suite; pending | scope/semantic/assurance/outcome `VAL-*`; pending | `TRACE(WP-PAY-001)` + predecessor/sidecar digests | common gate; PAY/SRV/DIS/OPS/ACC holds and WP pending |
| `WP-ACC-001` | `N/A-ID`: separated fiscal ledgers/solvency; `OPS-002`, `OPS-003`, `OPS-007`, `OPS-009` | `REQ-SCN-001`–`007`, `REQ-EMP-001`–`002`, `REQ-PAY-001`–`003`, `REQ-ACC-001`–`005` | `SPEC-SCN-001`–`003`, `SPEC-EMP-001`–`002`, `SPEC-PAY-001`–`002`, `SPEC-ACC-001`–`003`; applicable NF/UNK | `ARCH-ACC-001`; `IF-ACC-001.v1` | `DES-008`, `DES-012`, `DES-016`; `CR(WP-ACC-001)` | `PKG-ACC-001` + exact REV/TST sidecar delta | `EVID(WP-ACC-001)` + identities/residual/successor suite; pending | scope/semantic/assurance/outcome `VAL-*`; pending | `TRACE(WP-ACC-001)` + predecessor/sidecar digests | common gate; ACC/DST/upstream holds and WP pending |
| `WP-CND-001` | `N/A-ID`: bounded gap/null candidate; `OPS-007` | `REQ-ADQ-001`–`006`, `REQ-SRV-001`–`010`, `REQ-CND-001`–`007` | `SPEC-ADQ-001`–`002`, `SPEC-SRV-001`–`005`, `SPEC-CND-001`–`003`; applicable NF/UNK | `ARCH-CND-001`; no dedicated IF; fixed upstream inputs only | `DES-009`, `DES-011`, `DES-016`; `CR(WP-CND-001)` | CND in `PKG-PATH-001` + exact REV/TST sidecar delta | `EVID(WP-CND-001)` + alternative/valid-null suite; pending | scope/semantic/assurance/outcome `VAL-*`; pending | `TRACE(WP-CND-001)` + predecessor/sidecar digests | common gate; CND/upstream holds and WP pending |
| `WP-ADP-001` | `N/A-ID`: bounded 2.0 alternatives/lifecycle; `OPS-007`, `OPS-008` | `REQ-ADP-001`–`011` | `SPEC-ADP-001`–`004`; applicable NF/UNK | `ARCH-ADP-001`; `IF-ADP-001.v1` | `DES-010`, `DES-013`, `DES-016`; `CR(WP-ADP-001)` | ADP in `PKG-PATH-001` + exact REV/TST sidecar delta | `EVID(WP-ADP-001)` + comparator/lifecycle/bounded model; pending | scope/semantic/assurance/outcome `VAL-*`; pending | `TRACE(WP-ADP-001)` + predecessor/sidecar digests | common gate; ADP/OBS/upstream holds and WP pending |
| `WP-DEL-001` | `N/A-ID`: delivery ownership/realization; `OPS-007`, `OPS-008`, `OPS-009` | `REQ-SRV-001`–`010`, `REQ-CND-001`–`007`, `REQ-ADP-001`–`011` | `SPEC-SRV-001`–`005`, `SPEC-CND-001`–`003`, `SPEC-ADP-001`–`004`; applicable NF/UNK | `ARCH-DEL-001`; `IF-DEL-001.v1` | `DES-011`, `DES-013`, `DES-016`; `CR(WP-DEL-001)` | DEL in `PKG-PATH-001` + exact REV/TST sidecar delta | `EVID(WP-DEL-001)` + delivery/rollback/realization suite; pending | scope/semantic/assurance/outcome `VAL-*`; pending | `TRACE(WP-DEL-001)` + predecessor/sidecar digests | common gate; delivery/upstream holds and WP pending |
| `WP-REV-001` | `N/A-ID`: regenerated/reviewed/held evidence; `OPS-010` | `REQ-VFY-001`–`004` | `SPEC-VFY-001`–`003`; `SPEC-NF-001`, `SPEC-NF-002`, `SPEC-NF-003`, `SPEC-NF-009`, `SPEC-NF-010`, `SPEC-NF-012` | `ARCH-REV-001`; `IF-REV-001.v1` | `DES-014`, `DES-016`, `DES-018`; `CR(WP-REV-001)` | `PKG-REV-001` bootstrap only | `EVID(WP-REV-001)` independence/state bootstrap; pending | `VAL-SCOPE`, `VAL-ASSURANCE`; pending | `TRACE(WP-REV-001)` + bootstrap digest | common gate; review method and WP pending; no producer pass |
| `WP-HND-001` | `N/A-ID`: held Taxlane boundary/no policy need; `OPS-009` | `REQ-HND-001`–`003` | `SPEC-HND-001`–`002`; applicable NF/UNK | `ARCH-HND-001`; `IF-HND-001.v1` | `DES-002`, `DES-015`, `DES-016`; `CR(WP-HND-001)` | `PKG-HND-001` + exact REV/TST sidecar delta | `EVID(WP-HND-001)` + no-emission/backflow suite; pending | all five `VAL-*`, `VAL-EXT` = no emission; pending | `TRACE(WP-HND-001)` + all predecessor/sidecar digests | common gate exception: open holds are proof inputs; no emission |
| `WP-TST-001` | `N/A-ID`: reproducible reject/hold evidence; `OPS-010` | `REQ-VFY-001`–`004` | `SPEC-VFY-001`–`003`; `SPEC-NF-001`–`012`; all 15 held `SPEC-UNK-*` proof inputs | no product ARCH/IF: independent `PKG-TST-001` | `DES-014`, `DES-017`, `DES-018`; `CR(WP-TST-001)` | `PKG-TST-001` bootstrap only | `EVID(WP-TST-001)` harness isolation; pending | `VAL-SCOPE`, `VAL-ASSURANCE`; pending | `TRACE(WP-TST-001)` + bootstrap digest | common gate; test method and WP pending; no producer evidence |
| `WP-GEN-001` | `N/A-ID`: reproducible artifacts; `OPS-001`, `OPS-010` | `N/A`: no allocated requirement | applicable held `SPEC-UNK-*`; no allocated functional/NF specification | no product ARCH/IF: `PKG-GEN-001` derivative only | `DES-016`, `DES-017`; `CR(WP-GEN-001)` | `PKG-GEN-001` only | `EVID(WP-GEN-001)` regeneration/no-reverse-edge; pending | `VAL-SCOPE`, `VAL-SEM`, `VAL-ASSURANCE`; pending | `TRACE(WP-GEN-001)` + all producer digests | common gate; generator and producer digests pending |
| `WP-DOC-001` | `N/A-ID`: source-labelled reviewable explanation; `OPS-010` | `REQ-VFY-001`–`004` | `SPEC-VFY-001`–`003`, `SPEC-NF-012` | no product ARCH/IF: `PKG-DOC-001` normative docs only | `DES-014`, `DES-017`; `CR(WP-DOC-001)` | `PKG-DOC-001` only | `EVID(WP-DOC-001)` trace/contradiction/false-claim audit; pending | scope/semantic/assurance/outcome `VAL-*`; pending | `TRACE(WP-DOC-001)` + all producer digests | common gate; final producer digests pending |
| `WP-INT-001` | `N/A-ID`: full Mission success condition; `OPS-001`–`OPS-010` | `REQ-ALL` | `SPEC-ALL` | `ARCH-ALL`; `IF-ALL` | `DES-ALL`; `CR-001`–`040` | fixed 10-package graph; no new boundary | `EVID(WP-INT-001)` + all L2 at final GEN/DOC digests; pending | all five `VAL-*`; pending | complete 209-source transpose + exact predecessor digests | common gate; exact predecessors are `WP-CURRENT-PRODUCT` + `WP-SUPPORT`; future emission excluded |

Each producer from CUST through DEL and HND no-emission includes its own exact
REV/TST delta in `TRACE(WP)` and `EVID(WP)`.
Bootstrap completion never satisfies that producer-specific V-closure.

## 5. Per-WP assurance matrix

Every `R/P` cell means required and pending at the exact WP digest. `PASS`
means completed at the accepted exact WP digest. `N/A-C`
means no product semantics in the empty coordination boundary; `N/A-D` means
no software is created by document-only planning. Any later scope change
invalidates N/A. Role names are exact `.roles` voices.

`PARLIAMENT-ALL` means exactly Retirement-System Actuary, Disability Policy &
Access Lead, Benefits Operations Administrator, Labor & Employer Economist,
Aging & Adequacy Advocate, Public Finance & Solvency Steward, and Payment
Integrity & Due Process Realist. `EDITORIAL-ALL` means exactly Citation
Auditor, Scope Keeper, and Numeracy Checker. `ASSURANCE-BOTH` means exactly
Privacy & Identity Minimization and Distribution, Disability Rights & Appeals.

| WP | Systems engineering | Requirements traceability | V&V | Software assurance | Privacy/security | Safety/mission | Source custody | Configuration/change control | Named domain and assurance roles |
|---|---|---|---|---|---|---|---|---|---|
| `WP-VV-001` | PASS | PASS | PASS | `N/A-D` | PASS | PASS | PASS | PASS | accepted Privacy & Identity Minimization; Distribution, Disability Rights & Appeals; Methodology Panel; Role review steward |
| `WP-WS-001` | PASS | PASS | PASS | PASS | `N/A-C` | `N/A-C` | `N/A-C` | PASS | accepted ANCHOR maintainer; Scope Keeper; independent Role review steward |
| `WP-CUST-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Public-data steward; Privacy & Identity Minimization; Citation Auditor; Scope Keeper; Role review steward |
| `WP-SCN-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Retirement-System Actuary; Public Finance & Solvency Steward; Privacy & Identity Minimization; Distribution, Disability Rights & Appeals; Methodology Panel |
| `WP-ADQ-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Aging & Adequacy Advocate; Retirement-System Actuary; `ASSURANCE-BOTH`; Methodology Panel |
| `WP-SRV-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Disability Policy & Access Lead; Benefits Operations Administrator; Retirement-System Actuary; `ASSURANCE-BOTH` |
| `WP-EMP-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Labor & Employer Economist; Public Finance & Solvency Steward; `ASSURANCE-BOTH` |
| `WP-PAY-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Payment Integrity & Due Process Realist; Public Finance & Solvency Steward; `ASSURANCE-BOTH` |
| `WP-ACC-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Public Finance & Solvency Steward; Retirement-System Actuary; Numeracy Checker; `ASSURANCE-BOTH` |
| `WP-CND-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Aging & Adequacy Advocate; Public Finance & Solvency Steward; Benefits Operations Administrator; `ASSURANCE-BOTH` |
| `WP-ADP-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | `PARLIAMENT-ALL`; `ASSURANCE-BOTH`; Methodology Panel |
| `WP-DEL-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Benefits Operations Administrator; Disability Policy & Access Lead; Payment Integrity & Due Process Realist; `ASSURANCE-BOTH` |
| `WP-REV-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Role review steward; `ASSURANCE-BOTH`; Citation Auditor; Scope Keeper |
| `WP-HND-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Adapter steward; Public Finance & Solvency Steward; Scope Keeper; `ASSURANCE-BOTH`; Role review steward |
| `WP-TST-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Methodology Panel; Role review steward; `ASSURANCE-BOTH`; fixed semantic owners |
| `WP-GEN-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | Public-data steward; Citation Auditor; Scope Keeper; `ASSURANCE-BOTH` |
| `WP-DOC-001` | R/P | R/P | R/P | `N/A-D`: docs only | R/P | R/P | R/P | R/P | Citation Auditor; Numeracy Checker; Scope Keeper; `ASSURANCE-BOTH`; Role review steward |
| `WP-INT-001` | R/P | R/P | R/P | R/P | R/P | R/P | R/P | R/P | `PARLIAMENT-ALL`; `EDITORIAL-ALL`; `ASSURANCE-BOTH`; Methodology Panel; Role review steward |

## 6. Per-WP entry and exit deltas

All WPs inherit the common gates. The entries below are additional and exact.
Every semantic producer WP also exits only after its producer-owned REV/TST
sidecar delta is independently complete at the exact producer/output digest;
the rows below state only the remaining WP-specific delta.

| WP | Additional entry criterion | Exact exit evidence |
|---|---|---|
| `WP-VV-001` | assignment authorizes planning only | two accepted fixed-point digests; every command slot bound; all source/evidence transposes zero-orphan; no code/Cargo diff |
| `WP-WS-001` | exact Rust edition/MSRV/toolchain/profile/package-membership decision accepted | workspace policy gates run; dependency graph contains only fixed edges; no product semantics |
| `WP-CUST-001` | `TBD-PRIV-001` closed; source/privacy schemas, bounds, and safe corpora accepted | SRC/PRIV positive and negative contracts pass; XREL active-flow cases reject; aggregate-only and immutable provenance plus this producer's REV/TST delta proven |
| `WP-SCN-001` | `TBD-SCN-001`, `TBD-SRC-001`, `TBD-ACC-001` closed for exact slice | scenario versions reproduce; incompatible bases hold; ACC feedback creates only a distinct successor; exact REV/TST delta closes |
| `WP-ADQ-001` | `TBD-ADQ-001` and transitive scenario/source/accounting holds closed | all six facets independently exercise result/null/reviewed-N/A/held/rejected cases; no composite substitution |
| `WP-SRV-001` | `TBD-SRV-001`, `TBD-DIS-001`, `TBD-PAY-001`, `TBD-OPS-001` and upstream holds closed | retirement/disability paths remain separate; all stages/owners/waits/rights/floors/degraded cases conserved |
| `WP-EMP-001` | `TBD-EMP-001`, `TBD-ACC-001`, privacy hold closed | aggregate incidence categories conserved; person-linkage and unsafe composition reject |
| `WP-PAY-001` | service predecessor complete; `TBD-PAY-001` and accounting/upstream holds closed | states remain distinct; gross-to-realization reconciles; denied access is never savings |
| `WP-ACC-001` | `TBD-ACC-001`, `TBD-DST-001`, and all predecessor holds closed | checked identities, ledgers, cohorts, horizons, residuals, depletion, exhaustion and successor rules pass |
| `WP-CND-001` | `TBD-CND-001` and all predecessor holds closed | every bounded alternative is complete or valid-null; policy/rate authority tests reject |
| `WP-ADP-001` | `TBD-ADP-001`, `TBD-OBS-001` and all predecessor holds closed | comparator non-conversion, lifecycle, stop/rollback, observation, bounded termination, and successor properties pass |
| `WP-DEL-001` | delivery/observation methods and all predecessor holds closed | incomplete readiness holds; unsafe floor and paper realization reject; feedback creates only a distinct successor |
| `WP-REV-001` | review record schema, independence rules, severity and convergence method accepted | bootstrap digest/staleness/conflict/dissent/self-approval/false-evidence tests pass; review never mutates product; no producer pass is claimed |
| `WP-HND-001` | verification/validation plans and exact no-emission representation accepted; open holds remain inputs | current exact result is held/no emission; no Taxlane state, backflow, person data, policy/rate/allocation/release authority; exact REV/TST delta closes |
| `WP-TST-001` | test-package isolation and safe-corpus plan accepted | bootstrap harness isolation passes; product behavior is identical without tests; no producer evidence is pre-claimed |
| `WP-GEN-001` | generator and output schema accepted; source and privacy holds closed | deterministic regeneration, provenance, no-hand-edit, and no-reverse-edge checks pass |
| `WP-DOC-001` | all described implementation digests fixed | documentation trace matches implementation; planned/executed states truthful; no authority expansion |
| `WP-INT-001` | exact `WP-CURRENT-PRODUCT` + `WP-SUPPORT` predecessor set complete at accepted digests; `FUT-HND-EMIT-001` excluded | L2 source spine, 13-interface matrix, 20-invariant coverage, 15-hold transpose, DAG/rank, support isolation, documentation trace, forbidden edges, and HND no-emission all pass against final digests |

## 7. Planned L0/L1/L2 assignment by WP

`WP-WS-001` exact executable commands are complete. Symbolic slots for every
later WP remain unavailable until its exact acceptance and must not be reported
as runs.

| WP class | L0 | L1 | L2 |
|---|---|---|---|
| `WP-VV-001` | `N/A` at its historical exit: document-only planning; no executable target then existed | `N/A` at its historical exit: no accepted workspace/toolchain then existed | `N/A`: no product integration existed; planning digest/orphan/contradiction/independent-review checks only |
| `WP-WS-001` | accepted and complete | accepted and complete | fixed-edge/no-semantics model and adversarial evidence accepted and complete |
| each producer in `WP-CURRENT-PRODUCT` | `CMD-L0-FORMAT`, `CMD-L0-CHECK`, `CMD-L0-FOCUSED-TEST` | all six `CMD-L1-*` slots | interface-specific contract/property/adversarial slots required by its CR rows |
| `WP-TST-001` | all L0 slots | all L1 slots | all seven `CMD-L2-*` slots |
| `WP-GEN-001` | all L0 slots | check/lint/test/doc/static/supply-chain | source-spine regression, adversarial privacy, forbidden reverse edge |
| `WP-DOC-001` | documentation/static slots fixed by `WP-VV-001` | doc/static/trace gates | contract/invariant contradiction and false-claim audit |
| `WP-INT-001` | all L0 slots for changed integration surface | all L1 slots | all seven `CMD-L2-*` slots, mandatory |

## 8. Product work versus VTRACE closeout

`WP-VV-001` owns only verification/validation planning and its fixed-point
record. It cannot create Cargo files or product/support code. `WP-IMPLEMENTATION`
owns future Rust/support work only after entry. Product evidence may update
VTRACE ledgers as part of its accepted WP, but a ledger update never supplies a
missing semantic decision, closes a hold, or self-accepts implementation.

## 9. Orphan and readiness audit

| Controlled class | Count | Allocation result |
|---|---:|---|
| Requirements | 67 | all in section 3.1; zero orphan |
| Functional specifications | 34 | all in section 3.1; zero orphan |
| Nonfunctional specifications | 12 | all in section 3.2; zero orphan |
| Held specification identities | 15 | all explicit `block` in section 3.3; zero orphan and zero closed |
| Design decisions | 18 | all in section 3.4; zero orphan |
| Interfaces | 13 | all in section 3.4; zero orphan |
| Packages | 10 | all in section 3.4; zero orphan |
| Code-rigor constraints | 40 | all in section 3.5; zero orphan |
| **Controlled REQ/SPEC/DES/IF/PKG/CR identities** | **209** | **209 allocated; zero orphan** |

The 20 invariants are allocated through their fixed `CR-*` rows and must be
proven by `WP-TST-001` and `WP-INT-001`; none is assumed. There are zero
accepted waivers. The register contains exactly 18 WPs: completed planning and
WS baselines, two acceptance-ready bootstrap WPs, and 14 blocked later WPs.
`FUT-HND-EMIT-001` is a non-WP deferred-change candidate and is excluded from
all counts and predecessor sets. Semantic implementation remains entry-blocked.
