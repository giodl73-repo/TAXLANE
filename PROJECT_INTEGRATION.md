# Portfolio project and workbench integration

Use `projects/<id>/` for a named project. Its directory contains its own source, build entry points, tests, licenses, and evidence. Register each import in [the project catalog](projects/catalog.json) using `portfolio.project-catalog.v1`.

| Field | Meaning |
| --- | --- |
| `id` | Stable, human-recognizable project ID used in the launcher URL |
| `label` | A short description of the project |
| `path` | Project directory relative to the destination repository root |
| `source` | Public destination source URL |
| `workbench` | Verified browser entry point, or null for a source-only project |

The [shared launcher](https://giodl73-repo.github.io/NETWORK/) uses the catalog to route browsers to independently built project workbenches. Keep the project's inputs, Rust/WASM module, evidence, and outputs together. A browser release needs an accessible title, a readiness or error state, and reproducible scenario or build provenance. Preserve existing workspace boundaries, source access rules, share URLs, and downloads.

For a cutover, pin the source tree, exercise the original project checks from the new directory, and verify the public route and one representative interaction. For a reusable crate, also exercise an existing downstream consumer. Record exceptions before declaring the cutover complete.

## Shared operating rules

Follow the [portfolio project-hosting standard](https://github.com/giodl73-repo/giodl73-repo/blob/main/docs/project-hosting-standard.md). Keep the [project index](projects/README.md), [catalog data](projects/catalog.json), and [review roles](.roles/ROLE.md) in sync. Record the validation command, source revision, result, and outstanding evidence for changed public contracts. The budget explorer browser check compares hosted links against the catalog and verifies that source-only projects have no workbench link.

## Workbench acceptance

Apply [CHARTER's workbench contract](https://github.com/giodl73-repo/CHARTER/blob/main/contracts/workbenches.md)
to the budget explorer and fiscal workbenches. Record the public route,
fixture and units, expected result, source revision, release provenance,
commands, and observed evidence in the owning acceptance record.

- At mobile width, open the launcher and standalone route. Use the keyboard
  to run one task with the published engine.
- Exercise a failure or interruption, check that stale exports are
  unavailable, then recover and verify the current download.
- State the evidence boundary for a hypothetical comparison or sourced
  observation. Preserve the original access and admission rules.

Use the [budget explorer record](docs/acceptance.md) and
[TRIBUNAL record](projects/acceptance/tribunal.md) as examples. Use an
equivalent documented task or artifact inspection for source-only projects.

### From a task to an evidence decision

Use the [transportation walkthrough](docs/transportation-walkthrough.md) and
[LIFELINE walkthrough](docs/research/isf-lifeline-snap-intake.md) as examples.

1. Name a representative task in the catalog and link its acceptance record.
2. In acceptance, give the input, route or command, units, expected output,
   and pinned provenance. Use a reproducible artifact inspection for a
   source-only project such as RATIFY.
3. Link the record that governs fiscal use. Record scope, payer and time
   basis when applicable, and any gaps or review conditions. Where the
   project currently supports a synthetic or source-only task, use its
   acceptance scope as the evidence boundary. Use the
   [evidence intake contract](docs/research/network-evidence-intake-contract.md)
   when an owner submits a result for fiscal review.

Each fiscal project publishes a host release receipt at
`workbenches/<project>-runtime.json`. It identifies the TAXLANE revision,
staged project revision, and Git tree. Its SHA-256 inventory covers the
files staged for that workbench's public Pages site. The project provenance
and existing source access rules still apply.
