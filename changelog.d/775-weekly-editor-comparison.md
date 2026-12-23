### Changed
- The weekly editor comparison on Linux and Windows runners runs in two groups, so it finishes within the job time limit, and leaves a patch with the results, shown apart from local machines' rows (#775).

## Status
- #775: weekly hosted-runner comparison split into two jobs per system; `editors-results` patch artifact. Left: opening the PR automatically needs write permissions for the workflow (owner decision); the full 350-minute runs have not been run yet.
