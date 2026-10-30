# LIFELINE

Source access: this repository is private; GitHub source/archive/research links
require authorized access. The [public WASM demo](https://giodl73-repo.github.io/LIFELINE/)
and its site-local downloads need no account. Owner, portable subset and review
triggers: [access record](context/waves/2026-10-29-private-source-access/README.md).

Try the [official SNAP comparison](https://giodl73-repo.github.io/LIFELINE/#snap-source):
compare frozen FY2024/FY2025 national monthly participation/benefits and annual
nominal costs in either direction or against the same year. Shared Rust keeps
source rounding residuals, revision labels, distinct cost categories and unknown
eligibility/take-up/adequacy visible. Original PDF, SHA-256 and verified derived
rows ship with Pages. Run `python tools/snap_source.py` after installing the
hash-pinned build-only `tools/requirements-source.txt`. No eligibility or benefit
decision, savings, recommendation or fiscal admission follows.

Try the [live household resource explorer](https://giodl73-repo.github.io/LIFELINE/):
edit synthetic aggregate earnings/benefit rows, inspect
resource cliffs, retain separate rights/access measures and download results.
Retry a failed download or engine without reloading or replacing the current
draft, including empty input. Reset Cedar remains a separate explicit reset.
Draft rows can still be edited/downloaded while the engine is unavailable; SNAP
restart independently retains selected years. Drafts are not stored on reload.
See its [build commands and validation evidence](docs/browser-explorer.md); publication status is recorded
in the [browser wave](context/waves/2026-10-23-browser-path/README.md).

**Income Security 2.0 — show where earning more can leave a household with
less, without calling lost benefits savings.**

> A support system has not preserved stability if earnings rise while household
> resources fall—or if people lose access before support arrives.

LIFELINE turns that principle into executable, aggregate research. Its Rust CLI
follows earnings, benefits, access, rights, delivery, and accounting as separate
claims; repo-local review roles then test whether the evidence is strong enough
to advance. The result is an AI-first workflow in which repeated review becomes
replayable product behavior, not a one-time memo.

## Principle: measure continuity before claiming efficiency

A smaller caseload, lower benefit total, or administrative offset is not
automatically an improvement. LIFELINE keeps household resources, take-up,
notice, appeal, adequacy, delivery burden, and public accounting visible at the
same time. Missing evidence holds a finding instead of being filled with an
assumption.

This matters because an apparently efficient change can transfer cost and
workload to households while making the public ledger look better.

## Start here

Run the fictional Cedar path to see the core screen:

```powershell
cargo run --quiet -- analyze fixtures/cedar-benefit-path.tsv
```

The path raises earnings from $20,000 to $30,000 while benefits fall from
$18,000 to $6,000. Net resources therefore fall from $38,000 to $36,000:

```text
earnings       $20,000 -> $30,000
benefits       $18,000 ->  $6,000
net resources  $38,000 -> $36,000   cliff: -$2,000
```

The fixture is deliberately synthetic. It proves that a resource cliff can be
detected; it does not determine eligibility, recommend a benefit, or book the
reduction as savings.

Next, inspect the machine-readable held handoff:

```powershell
cargo run --quiet -- held-pack fixtures/cedar-benefit-path.tsv
```

For the full executable sequence, see the
[semantic-program guide](docs/program/SEMANTIC_PROGRAM.md).

## How the evidence gate works

1. **Replay the path.** Compute aggregate resources or service realization at
   each step.
2. **Keep unlike claims separate.** Participation is not take-up; an offset is
   not delivery efficiency; lost benefits are not public savings.
3. **Test independent floors.** Access, adequacy, notice, appeal, incidence,
   delivery capacity, and source freshness can each hold promotion.
4. **Preserve the gaps.** LIFELINE emits a held Taxlane ISF evidence pack with
   admission, allocation, savings, and rate authority still false.

## Evidence you can replay

| Surface | Concrete evidence | What it does not establish |
|---|---|---|
| Cedar continuity screen | One synthetic $2,000 annual resource cliff | Eligibility, adequacy, or policy effect |
| USDA SNAP scale | FY2025 average monthly participation of 42.382M and total cost of $102.590B | Take-up, performance, or savings |
| California candidate envelope | $86.8M gross administration, -$78.6M caseload-related offset, and $8.2M net administration cost | Efficiency or an observed outcome |
| Current access baseline | May 2026 operations, February 2026 error measures, aggregate hearings, and stale churn data | A postimplementation H.R. 1 effect |
| Synthetic semantic program | Scenarios, realization, accounting, alternatives, incidence, delivery, adaptation, and a held handoff | Candidate selection or public authority |

The official SNAP fixture is a compact derivation of the FNS national annual
summary with its capture checksum. Its FY2025 participation was 673,000
(1.61%) above FY2024; total program costs rose 2.50%, with benefits representing
93.36% of the total. Those are scale and movement facts only.

## California implementation stress test

California's official H.R. 1 CalFresh estimates make the accounting stakes
concrete. The proposal pairs $86.8 million of gross administration work with a
-$78.6 million caseload-related administration offset, producing an $8.2
million two-year net administration cost. The same record estimates 302,300
affected people and $758 million in lost benefits in FY2026-27.

LIFELINE shows all of those quantities together. It never relabels the
administrative offset or household benefit loss as efficiency.

California began expanded work and community-engagement rules on June 1, 2026,
but the checked operational workbook still ended core household, person,
application, and timeliness data in May; quality measures ended in February.
The executable readiness check consequently reports zero postimplementation
operations rows, zero candidate-coded rows, and zero complete recertification
cycles. A refreshed file or later payment aggregate cannot substitute for
outcome evidence.

Run the candidate and observation surfaces directly:

```powershell
cargo run --quiet -- candidate-baseline fixtures/official/california-hr1-abawd-administration-2025-2027.tsv
cargo run --quiet -- observation-readiness fixtures/official/calfresh-postimplementation-observation-readiness-2026-07-31.tsv
```

## What the complete program demonstrates

The aggregate semantic program contains fifteen executable features. A
synthetic stress path moves access from 88.91% to 78.00%, then recovers to
90.00% without rewriting either predecessor. An illustrative 100,000-
application chain reaches 68,000 benefit receipts and 54,000 renewals, keeping
each handoff loss distinct from savings.

Accounting makes $86.8M of gross administration, a -$78.6M caseload offset, and
$12.0M of synthetic transition work visible as $20.2M of net public pressure.
Three alternatives expose different access, rights, and cost results; two pass
the declared synthetic screen, but LIFELINE selects neither. Missing county
capacity keeps delivery held, and a declared access trigger creates immutable
successor version 2 rather than rewriting history.

The definition-matched 95% comparison is illustrative—not an official peer or
policy target. Replacing it with a custodied public comparator remains evidence
work.

## What this enables

- Find benefit cliffs and service drop-offs without merging unlike measures.
- Replay official quantities while preserving their source and meaning.
- Make administrative burden, rights failures, transition costs, and
  distribution visible before promotion.
- Hand bounded evidence to a fiscal system without transferring domain
  authority or manufacturing savings.
- State exactly what new observation would reopen a held finding.

## Validate

```powershell
cargo fmt --check
cargo test --all-targets
cargo test --workspace --all-targets
cargo run --quiet -- analyze fixtures/cedar-benefit-path.tsv
cargo run --quiet -- official-baseline fixtures/official/usda-fns-snap-2024-2025.tsv
cargo run --quiet -- observation-readiness fixtures/official/calfresh-postimplementation-observation-readiness-2026-07-31.tsv
cargo run --quiet -- program-held-pack fixtures/synthetic/calfresh-semantic-program.tsv
```

## Sources

- [HHS 2026 Poverty Guidelines](https://aspe.hhs.gov/topics/poverty-economic-mobility/poverty-guidelines)
- [LAO CalFresh County Administration](https://lao.ca.gov/Publications/Report/5149)
- [LAO Food Assistance](https://lao.ca.gov/Publications/Report/5126)
- [USDA FY2024 recertification timeliness](https://www.fns.usda.gov/snap/qc/timeliness/rpt-fy24)
- [CDSS CalFresh Data Dashboard](https://www.cdss.ca.gov/inforesources/data-portal/research-and-data/calfresh-data-dashboard)
- [CDSS FY2025-26 Hearing Data Report](https://www.cdss.ca.gov/Portals/9/SHD/SHD%20Hearing%20Data%20Summary%20Report%20FY%202025-2026.pdf)
- [CDSS work and community-engagement requirements](https://www.cdss.ca.gov/inforesources/calfresh/abawd)

## Reuse boundary

LIFELINE is intentionally a specialist aggregate research lab, not a shared
policy engine or portfolio library. Its household-resource, benefit,
eligibility-boundary, and rights-floor types remain domain-owned. Other
repositories may reuse the evidence-gating method and consume bounded findings,
but should not depend on LIFELINE crates or treat its schema as a generic policy
contract. Reconsider extraction only when a named downstream adopter requires
the same stable schema across at least two policy domains.

## Boundary

LIFELINE uses public aggregate or explicitly synthetic evidence. It is research
software—not legal advice, an eligibility engine, an official score, a benefit
recommendation, an automated adverse action, a savings claim, a rate
instruction, or public-release authorization. It does not use person records.

## License

LIFELINE uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.
