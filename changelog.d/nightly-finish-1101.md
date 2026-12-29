## Status
- #1101: a merge no longer cancels the running Package build on main, so
  the nightly is published even when pull requests merge in a row; the
  newest commit is built next. A rerun of an older commit does not replace
  a newer nightly. Pull request runs still cancel superseded ones.
