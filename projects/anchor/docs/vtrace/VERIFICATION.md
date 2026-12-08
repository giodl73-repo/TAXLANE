# ANCHOR Verification Plan

## 1. Status, scope, and authority

Status: `accepted planning fixed point; WP-WS-001 evidence executed and
accepted; later-WP evidence absent`.

Assignment: `ASG-ANCHOR-VV-PLANNING-001`.

This plan defines future verification methods, symbolic command slots, fixture
contracts, evidence destinations, and acceptance rules for the exact ANCHOR
implementation-planning baseline. It performs no command, selects no
toolchain, creates no Cargo workspace or source code, accepts no work package,
closes no hold, and supplies no missing domain method, value, threshold,
tolerance, schema, mapping, or evidence.

Only public aggregate or explicitly marked safe-synthetic fixtures are
permitted. Person records, individual benefit or eligibility examples,
medical/earnings histories, quasi-identifying combinations, official scores,
policy/rate instructions, Taxlane admission state, and release fixtures are
prohibited.

## 2. Frozen planning baseline

| Artifact | SHA-256 |
|---|---|
| `MISSION.md` | `f76c5faf633f87de39418df9f11bba549b2f21aa2776c4bc19193e4c3e42d47b` |
| `CONOPS.md` | `bdce63267f9e16ee9c75b2540b0fe4d5509c0f1c91629f446a8cbfa057e855e6` |
| `REQUIREMENTS.md` | `e7a603024cc7be77a9ffc69b31005d2f639b76b369b31d76cc6f17cb03e102ec` |
| `SPECIFICATION_BASELINE.md` | `ece73ddfa9fac1be3e4db4f04d21b49951afafcb192f32ca62875d7fa3215657` |
| `ARCHITECTURE.md` | `172f2294a52a1b052a6a9840b6a5f88e123e20be975bb29623e89251d0f44742` |
| `PACKAGE_BOUNDARIES.md` | `b84a89d3fede511023e144b0f5e19e81290cc515d807bcf13410cd373545739d` |
| `INTERFACES.md` | `a035d3238cc4f832eb83efba5b36d8aa21c69ddfba6cbd48d47e2e3686b86c66` |
| `DESIGN.md` | `f694426540b01018abb14a18596003c02f8352b8a8a5521ba85fab5c13a30b99` |
| `CODE_RIGOR.md` | `82c2b2afb4c2756a1fef2d81ae1546469336fab507d2724b0db51cf4bd9e1811` |
| `IMPLEMENTATION_PLAN.md` | `f28f5be6f510194563271b235f4806a5898f65841f50cb7972685af986f3cfbc` |
| `WORK_PACKAGES.md` | `f5b1ddded1b1caa77c55365dc572c365638e757943e172f3f084fd3df94d7ad2` |
| Planning fixed-point record `pulse-09-implementation-planning.md` | `ed6489f6dd697ef951bc41bb2b036a70f8b1b621464899af928bcb08e7007a0f` |

Any mismatch invalidates this plan's application. The controlled universe is
67 requirements, 61 specifications (34 functional, 12 nonfunctional, 15
held), 18 design decisions, 13 interfaces, 10 packages, and 40 code-rigor
constraints: exactly 209 source identities. It also contains exactly 18
current WPs and 15 open `SPEC-UNK-*` / `TBD-*` pairs.

## 3. Exact aliases and result vocabulary

- `REQ-ALL` is the exact union of `REQ-SCP-001`–`004`, `REQ-DAT-001`–`005`,
  `REQ-SCN-001`–`007`, `REQ-ADQ-001`–`006`, `REQ-SRV-001`–`010`,
  `REQ-EMP-001`–`002`, `REQ-PAY-001`–`003`, `REQ-ACC-001`–`005`,
  `REQ-CND-001`–`007`, `REQ-ADP-001`–`011`, `REQ-HND-001`–`003`, and
  `REQ-VFY-001`–`004`: 67 identities.
- `SPEC-FUNCTIONAL-ALL` is the exact union of `SPEC-SCP-001`–`002`,
  `SPEC-DAT-001`–`003`, `SPEC-SCN-001`–`003`, `SPEC-ADQ-001`–`002`,
  `SPEC-SRV-001`–`005`, `SPEC-EMP-001`–`002`, `SPEC-PAY-001`–`002`,
  `SPEC-ACC-001`–`003`, `SPEC-CND-001`–`003`, `SPEC-ADP-001`–`004`,
  `SPEC-HND-001`–`002`, and `SPEC-VFY-001`–`003`: 34 identities.
- `SPEC-NF-ALL` is `SPEC-NF-001`–`012`: 12 identities.
- `HOLD-ALL` is the 15 exact held specification identities in section 10.
- `SPEC-ALL` is `SPEC-FUNCTIONAL-ALL` + `SPEC-NF-ALL` + `HOLD-ALL`: 61.
- `DES-ALL` is `DES-001`–`018`. `IF-ALL` is `{IF-SRC-001.v1,
  IF-PRIV-001.v1, IF-XREL-001.v1, IF-SCN-001.v1, IF-ADQ-001.v1,
  IF-SRV-001.v1, IF-EMP-001.v1, IF-PAY-001.v1, IF-ACC-001.v1,
  IF-ADP-001.v1, IF-DEL-001.v1, IF-REV-001.v1, IF-HND-001.v1}`.
  `PKG-ALL` is `{PKG-WS-001, PKG-CUST-001, PKG-DOM-001, PKG-ACC-001,
  PKG-PATH-001, PKG-REV-001, PKG-HND-001, PKG-DOC-001, PKG-TST-001,
  PKG-GEN-001}`. `CR-ALL` is `CR-001`–`040`; `WP-ALL` is the exact 18-WP
  set in `WORK_PACKAGES.md`.

The six and only six product postures are `result`, `null`,
`not_applicable`, `held`, `rejected`, and `superseded`. `stale` is an
invalidation reason, never a seventh posture. `missing` is an absent input,
never a posture and never zero.

| Condition | Expected posture or action |
|---|---|
| Complete accepted value under its exact contract | `result` |
| Complete valid no-effect/no-candidate branch with custody | `null` |
| Genuinely inapplicable branch with reason, owner, evidence, alternative boundary, and independent review | `not_applicable` |
| Missing, incomplete, unresolved, unsafe-to-promote, or open-blocker input | `held` |
| Unsafe, unauthorized, contract-incompatible, unrecognized, multiple, or floor-violating input | `rejected` |
| Accepted successor replaces an immutable prior version | prior version `superseded`; history retained |

## 4. Evidence tiers and truth states

| Tier | Meaning | Minimum future contents | Current state |
|---|---|---|---|
| `EV-T0` | Planning and trace proof | exact identities, digests, allocation transpose, contradiction scan, independent decision | `pending; absent` |
| `EV-T1` | Static and local construction proof | accepted tool/version, command, exit rule, source/static inspection, focused positive/negative cases | `pending; absent` |
| `EV-T2` | Behavioral contract proof | unit/contract/property/state/model cases, safe fixtures, expected posture/reason, observed result | `pending; absent` |
| `EV-T3` | Integrated assurance proof | complete source spine, adversarial/privacy/rights/accounting/DAG/replay/HND suites, role decisions | `pending; absent` |

An evidence record is truthful only when it binds evidence ID, WP, commit and
artifact digests, baseline digests, command identity and exact invocation,
tool/version, input/fixture digests, expected exit/result/posture/reason,
observed result, start/end time, environment bounds, output pointers, reviewer
decisions, and supersession relation. Planned, absent, failed, stale,
conflicted, and passed evidence remain distinct. `WP-WS-001` is the sole
executed implementation evidence row below; every later-WP row is absent.

## 5. Symbolic future command registry and L0/L1/L2

The accepted workspace/toolchain and completed `WP-WS-001` command bindings
are fixed by its acceptance record. Each later WP must separately bind every
applicable slot to one exact Cargo/tool invocation, accepted version, input
scope, expected exit code, timeout/resource bounds, output path, and evidence
digest. A placeholder cannot satisfy WP entry.

| Level | Symbolic slots | Future purpose | Current state |
|---|---|---|---|
| L0 | `CMD-L0-FORMAT`, `CMD-L0-CHECK`, `CMD-L0-FOCUSED-TEST` | accepted formatter; changed-package compile/check; focused positive and negative behavior | `WP-WS-001` bindings executed; later-WP bindings absent pending separate acceptance |
| L1 | `CMD-L1-WORKSPACE-CHECK`, `CMD-L1-LINT`, `CMD-L1-TEST`, `CMD-L1-DOC`, `CMD-L1-STATIC`, `CMD-L1-SUPPLY-CHAIN` | full accepted Cargo workspace, lint, test, docs, static, dependency/feature/license/advisory gates | `WP-WS-001` bindings executed; later-WP bindings absent pending separate acceptance |
| L2 | `CMD-L2-SOURCE-SPINE`, `CMD-L2-CONTRACT-MATRIX`, `CMD-L2-PROPERTY`, `CMD-L2-MODEL`, `CMD-L2-ADVERSARIAL`, `CMD-L2-HOLD-CLOSURE`, `CMD-L2-NO-EMISSION` | integrated provenance, all interfaces, invariants, finite state/DAG, attacks, exact holds, HND no-emission | `WP-WS-001` applicable bindings executed; later-WP bindings absent pending separate acceptance |

`WP-VV-001` has product L0/L1/L2 `N/A`: its closeout uses only T0 digest,
coverage, contradiction, and independent-review checks. Every later accepted
implementation WP must run its assigned L0 and L1 slots. L2 is selected by its
exact CR/interface obligations and is mandatory in full for `WP-TST-001` and
`WP-INT-001`. No symbolic slot is evidence of a run.

## 6. Safe fixture taxonomy

Every future fixture must be either identified public aggregate evidence or
clearly marked safe-synthetic data, and must bind fixture ID, purpose, source
or synthetic recipe, version, cohort granularity, scenario/horizon, unit and
denominator, expected posture/reason, allowed WPs, privacy review, digest, and
supersession behavior.

| Fixture class | Required cases | Prohibited content |
|---|---|---|
| `FX-POS` | complete contract-permitted public-aggregate and safe-synthetic branches | person or official decision data |
| `FX-NEG` | missing, malformed, stale, mismatch, incompatible, unauthorized, unsafe, omitted field/facet/path, bad arithmetic | reconstructive rejected payloads in logs/evidence |
| `FX-PROP` | conservation, determinism, order independence where permitted, monotone rank, checked identities, non-additivity | invented semantic thresholds |
| `FX-ADV` | small-cell, rare combination, linkage, differencing, cross-release composition, denial-as-savings, floor erosion, double count | operational re-identification recipes |
| `FX-REPLAY` | identical-input reproduction, reviewed successor, supersession, stale evidence, rollback reproduction | update-by-default golden behavior |
| `FX-STATE` | all six postures, missing input, stale reason, G6 zero/singleton/multiple partitions, terminal/forbidden transitions | implicit default or wildcard success |
| `FX-DAG` | bootstrap order, source/test gates, no retry/back edge, successor invocation, GEN/DOC isolation | recursive/same-version mutation |
| `FX-HND` | open mapping/no emission, held proof, unsafe/backflow/authority/release attempts | real Taxlane state or emitted pack |

## 7. Verification case families

| Case family | Methods and minimum cases | Expected result | Evidence tier |
|---|---|---|---|
| `VCASE-CUST` | inspection, contract, negative, adversarial: source custody, exact digest re-admission, provenance, privacy context, XREL dormant | safe complete aggregate may proceed; missing holds; unsafe/mismatch rejects; XREL has no flow | T1–T3 |
| `VCASE-SCN` | positive/negative/property/replay: scenario identity, three horizons, uncertainty/downside, baseline reconciliation, reviewed probability N/A, successor | complete versioned envelope reproduces; omission/incompatibility holds; in-place mutation rejects | T1–T3 |
| `VCASE-ADQ` | property/adversarial: six independent facets, denominators, distributions/tails, null/N/A, no composite substitution | six facets remain separate; omitted definition/procedure holds; inference/substitution rejects | T2–T3 |
| `VCASE-RET` | retirement-only path cases: stages, ownership, access, timing, correction, notice, appeal, payment, degraded/restoration | complete retirement path preserves every dimension/floor; missing dimension holds; floor violation rejects | T2–T3 |
| `VCASE-DIS` | disability-only path cases: evidence burden, accommodation, continuity, decision/review/appeal, humane timing, channels | disability path remains distinct; inaccessible/rights-erasing shortcut rejects | T2–T3 |
| `VCASE-EMP` | aggregate employer/payroll incidence, correction, burden, work/caregiving transition, no linkage | incidence and burden remain aggregate and separated; person linkage or burden erasure rejects | T2–T3 |
| `VCASE-PAY` | error-state taxonomy, correction/recovery, notice/appeal/hardship, gross-to-realizable bridge | categories conserve; denial/gross exposure cannot become savings; unsafe recovery rejects | T2–T3 |
| `VCASE-ACC` | checked stock-flow, closing identity, depletion/exhaustion, residual, units/price year/PV, separated ledgers | identities reconcile or hold with visible residual; false netting/double counting rejects | T2–T3 |
| `VCASE-CND` | all bounded alternative classes, complete candidate boundary, preference misuse, valid null | every applicable class and null is explicit; omission/target conversion holds or rejects | T2–T3 |
| `VCASE-ADP` | six non-additive pathways, comparator, lifecycle, observation/reopen, successor generation | no automatic addition/monetization; later feedback creates a distinct successor only | T2–T3 |
| `VCASE-DEL` | owner, authority, capacity, dependencies, measures, floors, stops, rollback, transition, realization | incomplete branch remains held hypothesis; paper realization or floor failure rejects | T2–T3 |
| `VCASE-REV` | digest-bound review, independence, self-approval, finding/defer/dissent, stale/conflict/successor | review never mutates product; incomplete/conflicted review holds; history retained | T1–T3 |
| `VCASE-POSTURE` | all six postures, missing, stale reason, five G6 partitions, unknown values, forbidden transitions | exactly one permitted posture/reason; no default/zero conversion; state machine finite | T2–T3 |
| `VCASE-DAG` | bootstrap→producer, freeze→SOURCE→TEST→consumer, rank, no retry/back edge, feedback successor, support isolation | graph is finite and acyclic; reverse/recursive edge rejects | T1–T3 |
| `VCASE-HND` | mapping absent/open hold, deterministic no-emission, semantic replay, unsafe/category loss, backflow, Taxlane/release claims | current output is no pack; held proof only; backflow/authority/release attempts reject | T2–T3 |
| `VCASE-GEN-DOC` | deterministic derivative generation, no hand edit/reverse edge, documentation/trace truth, false-claim scan | derivatives bind accepted inputs; product never depends on generated/docs; planned never appears executed | T1–T3 |

## 8. Exact controlled-source forward coverage

Each atomic identity in an exact source set maps to exactly one primary suite
below. Cross-suite cases may strengthen closure but do not change this primary
partition.

| Exact source set | Count | Primary suite | Required cross-closure |
|---|---:|---|---|
| `REQ-ALL` | 67 | `VS-REQ-001` | relevant `VCASE-*`, WP ledger, validation scenario |
| `SPEC-FUNCTIONAL-ALL` | 34 | `VS-SPEC-F-001` | exact parent REQ, interface/decision cases |
| `SPEC-NF-ALL` | 12 | `VS-SPEC-NF-001` | posture, privacy/rights, deterministic/resource/evidence cases |
| `HOLD-ALL` | 15 | `VS-HOLD-001` | section 10 blocker/proof-input case; no closure inferred |
| `DES-ALL` | 18 | `VS-DES-001` | design case, invariant and interface observation |
| `IF-ALL` | 13 | `VS-IF-001` | positive/negative/round-trip/compatibility/unauthorized-consumer matrix |
| `PKG-ALL` | 10 | `VS-PKG-001` | exact 48-pair package-touch transpose, dependency direction and isolation |
| `CR-ALL` | 40 | `VS-CR-001` | `CR-EVID-001`–`010`, exact WP allocation, applicable L0/L1/L2 |
| **Atomic total** | **209** | **209 mapped; zero orphan** | |

## 9. Exact verification-suite reverse transpose

| Suite | Exact source set | Atomic count |
|---|---|---:|
| `VS-REQ-001` | `REQ-ALL` | 67 |
| `VS-SPEC-F-001` | `SPEC-FUNCTIONAL-ALL` | 34 |
| `VS-SPEC-NF-001` | `SPEC-NF-ALL` | 12 |
| `VS-HOLD-001` | `HOLD-ALL` | 15 |
| `VS-DES-001` | `DES-ALL` | 18 |
| `VS-IF-001` | `IF-ALL` | 13 |
| `VS-PKG-001` | `PKG-ALL` | 10 |
| `VS-CR-001` | `CR-ALL` | 40 |

Sections 8 and 9 are authoritative exact transposes: 209 atomic forward pairs,
209 atomic reverse pairs, zero forward-only pairs, and zero reverse-only pairs.

## 10. Exact open-hold verification register

| Held pair | Required blocker/proof verification | Current result |
|---|---|---|
| `SPEC-UNK-PRIV-001` / `TBD-PRIV-001` | privacy/composition, safe failure, HND/TEST proof input | `pending; open; absent` |
| `SPEC-UNK-SRV-001` / `TBD-SRV-001` | separate service measures/floors and degraded path | `pending; open; absent` |
| `SPEC-UNK-DIS-001` / `TBD-DIS-001` | disability evidence, accommodation, continuity, appeal | `pending; open; absent` |
| `SPEC-UNK-EMP-001` / `TBD-EMP-001` | aggregate incidence, burden and no linkage | `pending; open; absent` |
| `SPEC-UNK-PAY-001` / `TBD-PAY-001` | error taxonomy, due process, realization bridge | `pending; open; absent` |
| `SPEC-UNK-OPS-001` / `TBD-OPS-001` | capacity, staffing, surge, restoration, delivery | `pending; open; absent` |
| `SPEC-UNK-DST-001` / `TBD-DST-001` | cohort/distribution/tail and separated incidence | `pending; open; absent` |
| `SPEC-UNK-ADQ-001` / `TBD-ADQ-001` | six facet definitions/procedures/null/N/A | `pending; open; absent` |
| `SPEC-UNK-SCN-001` / `TBD-SCN-001` | horizons, uncertainty, downside, probability/N/A | `pending; open; absent` |
| `SPEC-UNK-SRC-001` / `TBD-SRC-001` | accepted baseline corpus, vintages, reconciliation | `pending; open; absent` |
| `SPEC-UNK-CND-001` / `TBD-CND-001` | candidate applicability and valid-null completeness | `pending; open; absent` |
| `SPEC-UNK-ADP-001` / `TBD-ADP-001` | comparator/pathway meaning and non-additivity | `pending; open; absent` |
| `SPEC-UNK-OBS-001` / `TBD-OBS-001` | observation cadence, reopen and successor rules | `pending; open; absent` |
| `SPEC-UNK-HND-001` / `TBD-HND-001` | mapping absent/no-emission proof; future mapping remains deferred | `pending; open; absent` |
| `SPEC-UNK-ACC-001` / `TBD-ACC-001` | accounting schemas, dimensions, identities, residuals | `pending; open; absent` |

Domain holds remain conjunctive blockers for the exact producer/downstream WPs
in `WORK_PACKAGES.md`. They may be consumed only as explicitly allocated
fail-closed/no-emission proof inputs by TST/HND/INT and producer sidecars. A
passing proof about an open hold does not close it or supply favorable meaning.

## 11. Exact per-WP evidence ledger

| WP | Evidence ID | Required minimum | Current result |
|---|---|---|---|
| `WP-VV-001` | `EVID-WP-VV-001` | T0 baseline, 209/18/15 coverage transposes, contradiction and independent-review record | `complete; accepted planning evidence` |
| `WP-WS-001` | `EVID-WP-WS-001` | accepted representation/toolchain/commands; empty membership and fixed-edge/no-semantics proof | `complete; accepted at 42e294617ef235db89e574dccf48200992842ca9` |
| `WP-CUST-001` | `EVID-WP-CUST-001` | CUST contract, source/privacy/XREL and producer-owned REV/TST cases | `pending; absent` |
| `WP-SCN-001` | `EVID-WP-SCN-001` | scenario/replay/successor cases and sidecar | `pending; absent` |
| `WP-ADQ-001` | `EVID-WP-ADQ-001` | six-facet property/adversarial cases and sidecar | `pending; absent` |
| `WP-SRV-001` | `EVID-WP-SRV-001` | separate retirement/disability/degraded cases and sidecar | `pending; absent` |
| `WP-EMP-001` | `EVID-WP-EMP-001` | aggregate incidence/privacy/burden cases and sidecar | `pending; absent` |
| `WP-PAY-001` | `EVID-WP-PAY-001` | payment taxonomy/due-process/realization cases and sidecar | `pending; absent` |
| `WP-ACC-001` | `EVID-WP-ACC-001` | accounting identities/residual/successor cases and sidecar | `pending; absent` |
| `WP-CND-001` | `EVID-WP-CND-001` | alternative completeness/valid-null cases and sidecar | `pending; absent` |
| `WP-ADP-001` | `EVID-WP-ADP-001` | pathway/comparator/lifecycle/successor cases and sidecar | `pending; absent` |
| `WP-DEL-001` | `EVID-WP-DEL-001` | delivery/rollback/realization/floor cases and sidecar | `pending; absent` |
| `WP-REV-001` | `EVID-WP-REV-001` | independent bootstrap state/digest/conflict/dissent proof; no producer pass | `pending; absent` |
| `WP-HND-001` | `EVID-WP-HND-001` | open-hold/no-emission, TERM/backflow/authority proof and sidecar | `pending; absent` |
| `WP-TST-001` | `EVID-WP-TST-001` | isolated safe-corpus harness bootstrap and all L2 slot bindings; no producer evidence | `pending; absent` |
| `WP-GEN-001` | `EVID-WP-GEN-001` | deterministic regeneration, provenance, no-hand-edit/reverse-edge proof | `pending; absent` |
| `WP-DOC-001` | `EVID-WP-DOC-001` | exact trace, planned/executed truth and no-authority false-claim audit | `pending; absent` |
| `WP-INT-001` | `EVID-WP-INT-001` | final L2 source spine, 13 IFs, 20 invariants, 15 holds, DAG, support isolation, HND no emission | `pending; absent` |

The ledger is an exact 18-WP partition. Accepted results exist for
`WP-VV-001` planning and `WP-WS-001`; every later-WP result is absent.

## 12. Bootstrap sufficiency and later WP acceptance

After this plan and `VALIDATION.md` independently reach fixed points, they are
planning inputs sufficient to author and review the first bounded acceptance
decisions; they do not themselves accept a WP.

1. `WP-WS-001` may be considered first only after an exact accepted WP binds
   representation, toolchain/dependency decisions, all command slots it uses,
   finite resource bounds, rollback, and `EVID-WP-WS-001`. Its surface must
   remain an empty coordination scaffold with zero semantic content.
2. `WP-REV-001` and `WP-TST-001` may be considered after accepted WS only.
   Their accepted WPs must bind review/harness schemas, isolation, safe fixture
   custody, expected bootstrap cases, commands, and their exact ledgers. They
   require no completed CUST/product output and may claim no producer pass.
3. The 15 domain holds remain open proof inputs or blockers according to the
   fixed work-package allocation. They do not block verifying that empty
   WS/REV/TST scaffolds contain no semantics, but they block favorable domain
   behavior and every exact producer/downstream entry allocated to them.
4. ANCHOR CUST (`WP-CUST-001`) and every later producer must close its
   applicable blockers and exit atomically with its own digest-bound REV/TST
   sidecar evidence. Bootstrap evidence can never substitute for that producer
   closure.

## 13. Gate and current disposition

This plan is eligible for independent planning review only. A future evidence
row may pass only when its exact expected result is observed at the accepted
digests and all required independent lanes concur with no unresolved critical
or major finding. Failure, absence, stale evidence, digest mismatch, unsafe
fixture, contradictory trace, or missing owner holds the WP.

Current disposition: `WP-VV-001` planning and `WP-WS-001` evidence are
complete and accepted. Commands and evidence for every later WP remain
unbound/absent until separately accepted. All 15 holds are open;
`WP-REV-001` and `WP-TST-001` are acceptance-ready, while the other 14 later
WPs remain unaccepted and entry-blocked. No product implementation,
Taxlane admission, policy, benefit, eligibility, allocation, rate, official
use, external action, or release is authorized.
