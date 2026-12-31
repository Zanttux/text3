# SQL formatter: the code of an example extension (#1014)

The text command "Format SQL" of extension API 1 (ADR 0007): query in,
query or message out. No dependencies, no host imports, no permissions.
This folder is its own Cargo workspace; nothing of it is in the app.

It is not yet an installable package: the module has not been built.

## Test

    cargo test --locked
    cargo clippy --all-targets --locked -- -D warnings
    cargo fmt --check

## Build (second half of #1014, not yet run)

    rustup target add wasm32-unknown-unknown
    cargo build --release --locked --target wasm32-unknown-unknown

The module is `target/wasm32-unknown-unknown/release/sql_format.wasm`; in a
package it is `code/commands.wasm`, with `api = 1` and
`command.1 = Format SQL` in `package.toml`. Still to check then: that the
sandbox loads it, its size, and speed and memory on large texts.

## The layout rules

These are our own. Only white space changes; letter case never does.

1. Two pieces with white space between them get one space or a new line.
   Two that touch stay touching, except that a comma gets a space after it
   and a line may start beside `(`, `)`, `,`, `;`, `*` or quoted text. So no
   spaces are added around operators.
2. In a query these start a line: `select`, `from`, `where`, `group by`,
   `order by`, `having`, `qualify`, `limit`, `offset`, `fetch`, `window`,
   `union`, `intersect`, `except`, `returning`, joins, `values` and `set`
   in their statements, `on conflict`, `on duplicate`.
3. `and` and `or` of `where`, `having` and a join's `on` start a line one
   level in; the `and` of `between` does not.
4. Each further item of a `select`, `from`, `group by`, `order by`,
   `values`, `set` or `returning` list is on its own line, one level in.
5. A subquery in parentheses is indented a level, its `)` on a line of its
   own. Other parentheses, and what is in them, stay in the line.
6. `case` has `when` and `else` one level in from the line it is on, and
   `end` on the level of that line.
7. A statement starts a line. One blank line is kept where there was one or
   more. White space before the first and after the last piece stays.
8. Comments stay at the end of their line or on their own line. A line
   break between two strings stays, since it joins them in standard SQL.
9. A level is `tab_width` spaces (1 to 16), 16 levels at most.

Before and after:

    select a.id, count(*) from a left join b on b.a=a.id and b.x>0 where a.n between 1 and 9 group by a.id;

    select a.id,
      count(*)
    from a
    left join b on b.a=a.id
      and b.x>0
    where a.n between 1 and 9
    group by a.id;

## Dialects: nothing is guessed

The dialect is unknown, so the text is read under every combination of the
rules dialects disagree on:

- `#` and `//` begin a comment, or not;
- `--` begins a comment always, or only before white space (MySQL);
- block comments nest, or not;
- a backslash escapes in `'...'` and `"..."`, or not;
- `[` opens a quoted name, or a subscript.

White space changes only on lines where all readings agree, byte for byte,
on what is inside a string, a name, a comment or brackets. A line where they
differ is kept whole, its indent and line break included. A reading that
leaves something open at the end of the text is dropped, as no query of its
dialect; if none is left, the text is refused. In addition:

- After a `#`, `--`, `//` or `\` on a line no line break is added, and after
  `#`, `--` and `//` none is removed: whatever a reading takes for a comment
  stays the same. (A `\` before a quote does not count.)
- Nothing is put between two pieces that any reading takes for one.

So `select * from #tmp where a = 1`, a line with `serial#`, `--1` or
`[a]]b]` next to a later quote is not laid out.

## What else is kept as it is

- Statements that do not begin with `select`, `with`, `insert`, `update`,
  `delete` or `(select`: `create table`, `grant`, `merge`, `replace`,
  procedure bodies, text that is not SQL. `explain ...` and
  `create view ... as` are laid out from the query on. A statement without
  `;` ends where the next line begins with a word such as `create`, `drop`
  or `update` in the first column, or at a client program's line.
- Quoted text: `'...'`, `E'...'`, `q'[...]'`, `"..."`, backquotes,
  `[...]` (names and array subscripts alike), `$tag$...$tag$`, comments.
- A line that a client program may read as its command: `/` alone, or one
  beginning with `\`, `:`, `@`, `!!`, `.`, `go`, `exit`, `spool`, `exec`,
  `use` and the like (`src/client.rs`). The layout never starts a line that
  begins so, or leaves a `go` alone on one. A line break before `set` stays.
- The data of `COPY ... FROM stdin`. A text with a MySQL `DELIMITER` line is
  not touched at all.

## Refused, with the text unchanged

A text over 1 MiB (so that the worst one fits in the module's 64 MiB;
`tests/memory.rs` counts it); a string, quoted name, bracket, dollar quote
or comment that no reading closes; a `*/` or `]` that closes nothing in any
reading; a result over 8 times the text plus 64 KiB.

## Other limits

- SQL Server: without `;`, statements other than those above can be joined
  to the line before.
- PL/SQL and T-SQL blocks: only the parts between `;` that begin like a
  query are laid out.
- A column named like a keyword (`values`, `limit`, `offset`, `window`)
  can start a line.
- A result can be over 1 MiB, and is then not taken a second time.
- A text with all of the above marks is read up to 32 times. How long that
  takes in the sandbox is not measured.
- Messages are in English: the context gives no interface language.
