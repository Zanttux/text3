### Folder sidebar
- View › Folder Sidebar (Cmd/Ctrl+Shift+B) shows the files of the project
  folder as a tree at the far left; File › Open Folder… chooses the folder.
  Hidden until you open it. Click a file to open it, a folder to expand it;
  the arrow keys, Return, Escape and typing a name work from the keyboard,
  and the right-click menu has Open in Other Pane, Copy File Path and Show
  in Finder/Explorer. View › Reveal Active File in Sidebar finds the current
  file. The sidebar, Find in Folder and Go to Anything share one project
  folder, remembered for the next start. Hidden files and build folders
  (node_modules, target …) are left out, as in Find in Folder. File › Local
  History and Clear Local History are now in a Local History submenu.

## Status
- Folder sidebar (roadmap Should): `text3_app::foldertree` (one folder
  listed per expansion on a background thread, hidden and SKIP_DIRS left
  out, natural sort, 5,000 entries per folder with "… and N more", reveal,
  refresh keeping expansion and selection; tests) and `sidebar.rs` (shared
  ToolBar header with Open Folder…, Refresh, close; empty and no-access
  states; one focus stop with Up/Down/Left/Right/Home/End/Enter/Escape,
  type-ahead resetting after 1 s, Shift+F10 menu; AccessKit Tree/TreeItem
  with level, expanded, selected; Loading row after 300 ms, announced).
  `Region::Sidebar` first in the F6 order; settings `project_folder` and
  `sidebar_open`; the project folder is Find in Folder's root restored at
  start, so Go to Anything uses it too; nothing is listed while the sidebar
  is hidden. File › Local History and Clear Local History moved into a
  one-level submenu to keep File at 20 entries. G1 designer review: approve
  with changes, all done (Cmd/Ctrl+Shift+B, single click opens files and
  toggles folders, arrows never open, one term "Open Folder…", empty-state
  and no-access wording, existing Copy File Path / Show in labels, F6 order,
  plural "… and N more", AccessKit test, unified project folder, reworded
  goto-anything-no-folder). Not done: startup/idle RSS measurement with
  the sidebar hidden (no code runs then: only two settings fields are
  read); store-build access relies on the existing remembered bookmarks.
