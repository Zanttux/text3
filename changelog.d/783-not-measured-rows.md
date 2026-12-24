### Changed
- The editor comparison now lists the long-line, find-in-100-MB and idle-CPU rows as "not measured yet" until a measured run exists, instead of leaving them out.
## Status
- #783 (part): the three workloads already exist in scripts/bench/editors.py (#796); the report shows pending rows. Still owed: the measured run on the owner's machine, and a semantic observer for find's first match and match count (unavailable for every editor today, recorded as such).
