# ANCHOR Detailed Design

## 1. Status and controlled inputs

Repo: ANCHOR

Assignment: `ASG-ANCHOR-DESIGN-001`

State: **review-ready encoding-neutral conceptual design; not a fixed point**.

| Fixed input | SHA-256 |
|---|---|
| `MISSION.md` | `f76c5faf633f87de39418df9f11bba549b2f21aa2776c4bc19193e4c3e42d47b` |
| `CONOPS.md` | `bdce63267f9e16ee9c75b2540b0fe4d5509c0f1c91629f446a8cbfa057e855e6` |
| `REQUIREMENTS.md` | `e7a603024cc7be77a9ffc69b31005d2f639b76b369b31d76cc6f17cb03e102ec` |
| `SPECIFICATION_BASELINE.md` | `ece73ddfa9fac1be3e4db4f04d21b49951afafcb192f32ca62875d7fa3215657` |
| `ARCHITECTURE.md` | `172f2294a52a1b052a6a9840b6a5f88e123e20be975bb29623e89251d0f44742` |
| `PACKAGE_BOUNDARIES.md` | `b84a89d3fede511023e144b0f5e19e81290cc515d807bcf13410cd373545739d` |
| `INTERFACES.md` | `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66` |

This design allocates conceptual decisions to the fixed requirements,
specifications, components, package boundaries, and interfaces. It changes no
upstream meaning, producer, consumer, dependency, owner, concurrence, hold, or
authority boundary.

## 2. Scope and explicit deferrals

The design controls semantic procedures, ordering, invariants, state
transitions, failure containment, conceptual responsibility placement, and
future code-rigor obligations. It uses words such as record, input, output,
operation, and digest only semantically.

It does **not** select or authorize:

- Rust types, traits, functions, modules, crates, manifests, workspace
  membership, features, ownership/lifetime forms, unsafe policy, or toolchain;
- field names, cardinalities, schemas, encodings, serialization, byte order,
  file formats, paths, configuration, CLI, transport, protocol, storage,
  database, process topology, runtime, deployment, retention technology, or
  external dependency;
- algorithms, models, measures, thresholds, tolerances, probability methods,
  taxonomies, peer sets, baselines, cadences, fallback values, policy choices,
  benefit rules, financing rules, savings values, or rates; or
- a corpus, generator, fixture implementation, verification command, work
  package, implementation, Taxlane action, official action, or release.

All 15 `SPEC-UNK-*` / `TBD-*` controls remain open. A conceptual step that
needs one of their governed meanings stops in `held`; this document never
supplies a default.

## 3. Design decision summary

| ID | Conceptual decision | Primary fixed allocation | Rationale | Status |
|---|---|---|---|---|
| `DES-001` | Admit only identified public aggregate evidence through immutable custody and provenance before analytic use. | SCP, DAT, CUST, SRC | Prevents unlabelled or person-level material from entering analysis. | proposed; privacy/source details held |
| `DES-002` | Apply privacy as an exact digest/context gate at every applicable active crossing; keep XREL dormant. | DAT, CUST, PRIV, XREL | Privacy posture is not a value or release authority. | proposed; `TBD-PRIV-001` held |
| `DES-003` | Build a versioned scenario envelope before dependent analysis and reconcile only through successor custody. | SCN, SCN component/interface | Prevents implicit baselines and same-version feedback. | proposed; SCN/SRC/ACC methods held |
| `DES-004` | Evaluate six adequacy facets independently and preserve result/null/reviewed-N/A per facet. | ADQ | Prevents composite substitution and hidden tails. | proposed; adequacy definitions held |
| `DES-005` | Maintain distinct retirement and disability service-path graphs with explicit stages, owners, waits, handoffs, drop-offs, rights, floors, and degraded restoration. | SRV | Prevents cross-path inference and administrative convenience from erasing rights. | proposed; service/disability/ops methods held |
| `DES-006` | Preserve aggregate employer, payroll, covered-work, contribution, record, correction, caregiving, and benefit-service handoff incidence separately. | EMP | Exposes burden shifts without person linkage. | proposed; employer measures held |
| `DES-007` | Preserve payment-integrity states and gross-to-realization quantities without premature netting. | PAY | Gross exposure and denied access are not savings. | proposed; taxonomy/bridge held |
| `DES-008` | Reconcile immutable accounting identities, cited aggregates, ledgers, cohorts, horizons, residuals, depletion, and exhaustion before use. | ACC | Keeps fiscal authority, dimensions, and residuals explicit. | proposed; accounting schema/method held |
| `DES-009` | Assemble complete candidates, including the valid null and every applicable alternative class, without inventing readiness. | CND | A hypothesis remains held until its full boundary is present. | proposed; candidate threshold held |
| `DES-010` | Maintain six non-additive adaptive pathways, diagnostic comparators, null custody, observation, reopen, and lifecycle history. | ADP | Enables recurrent correction without turning peer gaps into targets. | proposed; comparator/cadence methods held |
| `DES-011` | Require delivery posture for every candidate/pathway/floor/null branch before realization or handoff. | DEL | Planned activity cannot become realized value without capacity, evidence, floors, and rollback. | proposed; delivery/ops methods held |
| `DES-012` | Route ACC reconciliation only from version `n` through custody to SCN successor `n+1`. | ACC→CUST→SCN | Preserves acyclic immutable scenario/accounting history. | proposed; no implementation selected |
| `DES-013` | Route DEL observation only from version `n` through custody to ADP successor `n+1`. | DEL→CUST→ADP | Preserves acyclic immutable adaptation/delivery history. | proposed; no implementation selected |
| `DES-014` | Use non-mutating digest-bound independent review and retain findings, defers, dissent, and closure. | REV | Prevents self-approval and review-as-domain-authority. | proposed; verification mechanics held |
| `DES-015` | Keep HND deterministic, held, and non-emitting until the shared mapping is accepted; keep Taxlane exclusive. | HND | Prevents semantic loss and false admission/rate authority. | proposed; `TBD-HND-001` held |
| `DES-016` | Treat the six controlled postures and stale-reason invalidation uniformly across all active interfaces. | all components/interfaces | Makes missing, invalid, historical, and rejected states fail closed. | proposed |
| `DES-017` | Keep product, independent review, tests/fixtures, generated output, docs, and workspace coordination in their fixed physical directions. | all packages | Prevents dependency cycles and convenience-driven semantic ownership. | proposed; physical forms deferred |
| `DES-018` | Require accepted code-rigor constraints before any implementation of high-harm semantic or boundary logic. | NF, future code | Converts conceptual hazards into explicit pre-code gates. | proposed; no code authorized |

No decision in this table is an implemented algorithm or accepted policy
value. `proposed` means eligible for independent design review only.

## 4. Total decision allocation

### 4.1 Requirements

The following family rows exhaust all 67 fixed requirement IDs.

| Exact requirement set | Count | Design decisions |
|---|---:|---|
| `REQ-SCP-001`–`004` | 4 | `DES-001`, `DES-002`, `DES-016` |
| `REQ-DAT-001`–`005` | 5 | `DES-001`, `DES-002`, `DES-016` |
| `REQ-SCN-001`–`007` | 7 | `DES-003`, `DES-008`, `DES-012`, `DES-016` |
| `REQ-ADQ-001`–`006` | 6 | `DES-004`, `DES-009`, `DES-016` |
| `REQ-SRV-001`–`010` | 10 | `DES-005`, `DES-011`, `DES-016` |
| `REQ-EMP-001`–`002` | 2 | `DES-006`, `DES-008`, `DES-016` |
| `REQ-PAY-001`–`003` | 3 | `DES-007`, `DES-008`, `DES-016` |
| `REQ-ACC-001`–`005` | 5 | `DES-008`, `DES-012`, `DES-016` |
| `REQ-CND-001`–`007` | 7 | `DES-009`, `DES-011`, `DES-014`, `DES-016` |
| `REQ-ADP-001`–`011` | 11 | `DES-010`, `DES-011`, `DES-013`, `DES-016` |
| `REQ-HND-001`–`003` | 3 | `DES-002`, `DES-015`, `DES-016` |
| `REQ-VFY-001`–`004` | 4 | `DES-014`, `DES-016`, `DES-018` |
| **Total** | **67** | **No requirement omitted or duplicated within a family.** |

### 4.2 Controlled specifications, nonfunctional constraints, and holds

The controlled specification allocation exhausts all 34 fixed functional
specifications.

| Exact specification set | Count | Design decisions |
|---|---:|---|
| `SPEC-SCP-001`–`002` | 2 | `DES-001`, `DES-002` |
| `SPEC-DAT-001`–`003` | 3 | `DES-001`, `DES-002` |
| `SPEC-SCN-001`–`003` | 3 | `DES-003`, `DES-012` |
| `SPEC-ADQ-001`–`002` | 2 | `DES-004` |
| `SPEC-SRV-001`–`005` | 5 | `DES-005`, `DES-011` |
| `SPEC-EMP-001`–`002` | 2 | `DES-006` |
| `SPEC-PAY-001`–`002` | 2 | `DES-007` |
| `SPEC-ACC-001`–`003` | 3 | `DES-008`, `DES-012` |
| `SPEC-CND-001`–`003` | 3 | `DES-009`, `DES-011` |
| `SPEC-ADP-001`–`004` | 4 | `DES-010`, `DES-013` |
| `SPEC-HND-001`–`002` | 2 | `DES-015` |
| `SPEC-VFY-001`–`003` | 3 | `DES-014`, `DES-016`, `DES-018` |
| **Total** | **34** | **No controlled specification omitted or duplicated within a family.** |

| Nonfunctional constraint | Design allocation |
|---|---|
| `SPEC-NF-001` | `DES-001`–`016`, `DES-018` |
| `SPEC-NF-002` | `DES-001`, `DES-014`, `DES-015`, `DES-016` |
| `SPEC-NF-003` | `DES-001`, `DES-002`, `DES-006`, `DES-015`, `DES-016` |
| `SPEC-NF-004` | `DES-005`, `DES-007`, `DES-009`, `DES-011`, `DES-016` |
| `SPEC-NF-005` | `DES-004`, `DES-006`, `DES-008`, `DES-016` |
| `SPEC-NF-006` | `DES-003`, `DES-007`, `DES-008`, `DES-012`, `DES-016` |
| `SPEC-NF-007` | `DES-008`, `DES-010`, `DES-016` |
| `SPEC-NF-008` | `DES-001`, `DES-003`, `DES-004`, `DES-010`, `DES-016` |
| `SPEC-NF-009` | `DES-002`, `DES-014`, `DES-015`, `DES-016` |
| `SPEC-NF-010` | `DES-001`, `DES-003`, `DES-010`, `DES-012`, `DES-013`, `DES-014`, `DES-016` |
| `SPEC-NF-011` | `DES-003`, `DES-010`, `DES-015`, `DES-016` |
| `SPEC-NF-012` | `DES-014`, `DES-018` |

The 15 holds remain exact and conjunctive. The design allocation below routes
them; it does not close, narrow, or value them.

| Unknown / TBD | Blocking design decisions |
|---|---|
| `SPEC-UNK-PRIV-001` / `TBD-PRIV-001` | `DES-001`, `DES-002`, `DES-015` and every privacy-dependent use |
| `SPEC-UNK-SRV-001` / `TBD-SRV-001` | `DES-005`, `DES-009`, `DES-010`, `DES-011`, `DES-015` |
| `SPEC-UNK-DIS-001` / `TBD-DIS-001` | disability branch of `DES-005`, plus dependent `DES-007`, `DES-011`, `DES-015` |
| `SPEC-UNK-EMP-001` / `TBD-EMP-001` | `DES-006`, dependent `DES-008`, `DES-010`, `DES-015` |
| `SPEC-UNK-PAY-001` / `TBD-PAY-001` | `DES-005`, `DES-007`, dependent `DES-008`, `DES-010`, `DES-011`, `DES-015` |
| `SPEC-UNK-OPS-001` / `TBD-OPS-001` | operational/degraded branches of `DES-005`, `DES-010`, `DES-011`, `DES-015` |
| `SPEC-UNK-DST-001` / `TBD-DST-001` | `DES-008`, `DES-010`, `DES-011`, `DES-015` |
| `SPEC-UNK-ADQ-001` / `TBD-ADQ-001` | `DES-004`, `DES-009`, `DES-010`, `DES-011`, `DES-015` |
| `SPEC-UNK-SCN-001` / `TBD-SCN-001` | `DES-003`, `DES-008`, `DES-010`, `DES-012`, `DES-015` |
| `SPEC-UNK-SRC-001` / `TBD-SRC-001` | `DES-001`, `DES-003`, `DES-012` and dependent results |
| `SPEC-UNK-CND-001` / `TBD-CND-001` | `DES-009`, `DES-010`, `DES-011`, `DES-015` |
| `SPEC-UNK-ADP-001` / `TBD-ADP-001` | `DES-010`, `DES-015` |
| `SPEC-UNK-OBS-001` / `TBD-OBS-001` | `DES-010`, `DES-013`, dependent `DES-015` |
| `SPEC-UNK-HND-001` / `TBD-HND-001` | `DES-015`; no pack emission |
| `SPEC-UNK-ACC-001` / `TBD-ACC-001` | `DES-003`, `DES-006`, `DES-007`, `DES-008`, `DES-010`, `DES-012`, `DES-015` |

#### 4.2.1 Exhaustive direct and transitive hold closure

`H-ALL` is the exact set `{TBD-PRIV-001, TBD-SRV-001, TBD-DIS-001,
TBD-EMP-001, TBD-PAY-001, TBD-OPS-001, TBD-DST-001, TBD-ADQ-001,
TBD-SCN-001, TBD-SRC-001, TBD-CND-001, TBD-ADP-001, TBD-OBS-001,
TBD-HND-001, TBD-ACC-001}`.

The authoritative closure is regenerated from INTERFACES section 7 and the
exact authorized-consumer graph. For each hold: seed its named interface or
conceptual CND surface; traverse only fixed consumers; include the consuming
design decision before its next emitted interface; include REV/HND only when
the reached artifact requires those gates; stop at external Taxlane. ACC→SCN
and DEL→ADP are not same-invocation edges and enter only a separately identified
successor invocation. No reviewer is treated as a domain consumer.

| Hold | Direct seed | Exact transitive IF/CND closure | Exact blocked DES closure |
|---|---|---|---|
| `TBD-PRIV-001` | SRC, PRIV, dormant XREL, every active privacy gate, HND | `IF-ALL` plus CND | `DES-001`–`016` |
| `TBD-SRV-001` | SRV, ADP, DEL, HND | `{IF-SRV-001.v1, IF-PAY-001.v1, IF-ACC-001.v1, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` plus CND | `{DES-005, DES-007, DES-008, DES-009, DES-010, DES-011, DES-012, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-DIS-001` | disability branch of SRV | `{IF-SRV-001.v1, IF-PAY-001.v1, IF-ACC-001.v1, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` plus CND | `{DES-005, DES-007, DES-008, DES-009, DES-010, DES-011, DES-012, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-EMP-001` | EMP, ACC, ADP, HND | `{IF-EMP-001.v1, IF-ACC-001.v1, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` plus CND | `{DES-006, DES-008, DES-009, DES-010, DES-011, DES-012, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-PAY-001` | SRV, PAY | `{IF-SRV-001.v1, IF-PAY-001.v1, IF-ACC-001.v1, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` plus CND | `{DES-005, DES-007, DES-008, DES-009, DES-010, DES-011, DES-012, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-OPS-001` | degraded SRV, ADP, DEL, HND | `{IF-SRV-001.v1, IF-PAY-001.v1, IF-ACC-001.v1, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` plus CND | `{DES-005, DES-007, DES-008, DES-009, DES-010, DES-011, DES-012, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-DST-001` | ACC | `{IF-ACC-001.v1, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` plus CND | `{DES-008, DES-009, DES-010, DES-011, DES-012, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-ADQ-001` | ADQ | `{IF-ADQ-001.v1, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` plus CND | `{DES-004, DES-009, DES-010, DES-011, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-SCN-001` | SCN, ACC, ADP | `{IF-SCN-001.v1, IF-ADQ-001.v1, IF-SRV-001.v1, IF-PAY-001.v1, IF-ACC-001.v1, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` plus CND | `{DES-003, DES-004, DES-005, DES-007, DES-008, DES-009, DES-010, DES-011, DES-012, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-SRC-001` | SCN baseline/reproduction branch | `{IF-SCN-001.v1, IF-ADQ-001.v1, IF-SRV-001.v1, IF-PAY-001.v1, IF-ACC-001.v1, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` plus CND | `{DES-003, DES-004, DES-005, DES-007, DES-008, DES-009, DES-010, DES-011, DES-012, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-CND-001` | CND, ADP, DEL | `{CND, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` | `{DES-009, DES-010, DES-011, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-ADP-001` | ADP | `{IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` | `{DES-010, DES-011, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-OBS-001` | ADP lifecycle, DEL observation | `{IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` | `{DES-010, DES-011, DES-013, DES-014, DES-015, DES-016}` |
| `TBD-HND-001` | HND mapping/emission | `{IF-HND-001.v1, IF-REV-001.v1}` where REV is the required sidecar gate, not a domain consumer | `{DES-014, DES-015, DES-016}` |
| `TBD-ACC-001` | SCN, EMP, PAY, ACC, ADP, HND | `{IF-SCN-001.v1, IF-ADQ-001.v1, IF-SRV-001.v1, IF-EMP-001.v1, IF-PAY-001.v1, IF-ACC-001.v1, IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}` plus CND | `{DES-003, DES-004, DES-005, DES-006, DES-007, DES-008, DES-009, DES-010, DES-011, DES-012, DES-013, DES-014, DES-015, DES-016}` |

The reverse index is exhaustive over all 18 design decisions:

| DES | Exact hold set |
|---|---|
| `DES-001` | `{TBD-PRIV-001}` |
| `DES-002` | `{TBD-PRIV-001}` |
| `DES-003` | `{TBD-PRIV-001, TBD-SCN-001, TBD-SRC-001, TBD-ACC-001}` |
| `DES-004` | `{TBD-PRIV-001, TBD-ADQ-001, TBD-SCN-001, TBD-SRC-001, TBD-ACC-001}` |
| `DES-005` | `{TBD-PRIV-001, TBD-SRV-001, TBD-DIS-001, TBD-PAY-001, TBD-OPS-001, TBD-SCN-001, TBD-SRC-001, TBD-ACC-001}` |
| `DES-006` | `{TBD-PRIV-001, TBD-EMP-001, TBD-ACC-001}` |
| `DES-007` | `{TBD-PRIV-001, TBD-SRV-001, TBD-DIS-001, TBD-PAY-001, TBD-OPS-001, TBD-SCN-001, TBD-SRC-001, TBD-ACC-001}` |
| `DES-008` | `{TBD-PRIV-001, TBD-SRV-001, TBD-DIS-001, TBD-EMP-001, TBD-PAY-001, TBD-OPS-001, TBD-DST-001, TBD-SCN-001, TBD-SRC-001, TBD-ACC-001}` |
| `DES-009` | `{TBD-PRIV-001, TBD-SRV-001, TBD-DIS-001, TBD-EMP-001, TBD-PAY-001, TBD-OPS-001, TBD-DST-001, TBD-ADQ-001, TBD-SCN-001, TBD-SRC-001, TBD-CND-001, TBD-ACC-001}` |
| `DES-010` | `{TBD-PRIV-001, TBD-SRV-001, TBD-DIS-001, TBD-EMP-001, TBD-PAY-001, TBD-OPS-001, TBD-DST-001, TBD-ADQ-001, TBD-SCN-001, TBD-SRC-001, TBD-CND-001, TBD-ADP-001, TBD-OBS-001, TBD-ACC-001}` |
| `DES-011` | `{TBD-PRIV-001, TBD-SRV-001, TBD-DIS-001, TBD-EMP-001, TBD-PAY-001, TBD-OPS-001, TBD-DST-001, TBD-ADQ-001, TBD-SCN-001, TBD-SRC-001, TBD-CND-001, TBD-ADP-001, TBD-OBS-001, TBD-ACC-001}` |
| `DES-012` | `{TBD-PRIV-001, TBD-SRV-001, TBD-DIS-001, TBD-EMP-001, TBD-PAY-001, TBD-OPS-001, TBD-DST-001, TBD-SCN-001, TBD-SRC-001, TBD-ACC-001}` |
| `DES-013` | `{TBD-PRIV-001, TBD-SRV-001, TBD-DIS-001, TBD-EMP-001, TBD-PAY-001, TBD-OPS-001, TBD-DST-001, TBD-ADQ-001, TBD-SCN-001, TBD-SRC-001, TBD-CND-001, TBD-ADP-001, TBD-OBS-001, TBD-ACC-001}` |
| `DES-014` | `H-ALL` |
| `DES-015` | `H-ALL` |
| `DES-016` | `H-ALL` |
| `DES-017` | `N/A` — preserves fixed physical graph without resolving a held semantic value |
| `DES-018` | `N/A` — records future rigor obligations without resolving a held semantic value |

### 4.3 Components and physical boundaries

| Logical component | Sole fixed package | Design decisions | Conceptual responsibility |
|---|---|---|---|
| `ARCH-CUST-001` | `PKG-CUST-001` | `DES-001`, `DES-002`, `DES-012`, `DES-013`, `DES-016` | Admission, provenance, privacy, immutable successor custody, dormant XREL custody |
| `ARCH-SCN-001` | `PKG-DOM-001` | `DES-003`, `DES-012`, `DES-016` | Rule/scenario envelope and successor-only reconciliation input |
| `ARCH-ADQ-001` | `PKG-DOM-001` | `DES-004`, `DES-016` | Six independent adequacy facets |
| `ARCH-SRV-001` | `PKG-DOM-001` | `DES-005`, `DES-011`, `DES-016` | Separate retirement/disability service and rights paths |
| `ARCH-EMP-001` | `PKG-DOM-001` | `DES-006`, `DES-016` | Aggregate employer/labor/handoff incidence |
| `ARCH-PAY-001` | `PKG-DOM-001` | `DES-007`, `DES-016` | Payment-integrity states and realization bridge |
| `ARCH-ACC-001` | `PKG-ACC-001` | `DES-008`, `DES-012`, `DES-016` | Accounting identities, separated ledgers, reconciliation |
| `ARCH-CND-001` | `PKG-PATH-001` | `DES-009`, `DES-011`, `DES-016` | Complete candidate and valid-null assembly |
| `ARCH-ADP-001` | `PKG-PATH-001` | `DES-010`, `DES-013`, `DES-016` | Pathway, comparator, observation, and lifecycle custody |
| `ARCH-DEL-001` | `PKG-PATH-001` | `DES-011`, `DES-013`, `DES-016` | Delivery posture and successor request |
| `ARCH-REV-001` | `PKG-REV-001` | `DES-014`, `DES-016`, `DES-018` | Non-mutating review, dissent, convergence, trace |
| `ARCH-HND-001` | `PKG-HND-001` | `DES-015`, `DES-016` | Deterministic held/no-emission external candidate posture |

| Remaining fixed package | Design allocation and prohibition |
|---|---|
| `PKG-WS-001` | `DES-017`; coordination only, no product semantics or selected membership |
| `PKG-DOC-001` | `DES-014`, `DES-017`; normative documents only, never a product dependency |
| `PKG-TST-001` | `DES-014`, `DES-017`, `DES-018`; future independent tests only, never a product dependency |
| `PKG-GEN-001` | `DES-016`, `DES-017`; derivative output custody only, never source of truth |

Thus all 12 logical components and all 10 package boundaries have a design
allocation. The fixed physical dependency matrices remain authoritative; this
design adds no edge.

### 4.4 All 13 fixed interfaces

| Interface | Design decisions | Conceptual use and fail-closed result |
|---|---|---|
| `IF-SRC-001.v1` | `DES-001`, `DES-016` | Admit exact custody/provenance or hold/reject; invalidate bound dependents on stale reason. |
| `IF-PRIV-001.v1` | `DES-002`, `DES-016` | Gate exact context at every authorized consumer, including HND when applicable; never carry a domain value. |
| `IF-XREL-001.v1` | `DES-002` | Dormant identity/no-flow posture only; any active behavior rejects. |
| `IF-SCN-001.v1` | `DES-003`, `DES-012`, `DES-016` | Carry versioned rules/scenarios; incompatible or unsupported basis holds. |
| `IF-ADQ-001.v1` | `DES-004`, `DES-016` | Carry six separate facets; omission/composite/inference holds or rejects. |
| `IF-SRV-001.v1` | `DES-005`, `DES-011`, `DES-016` | Carry separate service paths and rights; missing content holds and failed non-waivable floor rejects promotion. |
| `IF-EMP-001.v1` | `DES-006`, `DES-016` | Carry aggregate incidence; person linkage rejects and unresolved cost shift holds. |
| `IF-PAY-001.v1` | `DES-007`, `DES-008`, `DES-016` | Carry distinct integrity/realization states; false savings and rights failure reject. |
| `IF-ACC-001.v1` | `DES-008`, `DES-012`, `DES-016` | Carry reconciled identities/ledgers; conflicts and residuals hold; feedback only to SCN successor. |
| `IF-ADP-001.v1` | `DES-010`, `DES-013`, `DES-016` | Carry separate pathways/lifecycle; peer conversion rejects and incomplete custody holds. |
| `IF-DEL-001.v1` | `DES-011`, `DES-013`, `DES-016` | Carry delivery posture; incomplete readiness/capacity/evidence holds; unsafe floor failure rejects. |
| `IF-REV-001.v1` | `DES-014`, `DES-016` | Carry non-mutating review; stale reason, conflict, failed gate, or unresolved finding holds promotion. |
| `IF-HND-001.v1` | `DES-002`, `DES-015`, `DES-016` | Current result is no emission/held; after future mapping only deterministic held/rejection semantics may reach external Taxlane consideration. |

### 4.5 Authoritative per-decision control matrix

This is the normative decision allocation. Every range is inclusive and every
`N/A` is intentional; no qualifier adds an unstated allocation. The family and component tables above are audit views of this
matrix, not independent grants.

For compact exact cells, `ARC-ALL` means the exact 12-component set in section
4.3; `PKG-ALL` means the exact 10-package set in section 4.3; `IF-ALL` means the
exact 13-interface set in section 4.4; and `VERIF-ALL` means
`{VER-IF-SRC-001, VER-IF-PRIV-001, VER-IF-XREL-001, VER-IF-SCN-001,
VER-IF-ADQ-001, VER-IF-SRV-001, VER-IF-EMP-001, VER-IF-PAY-001,
VER-IF-ACC-001, VER-IF-ADP-001, VER-IF-DEL-001, VER-IF-REV-001,
VER-IF-HND-001}`. These aliases add nothing outside those enumerated sets.

| DES | Exact REQ / SPEC / NF allocation | Exact open holds | Exact ARC / PKG / IF allocation | Accountable ownership and concurrence | Fixed planned verification allocation |
|---|---|---|---|---|---|
| `DES-001` | `REQ-SCP-001`–`002`; `REQ-DAT-001`, `003`, `005`; `SPEC-SCP-001`; `SPEC-DAT-001`, `003`; `SPEC-NF-001`–`003`, `008`, `010` | `TBD-PRIV-001` | `ARCH-CUST-001`; `PKG-CUST-001`; `IF-SRC-001.v1` | Public-data steward; Privacy Assurance and Citation concurrence on governed surfaces | `VER-SCP-001`; `VER-DAT-001`, `003`; `VER-NF-001`–`003`, `008`, `010`; `VER-IF-SRC-001` |
| `DES-002` | `REQ-DAT-002`, `004`–`005`; `REQ-HND-002`–`003`; `SPEC-DAT-002`; `SPEC-HND-002`; `SPEC-NF-003`, `009` | `TBD-PRIV-001` | `ARCH-CUST-001`, `ARCH-HND-001`; `PKG-CUST-001`, `PKG-HND-001`; `IF-PRIV-001.v1`, `IF-XREL-001.v1`, privacy gate of `IF-HND-001.v1` | Privacy & Identity Minimization assurance owner; Scope and affected semantic owners concur where fixed | `VER-DAT-002`; `VER-HND-002`; `VER-NF-003`, `009`; `VER-IF-PRIV-001`, `VER-IF-XREL-001` |
| `DES-003` | `REQ-SCP-003`–`004`; `REQ-SCN-001`–`007`; `SPEC-SCP-002`; `SPEC-SCN-001`–`003`; `SPEC-NF-001`, `006`, `008`, `010`–`011` | `TBD-PRIV-001`, `TBD-SCN-001`, `TBD-SRC-001`, `TBD-ACC-001` | `ARCH-SCN-001`; `PKG-DOM-001`; `IF-SCN-001.v1` | Rule/scenario steward; Retirement-system actuary and Citation Auditor concurrence | `VER-SCP-002`; `VER-SCN-001`–`003`; `VER-NF-001`, `006`, `008`, `010`–`011`; `VER-IF-SCN-001` |
| `DES-004` | `REQ-ADQ-001`–`006`; `SPEC-ADQ-001`–`002`; `SPEC-NF-001`, `005`, `008` | `TBD-PRIV-001`, `TBD-ADQ-001`, `TBD-SCN-001`, `TBD-SRC-001`, `TBD-ACC-001` | `ARCH-ADQ-001`; `PKG-DOM-001`; `IF-ADQ-001.v1` | Cohort and adequacy analyst; Aging & Adequacy Advocate concurrence | `VER-ADQ-001`–`002`; `VER-NF-001`, `005`, `008`; `VER-IF-ADQ-001` |
| `DES-005` | `REQ-SRV-001`–`010`; `SPEC-SRV-001`–`005`; `SPEC-NF-001`, `004` | `TBD-PRIV-001`, `TBD-SRV-001`, `TBD-DIS-001`, `TBD-PAY-001`, `TBD-OPS-001`, `TBD-SCN-001`, `TBD-SRC-001`, `TBD-ACC-001` | `ARCH-SRV-001`; `PKG-DOM-001`; `IF-SRV-001.v1` | Benefits operations and Disability access analysts; Payment-integrity and Rights & Appeals concurrence | `VER-SRV-001`–`005`; `VER-NF-001`, `004`; `VER-IF-SRV-001` |
| `DES-006` | `REQ-EMP-001`–`002`; `SPEC-EMP-001`–`002`; `SPEC-NF-001`, `003`, `005` | `TBD-PRIV-001`, `TBD-EMP-001`, `TBD-ACC-001` | `ARCH-EMP-001`; `PKG-DOM-001`; `IF-EMP-001.v1` | Employer and labor analyst; Labor & Employer Economist concurrence | `VER-EMP-001`–`002`; `VER-NF-001`, `003`, `005`; `VER-IF-EMP-001` |
| `DES-007` | `REQ-PAY-001`–`003`; `SPEC-PAY-001`–`002`; `SPEC-NF-001`, `004`, `006` | `TBD-PRIV-001`, `TBD-SRV-001`, `TBD-DIS-001`, `TBD-PAY-001`, `TBD-OPS-001`, `TBD-SCN-001`, `TBD-SRC-001`, `TBD-ACC-001` | `ARCH-PAY-001`; `PKG-DOM-001`; `IF-PAY-001.v1` | Payment-integrity and due-process reviewer; Fiscal/economics concurrence | `VER-PAY-001`–`002`; `VER-NF-001`, `004`, `006`; `VER-IF-PAY-001` |
| `DES-008` | `REQ-ACC-001`–`005`; `SPEC-ACC-001`–`003`; `SPEC-NF-001`, `005`–`007` | `TBD-PRIV-001`, `TBD-SRV-001`, `TBD-DIS-001`, `TBD-EMP-001`, `TBD-PAY-001`, `TBD-OPS-001`, `TBD-DST-001`, `TBD-SCN-001`, `TBD-SRC-001`, `TBD-ACC-001` | `ARCH-ACC-001`; `PKG-ACC-001`; `IF-ACC-001.v1` | Public Finance & Solvency Steward; Retirement-system actuary and Numeracy concurrence | `VER-ACC-001`–`003`; `VER-NF-001`, `005`–`007`; `VER-IF-ACC-001` |
| `DES-009` | `REQ-CND-001`–`007`; `SPEC-CND-001`–`003`; `SPEC-NF-001`, `004` | `TBD-PRIV-001`, `TBD-SRV-001`, `TBD-DIS-001`, `TBD-EMP-001`, `TBD-PAY-001`, `TBD-OPS-001`, `TBD-DST-001`, `TBD-ADQ-001`, `TBD-SCN-001`, `TBD-SRC-001`, `TBD-CND-001`, `TBD-ACC-001` | `ARCH-CND-001`; `PKG-PATH-001`; no dedicated public IF, consumes fixed ADQ/SRV/EMP/PAY/ACC interfaces | Cohort and adequacy analyst; Role review steward and Delivery owner concurrence | `VER-CND-001`–`003`; `VER-NF-001`, `004`; candidate-consumer branches in `VER-IF-ADQ-001`, `VER-IF-SRV-001`, `VER-IF-EMP-001`, `VER-IF-PAY-001`, `VER-IF-ACC-001` |
| `DES-010` | `REQ-ADP-001`–`011`; `SPEC-ADP-001`–`004`; `SPEC-NF-001`, `007`–`008`, `010`–`011` | `TBD-PRIV-001`, `TBD-SRV-001`, `TBD-DIS-001`, `TBD-EMP-001`, `TBD-PAY-001`, `TBD-OPS-001`, `TBD-DST-001`, `TBD-ADQ-001`, `TBD-SCN-001`, `TBD-SRC-001`, `TBD-CND-001`, `TBD-ADP-001`, `TBD-OBS-001`, `TBD-ACC-001` | `ARCH-ADP-001`; `PKG-PATH-001`; `IF-ADP-001.v1` | Fiscal/economics analyst; Actuary, Scope, Role review, and maintainer concurrences per fixed semantic allocation | `VER-ADP-001`–`004`; `VER-NF-001`, `007`–`008`, `010`–`011`; `VER-IF-ADP-001` |
| `DES-011` | `REQ-SRV-006`; `REQ-CND-002`–`005`; `REQ-ADP-004`, `010`; `SPEC-SRV-005`; `SPEC-CND-002`–`003`; `SPEC-ADP-003`; `SPEC-NF-001`, `004` | `TBD-PRIV-001`, `TBD-SRV-001`, `TBD-DIS-001`, `TBD-EMP-001`, `TBD-PAY-001`, `TBD-OPS-001`, `TBD-DST-001`, `TBD-ADQ-001`, `TBD-SCN-001`, `TBD-SRC-001`, `TBD-CND-001`, `TBD-ADP-001`, `TBD-OBS-001`, `TBD-ACC-001` | `ARCH-DEL-001`; `PKG-PATH-001`; `IF-DEL-001.v1` | Delivery owner; all fixed upstream semantic concurrences and harm lenses | `VER-SRV-005`; `VER-CND-002`–`003`; `VER-ADP-003`; `VER-NF-001`, `004`; `VER-IF-DEL-001` |
| `DES-012` | `REQ-SCN-005`; `REQ-ACC-001`–`002`, `004`; `SPEC-SCN-003`; `SPEC-ACC-001`, `003`; `SPEC-NF-001`, `006`, `010` | `TBD-PRIV-001`, `TBD-SRV-001`, `TBD-DIS-001`, `TBD-EMP-001`, `TBD-PAY-001`, `TBD-OPS-001`, `TBD-DST-001`, `TBD-SCN-001`, `TBD-SRC-001`, `TBD-ACC-001` | `ARCH-ACC-001` → `ARCH-CUST-001` → `ARCH-SCN-001`; `PKG-ACC-001` → `PKG-CUST-001` → `PKG-DOM-001`; `IF-ACC-001.v1`, `IF-SRC-001.v1`, `IF-PRIV-001.v1`, `IF-SCN-001.v1` | ACC steward owns result; CUST owns successor admission; SCN steward/actuary own successor scenario meaning | `VER-ACC-001`, `003`; `VER-SCN-003`; `VER-NF-001`, `006`, `010`; ACC stale/same-version and SCN reproduction branches |
| `DES-013` | `REQ-ADP-005`–`006`, `009`; `REQ-CND-003`–`005`; `SPEC-ADP-004`; `SPEC-CND-003`; `SPEC-NF-001`, `010` | `TBD-PRIV-001`, `TBD-SRV-001`, `TBD-DIS-001`, `TBD-EMP-001`, `TBD-PAY-001`, `TBD-OPS-001`, `TBD-DST-001`, `TBD-ADQ-001`, `TBD-SCN-001`, `TBD-SRC-001`, `TBD-CND-001`, `TBD-ADP-001`, `TBD-OBS-001`, `TBD-ACC-001` | `ARCH-DEL-001` → `ARCH-CUST-001` → `ARCH-ADP-001`; `PKG-PATH-001` → `PKG-CUST-001` → `PKG-PATH-001` by successor custody, not a build edge; `IF-DEL-001.v1`, `IF-SRC-001.v1`, `IF-PRIV-001.v1`, `IF-ADP-001.v1` | Delivery owner owns observation; CUST owns successor admission; Fiscal/economics owner and fixed ADP concurrences own successor | `VER-ADP-004`; `VER-CND-003`; `VER-NF-001`, `010`; DEL/ADP stale, missed-trigger, history, and same-version rejection branches |
| `DES-014` | `REQ-VFY-001`–`004`; `SPEC-VFY-001`–`003`; `SPEC-NF-001`–`002`, `009`–`010`, `012` | `H-ALL`, because review promotion is conjunctive over the reviewed artifact's closure | `ARCH-REV-001`; `PKG-REV-001`; `IF-REV-001.v1` | Role review steward; all fixed independent role decisions and both assurance gates where required | `VER-VFY-001`–`003`; `VER-NF-001`–`002`, `009`–`010`, `012`; `VER-IF-REV-001` |
| `DES-015` | `REQ-HND-001`–`003`; `SPEC-HND-001`–`002`; `SPEC-NF-001`–`003`, `009`, `011` | `H-ALL`; `TBD-HND-001` directly requires no emission | `ARCH-HND-001`; `PKG-HND-001`; `IF-HND-001.v1`, with sidecar gates `IF-SRC-001.v1`, `IF-PRIV-001.v1`, `IF-REV-001.v1` | ANCHOR Taxlane adapter steward; every semantic owner concurrence; future joint mapping acceptance only; Taxlane owns admission | `VER-HND-001`–`002`; `VER-NF-001`–`003`, `009`, `011`; `VER-IF-HND-001` |
| `DES-016` | `REQ-DAT-005`; `REQ-VFY-001`–`004`; `SPEC-DAT-003`; `SPEC-VFY-001`–`003`; `SPEC-NF-001`, `003`–`011` | `H-ALL`, because state/failure semantics apply to every blocked branch | `ARC-ALL`; six product boundaries `{PKG-CUST-001, PKG-DOM-001, PKG-ACC-001, PKG-PATH-001, PKG-REV-001, PKG-HND-001}`; `IF-ALL` | Each semantic owner retains state meaning; Role review steward controls promotion; assurance gates remain independent | `VERIF-ALL`; `VER-NF-001`, `003`–`011`; state-exhaustiveness and unknown-posture cases |
| `DES-017` | REQ: `N/A` — fixed physical realization control; SPEC: `N/A`; NF: `N/A` | `N/A` — no held value is needed to preserve the already fixed deny-by-default boundary graph | `ARC-ALL`; `PKG-ALL`; IF: `N/A` — no semantic interface is added | Fixed physical custodians and ANCHOR maintainer; semantic owners unchanged | `ARCH-VER-001`–`015` and fixed package-boundary graph/crossing inspections; expected no added edge, cycle, or public surface |
| `DES-018` | `REQ-VFY-001`–`004`; `SPEC-VFY-001`–`003`; `SPEC-NF-001`, `012` | `N/A` — defining future rigor obligations closes no held method | `ARCH-REV-001`; `PKG-REV-001`, `PKG-TST-001`, `PKG-DOC-001`; IF: `N/A` — rigor is not a semantic crossing | Methodology panel and Role review steward; maintainer owns later accepted code-rigor artifact | `VER-VFY-001`–`003`; `VER-NF-001`, `012`; expected every hook remains planned until separately accepted evidence exists |

## 5. Conceptual record and responsibility design

Every active semantic artifact is an immutable version composed conceptually
of the required common interface envelope plus its owning domain groups. This
does not prescribe an object, type, table, or file.

| Conceptual record family | Accountable component | Required semantic partitions |
|---|---|---|
| Evidence/custody | CUST | source identity, publisher/access/vintage/scope, digest, provenance, derivation, privacy, limitations, supersession |
| Scenario | SCN | rule components, horizons, uncertainty/downside, baseline/reconciliation, compatibility, evidence |
| Adequacy | ADQ | six separately identified facets with definitions, procedures, cohorts, denominators, tails, and states |
| Service path | SRV | retirement and disability path identities, stages, owners, waits, drop-offs, dimensions, rights, floors, degraded/restoration posture |
| Employer/incidence | EMP | each aggregate employer/payroll/work/contribution/record/correction/caregiving/service handoff boundary and separated effects |
| Payment integrity | PAY | error/recovery/appeal states and gross-to-realization quantities with rights and accounting concurrence |
| Accounting | ACC | stock-flow identity, cited-aggregate reconciliation, depletion/exhaustion, dimensions, separated ledgers, residuals, cohorts/horizons |
| Candidate | CND | mechanism, outcome, cohort/service, eligibility/exclusion, baseline, counterfactual, non-goals, overlap, valid null, evidence threshold posture |
| Adaptive pathway | ADP | six pathway identities, comparator completeness, horizons, cost, floors, distribution, overlap, realization/null custody, cadence/reopen, lifecycle |
| Delivery | DEL | authority/owner, resources/dependencies, readiness/capacity, milestones/measures, floors, stop/rollback, transition/risk, evidence, observation |
| Review | REV | frozen subject identity/digest, role decisions, findings/defers, evidence, independence, dissent, closure, disposition |
| Handoff | HND | future accepted mapping identity, exact admitted semantic inputs, deterministic held/rejection artifact identity/digest/posture, external authority marker |

Privacy, rights, disability access, appeals, cohort distribution, and every
non-waivable floor are gates on promotion. They are never weights in a score
and cannot be offset by fiscal benefit, majority agreement, or delivery speed.

## 6. Deterministic semantic procedures

Determinism here means identical accepted semantic inputs, versions, owner and
review decisions, and held-method identities produce the identical semantic
result/posture and successor relation. It does not define bytes or a numeric
algorithm.

### 6.1 Evidence admission and privacy

1. Receive a candidate public-aggregate source identity; do not ingest its
   values before source and privacy gates accept the applicable use.
2. Check every required SRC metadata group and exact custody/provenance bond.
3. Evaluate the exact-context PRIV gate for every authorized consumer.
4. If required meaning is absent, produce `held`; if unsafe/prohibited or
   incompatible, produce `rejected`; retain only permitted minimum metadata.
5. Freeze accepted semantic identity/digest/posture. A change creates a
   successor and invalidates dependent use with a stale reason.

`TBD-PRIV-001` prevents selection of aggregation, suppression, linkage,
differencing, expiry, or reconstruction methods. XREL is excluded from active
processing and remains dormant.

### 6.2 Scenario and adequacy

1. SCN assembles only version-compatible accepted rule/scenario components.
2. SCN checks three horizon roles, uncertainty/downside, cited baseline,
   residual, and dimensional compatibility without selecting methods.
3. ADQ evaluates each of the six fixed facets independently for the exact
   cohort/horizon context.
4. Each facet records `result`, valid `null`, or reviewed `not_applicable`, or
   the branch holds/rejects; no facet supplies another facet's meaning.
5. Any incomplete SCN or ADQ branch blocks dependent candidate promotion.

### 6.3 Service, employer, and payment paths

1. SRV constructs two distinct conceptual paths: retirement and disability.
2. Within each path, preserve stages, owners, denominators, waits, handoffs,
   drop-offs, outcomes, service dimensions, rights/floors, and degraded
   restoration; never join a person trajectory.
3. EMP evaluates each aggregate handoff boundary and keeps party incidence,
   burden, delay, uncertainty, distribution, and tails separate.
4. PAY advances only through distinct error/prevention/correction/recovery/
   hardship/appeal states and separated gross-to-realization quantities.
5. A missing method remains held. Unsafe linkage or a non-waivable
   privacy/rights/floor failure rejects the attempted promotion.

### 6.4 Accounting reconciliation

1. Bind every quantity to exact ledger, unit, denominator, basis, price year,
   horizon, cohort, distribution, source, and scenario identities.
2. Test the fixed stock-flow identity, cited-aggregate reconciliation,
   depletion/exhaustion posture, and residual visibility using only a future
   accepted `TBD-ACC-001` method.
3. Keep gross need, realizable savings, external benefit, contributions/lawful
   receipts, costs, transfers, and net-public pressure separate.
4. Any incompatibility, unresolved residual, missing alternative boundary, or
   missing actuarial concurrence produces `held`; false netting rejects.
5. Freeze ACC version `n`. Reconciliation feedback is a custody input to a new
   SCN version `n+1`; ACC never mutates SCN in the same version.

### 6.5 Candidate and adaptive-pathway evaluation

1. Enumerate the valid null plus every applicable alternative class; omission
   holds the candidate set.
2. For each candidate, bind mechanism/outcome, cohort/service,
   eligibility/exclusion, baseline/counterfactual, non-goals, overlap, floors,
   and evidence posture.
3. For each of six pathway classes, preserve non-additive identity, three
   horizons, uncertainty/downside, transition cost, distribution, overlap,
   realization/null custody, and lifecycle.
4. A peer comparison is diagnostic only and must preserve functional match,
   institutional/rule differences, normalization, coverage/benefit and
   financing bases, price-year/PPP, vintage, uncertainty, and non-comparable
   portion.
5. Missing completeness or concurrence holds. Automatic addition,
   monetization, peer-to-target conversion, or fabricated owner/value rejects.

### 6.6 Delivery and observation

1. Create a DEL posture for every candidate/pathway/floor/null branch.
2. Require authority/owner, resources/dependencies, readiness/capacity,
   milestones/measures, floors/distribution, stop/rollback, transition/risk,
   schedule, evidence, and overlap.
3. If later authority/capacity is absent, retain a held research hypothesis;
   do not invent delivery readiness or realized value.
4. If a non-waivable privacy/rights/floor condition fails, reject promotion.
5. Freeze DEL version `n`. An observation requests ADP successor `n+1` only
   through custody, privacy, and review; no same-version reverse mutation.

### 6.7 Review and convergence

1. Freeze the subject identity, digest, context, evidence, and applicable role
   set before review.
2. Record each independent `pass`, `finding`, or `defer`, its owner,
   destination, evidence, dissent, and closure condition.
3. A stale reason, missing role, self-approval, failed assurance, ownerless
   defer, or unresolved critical/major finding produces held promotion.
4. Findings return through custody to the accountable producer for a
   successor; REV never edits product meaning.
5. Review cannot create official, policy, Taxlane, implementation, or release
   authority.

### 6.8 Held handoff

Current behavior is deterministic no-emission: while `TBD-HND-001` is open,
HND produces no LaneEvidencePack. After a future jointly accepted mapping:

1. Bind the exact accepted SRC/PRIV, SCN, ADQ/SRV/EMP/PAY, ACC, final ADP,
   matching DEL, REV, owner/concurrence, and mapping identities.
2. Reject or hold any stale-reason, incomplete, unsafe, unsupported,
   unreconciled, unowned, double-counted, floor-failing, distributionally
   unresolved, or incompatible branch.
3. Identical accepted semantic inputs, mapping, and interface version must
   yield identical semantic artifact identity, semantic digest, and posture.
4. Preserve a held/rejection ANCHOR posture only. Taxlane alone may admit,
   combine, allocate, rebalance, or test/set rates.

## 7. Controlled state transitions

Only the six fixed INTERFACES postures are used.

### 7.1 Finite invocation DAG

One conceptual evaluation is a separately identified invocation `INV-k@v`.
Its active graph is finite and acyclic:

```text
S0 CUST(SRC + PRIV)
  -> S1 SCN
S1 -> S2 {ADQ, SRV}
S0 -> S2 EMP
SRV -> S3 PAY
{SCN, EMP, PAY} -> S4 ACC
{ADQ, SRV, EMP, PAY, ACC} -> S5 CND
{SCN, ADQ, SRV, EMP, PAY, ACC, CND} -> S6 ADP
{ADQ, SRV, PAY, ACC, ADP} -> S7 DEL
{ACC, ADP, DEL, SRC, PRIV, REV concurrences} -> S8 HND
S8 -> external Taxlane consideration only when HND is not held
```

Every producer node `Sx` is followed by its non-mutating `REV(Sx)` gate before
an authorized consumer may use the frozen output. REV can pass the exact
artifact, terminate its promotion, or request a successor; it cannot create a
domain edge. `IF-XREL-001.v1` is outside the active graph in a dormant terminal
no-flow condition. The current HND node terminates held/no-emission because
`TBD-HND-001` is open.

The rank of a product node is `(v, x, 0)` and its review gate is `(v, x, 1)`.
Every within-invocation edge strictly increases `(x, gate)` lexicographically.
ACC reconciliation and DEL observation do not create reverse edges: either may
create a successor request that starts a new identity `INV-(k+1)@(v+1)` at
`S0`. Thus version and invocation identity increase monotonically and no node
can be revisited.

### 7.2 Total guard evaluation

Each node evaluates these guards once in order; the first failure determines
the terminal fail-closed posture for that node and dependent branch.

| Guard | Exact question | Failure result |
|---|---|---|
| `G1-custody` | Are required source identity, digest, provenance, version, and applicable privacy bonds complete and current? | missing/unresolved → `held`; unsafe/mismatched → `rejected` |
| `G2-contract` | Are every common and interface-specific required group, dimension, and compatibility rule satisfied? | missing/incompatible → `held` or `rejected` under fixed failure rule |
| `G3-holds` | Is every hold in the exact reverse DES→hold set closed by separately accepted evidence? | any open hold → `held` |
| `G4-authority` | Are exact owner, concurrence, privacy, rights, floor, and distribution gates present and passing? | missing → `held`; unsafe/failed non-waivable gate → `rejected` |
| `G5-review` | Is independent review bound to the exact artifact/context with no unresolved critical/major finding? | absent/stale-reason/conflicted/unresolved → `held` |
| `G6-outcome` | How many outcomes were supplied, and only when exactly one was supplied, is it recognized and permitted by the exact contract? | Apply the exhaustive cardinality-first partition below; no branch falls through or shares a reason. |

`G6-outcome` first partitions on supplied-outcome cardinality. Recognition and
contract permission are inspected only in the exactly-one partition. Each
evaluation records exactly one exclusive reason identity bound to the exact
evaluated candidate/context and supplied-outcome-set digest.

| Cardinality partition | Exclusive semantic subpartition | Terminal result | Exclusive reason identity / digest bond |
|---|---|---|---|
| zero supplied outcomes | no semantic subpartition is evaluated | `held` | `G6-OUTCOME-MISSING`; exact candidate/context and empty supplied-outcome-set digest |
| exactly one supplied outcome | recognized and permitted by the exact contract: `result`, `null`, or reviewed `not_applicable` where permitted | the one supplied outcome | `G6-OUTCOME-PERMITTED`; exact candidate/context and singleton supplied-outcome-set digest |
| exactly one supplied outcome | recognized but not permitted by the exact contract | `rejected` | `G6-OUTCOME-CONTRACT-INCOMPATIBLE`; exact candidate/context and singleton supplied-outcome-set digest |
| exactly one supplied outcome | unrecognized | `rejected` | `G6-OUTCOME-UNRECOGNIZED`; exact candidate/context and singleton supplied-outcome-set digest |
| more than one supplied outcome | no recognition or compatibility subpartition is evaluated | `rejected` | `G6-OUTCOME-MULTIPLE`; exact candidate/context and complete supplied-outcome-set digest |

The five rows are mutually exclusive and exhaustive for nonnegative finite
cardinality. A multiple-outcome set is rejected before any member is classified,
so it cannot also receive an unrecognized or contract-incompatible reason.

No favorable guard can compensate for a failed privacy, rights, floor,
authority, compatibility, or hold guard.

### 7.3 Terminal transition model

| Current condition | Permitted resulting posture | Transition rule |
|---|---|---|
| Complete accepted meaning and all gates pass | `result` | Freeze identity/digest/context; promotion still requires applicable review. |
| Accepted method supports no result/effect | `null` | Preserve evidence, owner, observation/reopen custody, and no-zero meaning. |
| Field/branch genuinely does not apply | `not_applicable` | Require reason, owner, evidence, and independent review; never replace missing required content. |
| Required meaning, evidence, method, owner, concurrence, compatibility, or open hold unresolved | `held` | Stop downstream promotion; retain history and named blocker. |
| Unsafe, prohibited, irreconcilable, rights/floor-failing, or incompatible input | `rejected` | Stop use; retain only permitted minimum non-reconstructive metadata. |
| Accepted successor replaces an immutable prior version | `superseded` | Preserve predecessor and successor identities, reason, evidence, and reproducibility. |

Stale is an invalidation reason, not a seventh posture. Attempted use becomes
held/rejected; a prior version becomes superseded only after successor
acceptance.

For a fixed `INV-k@v` and node, `result`, `null`, `not_applicable`, `held`, and
`rejected` are terminal evaluation outcomes. A frozen `result`, `null`, or
`not_applicable` may be consumed downstream but is never reevaluated in place.
`superseded` is the historical terminal posture applied only after an accepted
successor exists. There is no retry edge from `held` or `rejected`: changed
evidence, method, authority, context, review, or observation creates a new
invocation identity and monotone successor version with an explicit predecessor
bond. An identical invocation cannot silently retry, poll, or mutate.

## 8. Invariants

1. Only public aggregate evidence may cross admission; no person record or
   individual advice/eligibility path exists.
2. Every active artifact carries every applicable required common interface
   group; domain groups never migrate into the common envelope.
3. Privacy and Distribution/Disability Rights & Appeals assurance are
   non-waivable where applicable.
4. Adequacy, solvency, service access, timeliness, accuracy, disability rights,
   appeals, and cohort distribution remain simultaneous constraints.
5. Retirement and disability identities, stages, owners, outcomes, and rights
   remain distinct.
6. Missing is never zero; valid null and reviewed N/A remain first-class.
7. Reduced participation, denial, abandonment, or burden shift is not savings.
8. No non-waivable floor may be traded for fiscal, delivery, or majority-review
   benefit.
9. Ledgers, pathway classes, parties, cohorts, horizons, and overlap remain
   separate until an accepted reconciliation permits the exact use.
10. No peer gap becomes a target, mandate, savings, allocation, or rate.
11. No candidate becomes delivery-testable or realized without its complete
    boundary and mandatory delivery posture.
12. ACC `n` feedback reaches only SCN successor `n+1` through custody.
13. DEL `n` feedback reaches only ADP successor `n+1` through custody.
14. REV is non-mutating and cannot self-approve or create authority.
15. HND emits no pack while `TBD-HND-001` remains open.
16. HND never implies Taxlane admission, combination, allocation, rebalance,
    rate, official use, or release.
17. XREL has no active producer, consumer, artifact, approval, or emission.
18. Generated output is derivative, never source of truth, and never hand
    edited.
19. Product boundaries never depend on tests, fixtures, generated output, or
    governance documents for semantic behavior.
20. Every unknown remains open until its fixed acceptance condition is met in
    a separately authorized stage.

## 9. Edge cases

| Edge case | Expected conceptual behavior | Planned verification reference |
|---|---|---|
| Missing source metadata or custody bond | `held`; no analytic use | SRC omission fixtures |
| Unsafe join, rare combination, differencing, or reconstruction | `rejected`; no unsafe retention | PRIV adversarial fixtures |
| XREL producer or release route attempted | reject active behavior; emit nothing | XREL no-flow fixtures |
| Unsupported scenario probability or incompatible basis | `held`; no projection flow | SCN probability/basis fixtures |
| Adequacy facet definition/procedure absent | whole dependent promotion held | ADQ omission fixtures |
| Retirement/disability path merge | `rejected`; identities remain separate | SRV path-conservation fixtures |
| Degraded service lacks restoration posture | affected path held; no healthy-state inference | SRV/DEL degraded fixtures |
| Employer incidence requires person linkage | `rejected`; no record retained | EMP no-linkage fixtures |
| Gross exposure or shifted burden claimed as savings | `rejected`; accounting/handoff blocked | PAY/ACC false-netting fixtures |
| Accounting residual unresolved or actuarial concurrence absent | `held`; no comparison/aggregation | ACC residual/concurrence fixtures |
| Same-version ACC→SCN feedback | `rejected`; custody successor required | ACC feedback fixtures |
| Peer comparator has non-comparable portion | preserve limitation; hold unsupported promotion | ADP comparator fixtures |
| Valid-null pathway lacks observation/custody owner | `held`; no fabricated owner | ADP null-custody fixtures |
| Candidate lacks non-goal, exclusion, counterfactual, or overlap | `held`; not delivery-testable | DEL candidate-boundary fixtures |
| Delivery lacks capacity, floor, rollback, or evidence | held hypothesis or rejected unsafe branch | DEL readiness fixtures |
| Same-version DEL→ADP mutation | `rejected`; custody successor required | DEL feedback fixtures |
| Review digest changed or author self-approves | promotion held; new independent review required | REV stale/conflict fixtures |
| HND mapping absent | deterministic no-emission/held posture | HND no-contract fixture |
| HND input double-counted or floor-failing | held/rejected; no pack or Taxlane state | HND rejection fixtures |
| Identical accepted HND semantic inputs repeat | identical semantic identity/digest/posture | HND golden semantic equivalence |
| Zero outcomes are supplied | `held` with only `G6-OUTCOME-MISSING`, bound to the exact empty-set evaluation digest | interface posture exhaustiveness |
| Exactly one recognized, contract-permitted outcome is supplied | that one outcome with only `G6-OUTCOME-PERMITTED`, bound to the exact singleton evaluation digest | interface posture exhaustiveness |
| Exactly one recognized but contract-incompatible outcome is supplied | `rejected` with only `G6-OUTCOME-CONTRACT-INCOMPATIBLE`, bound to the exact singleton evaluation digest | interface posture exhaustiveness |
| Exactly one unrecognized outcome is supplied | `rejected` with only `G6-OUTCOME-UNRECOGNIZED`, bound to the exact singleton evaluation digest | interface posture exhaustiveness |
| More than one outcome is supplied, including mixed recognized/unrecognized values | `rejected` first with only `G6-OUTCOME-MULTIPLE`, bound to the complete set digest; do not inspect member meaning | interface posture exhaustiveness |

All referenced fixtures remain planned and unexecuted.

### 9.1 Per-decision planned verification and alternative disposition

Every row is a planned semantic review case, not executed evidence. Accepted
approaches are the controlled choices in section 3; rejected `ALT-*` references
resolve to section 10.

| DES | Planned verification | Expected result | Accepted approach | Rejected alternatives |
|---|---|---|---|---|
| `DES-001` | Execute the fixed SCP/DAT/SRC round-trip, omission, mismatch, unsafe-content, provenance, and supersession cases. | Complete safe custody → `result`; omission → `held`; unsafe/mismatch → `rejected`; successor preserves history. | Aggregate immutable gated custody. | `ALT-001`, `ALT-010`, `ALT-012` |
| `DES-002` | Execute PRIV adversarial composition, context mismatch, enumerated-consumer bypass, and XREL no-flow cases. | Unsafe/mismatch/bypass → `rejected`; XREL remains dormant with no artifact. | Exact-context privacy gate and dormant release. | `ALT-001`, `ALT-008`, `ALT-011` |
| `DES-003` | Execute SCN manifest, unsupported probability, reviewed-N/A, incompatible basis, deterministic reproduction, and same-version feedback cases. | Complete basis reproduces semantic identity; missing/incompatible/bypass → `held` or `rejected`; no same-version edge. | Versioned scenario with successor-only reconciliation. | `ALT-006`, `ALT-012` |
| `DES-004` | Execute six-facet completeness, definition/procedure omission, composite, inference, tail, null, and N/A cases. | Six states remain separate; omission → `held`; composite/inference → `rejected`. | Independent adequacy facets. | `ALT-001`, `ALT-003` |
| `DES-005` | Execute retirement/disability path conservation, stage/owner/wait/drop-off, dimension, degraded restoration, held/reject, floor, and concurrence cases. | Paths remain distinct; missing → `held`; unsafe/failed non-waivable floor → `rejected`. | Two separately governed service paths. | `ALT-001`, `ALT-002`, `ALT-003` |
| `DES-006` | Execute aggregate-boundary, no-linkage, incidence reconciliation, tail, burden-shift, and handoff cases. | Person linkage → `rejected`; incomplete incidence → `held`; no shifted-cost savings. | Aggregate partitioned incidence. | `ALT-001`, `ALT-004` |
| `DES-007` | Execute state transition, arithmetic, gross-to-savings, hardship/rights, recovery, accounting, double-count, and concurrence cases. | Valid bridge preserves quantities; incomplete → `held`; false savings/rights failure → `rejected`. | Rights-bounded separated realization bridge. | `ALT-004`, `ALT-008` |
| `DES-008` | Execute stock-flow, cited aggregate, depletion/exhaustion, residual, dimension, N/A, false-netting, and actuarial-concurrence cases. | Reconciled identity → `result`; conflict/residual/missing concurrence → `held`; false netting → `rejected`. | Separated immutable accounting ledgers. | `ALT-004`, `ALT-006` |
| `DES-009` | Execute valid-null and every alternative-class completeness, boundary omission, evidence-threshold, double-count, floor, and promotion-role cases. | Complete accepted candidate may proceed; missing/unknown threshold → `held`; unsafe/floor failure → `rejected`. | Complete branch-preserving candidate set. | `ALT-003`, `ALT-004`, `ALT-012` |
| `DES-010` | Execute non-additivity, peer comparator/non-comparable portion, authority, completeness, null custody, cadence/reopen, lifecycle, and concurrence-allocation cases. | Complete pathway preserves history; missing → `held`; conversion/fabrication/in-place mutation → `rejected`. | Six non-additive successor-versioned pathways. | `ALT-004`, `ALT-005`, `ALT-006` |
| `DES-011` | Execute candidate boundary, readiness/capacity, degraded restoration, owner/floor/rollback, valid-null, realization shortcut, and double-count cases. | Complete accepted delivery posture may flow; incomplete → held hypothesis; unsafe/floor failure/shortcut → `rejected`. | Mandatory delivery posture for every branch. | `ALT-004`, `ALT-006`, `ALT-012` |
| `DES-012` | Execute ACC predecessor, custody bond, SCN successor identity, stale-reason, same-version, and in-place mutation cases. | Only distinct `n+1` invocation accepted; same-version or missing bond → `rejected`/`held`. | Custody-mediated ACC→SCN successor invocation. | `ALT-006` |
| `DES-013` | Execute DEL observation, trigger, custody bond, ADP successor identity, missed trigger, same-version, and mutation cases. | Only distinct `n+1` invocation accepted; same-version or absent bond → `rejected`/`held`. | Custody-mediated DEL→ADP successor invocation. | `ALT-006` |
| `DES-014` | Execute frozen review, stale/digest, missing role, failed assurance, self-approval, finding/defer completeness, dissent, and successor cases. | Complete independent review records posture; every incomplete/conflicted branch holds promotion. | Non-mutating digest-bound review. | `ALT-007`, `ALT-008` |
| `DES-015` | Execute no-contract, deterministic golden semantic equivalence, rejection matrix, round-trip/category loss, provenance, mapping change, authority, and backflow cases. | Current no pack; future identical semantic inputs yield identical semantic identity/digest/posture; unsafe/incompatible → held/rejected; no Taxlane state. | Deterministic held adapter with external Taxlane authority. | `ALT-004`, `ALT-010`, `ALT-011` |
| `DES-016` | Across `IF-ALL`, execute all six postures and the five cardinality-first G6 partitions: zero; singleton recognized/permitted; singleton recognized/contract-incompatible; singleton unrecognized; and multiple including mixed values. Also execute stale-reason invalidation, forbidden transition, downstream invalidation, and supersession cases. | Zero → `held`/`G6-OUTCOME-MISSING`; singleton recognized/permitted → its one outcome/`G6-OUTCOME-PERMITTED`; singleton recognized/incompatible → `rejected`/`G6-OUTCOME-CONTRACT-INCOMPATIBLE`; singleton unrecognized → `rejected`/`G6-OUTCOME-UNRECOGNIZED`; multiple → `rejected`/`G6-OUTCOME-MULTIPLE` before member classification. Each records exactly one reason bound to the exact evaluation digest; history is retained. | Six-state total semantic model. | `ALT-003`, `ALT-004`, `ALT-008` |
| `DES-017` | Inspect fixed dependency matrices, component/package allocation, interface crossings, cycle proof, and forbidden test/generated/docs dependencies. | Exact fixed graph only; no added edge, cycle, package, public surface, or semantic owner. | Fixed deny-by-default physical graph. | `ALT-009`, `ALT-010`, `ALT-012` |
| `DES-018` | Inspect every code-rigor hook for named risk, constraint, owner, evidence destination, and planned/unexecuted status. | Complete hook remains planned; absent hook or planned-as-executed claim blocks advancement. | Contract-before-code rigor gates. | `ALT-012` |

## 10. Rejected alternatives

| ID | Rejected alternative | Rejection rationale |
|---|---|---|
| `ALT-001` | Person-level longitudinal model | Violates public-aggregate scope and creates identity, advice, and eligibility harm. |
| `ALT-002` | One combined retirement/disability path | Erases distinct service, eligibility, accommodation, rights, appeal, and outcome meaning. |
| `ALT-003` | Composite adequacy/readiness score | Hides omitted facets, tails, conflicts, and non-waivable floors. |
| `ALT-004` | Automatic net savings total | Conflates ledgers, avoided risk, external benefit, receipts, burden shifts, and overlap. |
| `ALT-005` | Peer-average target | Converts a diagnostic comparison into unsupported policy authority. |
| `ALT-006` | Same-version reconciliation or observation callback | Creates a mutation cycle and destroys immutable evidence lineage. |
| `ALT-007` | Review component editing producer records | Breaks ownership, independence, and reproducibility. |
| `ALT-008` | Privacy or review pass used as a domain value | Converts a gate into unsupported analytic meaning. |
| `ALT-009` | Generic shared domain model/package | Risks semantic owner loss; extraction requires three independent proofs and a fixed contract first. |
| `ALT-010` | Generated artifact as source of truth | Breaks attributable regeneration and permits silent hand edits. |
| `ALT-011` | HND output before mapping acceptance | Violates the fixed hold and may imply Taxlane admission or fiscal authority. |
| `ALT-012` | Implementation-first discovery | Would encode unresolved methods and values outside accepted work-package authority. |

## 11. Migration and rollout posture

There is no implementation, persisted design representation, accepted corpus,
or deployed system to migrate. The only current rollout is document review:

1. freeze this DESIGN digest for independent role review;
2. remediate findings by successor document, never in-place evidence claims;
3. reach a repo-local design fixed point before opening verification planning;
4. create future work packages only after verification and code-rigor controls
   identify exact evidence and permitted paths; and
5. implement and integrate only under accepted work packages.

Any later representation must demonstrate semantic round-trip compatibility
for all 13 interfaces and deterministic successor/invalidation behavior. A
representation or implementation that cannot preserve an invariant reopens
the owning DESIGN, INTERFACES, PACKAGE_BOUNDARIES, ARCHITECTURE, or
SPECIFICATION artifact; it does not silently weaken the invariant.

No feature flag, dual write, data conversion, backward-compatibility window,
deployment phase, rollback command, or release route is selected here.

## 12. Code rigor hooks

These are future `CODE_RIGOR.md` obligations, not code or selected tooling.

| Area | Risk | Required future code-rigor constraint before code |
|---|---|---|
| Source/privacy admission | Unsafe ingestion, reconstructive logging, stale-context reuse | Deny by default; exhaustive posture handling; minimum safe failure evidence; adversarial composition review. |
| Identity/digest/supersession | Collision, ambiguous context, in-place mutation | Canonical semantic identity specification, immutable history, deterministic equality, successor checks. |
| Scenario/reproduction | Hidden defaults or nondeterministic result | Explicit accepted method/version inputs, deterministic semantic reproduction, no ambient configuration. |
| Adequacy/service domains | Facet/path loss or cross-domain inference | Exhaustive facet/path cases, distinct owners, no wildcard/default branch that converts missing meaning. |
| Accounting | Overflow, unit mismatch, rounding, false netting, duplicate effect | Checked arithmetic policy, explicit dimension/price/horizon bases, reconciliation and residual proofs, no implicit conversion. |
| Adaptive comparators | Peer-gap authority or non-comparability loss | Complete comparator partitions, provenance, no automatic target/savings conversion. |
| Delivery/lifecycle | Fabricated readiness, missed trigger, history loss | Total state-transition table, immutable predecessors, idempotent successor request, stop/rollback evidence. |
| Review | Self-approval, mutable findings, lost dissent | Independent ownership checks, append-preserved findings/dissent, digest-bound decisions, fail-closed gate aggregation. |
| Handoff | Category loss, nondeterminism, inferred external state | Semantic golden equivalence, complete mapping exhaustiveness, no pack while held, no Taxlane backflow/default. |
| Test/fixture isolation | Test logic becoming production truth | Product has no test/fixture dependency; fixtures synthetic/public-aggregate and security-reviewed. |
| Generated artifacts | Hand edit or provenance loss | Source-owned deterministic regeneration contract before generator selection; generated output never product input. |
| Unsafe/dependency/runtime surface | Unreviewed mechanism broadens attack or failure surface | Explicit later acceptance for any unsafe use, dependency, runtime, storage, transport, or deployment choice. |

## 13. Role synthesis and review routing

This design normatively inherits the complete fixed ARCHITECTURE role/harm
matrix. The summary below routes design concerns without turning reviewers into
semantic consumers or changing owners. It incorporates exactly 20 role records:
one `.roles/ROLE.md` governance manifest plus all 19 substantive parliament,
stakeholder, editorial, assurance, and methodology role files.

| Review group | Design surfaces | Required challenge |
|---|---|---|
| Retirement-system actuary and Public Finance/Solvency | SCN, ACC, ADP, HND | horizons, uncertainty, cohorts, depletion/exhaustion, residuals, comparator and accounting meaning |
| Disability access, Benefits operations, Payment integrity | SRV, PAY, DEL | distinct paths, stages/waits/drop-offs, accommodation, notice, appeal, hardship, degraded restoration |
| Labor/employer and Aging/adequacy | EMP, ADQ, CND, ADP | incidence, burden shifts, six facets, longevity/caregiving, candidate completeness |
| Citation, Numeracy, Scope | all evidence and quantitative boundaries | custody, dimensions, arithmetic, peer limits, no policy/official/release authority |
| Privacy assurance | every applicable active crossing and HND | minimization, linkage, composition, reconstruction, expiry, safe failure metadata |
| Distribution/Disability Rights & Appeals assurance | ADQ, SRV, PAY, ADP, DEL, HND | floors, distribution/tails, accommodation, notice, contestability, non-waiver |
| Six stakeholder lenses | applicable candidate, pathway, delivery, and handoff surfaces | retiree, disabled claimant, worker/caregiver, employer/payroll, frontline worker, future beneficiary/taxpayer harm |
| Methodology panel | all deterministic procedures and edge cases | reproducibility, falsifiability, null/N/A integrity, negative cases, no hidden method |
| Role review steward and maintainer | REV, lifecycle, stage trace | independence, dissent, closure, cadence/reopen semantics, stage authority |

Both assurance gates must independently pass every applicable safety-sensitive
promotion. Majority agreement, economics, urgency, or a passing test cannot
waive either gate.

## 14. Open design risks and disposition

Principal risks remain semantic category loss in a future representation,
privacy context hidden in a convenience API, retirement/disability merging,
accounting false netting, delivery posture treated as realization, successor
feedback implemented as mutation, review independence weakened by package
convenience, and HND interpreted as Taxlane admission. The invariants and code-
rigor hooks make each a reopen trigger rather than an accepted shortcut.

Disposition: **review-ready encoding-neutral conceptual design; not a fixed
point**. All 15 inherited unknowns remain open and all planned verification is
unexecuted. This artifact authorizes no representation, DESIGN successor,
verification plan, work package, package/Cargo/Rust change, dependency,
runtime, corpus, generator, implementation, Taxlane action, official action,
release, commit, push, integration, or public action.
