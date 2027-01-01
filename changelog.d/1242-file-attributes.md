### Fixed
- Linux, macOS: saving a document keeps what else the file has. On Linux that is its access control list and user attributes, on macOS its attributes, such as Finder tags and the download quarantine mark. Still not kept: access control lists on macOS and on NFS or Windows network shares.
- Linux: exporting over a file with an access control list no longer gives anyone rights the list did not give them; only the owner can then open the new file.

## Status
- Saving (#1242): a saved document keeps its POSIX access control list, `user.` attributes and SELinux label on Linux, and its attributes on macOS, except system ones, code signatures and those flagged as tied to the old contents. A list or quarantine mark that cannot be kept leads to a save in place. Exports, PDF, recipe and settings-import writes copy no attributes; over a listed Linux file only the owner keeps rights. Still lost: access control lists on macOS, NFSv4 and CIFS. To be seen on the signed store build: what the sandbox does with quarantine.
