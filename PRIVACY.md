# Privacy commitments
Text³ is designed for offline use. No advertising, analytics, mandatory accounts or telemetry. File contents remain local unless a user explicitly invokes a future network feature with informed consent. Remote Markdown resources are never loaded (images from the web are shown as a note; local images only from the document's folder); do not execute embedded scripts. Unsaved text is checkpointed locally for crash recovery: macOS
`~/Library/Application Support/text3/Recovery`, Windows
`%LOCALAPPDATA%\text3\Recovery`, Linux `$XDG_DATA_HOME/text3/recovery`
(set `TEXT3_RECOVERY_DIR` to change it; the earlier variable name still works). Files are plain text, readable
only by your user account on macOS and Linux, and deleted when the document
is saved or its changes are discarded. They are not encrypted. Settings are stored in `settings` in the same per-user folder (Windows:
`%APPDATA%\text3`, Linux: `$XDG_CONFIG_HOME/text3`; `TEXT3_CONFIG_DIR` overrides it). The list of open file paths is stored next to
that folder (`session`) to reopen them on the next launch. Crash reports stay local and require explicit review before sharing. Local history: when you save, Text³ keeps a copy of the saved file in
its data folder (next to crash recovery), readable only by your user
account on macOS and Linux, unencrypted. Up to 50 versions per file are
kept for 30 days; files over 10 MB are skipped. Turn it off in Settings;
File > Clear Local History deletes all copies.

Earlier versions (published under the previous name): on its first start
Text³ copies their folders (settings, macros, themes, recent files, crash
recovery, session and local history) into its own folders, without
overwriting anything already there, and leaves the earlier folders
unchanged. Nothing is sent anywhere; delete the old folders yourself once
you no longer need the earlier version.

Update checks: Text³ contacts the network only when you choose "Check
for Updates", or choose Stable releases or Nightly builds under "Check for
updates" in Settings › General (Off by default; on first start you are
asked once, with the box unticked). It then sends one HTTPS request to
api.github.com, at most once a day for the automatic check: for the
newest Text³ release, or with Nightly builds for the `nightly` build,
identifying itself as `Text3/<version>`; nothing about you or your files
is sent. Text³ does not download or install anything by itself. GitHub's own privacy policy applies to that request. GitHub and sponsor platforms have their own privacy policies. This is a design commitment, not a claim about unimplemented software.
