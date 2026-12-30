# Extension packages

Each folder here is one extension package: data only, no code. The website
build packs it for [text3.app/extensions.html](https://text3.app/extensions.html).
To add one, use the [Share an extension](https://github.com/Zanttux/text3/issues/new?template=share-extension.yml)
form or open a pull request with the folder. The rules are in the wiki page
"Extension packages", section "Share an extension"; `python3 website/extensions.py`
checks most of them, and the app's own tests install every package.
