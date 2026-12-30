### Changed
- Find in Folder and Go to Anything leave out what `.gitignore` files and `.git/info/exclude` name, and say how many items that was. **Search ignored files** in the Find in Folder panel brings them back, together with build folders such as `target`, which were always left out before (#1137).

## Status
- #1137: listing 50,000 files in 100 folders took 97 ms with 180 patterns and 90 ms without (release build, macOS). `gitignore.rs` is our own reader, compared with `git check-ignore --no-index` on a fixture tree and on 250 sets of made-up patterns. A tracked file that a pattern names is left out too; `core.excludesFile` is not read; case counts as on the system's usual disks, not as `core.ignorecase` says. An ignore file is read up to 256 KiB and 2,000 wildcard patterns; that it was cut is not told. On macOS a name stored with separate accents is not matched by a pattern with composed letters. A `.git` file that names a share on another computer is not followed.
