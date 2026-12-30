# Security policy

Report vulnerabilities privately through GitHub:
**Security → Report a vulnerability** on github.com/Zanttux/text3.
Do not open public issues for security problems or attach real documents.

Text³ is pre-alpha; no version is supported for production use yet and
there is no response-time commitment. Reports are acknowledged and triaged
as capacity allows.

In scope: data loss or corruption, hostile files (parser crashes, resource
exhaustion), unsafe rendering, unexpected network access, recovery-file
leakage, supply-chain issues in the build.

Design rules: offline by default, no scripts or network from documents,
bounded parsing, extension packages are data only and can be turned off or removed in
Settings › Extensions (no code runs, caps on
size and count, symbolic links never followed; an archive is checked and
unpacked whole before anything is written, and the SHA-256 shown is that of
the files installed), `unsafe_code` forbidden in project crates, locked
dependencies.
