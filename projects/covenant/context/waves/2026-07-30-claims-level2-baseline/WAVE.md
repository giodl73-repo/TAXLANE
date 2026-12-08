# H.R. 2137 Level 2 baseline gate

## Outcome

Establish current claims, appeals, accuracy, rural-context, and legislative
baselines required to evaluate H.R. 2137 without pretending an unenacted bill
has observed effects.

## Result

- official current rating inventory, backlog, accuracy, and processing-time
  metrics captured;
- Direct, Evidence, and Hearing AMA waits preserved as separate rights paths;
- rural VHA scale kept separate from VBA claims incidence;
- current introduced/not-enacted status rechecked;
- fourteen-section Level 2 held pack emitted; and
- no outcome, savings, admission, allocation, rate, or release authority added.

Replay command:
`cargo run --quiet -- level2-held-pack fixtures/official/va-claims-appeals-floors-2026-07-27.tsv`.
Exact output SHA-256:
`81d0f3b0a4d8cc2905ca431aaf7730b66c882a47c2b659acf321faebd9bae5dd`.

The Level 2 baseline gate is complete. Full Level 2 remains held until an
enacted and funded candidate produces matched outcome and service-floor cohorts.

Fixed point: `pass_with_risk`. Review:
[level2-role-review.md](reviews/level2-role-review.md).
