# Extension packages

Each folder here is one extension package: data only, no code. The website
build packs it for [text3.app/extensions.html](https://text3.app/extensions.html).
To add one, use the [Share an extension](https://github.com/Zanttux/text3/issues/new?template=share-extension.yml)
form or open a pull request with the folder. The rules are in the wiki page
"Extension packages", section "Share an extension"; `python3 website/extensions.py`
checks most of them, and the app's own tests install every package.

The page shows what each package does to one short file,
`website/samples/<package>/<file>` (for a recipe, a file with the recipe's
file name). After adding one, write `website/samples.json` with
`TEXT3_WRITE_SAMPLES=1 cargo test -p text3-app --bin text3 the_website_samples`.
