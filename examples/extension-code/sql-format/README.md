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
6. `case` has `when` and `else` two levels in and `end` one level in.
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

## What is kept as it is

- Statements that do not begin with `select`, `with`, `insert`, `update`,
  `delete` or `(select`: `create table`, `grant`, `merge`, `replace`,
  procedure bodies, text that is not SQL. `explain ...` and
  `create view ... as` are laid out from the query on. A statement without
  `;` ends where the next line begins, in the first column, with a word
  such as `create`, `drop`, `declare` or `update`.
- Quoted text: `'...'`, `E'...'`, `q'[...]'`, `"..."`, backquotes,
  `[...]` (names and array subscripts alike), `$tag$...$tag$`, comments.
- Lines of client programs: `GO`, `/`, `\...`, the data of
  `COPY ... FROM stdin`. A text with a MySQL `DELIMITER` line is not
  touched at all.

## Refused, with the text unchanged

Unclosed strings, quoted names, brackets, dollar quotes and comments; a
backslash before a quote that reads two ways; a `#` with no space after it
whose line opens a quote that it does not close; a result over 8 times the
text plus 64 KiB.

## Known limits by dialect

The dialect is not known, so where they differ the cautious reading wins.

- MySQL: the rest of a line from `#` or `--` is left as it is, also where
  `#` or `--1` is not a comment.
- PostgreSQL: the same holds after the operators `#`, `#>` and `#>>`, so
  what follows them on the line is not laid out.
- SQL Server: without `;`, statements other than those above can be joined
  to the line before. `#temp` keeps the rest of its line as it is.
- SQL Server and arrays: `[a'b]` followed later by another quote can be
  refused.
- PL/SQL and T-SQL blocks: only the parts between `;` that begin like a
  query are laid out.
- A column named like a keyword (`values`, `limit`, `offset`, `window`)
  can start a line.
- Messages are in English: the context gives no interface language.
