### Internal
- Editor comparison on macOS: the focus check reads the app that is in front now. The helper never ran its main run loop, so it kept reporting the app that was in front at its first question and failed every key workload with "another window took the keyboard". A run that does lose the keyboard names the app that took it (#807, #833).

## Status
- macOS editor comparison key workloads no longer fail on a stale focus reading (#833).
