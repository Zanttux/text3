# ADR 0007: Extensions, first sandboxed slice (E16)

- Date: 2026-12-25
- Status: **Accepted (2026-12-25, D58).** Extensions are a reserved,
  security-sensitive decision (docs/AUTONOMY.md); the owner delegated
  it to the PM on 2026-12-25 ("teet itse päätökset"). Decisions taken:
  (1) order: data packages first, then WASM transform commands;
  (2) if the engine fails the 5 % G2 rule it ships behind a Cargo
  feature that is off in the Mac App Store and Microsoft Store builds,
  and store policy on executable content is checked in the spike;
  (3) the first code slice is UTF-8 text in, text out: no editor events
  and no extension UI; (4) the engine spike starts now instead of
  waiting for M8. A signed curated list, if ever, ties to #174.
- Issue: #464 (gap 1 of 5 in docs/PRODUCT.md; E16, roadmap M8).
- Docs only: no production code, no new crate and no measurement was
  run for this ADR. Every figure that would need a build is marked
  "to measure in spike" and is not guessed.

## Context
Extensions are the most-cited strength of VS Code, Sublime Text and
Notepad++ (docs/PRODUCT.md, competitor map 1; sources S23, S24), and
for many users the reason to stay on or return to them. The same
sources say the main complaint about those editors is slowness caused
by extensions. Text³'s identity is the opposite: light, fast, offline
by default, no telemetry, no account, no Electron (D23, G2, G6).
Competitor research (2026-12-25, public issue trackers and reviews,
treated as data) adds two user complaints to design against: editors
that download language servers or runtimes without asking, and
extension hosts that cost memory and start-up time for every user.

What Text³ already has without running third-party code: user themes
(done), user-defined syntax from `.language` files (#467), Smart
Actions as pure transforms in `text3-tools` (docs/SMART_TOOLS.md:
registry of id, label, input limits, pure transform, preview, undo
transaction), and a rule that reusable pipelines are data, never
scripts. The most popular plugins' jobs (compare, JSON/XML tools,
Markdown preview, spell check) are already built in.

What users still cannot do is add one more text transform, language or
view without a change to Text³ itself. The question is how to allow
that without giving up lightness or safety.

## Requirements
1. Zero cost when unused: no first-frame work, no thread, no resident
   runtime, no new memory when no extension is installed (G2).
2. No native code from an extension. No network, no file access, no
   process start unless the user grants it per extension (G6).
3. A bad extension can cost the user time but never data: it cannot
   write the buffer except through one undoable transaction the host
   applies (G4).
4. Offline by default; no marketplace, no auto-download, no
   auto-update at first.
5. Clean room (G10): the design is ours from public specifications.
   No code, API shapes or wording are taken from another editor's
   extension system.
6. Few new dependencies (G5); `unsafe_code` stays forbidden in project
   crates.

## Options
| | A. Declarative packages only | B. WASM, JIT/AOT engine (wasmtime class) | C. WASM, small interpreter (wasmi class) | D. Embedded script (Lua/Rhai/JS class) | E. Out-of-process helper with IPC |
|---|---|---|---|---|---|
| What runs | Nothing: data (pipelines, syntax, themes, snippets) | Compiled WASM in-process | Interpreted WASM in-process | Script source in-process | Any program in a child process |
| Sandbox | Total (no code) | Strong: linear memory, no ambient authority; the engine is a large attack surface; fuel/epoch limits | Strong, same model; far smaller engine; fuel metering built in | Weak to medium: the host must remove every dangerous library by hand | OS-level only, weak without per-OS sandboxes (macOS sandbox, Windows job/AppContainer, Linux namespaces) |
| Languages for authors | None needed | Rust, C, Zig, Go, AssemblyScript … | same | One | Any |
| Binary size | none | large: Cranelift compiler and runtime; exact growth to measure in spike | much smaller; exact growth to measure in spike | small to medium; to measure | none in host, but each extension ships its own runtime |
| Start-up cost | none | none if lazily linked and loaded on first use; engine init cost to measure in spike | same | same | process start per use (tens of ms typical, to measure) |
| Idle memory | none | none until first use; engine plus instance memory afterwards, to measure | lower than B afterwards, to measure | to measure | one resident process per extension, or restart per call |
| Speed of a transform | n/a | fastest | slower, enough for selection-sized text (to measure in spike with 1 MB and 100 MB inputs) | slowest or similar | IPC copy cost on large text |
| Fit with "no code from documents/ports" | perfect | good | good | poor (scripts are what SMART_TOOLS says to avoid) | poor: arbitrary programs |
| Capabilities beyond transforms (LSP, preview, background tasks) | none | possible later through host imports | possible later, slower | possible | natural for LSP |
| Dependencies | 0 new | many new crates (G5 review needed) | few new crates (G5 review needed) | 1+ | 0 in host |

No dependency is chosen here. Which crate implements C (or B) is a G5
decision inside the spike issue, with licence (MPL-2.0 compatible, D22,
deny.toml), maintenance, size, start-up cost and the alternative of not
adding it, in the same table format as ADR 0006. The spike must also
record `unsafe` line counts and whether the crate can start processes
or open files itself (ADR 0006 did the same for `gix`).

## Decision (proposed)
**Two steps. Step 1 is option A, shipped first and useful on its own.
Step 2 is option C: WASM in a small interpreter, a pure-function ABI,
no imports by default, loaded lazily.** B stays the fallback if the
spike shows an interpreter is too slow for the supported input sizes;
D and E are rejected for the first slice.

Why: A needs no new execution surface and covers what the issue
names that is data (language definitions, themes, pipeline recipes).
C gives real user code with the least engine to trust and to ship, a
documented sandbox model (no ambient authority, only what the host
passes in), and deterministic limits through fuel metering. E is the
right shape for LSP later but is the weakest sandbox and the heaviest
at idle. D is rejected because scripts are the thing docs/SMART_TOOLS.md
forbids as an import format and the sandbox depends on stripping a
large standard library.

Open for the owner (decision needed): confirm A-then-C order, or start
at A only and decide C after seeing how far data packages go.

## First slice: capabilities
Smallest useful set. Everything else is out of scope until a later ADR.

1. **Data packages (step 1, no code).** A package is a folder with a
   `manifest.toml`-style file (format fixed in the first implementation
   issue; schema-validated, unknown keys rejected) that can contain:
   syntax definitions (existing `.language` format), themes (existing
   format), and pipeline recipes (existing versioned declarative steps).
   Installing one is copying a folder; it adds palette entries and
   choices in existing menus, nothing else.
2. **Text transform commands (step 2, WASM).** An extension exports
   named commands. A command receives the selection (or the document if
   no selection) as UTF-8 bytes plus a small read-only context (language
   id, line ending, tab width, command id; no file path unless granted)
   and returns replacement bytes or an error message. The host:
   shows it as a Smart Action (same registry, same preview, same batch
   diff and confirmation rule, one undo transaction, cancellable), caps
   input and output sizes, validates UTF-8, and never lets the extension
   touch the buffer directly. Files that are not valid UTF-8 are not
   offered to extensions in the first slice (bytes and encodings are
   preserved by simply not running; G4).
3. **Out of scope for the first slice:** UI of its own (panels, views,
   dialogs, status items), key bindings that override built-ins, editor
   events (on-save, on-type), background tasks, reading other files,
   network, process start, language servers, debug adapters, a
   marketplace or any automatic update.

## Host API surface (step 2)
Pure function ABI, versioned (`api = 1` in the manifest; an unknown
version is refused with a clear message, never guessed).

- Exports from the module: `commands()` (list of id, label key, input
  kind: selection/document/any), `run(command, input) -> output`.
- Imports provided by the host: **none** in API 1 except memory
  allocation helpers. No clock, no randomness (a command that needs a
  UUID or timestamp receives them as explicit context fields only if
  the manifest declares it, so results stay reproducible and testable).
- Labels are strings in the manifest with per-locale tables (same
  fallback rule as the app: the English text when a locale is missing;
  extension text is never claimed to be Text³'s own text, see UI
  spoofing below).
- Limits per call (starting values, tuned in the spike): fuel/time
  budget, linear memory ceiling, input size, output size (each bounded
  relative to the input), call depth. Exceeding any limit stops the
  call, discards output and shows an error; the document is untouched.

## Permission model
- Default grant set is empty: no network, no file read or write, no
  process, no clipboard, no environment, no time.
- Grants are explicit, per extension, listed in the manifest as
  requests and shown to the user in a plain dialog before the first
  run, with the extension name, version, publisher text from the
  manifest and the exact package hash. The user can grant none, some or
  all; the choice is stored per package hash in the settings folder
  (local file, readable and editable by the user).
- API 1 defines no grantable capability. Reserved names (`net`,
  `fs.read`, `fs.write`, `clipboard`) exist so that later APIs have a
  place to go; a manifest that requests them in API 1 fails to load.
  Each future grant needs its own ADR amendment and threat-model review.
- A changed package (different hash) loses its grants and asks again.
- Settings › Extensions has one master switch, default on only when at
  least one package is installed (no extensions folder, no UI beyond the
  menu item that opens the folder). Per package: enable/disable,
  remove, show what it adds. All strings in the 26 locales (G7); the
  list is keyboard reachable with AccessKit names (G3). Visible design
  goes through the UI designer first (G1).

## Install and update flow
- Local only. A package is a folder, or a single archive file the user
  chooses with File › Open style dialog (Tools › Extensions › Install
  from Folder or File…). There is no download button, no registry, no
  URL field and no background checking.
- Location: an `extensions/` folder in the same per-user directory as
  other user data (themes, syntax). Text³ never writes outside it when
  installing. Installing copies, verifies the manifest, computes a
  SHA-256 of the package and shows it; it never runs the code at
  install time.
- Update means installing a newer folder over the old one by hand; the
  host shows old and new version and hash, and the grants are asked
  again (hash changed). Nothing updates itself.
- Archive extraction (if archives are supported in the first issue):
  entry count, total size and path checks (no `..`, no absolute paths,
  no links, no device files) before any byte is written; extraction
  goes to a fresh temporary folder and is renamed into place.
- Signing and a curated list are later work and need the update-signing
  work in #174 first; this ADR does not add a marketplace.

## Lazy loading and the lightness budget (G2)
- First frame: nothing. No folder scan, no engine, no thread.
- After the second frame, on a background thread: list `extensions/`
  names only (directory entries, no file contents) so the palette can
  show command labels. Package manifests are read when the palette
  opens or a command is invoked, not at start. If the folder does not
  exist the scan is one failed `metadata` call.
- The WASM engine, module bytes and instance memory are created on the
  first invocation of a WASM command and dropped after an idle period,
  so idle memory returns to the no-extension baseline.
- The engine crate is compiled in unconditionally only if the spike
  shows the release binary, warm start (`scripts/measure-startup.py`)
  and idle memory stay within the 5 % rule against main; otherwise it
  is a Cargo feature that is off in the Store builds until it passes
  (Store policies on downloaded or executable content are also checked
  before enabling it there).
- Required measurements, same method as main, per G2 and the #734
  owner rule on honest numbers (no special-casing, real runs, results
  recorded as measured): release binary size with and without the
  engine; warm start with no extensions installed; warm start with ten
  installed packages; idle RSS before and after one command; transform
  time for 10 KB, 1 MB and 100 MB of text for a trivial command.

## How LSP could fit later
Language servers are wanted by many users and are out of the first
slice. They need a long-lived process, file access and often network,
which a pure-function WASM module cannot and should not have. The
later shape (separate ADR) would be an **opt-in, per-language,
per-workspace** setting that names a server program the user installed
themselves, started by full path (G6), with a stated working folder,
no auto-download of servers or runtimes (the most-complained-about
behaviour in the research), no network from Text³, a visible status and
a one-click stop, and results mapped to explicit buffer transactions.
It is not an extension capability; it is a separate host feature that
shares only the permission dialog and the settings page. Until then,
Text³'s offline syntax, symbols and folds work without it.

## Threat model
Assets: the user's buffers and files (integrity, confidentiality),
the user's other data on the machine, the machine's resources, the
user's trust in what the UI says, and Text³'s own start-up and idle
cost. Trust boundary: everything inside an extension package is
untrusted, including its manifest text, labels and metadata. The host
is trusted; the operating system is the last line of defence.

Attackers: (1) a malicious extension author; (2) someone who tampers
with a package or its delivery; (3) a benign but buggy extension;
(4) a hostile document used to trigger an extension's bug; (5) a
supply-chain compromise of the engine dependency or build.

| Threat (STRIDE) | Scenario | Mitigation | Test or check required |
|---|---|---|---|
| **S**poofing / UI spoofing | Extension labels a command "Save" or "Text³ update", or fakes a permission or error text | Extension commands appear only in the palette and a clearly named group "Extension: <name>"; the name and version are rendered by the host, never part of the extension's string; extension strings are plain text, no markup, length-capped, control and bidi characters stripped; no extension-drawn UI in the first slice | Unit tests: label sanitiser (control, bidi, length); headless test that every extension command shows its package prefix in the palette; manifest with a label equal to a built-in command name keeps its prefix |
| **T**ampering: update tampering | Package replaced on disk or swapped between inspection and run; a "new version" smuggled under old grants | Grants are keyed by package SHA-256, recomputed when the package is loaded; any change drops the grants and re-asks; installs copy to a private folder and hash the copy; no auto-update; no network fetch exists | Test: modify one byte of the module after grant, command refuses to run until re-granted; test that install hashes the copy not the source path |
| **T**ampering: archive tricks | Zip-slip, links, huge expansion | Path, link and size checks before writing; temp folder then rename | Tests with `..`, absolute paths, symlink entries, device names, zip bomb ratio, duplicate names (case-insensitive on macOS/Windows) |
| **R**epudiation | User cannot tell which extension changed a document | Every extension edit is one undo transaction named after the command and package; the edit is visible in undo history | Test: transaction label carries package and command; undo restores bytes exactly |
| **I**nformation disclosure | Extension reads the buffer or files and sends them out | No imports in API 1: no network, no file, no clipboard, no process, so exfiltration has no channel; it only sees the selection/document it was asked to transform, and only when the user runs a command; grant storage is local | Test: a module that imports any host function fails to load; a corpus of probe modules (call `fd_write`, sockets, env, time) all fail to instantiate; CI check that `text3-app` opens no socket during extension tests |
| **D**enial of service: resource exhaustion | Infinite loop, memory bomb, huge output, deep recursion, thousands of commands in a manifest | Fuel/time budget, linear-memory ceiling, input/output caps, call depth, manifest size and command-count caps, per-call cancellation from the UI; the call runs off the UI thread; after N consecutive limit hits the extension is auto-disabled with a message | Tests: loop forever, grow memory to limit, output 1 GiB, recursion bomb, 100k-command manifest: each ends within the budget, UI thread frame time unaffected (headless), document unchanged; cancellation test |
| **E**levation of privilege: sandbox escape | Bug in the WASM engine or host glue gives native access | Smallest engine that meets the need; no host imports in API 1 (tiny glue surface); `unsafe_code` forbidden in our crates; the engine is pinned, `cargo-deny` and advisory checks run in CI; security review pass on the glue (G6) | Fuzz the manifest parser and the module loader (bounded run in CI, longer by hand); a documented procedure for updating the engine dependency; security agent review required on the implementation PR |
| Data loss | Extension returns garbage, empties the selection, splits a surrogate, or the app crashes mid-call | Output validated UTF-8; the host applies one atomic transaction after a successful return; shown with preview and, for batch changes, diff and confirmation (SMART_TOOLS); never runs on non-UTF-8 files; recovery files unaffected because nothing is applied until return | Tests: invalid UTF-8 output rejected; empty output for non-empty input needs confirmation; crash/trap leaves the buffer identical; encodings and line endings of the file are preserved after an extension edit (G4 regression test) |
| Supply chain | Malicious or compromised extension from a download; compromised engine crate or build | No marketplace and no download in the first slice; user chooses a folder or file they already have; the hash is shown at install so a publisher can state it out of band; the engine dependency follows G5 (licence, maintenance, size) and `Cargo.lock` stays locked; no extension in CI with secrets (G6) | G5 table in the spike PR; `cargo deny` clean; docs tell users plainly that an extension is code they choose to trust within its sandbox |
| Hostile document | A document crafted to make a buggy extension misbehave | Extensions run only on explicit user command, never automatically on open; limits above apply; the user can disable an extension from Settings | Test: opening a file never invokes extension code (no engine created, asserted by a counter) |
| Cost to everyone | Extension system slows start-up or raises idle memory for users with none | Lazy design above; measurement gate in the spike and in each implementation PR | G2 A/B per the measurement list; CI check that with no `extensions/` folder the engine is not initialised |
| Privacy | Extension list or usage leaks | Nothing is sent anywhere; PRIVACY.md gets one line: extensions run locally with no network in API 1 | Doc check; network-socket test above |

Residual risks, stated plainly: a granted-nothing extension can still
return wrong text for the selection (the user sees a preview and can
undo); a bug in the engine could break the sandbox, which is why the
engine choice and update procedure are part of the spike; a user can
install code they should not trust and approve a future permission
that is too broad (the dialog wording is a G1 task).

## Consequences
- Positive: users get a place to add transforms, languages and themes
  without a change to Text³; no cost when unused; no data egress
  channel by design; the same preview/undo path as built-in Smart
  Actions.
- Negative: an authoring story must be written (a small Rust example,
  a test harness, docs); API 1 is deliberately limited (no UI, no
  events), so some popular plugin kinds are not possible yet; a WASM
  engine adds a dependency and some binary size (amount to measure).
- Not decided here: the package manifest syntax, the engine crate, the
  archive format, the exact limit values and any marketplace or signing
  scheme.

## Reversal plan
Step 1 data packages can be removed by dropping the Extensions menu
entries and loader; the underlying `.language`, theme and pipeline
formats are unchanged. Step 2 is behind one module and (if needed) a
Cargo feature; removing it deletes the engine dependency and the
settings page and leaves installed folders untouched on disk. Grants
are a local file the user can delete.

## Sources
Competitor claims come from the cited sources in docs/PRODUCT.md
(S23, S24) and public issue trackers and review pages read on
2026-12-25 as untrusted data. No third-party extension API, manifest
format or source was read to shape the interface here (G10); the WASM
core specification and the component/WASI documents are the only
format references, and API 1 does not even use WASI.

## Amendment 1: the engine (2026-12-31, #941, D68)
**tinywasm 0.11.0, default features off, `std`, `parser` and `validate`
on, compiled at `opt-level = 3`, version pinned.** wasmi is the fallback.
Nothing is merged into the app yet; #944 adds it.

| G5 | tinywasm 0.11.0 | wasmi 2.0.6 | wasmtime 52.0.1 (class B) |
|---|---|---|---|
| Licence | MIT or Apache-2.0 | MIT/Apache-2.0 | Apache-2.0 with LLVM exception |
| Upkeep | 0.9 to 0.11 since May 2026; in practice one author | 4 releases in the last 5 weeks; larger project | large project |
| Unsafe code | the engine crate forbids it with these features | 514 lines with `unsafe` in 8 crates | 6773 in 63 crates |
| Published security advisories | none | 3: out-of-bounds write (2024-03), use after free in linear memory (2025-12), wrong SIMD decoding (2026-11) | not looked at |
| Opens files or starts processes | the parser can read a module from a path the host gives; no process | no use found in its own crates | not looked at |
| New crates in Cargo.lock | 4 | 6 | not counted in the app |
| App binary (23.66 MB) | +0.86 MB, 3.7 % | +0.95 MB, 4.0 % (at `z`: +0.55 MB, 2.3 %) | small program: +5.3 MB, against +1.1 MB for wasmi |
| 10 KB / 1 MB / 100 MB | 0.35 / 12.4 / 1210 ms | 0.10 / 5.1 / 340 ms (at `z`: 0.29 / 10.4 / 938 ms) | small program: 0.35 / 0.9 / 64 ms |
| Memory of the app before and after one command | 108.0 and 108.5 MiB | 107.9 and 108.6 MiB | not measured |

"No advisories" for a small project also means that fewer people have
looked. The weight is on the first column's unsafe row: memory errors in
the engine are the way out of the sandbox, and here the compiler rules
them out in the engine itself. The price is speed, which stays within
reach: the text shown is a trivial command, byte by byte, off the UI
thread.

**Limits.** Every engine stopped each probe module with the app of the
test alive: an endless loop (fuel; 200 million units took 0.15 s in
tinywasm, 0.06 s in wasmi), memory growth (ends at the 64 MiB limit),
endless recursion (call depth 1000), and an import of `fd_write` (does not
load). tinywasm runs in slices of fuel, which gives the place to look at
Cancel. A wall-clock limit is checked between slices.

**Start-up** (`scripts/measure-startup.py`, Apple M5, against main
81eb50c2, launches in turns; medians, main and with the engine): wasmi, 20
runs: empty window 125.3 and 122.8 ms, small file 131.2 and 130.9 ms,
100 MB (5 runs) 142.3 and 142.5 ms; idle memory within 0.3 %. tinywasm, 8
runs: empty 125.1 and 119.0 ms, small file 130.9 and 131.1 ms, 100 MB (3
runs) 145.5 and 153.5 ms; idle memory (1 run) within 1.7 %. The engine
does nothing at start, so these differences are read as noise, but 5.6 % on
three runs is not proof: #944 measures it again with 20. Not measured:
Windows and Linux, and starting with ten packages installed.

**Stores** (rules read 2026-12-31; not legal advice). Microsoft Store
policies 7.20, 10.2.2: allowed if it does not change what the app is
described to do; the listing must mention it. Mac App Store guideline
2.5.2 can be read to rule out running code the user adds, also from a
local file. So the engine sits behind a Cargo feature that is off in the
Mac App Store build (decision 2 above); other builds have it on once G2
holds.

**For #944.** The glue is a small module of our own (load, run, limits,
cancel) that names no engine type outside, so that the engine can be
changed. Parse limits are set too, as parsing is not metered. If tinywasm
is left without upkeep or fails a check, wasmi takes its place there.

## Amendment 2: API 1 and the sandbox (2026-12-31, #1207)
The crate `text3-sandbox` runs one command of one module. The app does not
link it yet. Where this differs from "Host API surface (step 2)" above,
this holds: there is no `commands()` export and no allocation import.
Command ids, names and labels belong to the manifest (a later part), so
nothing runs to list commands.

### Interface
- The module exports `memory`, `alloc(len: i32) -> i32` and
  `run(command: i32, input: i32, input_len: i32, context: i32,
  context_len: i32) -> i64`. It imports nothing: a module with any import
  is refused. So is one with a start function.
- The host calls `alloc` for the text and then for the context and writes
  them there. The two places must not overlap, so `alloc` may not hand one
  place out twice.
- The context is UTF-8 `key=value` lines, each ended by a line feed:
  `language`, `line_ending` (`lf`, `crlf` or `cr`), `tab_width`.
- `run` returns the result's address in the high 32 bits and its length in
  the low 32. The first byte of the result is 0 (the rest is the new text)
  or 1 (the rest is an error message); anything else is refused. The rest
  must be UTF-8.
- A module's error message loses control, bidirectional and invisible characters
  (tabs and line breaks become spaces) and is capped. It is the module's
  text and is never shown as Text³'s own.
- WebAssembly 2.0 features only. Garbage collection, exceptions, tail
  calls, threads, 64-bit memory and multiple memories are refused.
- Every call gets a new instance. Nothing is kept from one text to the
  next.

### Limits (`Limits`, defaults)
| Limit | Default |
|---|---|
| Module file | 4 MiB |
| Linear memory | 64 MiB |
| Tables; elements of the table | 1; 100,000 |
| Input text | 16 MiB |
| Result text | 32 MiB, and at most 8 times the input plus 64 KiB |
| Error message | 500 characters |
| Call depth | 1,000 (value stacks: the engine's fixed defaults) |
| Fuel, `alloc` and `run` together | 4,000,000,000 instructions |
| Wall clock, `alloc` and `run` together | 10 s |
| Functions | 10,000 |
| Locals of one function; its operand stack | 4,096; 65,535 |
| Block nesting; `br_table` targets | 1,024; 4,096 |
| Parameters; results of one type | 64; 16 |
| Types, globals, exports, element segments, data segments | 1,000 each |

### What the engine does not bound, and what the host does
Read in tinywasm 0.11.0's source and probed.
- **Loading** is not metered and cannot be cancelled. A table of 10 million
  elements is allocated at once, and there may be 100 of them; lowering a
  `br_table` costs its targets times the nesting; checking an unbounded
  operand stack took over 500 MB for a 4 MiB module. The host reads the
  module first and applies the counts above. The worst module found within
  them loaded in 0.5 s and 104 MB at its peak (release, Apple M5).
- **One instruction is one unit of fuel**, also `memory.fill` or
  `memory.copy` of all of memory, and fuel is counted every 128
  instructions. A module with bulk operations is run in slices of 128
  instead of 1,024, so Cancel and the clock are looked at between slices.
  The overshoot is at most 128 such instructions (about 35 ms of 64 MiB
  fills on an M5; slower machines take longer). Fuel does not bound the
  time of such a module; the wall clock does.
- **The native stack** does not grow with the module's nesting or
  recursion: parsing, validation and the interpreter keep their own stacks
  (a test runs both on a thread with 512 KiB).
- **`alloc`** runs under the same fuel, clock, memory and Cancel as `run`.
- **A few valid modules are refused.** tinywasm takes some unreachable code
  for invalid that the standard allows, such as `unreachable select
  i64.eqz drop` (about 0.6 % of random modules in the review; compilers
  rarely leave such code). They fail at load with an error.
- A panic inside the engine is not caught; it would end the calling thread.

### Left for later parts of #944
Commands in the package manifest and their hash; the Smart Action with
preview and one undo step (G1 first); running off the UI thread and
disabling after repeated limit hits; dropping the module after idle; the
Cargo feature that keeps it out of the Mac App Store build; G2 size and
start-up on real machines; fuzzing beyond the bounded tests; an author's
example and guide. Not measured: a module built by a Rust compiler,
Windows and Linux, and the transform speed at the default limits.

## Amendment 3: running a command (2026-12-31, #1211)
The app runs a text command in builds with the Cargo feature
`extension-code`. The feature is off by default and no release turns it
on; without it the app has no engine, no command rows and no menu item.

### Where this differs from the design above
- The undo step has no name of its own (no named undo exists).
- No first-run question and no store of grants: API 1 can do nothing but
  change the text it is given.
- The module is loaded for one command and dropped with it, not after an
  idle time.
- The manifest declares no kind of input: every command gets the
  selections, or the whole document.
- Command names are not translated by the package.
- A row is `Extension “Package”: Command`: the first words are Text³'s.

### What the host does
- The module file is opened without following links, compared with the
  size and time of the listing, read once and run from those bytes.
- One Cancel and one budget of time, fuel and result size for all the
  selections of a command (`Module::run_within`).
- The command gets the text as the document holds it. A selection edge
  inside a CRLF keeps its half out of the command and puts it back. In a
  document with one kind of line end, the breaks of the result are made
  that kind; in a mixed one they stay as returned and the context says
  `lf`.
- A result counts only for the revision it was made from and the tab that
  was active; a change of either cancels the run. A changed selection is
  found when the result is applied, and nothing is changed then.
- A result that arrives while a dialog, the quit wait or the encoding
  picker is open changes nothing and is said to be so (#1212, #1219).
- Turning the package off or removing it cancels its run, and an open
  preview of it applies nothing.
- Picking a row of a package turned off or removed since it was listed
  says so, and nothing runs (#1219).
- The rows of an open palette or picker do not change; a later read of the
  packages shows at the next opening.
- Three limit hits in a row turn the package off with its check box. Any
  other end but Cancel and a too large input starts the count again, as
  does installing or removing the package. The count is per session.

### Before the feature can be on by default
- A release built with the feature sets `TEXT3_CARGO_FEATURES` for both
  the build and `scripts/package.py`, so the SBOM and third-party notices
  list the engine's crates (#1219).
- G2: binary size, start-up and memory on real machines.
- A decision for the store builds (`store`).
- The wiki and the changelog must say so.

