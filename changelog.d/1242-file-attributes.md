### Fixed
- Linux, macOS: saving a file keeps what else it has. On Linux that is its access control list and user attributes, on macOS its attributes, such as Finder tags and the download quarantine mark. Access control lists on macOS are still not kept.

## Status
- Saving (#1242): a replaced file keeps its POSIX access control list, `user.` attributes and SELinux label on Linux, and its attributes on macOS, with a few system ones left out on purpose. A list or quarantine mark that cannot be given to the new file leads to a save in place. macOS access control lists are still lost (no safe interface).
