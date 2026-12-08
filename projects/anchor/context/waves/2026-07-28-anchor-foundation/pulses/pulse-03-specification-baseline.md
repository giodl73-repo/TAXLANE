# Pulse 03 — specification baseline fixed point

Date: 2026-07-28
Assignment: `ASG-ANCHOR-SPECIFICATION-001`
Writer lease: exclusive specification-baseline author
Requirements input SHA-256:
`e7a603024cc7be77a9ffc69b31005d2f639b76b369b31d76cc6f17cb03e102ec`
Remediation assignment: `ASG-ANCHOR-SPECIFICATION-REMEDIATION-001`
Remediation input specification SHA-256:
`d11956d3ed23281aaf605d107e7dda75e67a480c9513f313832e67395aa891b2`
Settlement assignment: `ASG-ANCHOR-SPECIFICATION-SETTLE-001`
Settlement input specification SHA-256:
`33806e1ed30dc4fd7b4d8bf4c2120892d49e0b171b1600ec7efc1b1a3e556929`

## Objective

Bridge the 67 settled requirements to review-ready controlled logical behavior
and planned verification without choosing any of the 15 TBD-controlled values
or opening architecture, packages, implementation, Taxlane action, or release.

## Inputs read

- ANCHOR `AGENTS.md`, `README.md`, `PRODUCT_PLAN.md`, and `CLAUDE.md`
- `.roles/ROLE.md` and every parliament, stakeholder, editorial, assurance,
  and methodology-panel role file
- fixed-point `MISSION.md`, `CONOPS.md`, and digest-verified `REQUIREMENTS.md`
- VTRACE specification-baseline and spec-model templates plus specification,
  staged-execution, trace, contract-boundary, gate, and review guidance

## Output summary

- Created `docs/vtrace/SPECIFICATION_BASELINE.md` as a mixed, review-ready,
  not-settled author baseline.
- Defined 34 stable controlled `SPEC-*` items and 12 nonfunctional constraints.
- Mapped all 67 requirements explicitly; no requirement is called accepted or
  verified.
- Inherited all 15 TBDs as one-to-one `SPEC-UNK-*` controls and marked directly
  dependent specs held.
- Defined 13 logical versioned contracts for custody, privacy, cross-release
  review, scenarios/projections, six adequacy facets, trust/account
  reconciliation, service/appeals, employer/incidence, payment integrity,
  adaptive pathways, delivery/realization, review/convergence, and held
  LaneEvidencePack behavior.
- Assigned all 34 controlled specs and all 12 nonfunctional constraints planned
  `VER-*` coverage and expected results; no executed evidence is claimed.
- Deferred all physical crate, package, module, language, persistence, command,
  deployment, encoding, and implementation-API choices.

## Bounded remediation dispositions

| Grouped finding | Disposition |
|---|---|
| SPEC-ADP-003 inherited holds | remediated reciprocally: `SPEC-UNK-CND-001` and `SPEC-UNK-OPS-001` now hold SPEC-ADP-003 alongside the preserved SCN, ACC, SRV, and OBS controls; neither TBD was solved |
| Logical contract semantic ownership | remediated: IF-ACC requires actuarial concurrence; IF-SRV requires Payment Integrity concurrence; IF-PAY requires Fiscal/Economics concurrence; IF-ADP assigns applicable Actuary/Scope, Role Review, Maintainer, and Fiscal/Economics concurrence without removing accountable owners |
| SPEC-NF-001 determinism | remediated: deterministic semantic identity and logical ordering are encoding-independent; byte determinism remains deferred to a later accepted interface encoding |

Assurance advisory: future IF-SRV verification uses distinct retirement and
disability fixtures. Held-versus-rejected behavior remains controlled by the
accepted TBD procedures; no procedure or interface value was selected.

## Unknown and held posture

All 15 TBDs remain open, owned, and promotion-gating. Unknown thresholds,
measures, methods, sources, taxonomies, cadences, schemas, and interface fields
remain unknown—not zero, defaults, estimates, or implied choices. Exact held
LaneEvidencePack fields remain unresolved, so no pack is authorized for
emission. Taxlane admission, combination, allocation, rebalance, and rates
remain external.

## Author validation plan

1. Recheck the pinned requirements digest.
2. Check unique `SPEC-*`, `SPEC-NF-*`, `SPEC-UNK-*`, `IF-*`, and planned
   `VER-*` identifiers.
3. Compare the 67 source requirement IDs with requirement-to-spec coverage.
4. Compare the 15 source TBD IDs with the one-to-one unknown register.
5. Confirm every controlled spec has a planned verification and expected result.
6. Confirm all 13 contracts name owner, compatibility, missing/stale behavior,
   change trigger, and planned evidence.
7. Inspect for physical architecture or implementation leakage, complete role
   files, and trailing whitespace.

## Scope and authority posture

Public aggregate and safe synthetic research behavior only. No person records,
individual inference/advice/decision, legal or actuarial authority, official
score, policy or benefit choice, Taxlane action, architecture, package/work
planning, implementation, or public release is authorized.

## Fixed-point review record

| Review stage | Decision | Result |
|---|---|---|
| Initial author baseline | review-ready | 67 requirements, 34 controlled specs, 15 open unknowns, 13 contracts, 12 nonfunctional constraints, and planned verification. |
| Independent substance review | finding | Three grouped major findings: adaptive-pathway hold inheritance, shared-contract semantic concurrence, and encoding-dependent determinism. |
| Independent assurance review | pass_with_risk | Safety, rights, fixture-separation, TBD-procedure, and authority boundaries passed with an advisory retained. |
| Bounded remediation | remediated | Reciprocal CND/OPS holds, cross-role concurrence, and encoding-independent semantic determinism were recorded without selecting a TBD value. |
| Independent cross-convergence review | pass_with_risk | Counts, coverage, holds, contracts, determinism, evidence posture, and no-authority boundaries passed. |

Current specification findings: **zero critical; zero major; zero minor**.

## Decision

Specification status: **pass_with_risk; fixed point reached**.

All 15 `SPEC-UNK-*` / `TBD-*` controls remain open, owned, and
promotion-gating. Verification is planned and not executed; no evidence is
claimed.

Next eligible stage: `ARCHITECTURE`, only under a new assignment. No corpus,
interface encoding, architecture, design, work package, implementation,
Taxlane admission/action, policy, allocation, rate, official-use, or release
authority is conferred.
