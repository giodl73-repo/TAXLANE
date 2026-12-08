# ANCHOR Implementation Plan

## 1. Status and authority

Status: `active; WP-WS-001 complete; WP-REV-001 and WP-TST-001 acceptance-ready`.

This plan converts the fixed ANCHOR mission-through-code-rigor chain into
bounded future Rust work. It authorizes no implementation, dependency,
workspace, parser, data acquisition, person record, policy choice, fiscal
rate, allocation, Taxlane mutation, release, or public claim. The companion
`WORK_PACKAGES.md` is an allocation and entry-gate record, not an accepted work
package.

Implementation remains blocked until both `VERIFICATION.md` and
`VALIDATION.md` have accepted fixed points, the applicable held unknowns are
closed by their named owners, an exact work package is independently accepted,
and its representation, toolchain, resource bounds, fixtures, and commands are
fixed. Only the planning documents and pulse for this assignment may reach a
fixed point now.

### Bounded semantic demonstration overlay

The repository owner separately authorized `WP-SEM-001` through `WP-SEM-012`
as bounded semantic demonstrations. SEM-003 and SEM-011 admit exact official
public aggregate records; other analytic fixtures remain safe-synthetic. They
add executable product meaning but
do not close a held unknown, satisfy a canonical producer WP, change the
source-spine DAG, or authorize public-data, fiscal, policy, Taxlane, or release
work. The held SEM-012 candidate cannot emit or self-admit. The canonical
statuses and ordering below therefore remain unchanged.

## 2. Frozen baseline

| Input | SHA-256 |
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

Controlled inventory: 67 requirements, 61 specification identities (34
functional, 12 nonfunctional, and 15 held `SPEC-UNK` identities), 18 design
decisions, 13 interfaces, 10 packages, 20 invariants, and 40 code-rigor
constraints. This plan changes none of them.

## 3. Exact work-package aliases

The aliases below are exact and may be expanded mechanically.

- `WP-DOMAIN` = `{WP-SCN-001, WP-ADQ-001, WP-SRV-001, WP-EMP-001,
  WP-PAY-001}`.
- `WP-PATH` = `{WP-CND-001, WP-ADP-001, WP-DEL-001}`.
- `WP-CURRENT-PRODUCT` = `{WP-CUST-001}` + `WP-DOMAIN` + `{WP-ACC-001}` +
  `WP-PATH` + `{WP-REV-001, WP-HND-001}`. It contains exactly 12 current
  product WPs and excludes every future emission candidate.
- `WP-CURRENT-SEMANTIC` = `WP-CURRENT-PRODUCT` minus
  `{WP-REV-001, WP-HND-001}`, exactly 10 semantic producer WPs.
- `WP-SIDECAR-PRODUCERS` = `WP-CURRENT-SEMANTIC` + `{WP-HND-001}`,
  exactly 11 WPs. Each owns its exact `PKG-REV-001` and `PKG-TST-001`
  delta; the REV/TST bootstrap WPs do not own producer deltas.
- `WP-SUPPORT` = `{WP-WS-001, WP-DOC-001, WP-TST-001, WP-GEN-001}`.
- `WP-IMPLEMENTATION` = `WP-CURRENT-PRODUCT` + `WP-SUPPORT` +
  `{WP-INT-001}`, exactly 17 WPs.
- `WP-ALL` = `{WP-VV-001}` + `WP-IMPLEMENTATION`.

Within `WP-IMPLEMENTATION`, `WP-WS-001` is complete, `WP-REV-001` and
`WP-TST-001` are acceptance-ready, and the remaining semantic/support WPs are
`proposed; entry_blocked`. `WP-VV-001` planning is complete.

## 4. Implementation strategy and smallest coherent slices

| WP | Boundary | Coherent result | Current disposition |
|---|---|---|---|
| `WP-VV-001` | VTRACE closeout | Accepted verification and validation plans, command registry, evidence identities, and entry decisions | `complete`; planning fixed point |
| `WP-WS-001` | `PKG-WS-001` | Empty policy-bearing Rust workspace skeleton with no product semantics | `complete`; accepted exit |
| `WP-CUST-001` | `PKG-CUST-001` | Public-aggregate admission, immutable provenance, privacy gate, and dormant XREL behavior | `block` |
| `WP-SCN-001` | scenario slice of `PKG-DOM-001` | Versioned scenario envelope and successor-only reconciliation input | `block` |
| `WP-ADQ-001` | adequacy slice of `PKG-DOM-001` | Six independent adequacy facets with explicit null/N/A/hold behavior | `block` |
| `WP-SRV-001` | service slice of `PKG-DOM-001` | Separate retirement/disability paths, rights, waits, handoffs, and degraded restoration | `block` |
| `WP-EMP-001` | employer slice of `PKG-DOM-001` | Aggregate employer/labor incidence without person linkage | `block` |
| `WP-PAY-001` | payment slice of `PKG-DOM-001` | Distinct integrity states and gross-to-realization bridge | `block` |
| `WP-ACC-001` | `PKG-ACC-001` | Immutable accounting identities, ledgers, horizons, residuals, depletion, and exhaustion | `block` |
| `WP-CND-001` | candidate slice of `PKG-PATH-001` | Complete candidate/valid-null assembly without policy authority | `block` |
| `WP-ADP-001` | adaptation slice of `PKG-PATH-001` | Bounded alternatives, comparators, observations, and lifecycle custody | `block` |
| `WP-DEL-001` | delivery slice of `PKG-PATH-001` | Delivery readiness, stop/rollback, realization, and successor request | `block` |
| `WP-REV-001` | `PKG-REV-001` + membership integration | Non-mutating digest-bound review, dissent, convergence, and evidence state | `acceptance-ready` |
| `WP-HND-001` | `PKG-HND-001` | Held/no-emission proof only; the open HND hold is an input to the proof, not a blocker to proving no emission | `block` |
| `WP-TST-001` | `PKG-TST-001` + membership integration | Independent fixture and proof harness with no product dependency edge | `acceptance-ready` |
| `WP-GEN-001` | `PKG-GEN-001` | Reproducible derivative output custody with no reverse dependency | `block` |
| `WP-DOC-001` | `PKG-DOC-001` | Contract/trace documentation synchronized to accepted semantics | `block` |
| `WP-INT-001` | fixed cross-package graph | Final post-GEN/DOC source spine, support-isolation, documentation-trace, and forbidden-edge proof | `block` |

This split keeps the ten fixed package boundaries unchanged. Multiple WPs in a
single physical package are sequential semantic slices, not new crates or
dependency edges. The exact forward/reverse package-touch transpose contains
55 pairs: the first WP that creates each Rust package also touches
`PKG-WS-001` solely to add that member; every `WP-SIDECAR-PRODUCERS` member
touches its primary package plus `PKG-REV-001` and `PKG-TST-001`; and final INT
touches all ten packages. Workspace integration owns no semantics or runtime
edge and remains in the same accepted WP as the new member it registers.

## 5. Integration order and dependency plan

The only permitted order is:

1. Complete `WP-VV-001`; no implementation starts before its two fixed points.
2. Accept and complete `WP-WS-001`.
3. Accept and complete the pure-scaffolding `WP-REV-001` and `WP-TST-001`
   bootstraps. Their only predecessor is `WP-WS-001`; they require no CUST or
   product output and contain no producer evidence.
4. Complete `WP-CUST-001`, including its newly produced digest-bound REV/TST
   sidecar delta against the already present scaffolding.
5. Complete `WP-SCN-001`.
6. Complete `WP-ADQ-001`, `WP-SRV-001`, and `WP-EMP-001`; these may be
   independently scheduled after their exact gates, never merged as one WP.
7. Complete `WP-PAY-001` after the service slice.
8. Complete `WP-ACC-001` after scenario, employer, and payment outputs exist.
9. Complete `WP-CND-001` after adequacy, service, employer, payment, and
   accounting outputs exist.
10. Complete `WP-ADP-001` after all fixed upstream inputs and candidate output.
11. Complete `WP-DEL-001` after adaptation output.
12. Complete `WP-HND-001` as a no-emission proof while `TBD-HND-001` remains
    open. `FUT-HND-EMIT-001` is only a deferred change-control candidate: it
    cannot produce code and would require all holds/mapping prerequisites plus
    a newly authored and independently accepted future WP before emission work.
13. Complete derivative `WP-GEN-001` and `WP-DOC-001` from the accepted
    producer digests.
14. Complete `WP-INT-001` last with the exact direct predecessor set
    `WP-CURRENT-PRODUCT` + `WP-SUPPORT` (16 WPs), excluding
    `FUT-HND-EMIT-001`, so its source-spine,
    forbidden-edge, generated-isolation, documentation-trace, hold-transpose,
    and no-emission evidence binds the final complete digest set rather than a
    stale pre-derivative state.

`WP-REV-001` and `WP-TST-001` bootstrap only their independent control
substrates. Every producer WP owns and must close its own exact REV/TST sidecar
delta: contract cases, safe fixtures, expected result, review record, dissent,
evidence identity, and producer/output digest. A producer cannot exit on a
bootstrap-only pass, and later producers cannot mutate an earlier producer's
sidecar evidence. The invocation rank
remains `(v,x,0)` for a product step and `(v,x,1)` for review. ACC-to-SCN and
DEL-to-ADP feedback may create only a new `INV-(k+1)@(v+1)` at source stage;
there is no same-invocation cycle, retry, or back edge.

## 6. End-to-end source spine and fixtures

The planned source spine is:

`identified public aggregate or marked synthetic fixture -> CUST admission ->
exact privacy context -> SCN -> {ADQ, SRV, EMP} -> PAY -> ACC -> CND -> ADP ->
DEL -> non-mutating REV sidecars -> HND held/no emission`.

Fixtures are limited to identified public aggregates and clearly marked
synthetic records that cannot reconstruct real people. Every fixture has an
immutable source/version identity, custody metadata, expected posture, reason,
digest, and supersession behavior. Negative fixtures cover missing, malformed,
stale, incompatible, unauthorized, unsafe-composition, rights-floor,
arithmetic, graph, authority, and held-unknown cases. Golden files are
derivative evidence only and never product truth. No production data,
individual earnings/claims/medical/employee record, quasi-identifier, official
score, enacted-policy assumption, rate instruction, or release fixture is
permitted.

## 7. Verification levels and command posture

The accepted empty Cargo workspace and pinned toolchain exist. No product
package or test target exists yet. Concrete commands are bound only for the
completed `WP-WS-001`; every later WP must separately bind its command slots:

| Level | Required command identities | Planned purpose | Present disposition |
|---|---|---|---|
| L0 | `CMD-L0-FORMAT`, `CMD-L0-CHECK`, `CMD-L0-FOCUSED-TEST` | Changed-package formatting, compilation, and focused positive/negative tests | `WP-WS-001` bindings complete; each later WP must bind its exact applicable commands before entry |
| L1 | `CMD-L1-WORKSPACE-CHECK`, `CMD-L1-LINT`, `CMD-L1-TEST`, `CMD-L1-DOC`, `CMD-L1-STATIC`, `CMD-L1-SUPPLY-CHAIN` | Whole-workspace compiler, lint, test, docs, static, dependency/feature/license/advisory evidence | `WP-WS-001` bindings complete; each later WP must bind its exact applicable commands before entry |
| L2 | `CMD-L2-SOURCE-SPINE`, `CMD-L2-CONTRACT-MATRIX`, `CMD-L2-PROPERTY`, `CMD-L2-MODEL`, `CMD-L2-ADVERSARIAL`, `CMD-L2-HOLD-CLOSURE`, `CMD-L2-NO-EMISSION` | Integration, all-interface contracts, invariants, finite state/DAG, attacks, exact hold transpose, and HND no-emission | `WP-WS-001` bindings complete; each later WP must bind its exact applicable commands before entry |

At the historical `WP-VV-001` exit, product L0/L1/L2 execution was `N/A`:
it was document-only planning and no accepted workspace or executable target
then existed. Its exit
instead requires exact digest checks, the 209-identity orphan/transpose check,
planning-contradiction review, and independent fixed-point review. Those are
planning checks, not substitutes for later L0/L1/L2 product evidence.

The completed planning fixed point requires each separately accepted WP to
replace every applicable symbolic identity with an exact command,
tool/version, input scope, expected exit code, evidence path, and artifact
digest. A future WP cannot enter with an unavailable or placeholder command.
Its evidence remains `planned/absent` until that command actually runs against
its accepted implementation commit.

## 8. Assurance lanes

Privacy & Identity Minimization and Human Outcomes & Rights are independent,
non-compensating lanes. Privacy concurrence is required for custody, source,
cross-release, employer, generated-output, and handoff surfaces and for any
change affecting composition or retained failure metadata. Rights concurrence
is required for adequacy, retirement/disability service, payment, candidate,
adaptation, delivery, and handoff surfaces and for any floor or burden change.
Both are required where their scopes intersect. A fail, stale review, digest
mismatch, unresolved critical/major finding, or missing lane holds promotion.
Review records are non-mutating and no author self-approves.

## 9. Branch, worktree, change, and rollback discipline

- Create one clean child-repository worktree and one branch only after an exact
  WP is accepted. Planned branch form: `codex/<wp-id-lower>-<slug>`.
- A commit contains one WP's product/support change, its tests, and its
  digest-bound evidence. Never mix WPs or TRACKER pointer changes.
- Child-repository commit and push precede a separate TRACKER submodule-pointer
  change. No public release follows from either action.
- Any changed requirement, specification, hold, decision, interface, package,
  invariant, CR, owner, consumer, command, fixture contract, or resource bound
  invalidates affected evidence and reopens upstream planning before code.
- Roll back by a reviewed revert of the exact WP commit and retain the failed
  evidence and successor record. Do not rewrite history or delete evidence.
- Integration accepts only topologically eligible commits whose predecessor
  digests and required assurance concurrences match the WP record.

## 10. Common WP entry and exit gates

Every implementation WP has all of these entry criteria:

1. accepted, digest-bound `VERIFICATION.md` and `VALIDATION.md` fixed points;
2. an independently accepted exact WP revision and predecessor digests;
3. every directly or transitively applicable hold closed by its fixed owner,
   except that `WP-HND-001` and its exact test/review delta take open holds as
   inputs to prove no emission; `FUT-HND-EMIT-001` is not a WP, remains
   deferred, and cannot inherit the no-emission proof as emission authority;
4. exact representation/schema, toolchain/dependencies, finite resource bounds,
   commands, fixtures, expected results, evidence paths, and rollback fixed;
5. required semantic-owner and assurance-lane concurrences current and bound to
   the same input digest; and
6. clean isolated worktree/branch with no unrelated or TRACKER pointer change.

Every implementation WP exits only when its exact scope is implemented, L0 and
required L1/L2 commands pass, all evidence is present and digest-bound, both
applicable assurance lanes concur, independent review has no unresolved
major/critical finding, trace transposes are zero-orphan, rollback is proven,
and the product posture remains within ANCHOR's aggregate research authority.

`WP-WS-001` has satisfied its exact entry and exit criteria. `WP-REV-001` and
`WP-TST-001` may now seek separate exact acceptance; every semantic producer
remains blocked. The source-to-WP allocation and exact per-WP criteria are in
`WORK_PACKAGES.md`.

## 11. Readiness conclusion

The implementation decomposition contains exactly 18 WPs: completed planning
and WS baselines, two acceptance-ready bootstrap WPs, and 14 blocked later
implementation/support WPs. `FUT-HND-EMIT-001` is a non-WP deferred-change
control and is excluded from every current-WP alias, predecessor set, and
readiness count. Semantic product readiness remains deliberately `blocked`:
REV/TST bootstrap evidence and the 15 held pairs add exact semantic blocks.
There are no accepted waivers. HND emits
nothing; XREL carries no flow; Taxlane remains external; and ANCHOR gains no
policy, person, rate, allocation, release, or official-scoring authority.
