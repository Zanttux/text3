### Fixed
- Local history no longer misses the version from before a save when two saves follow each other closely (Windows).

## Status
- Local history (#1072): the history folder is named by the file's real path, which the background thread asked for while the next save could be replacing the file; on Windows that fails for a moment and the version went to another folder. The path is now settled when the save is made. Test `record_is_filed_right_while_the_file_is_away`; first seen as a random failure of `save_then_history_lists_original_and_saved` on Windows CI.
