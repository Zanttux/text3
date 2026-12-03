### Documentation
- CONTRIBUTING.md has a start path for new contributors (tools for macOS, Windows and Linux, build, checks, a good first issue), the changelog fragment rule, sections on reviewing translations and testing on Windows and Linux, and how pull requests are reviewed and merged (D41). The pull request template asks for a changelog fragment instead of a CHANGELOG.md edit.

## Status
- Contributor readiness (#456): CONTRIBUTING.md rewritten; PR template asks for a `changelog.d` fragment and all 26 locales; README and the wiki's Build from source and Contributing and translating pages link it. Linux build needs only a C/C++ compiler: a fresh debug build in the Ubuntu 24.04 VM links only libc, libm and libgcc_s (`ldd`); X11, Wayland, fontconfig and graphics libraries are loaded with dlopen. 10 open issues labelled good first issue.
