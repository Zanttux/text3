# SQL formatter: the code of an example extension (#1014)

The text command "Format SQL" of extension API 1 (ADR 0007): query in,
query or message out. No dependencies, no host imports, no permissions.
This folder is its own Cargo workspace; nothing of it is in the app.

It is not yet an installable package: there is no `package.toml` with the
module beside it.

## Test

    cargo test --locked
    cargo clippy --all-targets --locked -- -D warnings
    cargo fmt --check

## Build

    rustup target add wasm32-unknown-unknown
    cargo build --release --locked --target wasm32-unknown-unknown

The module is `target/wasm32-unknown-unknown/release/sql_format.wasm`; in a
package it is `code/commands.wasm`, with `api = 1` and
`command.1 = Format SQL` in `package.toml`. Packaging it is the second half
of #1014.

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
- `[` opens a quoted name, or a subscript;
- `\` and a line beginning with `rem`, `remark` or `prompt` are a client
  program's, to the end of the line, or SQL.

A combination is read only where it could differ, so a text without these
marks is read once, and `-- a comment` or `'http://x'` add no reading. All
readings together may read 3 MiB; past that the text is refused.

White space changes only where all readings agree, byte for byte, on what is
inside a string, a name, a comment or brackets. From where they differ, the
line is kept as it is, its line break included; what comes before on the line
is laid out. A reading that leaves something open at the end of the text is
dropped, as no query of its dialect; if none is left, the text is refused.
In addition:

- After a `#`, `--`, `//` or `\` that any reading finds outside a string, no
  line break is added or removed on that line: whatever a reading takes for a
  comment stays the same.
- Nothing is put between two pieces that any reading takes for one.

A text that has nowhere left to break comes back as it is, without a message.

## Lines of client programs with an open quote

A client program may read such a line its own way, so where a string starts
after it is not known. The whole text is refused, with the line's number, when
a line leaves a `'`, `"` or backquote open and it

- is one a client program may read as its command (see below; also `!`),
- begins with `set` where a statement could begin, or
- has a `\` outside quotation marks, as in `select 1 \echo it's`, with its
  strings read with and without backslash escapes.

A text whose result would have such a line is refused too.

Quotes are paired on the line alone, so this also refuses some plain SQL, for
example a line inside a long string that begins with `:` and has one quote.
The data of `COPY ... FROM stdin` is not checked.

## Assumed in every reading

A dialect that differs here can have a string changed by the layout. Two of
these are read as PostgreSQL reads them in every reading:

- `$a$` quotes. In MySQL, where it is a name, in
  `select $a$, 'x  y', $a$ from t` the middle would be laid out as part of a
  dollar quote and what follows read wrongly.
- `e'C:\'` has escapes. Where `e` is a column and `'C:\'` a whole string, what
  follows is read as inside the string.

- `'` and `"` open a string or a name, and two in a row are one quote inside.
- A backquoted name has no backslash escapes (BigQuery's are not read).
- `$tag$` at the start of a piece quotes, as in PostgreSQL; it is not the
  start of a name, which MySQL would allow.
- `E'...'` has backslash escapes, and `q'[...]'` is Oracle's quote; neither
  is read as a column name followed by a string.
- Triple-quoted strings (`'''` in BigQuery) are not known.
- A line ends at CR or LF, also one that ends a comment.
- White space is space, tab, CR, LF, vertical tab and form feed.
- The data of `COPY ... FROM stdin` runs to the line `\.`.

## What else is kept as it is

- Statements that do not begin with `select`, `with`, `insert`, `update`,
  `delete` or `(select`: `create table`, `grant`, `merge`, `replace`,
  procedure bodies, text that is not SQL. `explain ...` and
  `create view ... as` are laid out from the query on. A statement without
  `;` ends where the next line begins with a word such as `create`, `drop`
  or `update` in the first column, or at a client program's line.
- Quoted text: `'...'`, `"..."`, backquotes, `[...]` (names and array
  subscripts alike), dollar quotes, comments.
- A line that a client program may read as its command: `/` alone, or one
  beginning with `\`, `:`, `@`, `!!`, `.`, `go`, `exit`, `spool`, `exec`,
  `use` and the like (`src/client.rs`). The layout never starts a line that
  begins so, or leaves a `/` alone on one. A line break before `set` stays.
- A text with a MySQL `DELIMITER` line is not touched at all.

## Refused, with the text unchanged

A text over 1 MiB; one whose readings would read more than 3 MiB in all; a
string, quoted name, bracket, dollar quote or comment that no reading closes;
a `*/` or `]` that closes nothing in any reading; an open quote on a line of a
client program (above); a result over 8 times the
text plus 64 KiB.

## Speed and memory

Measured 2026-12-31 on an Apple M5, the module built as above (81 KB, loads
in 2 ms) and run in `text3-sandbox` with its default limits (4,000 M fuel,
10 s, 64 MiB). One run each.

| Text | Size | Time | Fuel |
|---|---|---|---|
| One query | 298 B | 0.5 ms | 0.1 M |
| Queries | 10 KB | 9 ms | 4.5 M |
| Queries | 100 KB | 89 ms | 45 M |
| Queries | 1 MiB | 0.9 s | 461 M |
| `select a,a,...` | 1 MiB | 3 s | 1,563 M |
| `(((...` | 1 MiB | 2 s | 844 M |
| A list read three ways | 1 MiB | 4 s | 1,875 M |
| A list read four ways | 768 KiB | 3 s | 1,531 M |

The last but one is the worst found. `opt-level = "z"` made the module 62 KB
and 4 to 5 times slower. The worst heap peak in `tests/memory.rs`, natively,
is 28 MiB.

To repeat: build the module, and in a crate of your own that depends on
`crates/text3-sandbox` load it with `Sandbox::load(&bytes, Limits::default())`
and call `run(1, text, &context, &Cancel::new())` around a clock, in a
release build. Fuel is the smallest `Limits::fuel` that does not give
`Error::OutOfFuel`, found by bisection. The texts above are one query or unit
repeated up to the size; the queries that are read in several ways start with
the line `select 1 #a--x` or `select a [b-c] --x`.

## Other limits

- SQL Server: without `;`, statements other than those above can be joined
  to the line before.
- PL/SQL and T-SQL blocks: only the parts between `;` that begin like a
  query are laid out.
- A column named like a keyword (`values`, `limit`, `offset`, `window`)
  can start a line.
- A result can be over 1 MiB, and is then not taken a second time.
- Messages are in English: the context gives no interface language.
