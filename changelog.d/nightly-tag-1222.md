## Status
- #1222: the nightly release was deleted before GitHub refused the new tag (403), so for a while there was none. The publish step moves the tag first and touches the release only after that; a refused run stops with a notice when main has a newer commit, whose own run publishes, and fails otherwise.
