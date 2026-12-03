# Contributing and translating

Text³ welcomes bug reports, ideas, translations and code. Contributions
are accepted under the project's licence, the Mozilla Public License
2.0. There is no contributor licence agreement.

## Report a bug or suggest an idea

Open an issue on [GitHub](https://github.com/Zanttux/text3/issues/new/choose).
The [[Troubleshooting]] page lists what a good bug report includes.
Never attach private files or secrets; a small made-up example is best.

## Improve a translation

Text³'s interface texts are in the `locales` folder, one folder per
language, each with one file: for example `locales/de-DE/main.ftl` for
German. The files use [Fluent](https://projectfluent.org), a simple
`id = text` format:

```
menu-file = Datei
file-open = Öffnen…
```

English (`locales/en-US/main.ftl`) is the reference. Finnish is a draft,
and the other 24 languages are machine translations that wait for
review by native speakers, so corrections are especially welcome.

To correct a translation:

1. Find the message in your language's `main.ftl`. The same `id` in the
   English file shows the original text.
2. Change only the text after `=`. Keep the `id`, and keep variables
   such as `{ $name }` exactly as they are.
3. Some messages have forms for different numbers (`[one]`,
   `*[other]`). Keep the structure; your language may need other
   forms, such as `[few]` or `[many]`.
4. Open a pull request. Say which messages you checked, and whether you
   checked them in the running app.

A language counts as reviewed when a fluent speaker has checked every
message in the running app. The comment on the first line of each file
says whether that has happened yet.

Automatic checks make sure that every file can be read, uses only
messages that exist in English, and keeps the same variables.

A new language needs a new folder with a full `main.ftl`, and an entry
for the Windows installer. Please open an issue first.

## Improve this wiki

The wiki pages are written in the repository, in `docs/wiki`, and
changed through pull requests like the code. Editing on the wiki itself
is restricted to collaborators. The tests check that shortcuts, menu
paths, settings and theme examples on these pages match the
application.

## Contribute code

1. For anything larger than a small fix, open an issue first, so the
   change can be discussed.
2. Add tests. Use made-up test files, never private documents.
3. Put every text that users see in `locales/en-US/main.ftl` and use its
   message `id` in the code; do not join translated pieces into
   sentences. Add the message to all 26 `locales/*/main.ftl` files; a
   machine translation is fine. If you cannot, say so in the pull
   request, and the maintainer will add machine translations before
   merging.
4. Run the checks on [[Build from source]] before opening a pull
   request.
5. Add a short changelog fragment instead of editing `CHANGELOG.md`;
   the format is in
   [CONTRIBUTING.md](https://github.com/Zanttux/text3/blob/main/CONTRIBUTING.md#changelog-fragment).
6. Say in the pull request if you used AI assistance or code from
   elsewhere.

Every pull request is reviewed and must pass the automated checks on
Windows, macOS and Linux before it is merged. Critique code, not
people: see the project's code of conduct.
