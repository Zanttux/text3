### Editing
- Line bookmarks (Edit › Bookmarks): Toggle Bookmark (Cmd/Ctrl+F2), Next
  (F2) and Previous Bookmark (Shift+F2) with wrap-around, Go to
  Bookmark… (a filterable list of the marked lines) and Clear Bookmarks,
  with Notepad++'s keys. A dot beside the line number shows a bookmark.
  Bookmarks move with the text as you edit, disappear with a deleted
  line, and come back with the session.

## Status
- Line bookmarks (roadmap Could): `Document::map_since` (bounded log of
  recent edits, also through undo/redo; test) — the foundation for
  positions that follow edits (incremental wrap later); `linemarks.rs`
  (line start + next line start mapped through it; a collapsed pair = a
  deleted line; merges; tests); `Tab::marks`, session `bookmarks=`
  (tests); Edit › Bookmarks submenu, Mod+F2 / F2 / Shift+F2, Notepad++
  importer ids 43005–43008; gutter dot without changing the gutter
  width; disabled in grid/tree and preview-only. G1 designer review:
  approve with changes, all done.
