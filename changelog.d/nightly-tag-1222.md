## Status
- #1222: the nightly release was deleted before GitHub refused the new one (403), so for a while there was none. The publish step now uploads the new one as a draft and moves the tag before it deletes the old one; a refused run stops with a notice when main has a newer commit, whose own run publishes, and fails otherwise.
