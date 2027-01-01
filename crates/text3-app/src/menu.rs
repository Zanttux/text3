//! Application menus. macOS gets the native menu bar; other platforms use
//! an in-window menu bar until native menus are verified there.

use eframe::egui::{self, Key, KeyboardShortcut, Modifiers};
use text3_app::keymap::{Binding, Chord, Keymap, Mods};

/// Whether File › Print… exists here (docs/adr/0005-printing.md): macOS,
/// Windows, and Linux with GTK 3 installed (#538). Where it does, Mod+P
/// prints and Go to Anything is Mod+T.
pub fn prints() -> bool {
    text3_platform::print::available()
}

/// Whether File › Export as PDF… exists (#537): where Text³ prints, except
/// the Mac App Store build until the export is checked in its sandbox.
/// The Microsoft Store MSIX exports as any Windows build does (#687).
pub fn exports() -> bool {
    exports_with(prints(), text3_app::MAC_STORE)
}

/// [`exports`] for a build that prints or not, inside the Mac App Store
/// sandbox or not.
fn exports_with(prints: bool, mac_store: bool) -> bool {
    prints && !mac_store
}

/// Everything a menu item can do. Both menu implementations emit these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    New,
    Open,
    Save,
    SaveAs,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    DuplicateLine,
    JoinLines,
    DeleteLine,
    MoveLineUp,
    MoveLineDown,
    CloseTab,
    ReopenTab,
    NextTab,
    PrevTab,
    MoveTabLeft,
    MoveTabRight,
    Find,
    FindNext,
    FindPrev,
    Replace,
    Settings,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    CommandPalette,
    MarkdownSource,
    MarkdownSplit,
    MarkdownPreview,
    JsonValidate,
    JsonFormat,
    JsonMinify,
    SortLines,
    SortLinesDesc,
    SortLinesNatural,
    SortLinesIgnoringCase,
    UniqueLines,
    TrimTrailing,
    UpperCase,
    LowerCase,
    TitleCase,
    CamelCase,
    PascalCase,
    SnakeCase,
    KebabCase,
    ConstantCase,
    Base64Encode,
    Base64Decode,
    UrlEncode,
    UrlDecode,
    TimestampUtc,
    TimestampLocal,
    InsertUuid,
    ToLf,
    ToCrLf,
    FolderSidebar,
    OpenFolder,
    RevealInSidebar,
    LogFollow,
    CompareIgnoreWhitespace,
    IndentDefault,
    IndentSpaces,
    IndentTabs,
    IndentWidth2,
    IndentWidth4,
    IndentWidth8,
    IndentToSpaces,
    IndentToTabs,
    IndentSettings,
    ChooseLanguage,
    /// The web or mail address at the caret, after a question (#1194).
    OpenLink,
    CompareTabs,
    StructuredView,
    ReopenWithEncoding,
    SaveWithEncoding,
    Fold,
    Unfold,
    UnfoldAll,
    FindInFolder,
    CheckUpdates,
    LocalHistory,
    ClearHistory,
    OpenLog,
    PinTab,
    UnpinTab,
    OpenLanguagesFolder,
    OpenExtensionsFolder,
    InstallExtensionFolder,
    InstallExtensionFile,
    /// Settings › Extensions (#945).
    ManageExtensions,
    /// Pick a text command of an installed extension and run it (#1211).
    #[cfg(feature = "extension-code")]
    RunExtensionCommand,
    ExportSettings,
    ImportSettings,
    AddCursorAbove,
    AddCursorBelow,
    AddCursorsToLineEnds,
    WordWrap,
    CheckSpelling,
    NextSpellingError,
    PrevSpellingError,
    Minimap,
    InvisibleCharacters,
    IndentGuides,
    ColumnGuide,
    /// Toggle the Vim key mode (#959).
    VimMode,
    Outline,
    DistractionFree,
    GoToLine,
    GoToHeading,
    GoToMatchingBracket,
    SelectInsideBrackets,
    ToggleBookmark,
    NextBookmark,
    PrevBookmark,
    NextChange,
    PrevChange,
    StageChange,
    DiscardChange,
    GoToBookmark,
    ClearBookmarks,
    GotoAnything,
    SelectNextOccurrence,
    SkipOccurrence,
    SelectAllOccurrences,
    InsertAtCursors,
    RecordMacro,
    PlayMacro,
    PlayMacroTimes,
    SaveMacro,
    PlaySavedMacro,
    DeleteSavedMacro,
    RunRecipe,
    NewRecipe,
    EditRecipe,
    CopyExampleRecipe,
    SaveRecipe,
    OpenRecipesFolder,
    CompareSaved,
    CompareCommitted,
    CompareClipboard,
    CompareFile,
    SplitEditor,
    SplitDown,
    ClosePane,
    FocusNextPane,
    FocusPrevPane,
    FocusNextRegion,
    FocusPrevRegion,
    About,
    XmlValidate,
    XmlFormat,
    YamlValidate,
    OpenRecent,
    SaveAll,
    Revert,
    ToggleComment,
    CompleteWord,
    MdBold,
    MdItalic,
    MdCode,
    MdLink,
    MdHeading,
    MdBullet,
    MdNumbered,
    MdTask,
    MdQuote,
    IndentLines,
    OutdentLines,
    CloseOthers,
    CloseAll,
    CopyPath,
    Reveal,
    /// Rename the active tab's file in the folder sidebar (#928); no menu
    /// entry, no shortcut: the palette and the sidebar's F2.
    RenameFile,
    Toolbar,
    Print,
    ExportPdf,
    /// The user guide (the wiki's front page), after a confirmation (#1100).
    Help,
    /// Settings › Keyboard shortcuts.
    KeyboardShortcuts,
    /// The issue tracker's forms, after a confirmation.
    ReportProblem,
    /// The Support window with its purchases (#1262), in builds that have a
    /// store to buy from.
    Support,
}

impl MenuAction {
    pub const ALL: [MenuAction; 184 + cfg!(feature = "extension-code") as usize] = [
        Self::New,
        Self::Open,
        Self::Save,
        Self::SaveAs,
        Self::Quit,
        Self::Undo,
        Self::Redo,
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::SelectAll,
        Self::DuplicateLine,
        Self::JoinLines,
        Self::DeleteLine,
        Self::MoveLineUp,
        Self::MoveLineDown,
        Self::CloseTab,
        Self::ReopenTab,
        Self::NextTab,
        Self::PrevTab,
        Self::MoveTabLeft,
        Self::MoveTabRight,
        Self::Find,
        Self::FindNext,
        Self::FindPrev,
        Self::Replace,
        Self::Settings,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomReset,
        Self::CommandPalette,
        Self::MarkdownSource,
        Self::MarkdownSplit,
        Self::MarkdownPreview,
        Self::JsonValidate,
        Self::JsonFormat,
        Self::JsonMinify,
        Self::SortLines,
        Self::SortLinesDesc,
        Self::SortLinesNatural,
        Self::SortLinesIgnoringCase,
        Self::UniqueLines,
        Self::TrimTrailing,
        Self::UpperCase,
        Self::LowerCase,
        Self::TitleCase,
        Self::CamelCase,
        Self::PascalCase,
        Self::SnakeCase,
        Self::KebabCase,
        Self::ConstantCase,
        Self::Base64Encode,
        Self::Base64Decode,
        Self::UrlEncode,
        Self::UrlDecode,
        Self::TimestampUtc,
        Self::TimestampLocal,
        Self::InsertUuid,
        Self::ToLf,
        Self::ToCrLf,
        Self::FolderSidebar,
        Self::OpenFolder,
        Self::RevealInSidebar,
        Self::LogFollow,
        Self::CompareIgnoreWhitespace,
        Self::IndentDefault,
        Self::IndentSpaces,
        Self::IndentTabs,
        Self::IndentWidth2,
        Self::IndentWidth4,
        Self::IndentWidth8,
        Self::IndentToSpaces,
        Self::IndentToTabs,
        Self::IndentSettings,
        Self::ChooseLanguage,
        Self::OpenLink,
        Self::CompareTabs,
        Self::StructuredView,
        Self::ReopenWithEncoding,
        Self::SaveWithEncoding,
        Self::Fold,
        Self::Unfold,
        Self::UnfoldAll,
        Self::FindInFolder,
        Self::CheckUpdates,
        Self::LocalHistory,
        Self::ClearHistory,
        Self::OpenLog,
        Self::PinTab,
        Self::UnpinTab,
        Self::OpenLanguagesFolder,
        Self::OpenExtensionsFolder,
        Self::InstallExtensionFolder,
        Self::InstallExtensionFile,
        Self::ManageExtensions,
        #[cfg(feature = "extension-code")]
        Self::RunExtensionCommand,
        Self::ExportSettings,
        Self::ImportSettings,
        Self::AddCursorAbove,
        Self::AddCursorBelow,
        Self::AddCursorsToLineEnds,
        Self::WordWrap,
        Self::CheckSpelling,
        Self::NextSpellingError,
        Self::PrevSpellingError,
        Self::Minimap,
        Self::InvisibleCharacters,
        Self::IndentGuides,
        Self::ColumnGuide,
        Self::VimMode,
        Self::Outline,
        Self::DistractionFree,
        Self::GoToLine,
        Self::GoToHeading,
        Self::GoToMatchingBracket,
        Self::SelectInsideBrackets,
        Self::ToggleBookmark,
        Self::NextBookmark,
        Self::PrevBookmark,
        Self::NextChange,
        Self::PrevChange,
        Self::StageChange,
        Self::DiscardChange,
        Self::GoToBookmark,
        Self::ClearBookmarks,
        Self::GotoAnything,
        Self::SelectNextOccurrence,
        Self::SkipOccurrence,
        Self::SelectAllOccurrences,
        Self::InsertAtCursors,
        Self::RecordMacro,
        Self::PlayMacro,
        Self::PlayMacroTimes,
        Self::SaveMacro,
        Self::PlaySavedMacro,
        Self::DeleteSavedMacro,
        Self::RunRecipe,
        Self::NewRecipe,
        Self::EditRecipe,
        Self::CopyExampleRecipe,
        Self::SaveRecipe,
        Self::OpenRecipesFolder,
        Self::CompareSaved,
        Self::CompareCommitted,
        Self::CompareClipboard,
        Self::CompareFile,
        Self::SplitEditor,
        Self::SplitDown,
        Self::ClosePane,
        Self::FocusNextPane,
        Self::FocusPrevPane,
        Self::FocusNextRegion,
        Self::FocusPrevRegion,
        Self::About,
        Self::Help,
        Self::KeyboardShortcuts,
        Self::ReportProblem,
        Self::Support,
        Self::XmlValidate,
        Self::XmlFormat,
        Self::YamlValidate,
        Self::OpenRecent,
        Self::SaveAll,
        Self::Revert,
        Self::ToggleComment,
        Self::CompleteWord,
        Self::MdBold,
        Self::MdItalic,
        Self::MdCode,
        Self::MdLink,
        Self::MdHeading,
        Self::MdBullet,
        Self::MdNumbered,
        Self::MdTask,
        Self::MdQuote,
        Self::IndentLines,
        Self::OutdentLines,
        Self::CloseOthers,
        Self::CloseAll,
        Self::CopyPath,
        Self::Reveal,
        Self::RenameFile,
        Self::Toolbar,
        Self::Print,
        Self::ExportPdf,
    ];

    /// Stable identifier used for native menu item ids.
    fn id(self) -> &'static str {
        match self {
            Self::New => "file.new",
            Self::Open => "file.open",
            Self::Save => "file.save",
            Self::SaveAs => "file.save-as",
            Self::Quit => "app.quit",
            Self::Undo => "edit.undo",
            Self::Redo => "edit.redo",
            Self::Cut => "edit.cut",
            Self::Copy => "edit.copy",
            Self::Paste => "edit.paste",
            Self::SelectAll => "edit.select-all",
            Self::DuplicateLine => "edit.duplicate-line",
            Self::JoinLines => "edit.join-lines",
            Self::DeleteLine => "edit.delete-line",
            Self::MoveLineUp => "edit.move-line-up",
            Self::MoveLineDown => "edit.move-line-down",
            Self::CloseTab => "file.close-tab",
            Self::ReopenTab => "file.reopen-tab",
            Self::NextTab => "window.next-tab",
            Self::PrevTab => "window.prev-tab",
            Self::MoveTabLeft => "window.move-tab-left",
            Self::MoveTabRight => "window.move-tab-right",
            Self::Find => "edit.find",
            Self::FindNext => "edit.find-next",
            Self::FindPrev => "edit.find-prev",
            Self::Replace => "edit.replace",
            Self::Settings => "app.settings",
            Self::ZoomIn => "view.zoom-in",
            Self::ZoomOut => "view.zoom-out",
            Self::ZoomReset => "view.zoom-reset",
            Self::CommandPalette => "view.command-palette",
            Self::MarkdownSource => "view.markdown-source",
            Self::MarkdownSplit => "view.markdown-split",
            Self::MarkdownPreview => "view.markdown-preview",
            Self::JsonValidate => "tools.json-validate",
            Self::JsonFormat => "tools.json-format",
            Self::JsonMinify => "tools.json-minify",
            Self::SortLines => "tools.sort-lines",
            Self::SortLinesDesc => "tools.sort-lines-desc",
            Self::SortLinesNatural => "tools.sort-lines-natural",
            Self::SortLinesIgnoringCase => "tools.sort-lines-ignoring-case",
            Self::UniqueLines => "tools.unique-lines",
            Self::TrimTrailing => "tools.trim-trailing",
            Self::UpperCase => "tools.upper-case",
            Self::LowerCase => "tools.lower-case",
            Self::TitleCase => "tools.title-case",
            Self::CamelCase => "tools.camel-case",
            Self::PascalCase => "tools.pascal-case",
            Self::SnakeCase => "tools.snake-case",
            Self::KebabCase => "tools.kebab-case",
            Self::ConstantCase => "tools.constant-case",
            Self::Base64Encode => "tools.base64-encode",
            Self::Base64Decode => "tools.base64-decode",
            Self::UrlEncode => "tools.url-encode",
            Self::UrlDecode => "tools.url-decode",
            Self::TimestampUtc => "tools.timestamp-utc",
            Self::TimestampLocal => "tools.timestamp-local",
            Self::InsertUuid => "tools.uuid-insert",
            Self::ToLf => "tools.to-lf",
            Self::ToCrLf => "tools.to-crlf",
            Self::FolderSidebar => "view.folder-sidebar",
            Self::OpenFolder => "file.open-folder",
            Self::RevealInSidebar => "view.reveal-in-sidebar",
            Self::LogFollow => "view.log-follow",
            Self::CompareIgnoreWhitespace => "view.compare-ignore-whitespace",
            Self::IndentDefault => "tools.indent-default",
            Self::IndentSpaces => "tools.indent-spaces",
            Self::IndentTabs => "tools.indent-tabs",
            Self::IndentWidth2 => "tools.indent-width-2",
            Self::IndentWidth4 => "tools.indent-width-4",
            Self::IndentWidth8 => "tools.indent-width-8",
            Self::IndentToSpaces => "tools.indent-to-spaces",
            Self::IndentToTabs => "tools.indent-to-tabs",
            Self::IndentSettings => "tools.indent-settings",
            Self::ChooseLanguage => "tools.choose-language",
            Self::OpenLink => "tools.open-link",
            Self::CompareTabs => "tools.compare",
            Self::StructuredView => "view.structured",
            Self::ReopenWithEncoding => "file.reopen-encoding",
            Self::SaveWithEncoding => "file.save-encoding",
            Self::Fold => "view.fold",
            Self::Unfold => "view.unfold",
            Self::UnfoldAll => "view.unfold-all",
            Self::FindInFolder => "edit.find-in-folder",
            Self::CheckUpdates => "app.check-updates",
            Self::LocalHistory => "file.local-history",
            Self::ClearHistory => "file.clear-history",
            Self::OpenLog => "file.open-log",
            Self::PinTab => "window.pin-tab",
            Self::UnpinTab => "window.unpin-tab",
            Self::OpenLanguagesFolder => "view.open-languages-folder",
            Self::OpenExtensionsFolder => "tools.open-extensions-folder",
            Self::InstallExtensionFolder => "tools.install-extension-folder",
            Self::InstallExtensionFile => "tools.install-extension-file",
            Self::ManageExtensions => "tools.manage-extensions",
            #[cfg(feature = "extension-code")]
            Self::RunExtensionCommand => "tools.run-extension-command",
            Self::ExportSettings => "tools.export-settings",
            Self::ImportSettings => "tools.import-settings",
            Self::AddCursorAbove => "edit.add-cursor-above",
            Self::AddCursorBelow => "edit.add-cursor-below",
            Self::AddCursorsToLineEnds => "edit.add-cursors-to-line-ends",
            Self::WordWrap => "view.word-wrap",
            Self::CheckSpelling => "view.check-spelling",
            Self::NextSpellingError => "edit.next-spelling-error",
            Self::PrevSpellingError => "edit.prev-spelling-error",
            Self::Minimap => "view.minimap",
            Self::InvisibleCharacters => "view.invisible-characters",
            Self::IndentGuides => "view.indent-guides",
            Self::ColumnGuide => "view.column-guide",
            Self::VimMode => "tools.vim-mode",
            Self::Outline => "view.outline",
            Self::DistractionFree => "view.distraction-free",
            Self::GoToLine => "edit.go-to-line",
            Self::GoToHeading => "edit.go-to-heading",
            Self::GoToMatchingBracket => "edit.go-to-matching-bracket",
            Self::SelectInsideBrackets => "edit.select-inside-brackets",
            Self::ToggleBookmark => "edit.toggle-bookmark",
            Self::NextBookmark => "edit.next-bookmark",
            Self::PrevBookmark => "edit.prev-bookmark",
            Self::NextChange => "edit.next-change",
            Self::PrevChange => "edit.prev-change",
            Self::StageChange => "edit.stage-change",
            Self::DiscardChange => "edit.discard-change",
            Self::GoToBookmark => "edit.go-to-bookmark",
            Self::ClearBookmarks => "edit.clear-bookmarks",
            Self::GotoAnything => "edit.goto-anything",
            Self::SelectNextOccurrence => "edit.select-next-occurrence",
            Self::SkipOccurrence => "edit.skip-occurrence",
            Self::SelectAllOccurrences => "edit.select-all-occurrences",
            Self::InsertAtCursors => "edit.insert-at-cursors",
            Self::RecordMacro => "tools.record-macro",
            Self::PlayMacro => "tools.play-macro",
            Self::PlayMacroTimes => "tools.play-macro-times",
            Self::SaveMacro => "tools.save-macro",
            Self::PlaySavedMacro => "tools.play-saved-macro",
            Self::DeleteSavedMacro => "tools.delete-saved-macro",
            Self::RunRecipe => "tools.run-recipe",
            Self::NewRecipe => "tools.new-recipe",
            Self::EditRecipe => "tools.edit-recipe",
            Self::CopyExampleRecipe => "tools.copy-example-recipe",
            Self::SaveRecipe => "tools.save-recipe",
            Self::OpenRecipesFolder => "tools.open-recipes-folder",
            Self::CompareSaved => "tools.compare-saved",
            Self::CompareClipboard => "tools.compare-clipboard",
            Self::CompareCommitted => "tools.compare-committed",
            Self::CompareFile => "tools.compare-file",
            // Kept from when it was the only split, for saved shortcuts.
            Self::SplitEditor => "view.split-editor",
            Self::SplitDown => "view.split-down",
            Self::ClosePane => "view.close-pane",
            Self::FocusNextPane => "view.focus-next-pane",
            Self::FocusPrevPane => "view.focus-prev-pane",
            Self::FocusNextRegion => "view.focus-next-region",
            Self::FocusPrevRegion => "view.focus-prev-region",
            Self::About => "app.about",
            Self::Help => "app.help",
            Self::KeyboardShortcuts => "app.keyboard-shortcuts",
            Self::ReportProblem => "app.report-problem",
            Self::Support => "app.support",
            Self::XmlValidate => "tools.xml-validate",
            Self::XmlFormat => "tools.xml-format",
            Self::YamlValidate => "tools.yaml-validate",
            Self::OpenRecent => "file.open-recent",
            Self::SaveAll => "file.save-all",
            Self::Revert => "file.revert",
            Self::ToggleComment => "edit.toggle-comment",
            Self::CompleteWord => "edit.complete-word",
            Self::MdBold => "edit.md-bold",
            Self::MdItalic => "edit.md-italic",
            Self::MdCode => "edit.md-code",
            Self::MdLink => "edit.md-link",
            Self::MdHeading => "edit.md-heading",
            Self::MdBullet => "edit.md-bullet",
            Self::MdNumbered => "edit.md-numbered",
            Self::MdTask => "edit.md-task",
            Self::MdQuote => "edit.md-quote",
            Self::IndentLines => "edit.indent",
            Self::OutdentLines => "edit.outdent",
            Self::CloseOthers => "file.close-others",
            Self::CloseAll => "file.close-all",
            Self::CopyPath => "file.copy-path",
            Self::Print => "file.print",
            Self::ExportPdf => "file.export-pdf",
            Self::Reveal => "file.reveal",
            Self::RenameFile => "file.rename",
            Self::Toolbar => "view.toolbar",
        }
    }

    /// The command with stable id `id` (the keymap's and the toolbar's).
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.id() == id)
    }

    /// Whether this build has the command: store builds have no update
    /// check, and Print and Export as PDF only where the system can. The
    /// palette, the toolbar and its default set ask here.
    pub fn available(self) -> bool {
        !(text3_app::STORE && self == Self::CheckUpdates)
            && !(text3_app::MAC_STORE && self == Self::StageChange)
            && (purchases() || self != Self::Support)
            && (prints() || self != Self::Print)
            && (exports() || self != Self::ExportPdf)
    }

    /// Localization message ID for the item label.
    pub fn label_id(self) -> &'static str {
        match self {
            Self::New => "file-new",
            Self::Open => "file-open",
            Self::Save => "file-save",
            Self::SaveAs => "file-save-as",
            Self::Quit => "app-quit",
            Self::Undo => "edit-undo",
            Self::Redo => "edit-redo",
            Self::Cut => "edit-cut",
            Self::Copy => "edit-copy",
            Self::Paste => "edit-paste",
            Self::SelectAll => "edit-select-all",
            Self::DuplicateLine => "edit-duplicate-line",
            Self::JoinLines => "edit-join-lines",
            Self::DeleteLine => "edit-delete-line",
            Self::MoveLineUp => "edit-move-line-up",
            Self::MoveLineDown => "edit-move-line-down",
            Self::CloseTab => "file-close-tab",
            Self::ReopenTab => "file-reopen-tab",
            Self::NextTab => "window-next-tab",
            Self::PrevTab => "window-prev-tab",
            Self::MoveTabLeft => "window-move-tab-left",
            Self::MoveTabRight => "window-move-tab-right",
            Self::Find => "edit-find",
            Self::FindNext => "edit-find-next",
            Self::FindPrev => "edit-find-prev",
            Self::Replace => "edit-replace",
            Self::Settings => "app-settings",
            Self::ZoomIn => "view-zoom-in",
            Self::ZoomOut => "view-zoom-out",
            Self::ZoomReset => "view-zoom-reset",
            Self::CommandPalette => "view-command-palette",
            Self::MarkdownSource => "view-markdown-source",
            Self::MarkdownSplit => "view-markdown-split",
            Self::MarkdownPreview => "view-markdown-preview",
            Self::JsonValidate => "tools-json-validate",
            Self::JsonFormat => "tools-json-format",
            Self::JsonMinify => "tools-json-minify",
            Self::SortLines => "tools-sort-lines",
            Self::SortLinesDesc => "tools-sort-lines-desc",
            Self::SortLinesNatural => "tools-sort-lines-natural",
            Self::SortLinesIgnoringCase => "tools-sort-lines-ignoring-case",
            Self::UniqueLines => "tools-unique-lines",
            Self::TrimTrailing => "tools-trim-trailing",
            Self::UpperCase => "tools-upper-case",
            Self::LowerCase => "tools-lower-case",
            Self::TitleCase => "tools-title-case",
            Self::CamelCase => "tools-camel-case",
            Self::PascalCase => "tools-pascal-case",
            Self::SnakeCase => "tools-snake-case",
            Self::KebabCase => "tools-kebab-case",
            Self::ConstantCase => "tools-constant-case",
            Self::Base64Encode => "tools-base64-encode",
            Self::Base64Decode => "tools-base64-decode",
            Self::UrlEncode => "tools-url-encode",
            Self::UrlDecode => "tools-url-decode",
            Self::TimestampUtc => "tools-timestamp-utc",
            Self::TimestampLocal => "tools-timestamp-local",
            Self::InsertUuid => "tools-uuid-insert",
            Self::ToLf => "tools-to-lf",
            Self::ToCrLf => "tools-to-crlf",
            Self::FolderSidebar => "view-folder-sidebar",
            Self::OpenFolder => "file-open-folder",
            Self::RevealInSidebar => "view-reveal-in-sidebar",
            Self::LogFollow => "view-log-follow",
            Self::CompareIgnoreWhitespace => "view-compare-ignore-whitespace",
            Self::IndentDefault => "tools-indent-default",
            Self::IndentSpaces => "tools-indent-spaces",
            Self::IndentTabs => "tools-indent-tabs",
            Self::IndentWidth2 => "tools-indent-width-2",
            Self::IndentWidth4 => "tools-indent-width-4",
            Self::IndentWidth8 => "tools-indent-width-8",
            Self::IndentToSpaces => "tools-indent-to-spaces",
            Self::IndentToTabs => "tools-indent-to-tabs",
            Self::IndentSettings => "tools-indent-settings",
            Self::ChooseLanguage => "tools-choose-language",
            Self::OpenLink => "tools-open-link",
            Self::CompareTabs => "tools-compare",
            Self::StructuredView => "view-structured",
            Self::ReopenWithEncoding => "file-reopen-encoding",
            Self::SaveWithEncoding => "file-save-encoding",
            Self::Fold => "view-fold",
            Self::Unfold => "view-unfold",
            Self::UnfoldAll => "view-unfold-all",
            Self::FindInFolder => "edit-find-in-folder",
            Self::CheckUpdates => "app-check-updates",
            Self::LocalHistory => "file-local-history",
            Self::ClearHistory => "file-clear-history",
            Self::OpenLog => "file-open-log",
            Self::PinTab => "tab-pin",
            Self::UnpinTab => "tab-unpin",
            Self::OpenLanguagesFolder => "language-open-folder",
            Self::OpenExtensionsFolder => "extensions-open-folder",
            Self::InstallExtensionFolder => "extensions-install-folder",
            Self::InstallExtensionFile => "extensions-install-file",
            Self::ManageExtensions => "extensions-manage",
            #[cfg(feature = "extension-code")]
            Self::RunExtensionCommand => "tools-run-extension-command",
            Self::ExportSettings => "tools-export-settings",
            Self::ImportSettings => "tools-import-settings",
            Self::AddCursorAbove => "edit-add-cursor-above",
            Self::AddCursorBelow => "edit-add-cursor-below",
            Self::AddCursorsToLineEnds => "edit-add-cursors-to-line-ends",
            Self::WordWrap => "view-word-wrap",
            Self::CheckSpelling => "view-check-spelling",
            Self::NextSpellingError => "edit-next-spelling-error",
            Self::PrevSpellingError => "edit-prev-spelling-error",
            Self::Minimap => "view-minimap",
            Self::InvisibleCharacters => "view-invisible-characters",
            Self::IndentGuides => "view-indent-guides",
            Self::ColumnGuide => "view-column-guide",
            Self::VimMode => "view-vim-mode",
            Self::Outline => "view-outline",
            Self::DistractionFree => "view-distraction-free",
            Self::GoToLine => "edit-go-to-line",
            Self::GoToHeading => "edit-go-to-heading",
            Self::GoToMatchingBracket => "edit-go-to-matching-bracket",
            Self::SelectInsideBrackets => "edit-select-inside-brackets",
            Self::ToggleBookmark => "edit-toggle-bookmark",
            Self::NextBookmark => "edit-next-bookmark",
            Self::PrevBookmark => "edit-prev-bookmark",
            Self::NextChange => "edit-next-change",
            Self::PrevChange => "edit-prev-change",
            Self::StageChange => "edit-stage-change",
            Self::DiscardChange => "edit-discard-change",
            Self::GoToBookmark => "edit-go-to-bookmark",
            Self::ClearBookmarks => "edit-clear-bookmarks",
            Self::GotoAnything => "edit-goto-anything",
            Self::SelectNextOccurrence => "edit-select-next-occurrence",
            Self::SkipOccurrence => "edit-skip-occurrence",
            Self::SelectAllOccurrences => "edit-select-all-occurrences",
            Self::InsertAtCursors => "edit-insert-at-cursors",
            Self::RecordMacro => "tools-record-macro",
            Self::PlayMacro => "tools-play-macro",
            Self::PlayMacroTimes => "tools-play-macro-times",
            Self::SaveMacro => "tools-save-macro",
            Self::PlaySavedMacro => "tools-play-saved-macro",
            Self::DeleteSavedMacro => "tools-delete-saved-macro",
            Self::RunRecipe => "tools-run-recipe",
            Self::NewRecipe => "tools-new-recipe",
            Self::EditRecipe => "tools-edit-recipe",
            Self::CopyExampleRecipe => "tools-copy-example-recipe",
            Self::SaveRecipe => "tools-save-recipe",
            Self::OpenRecipesFolder => "tools-open-recipes-folder",
            Self::CompareSaved => "tools-compare-saved",
            Self::CompareClipboard => "tools-compare-clipboard",
            Self::CompareCommitted => "tools-compare-committed",
            Self::CompareFile => "tools-compare-file",
            Self::SplitEditor => "view-split-right",
            Self::SplitDown => "view-split-down",
            Self::ClosePane => "view-close-pane",
            Self::FocusNextPane => "view-focus-next-pane",
            Self::FocusPrevPane => "view-focus-prev-pane",
            Self::FocusNextRegion => "view-focus-next-region",
            Self::FocusPrevRegion => "view-focus-prev-region",
            Self::About => "app-about",
            Self::Help => "app-help",
            Self::KeyboardShortcuts => "app-keyboard-shortcuts",
            Self::ReportProblem => "app-report-problem",
            Self::Support => "app-support",
            Self::XmlValidate => "tools-xml-validate",
            Self::XmlFormat => "tools-xml-format",
            Self::YamlValidate => "tools-yaml-validate",
            Self::OpenRecent => "file-open-recent",
            Self::SaveAll => "file-save-all",
            Self::Revert => "file-revert",
            Self::ToggleComment => "edit-toggle-comment",
            Self::CompleteWord => "edit-complete-word",
            Self::MdBold => "edit-md-bold",
            Self::MdItalic => "edit-md-italic",
            Self::MdCode => "edit-md-code",
            Self::MdLink => "edit-md-link",
            Self::MdHeading => "edit-md-heading",
            Self::MdBullet => "edit-md-bullet",
            Self::MdNumbered => "edit-md-numbered",
            Self::MdTask => "edit-md-task",
            Self::MdQuote => "edit-md-quote",
            Self::IndentLines => "edit-indent",
            Self::OutdentLines => "edit-outdent",
            Self::CloseOthers => "tab-close-others",
            Self::CloseAll => "tab-close-all",
            Self::CopyPath => "file-copy-path",
            Self::Print => "file-print",
            Self::ExportPdf => "file-export-pdf",
            Self::Reveal => REVEAL_LABEL,
            Self::RenameFile => "file-rename",
            Self::Toolbar => "view-toolbar",
        }
    }

    /// The shortcut for this command under `keymap`.
    pub fn shortcut(self, keymap: &Keymap) -> Option<KeyboardShortcut> {
        self.shortcut_if(keymap, self.available())
    }

    /// [`Self::shortcut`] for a command this build has or not: one it
    /// lacks (Print… on Linux without GTK 3) has no key, so a user's own
    /// chord for it does not swallow the key press (G1 on #468).
    fn shortcut_if(self, keymap: &Keymap, available: bool) -> Option<KeyboardShortcut> {
        if !available {
            return None;
        }
        match keymap.binding(self.id()) {
            Binding::Default if self.yields(keymap) => None,
            Binding::Default => self.default_shortcut(),
            Binding::None => None,
            Binding::Chord(c) => chord_to_egui(&c),
        }
    }

    /// Whether this command's default chord is left to a command already
    /// bound to it: F1, Mod+Shift+L, Mod+J and Mod+Shift+J came after users
    /// could bind them (#1100, #1192, #1196). Asked every frame: nothing is parsed or allocated.
    fn yields(self, keymap: &Keymap) -> bool {
        let written = match self {
            Self::Help => "F1",
            Self::SelectAllOccurrences => "Mod+Shift+L",
            Self::GoToMatchingBracket => "Mod+J",
            Self::SelectInsideBrackets => "Mod+Shift+J",
            _ => return false,
        };
        self.default_shortcut()
            .is_some_and(|s| binds(keymap, s, written))
    }

    /// Commands that edit text: in a focused text field other than the
    /// editor they belong to that field.
    pub fn edits_text(self) -> bool {
        matches!(
            self,
            Self::Undo | Self::Redo | Self::SelectAll | Self::Cut | Self::Copy | Self::Paste
        )
    }

    /// Stable command id, also used as the keymap key.
    pub fn command_id(self) -> &'static str {
        self.id()
    }

    fn default_shortcut(self) -> Option<KeyboardShortcut> {
        let cmd = Modifiers::COMMAND;
        let cmd_shift = Modifiers::COMMAND.plus(Modifiers::SHIFT);
        let (mods, key) = match self {
            Self::New => (cmd, Key::N),
            Self::Open => (cmd, Key::O),
            Self::Save => (cmd, Key::S),
            Self::SaveAs => (cmd_shift, Key::S),
            Self::SaveAll => (cmd.plus(Modifiers::ALT), Key::S),
            Self::OpenRecent => (cmd_shift, Key::E),
            Self::Quit => (cmd, Key::Q),
            // macOS: F1 needs Fn there, and Cmd+? is the system's "open the
            // Help menu".
            Self::Help if cfg!(target_os = "macos") => return None,
            Self::Help => (Modifiers::NONE, Key::F1),
            Self::Undo => (cmd, Key::Z),
            Self::Redo => (cmd_shift, Key::Z),
            Self::Cut => (cmd, Key::X),
            Self::Copy => (cmd, Key::C),
            Self::Paste => (cmd, Key::V),
            Self::SelectAll => (cmd, Key::A),
            Self::DuplicateLine => (Modifiers::ALT.plus(Modifiers::SHIFT), Key::ArrowDown),
            Self::AddCursorAbove => (cmd.plus(Modifiers::ALT), Key::ArrowUp),
            Self::AddCursorBelow => (cmd.plus(Modifiers::ALT), Key::ArrowDown),
            Self::DeleteLine => (cmd_shift, Key::K),
            Self::GoToLine => (cmd, Key::L),
            Self::SplitEditor => (cmd, Key::Backslash),
            Self::GoToHeading => (cmd_shift, Key::O),
            Self::GoToMatchingBracket => (cmd, Key::J),
            Self::SelectInsideBrackets => (cmd_shift, Key::J),
            // Mod+P prints and Go to Anything moves to Mod+T where Print
            // exists (D46; macOS, Windows, Linux with GTK 3).
            Self::Print if prints() => (cmd, Key::P),
            Self::Print => return None,
            Self::GotoAnything if prints() => (cmd, Key::T),
            Self::GotoAnything => (cmd, Key::P),
            Self::SelectNextOccurrence => (cmd, Key::D),
            Self::SkipOccurrence => (cmd_shift, Key::D),
            Self::SelectAllOccurrences => (cmd_shift, Key::L),
            Self::ToggleComment => (cmd, Key::Slash),
            // Real Ctrl on macOS too, as in VS Code and Sublime Text
            // (#465); rebind it where Ctrl+Space switches input sources.
            Self::CompleteWord => (Modifiers::CTRL, Key::Space),
            Self::MdBold => (cmd, Key::B),
            Self::MdItalic => (cmd, Key::I),
            Self::MdCode => (cmd, Key::E),
            Self::MdLink => (cmd, Key::K),
            Self::IndentLines => (cmd, Key::CloseBracket),
            Self::OutdentLines => (cmd, Key::OpenBracket),
            Self::RecordMacro => (cmd_shift, Key::R),
            Self::PlayMacro => (cmd_shift, Key::M),
            Self::MoveLineUp => (Modifiers::ALT, Key::ArrowUp),
            Self::MoveLineDown => (Modifiers::ALT, Key::ArrowDown),
            Self::CloseTab => (cmd, Key::W),
            Self::ReopenTab => (cmd_shift, Key::T),
            Self::NextTab => (Modifiers::CTRL, Key::Tab),
            Self::FocusNextRegion => (Modifiers::NONE, Key::F6),
            Self::ToggleBookmark => (cmd, Key::F2),
            Self::NextBookmark => (Modifiers::NONE, Key::F2),
            Self::PrevBookmark => (Modifiers::SHIFT, Key::F2),
            // macOS: Ctrl+Cmd+F is the system's full screen and F11 shows
            // the desktop.
            Self::DistractionFree if cfg!(target_os = "macos") => {
                (cmd.plus(Modifiers::CTRL).plus(Modifiers::SHIFT), Key::F)
            }
            Self::DistractionFree => (Modifiers::NONE, Key::F11),
            // F7 is a media key on Apple keyboards: Cmd+; there (HIG).
            Self::NextSpellingError if cfg!(target_os = "macos") => (cmd, Key::Semicolon),
            Self::PrevSpellingError if cfg!(target_os = "macos") => (cmd_shift, Key::Semicolon),
            Self::NextSpellingError => (Modifiers::NONE, Key::F7),
            Self::PrevSpellingError => (Modifiers::SHIFT, Key::F7),
            Self::FocusPrevRegion => (Modifiers::SHIFT, Key::F6),
            Self::PrevTab => (Modifiers::CTRL.plus(Modifiers::SHIFT), Key::Tab),
            Self::MoveTabLeft => (Modifiers::CTRL.plus(Modifiers::SHIFT), Key::PageUp),
            Self::MoveTabRight => (Modifiers::CTRL.plus(Modifiers::SHIFT), Key::PageDown),
            Self::Find => (cmd, Key::F),
            Self::FindNext => (cmd, Key::G),
            Self::FindPrev => (cmd_shift, Key::G),
            Self::Replace if cfg!(target_os = "macos") => (cmd.plus(Modifiers::ALT), Key::F),
            Self::Replace => (cmd, Key::H),
            Self::Settings => (cmd, Key::Comma),
            Self::ZoomIn => (cmd, Key::Plus),
            Self::ZoomOut => (cmd, Key::Minus),
            Self::ZoomReset => (cmd, Key::Num0),
            Self::CommandPalette => (cmd_shift, Key::P),
            Self::FindInFolder => (cmd_shift, Key::F),
            Self::FolderSidebar => (cmd_shift, Key::B),
            Self::MarkdownSplit => (cmd_shift, Key::V),
            Self::MarkdownSource | Self::MarkdownPreview | Self::ExportPdf => return None,
            Self::JsonValidate
            | Self::JsonFormat
            | Self::JsonMinify
            | Self::SortLines
            | Self::SortLinesDesc
            | Self::SortLinesNatural
            | Self::SortLinesIgnoringCase
            | Self::TitleCase
            | Self::CamelCase
            | Self::PascalCase
            | Self::SnakeCase
            | Self::KebabCase
            | Self::ConstantCase
            | Self::JoinLines
            | Self::UniqueLines
            | Self::TrimTrailing
            | Self::UpperCase
            | Self::LowerCase
            | Self::Base64Encode
            | Self::Base64Decode
            | Self::UrlEncode
            | Self::UrlDecode
            | Self::TimestampUtc
            | Self::TimestampLocal
            | Self::InsertUuid
            | Self::ToLf
            | Self::ToCrLf
            | Self::GoToBookmark
            | Self::ClearBookmarks
            | Self::CheckSpelling
            | Self::InsertAtCursors
            | Self::MdHeading
            | Self::MdBullet
            | Self::MdNumbered
            | Self::MdTask
            | Self::MdQuote
            | Self::OpenFolder
            | Self::RevealInSidebar
            | Self::LogFollow
            | Self::CompareIgnoreWhitespace
            | Self::IndentDefault
            | Self::IndentSpaces
            | Self::IndentTabs
            | Self::IndentWidth2
            | Self::IndentWidth4
            | Self::IndentWidth8
            | Self::IndentToSpaces
            | Self::IndentToTabs
            | Self::IndentSettings
            | Self::ChooseLanguage
            | Self::OpenLink
            | Self::CompareTabs
            | Self::StructuredView
            | Self::ReopenWithEncoding
            | Self::SaveWithEncoding
            | Self::Fold
            | Self::Unfold
            | Self::UnfoldAll
            | Self::CheckUpdates
            | Self::LocalHistory
            | Self::ClearHistory
            | Self::OpenLog
            | Self::PinTab
            | Self::UnpinTab
            | Self::OpenLanguagesFolder
            | Self::OpenExtensionsFolder
            | Self::InstallExtensionFolder
            | Self::InstallExtensionFile
            | Self::ManageExtensions
            | Self::ExportSettings
            | Self::ImportSettings
            | Self::WordWrap
            | Self::Minimap
            | Self::InvisibleCharacters
            | Self::IndentGuides
            | Self::ColumnGuide
            | Self::VimMode
            | Self::About
            | Self::KeyboardShortcuts
            | Self::ReportProblem
            | Self::Support
            | Self::XmlValidate
            | Self::XmlFormat
            | Self::YamlValidate
            | Self::Revert
            | Self::CloseOthers
            | Self::CloseAll
            | Self::CopyPath
            | Self::Reveal
            | Self::RenameFile
            | Self::CompareSaved
            | Self::CompareClipboard
            | Self::CompareCommitted
            | Self::NextChange
            | Self::PrevChange
            | Self::StageChange
            | Self::DiscardChange
            | Self::CompareFile
            | Self::PlayMacroTimes
            | Self::SaveMacro
            | Self::PlaySavedMacro
            | Self::DeleteSavedMacro
            | Self::RunRecipe
            | Self::NewRecipe
            | Self::EditRecipe
            | Self::CopyExampleRecipe
            | Self::SaveRecipe
            | Self::OpenRecipesFolder
            | Self::SplitDown
            | Self::ClosePane
            | Self::FocusNextPane
            | Self::FocusPrevPane
            | Self::Toolbar
            | Self::AddCursorsToLineEnds
            | Self::Outline => return None,
            #[cfg(feature = "extension-code")]
            Self::RunExtensionCommand => return None,
        };
        Some(KeyboardShortcut::new(mods, key))
    }
}

/// Whether the user, or the preset they chose, bound some command to
/// `shortcut`, which a preset writes as `written`.
fn binds(keymap: &Keymap, shortcut: KeyboardShortcut, written: &str) -> bool {
    keymap
        .custom
        .values()
        .flatten()
        .any(|c| chord_to_egui(c) == Some(shortcut))
        || keymap
            .preset
            .overrides()
            .iter()
            .any(|(id, chord)| *chord == written && !keymap.custom.contains_key(*id))
}

pub fn chord_to_egui(c: &Chord) -> Option<KeyboardShortcut> {
    let mut m = Modifiers::NONE;
    if c.mods.command {
        m = m.plus(Modifiers::COMMAND);
    }
    if c.mods.ctrl {
        m = m.plus(Modifiers::CTRL);
    }
    if c.mods.alt {
        m = m.plus(Modifiers::ALT);
    }
    if c.mods.shift {
        m = m.plus(Modifiers::SHIFT);
    }
    Some(KeyboardShortcut::new(m, Key::from_name(&c.key)?))
}

/// The chord for a key press, if it makes a usable shortcut (a modifier or
/// a function key is required so plain typing is never captured).
pub fn chord_from_press(key: Key, m: Modifiers) -> Option<Chord> {
    let mods = Mods {
        command: m.command,
        ctrl: m.ctrl && cfg!(target_os = "macos"),
        alt: m.alt,
        shift: m.shift,
    };
    let name = key.name();
    let function_key =
        name.len() > 1 && name.starts_with('F') && name[1..].chars().all(|c| c.is_ascii_digit());
    if !(mods.command || mods.ctrl || mods.alt || function_key) {
        return None;
    }
    Chord::parse(
        &Chord {
            mods,
            key: name.to_owned(),
        }
        .format(),
    )
}

/// Apply imported shortcuts (e.g. from Notepad++) as user overrides. As when
/// recording a shortcut, a command that is not part of the import loses a
/// chord the import gives to another command. Returns how many chords are
/// still shared by more than one command (the import itself bound them
/// twice).
pub fn apply_import(keymap: &mut Keymap, entries: &[(&str, Option<Chord>)]) -> usize {
    for (id, chord) in entries {
        keymap.custom.insert((*id).to_owned(), chord.clone());
    }
    let imported = |id: &str| entries.iter().any(|(e, _)| *e == id);
    for (id, chord) in entries {
        let Some(target) = chord.as_ref().and_then(chord_to_egui) else {
            continue;
        };
        for o in MenuAction::ALL {
            if o.id() != *id && !imported(o.id()) && o.shortcut(keymap) == Some(target) {
                keymap.custom.insert(o.id().to_owned(), None);
            }
        }
    }
    let mut seen: Vec<KeyboardShortcut> = Vec::new();
    let mut shared: Vec<KeyboardShortcut> = Vec::new();
    for s in MenuAction::ALL
        .into_iter()
        .filter_map(|a| a.shortcut(keymap))
    {
        if seen.contains(&s) {
            if !shared.contains(&s) {
                shared.push(s);
            }
        } else {
            seen.push(s);
        }
    }
    shared.len()
}

/// Labels resolved by the caller (keeps this module free of l10n state).
pub type Label<'a> = &'a dyn Fn(&str) -> String;

/// "Show in Finder/Explorer/File Manager", by platform.
pub const REVEAL_LABEL: &str = if cfg!(target_os = "macos") {
    "file-reveal-macos"
} else if cfg!(windows) {
    "file-reveal-windows"
} else {
    "file-reveal-other"
};

/// Whether the Tools menu holds `action` (tests).
#[cfg(test)]
pub fn tools_contains(action: MenuAction) -> bool {
    fn has(items: &[Item], a: MenuAction) -> bool {
        items.iter().any(|i| match i {
            Item::A(x) => *x == a,
            Item::Sub(_, sub) => has(sub, a),
            Item::Sep => false,
        })
    }
    has(TOOLS_ITEMS, action)
}

/// A menu entry: a command, a separator, or a one-level submenu (#188).
#[derive(Clone, Copy)]
pub enum Item {
    A(MenuAction),
    Sep,
    Sub(&'static str, &'static [Item]),
}

use Item::{A, Sep, Sub};

const ENCODING_ITEMS: &[Item] = &[
    A(MenuAction::SaveWithEncoding),
    A(MenuAction::ReopenWithEncoding),
];
const HISTORY_ITEMS: &[Item] = &[A(MenuAction::LocalHistory), A(MenuAction::ClearHistory)];
const FILE_ITEMS: &[Item] = &[
    A(MenuAction::New),
    A(MenuAction::Open),
    A(MenuAction::OpenFolder),
    A(MenuAction::OpenRecent),
    A(MenuAction::OpenLog),
    Sep,
    A(MenuAction::Save),
    A(MenuAction::SaveAs),
    A(MenuAction::SaveAll),
    A(MenuAction::Revert),
    Sub("menu-encoding", ENCODING_ITEMS),
    Sep,
    // One submenu, so Open Folder… fits the File menu's 20 entries; Clear
    // stays in a menu (the history panel has no clear button).
    Sub("menu-local-history", HISTORY_ITEMS),
    Sep,
    A(MenuAction::CloseTab),
    A(MenuAction::CloseOthers),
    A(MenuAction::CloseAll),
    A(MenuAction::ReopenTab),
    Sep,
    A(MenuAction::CopyPath),
    A(MenuAction::Reveal),
];
const WINDOW_ITEMS: &[Item] = &[
    A(MenuAction::NextTab),
    A(MenuAction::PrevTab),
    A(MenuAction::MoveTabLeft),
    A(MenuAction::MoveTabRight),
    Sep,
    A(MenuAction::PinTab),
];
const FORMAT_ITEMS: &[Item] = &[
    A(MenuAction::JsonValidate),
    A(MenuAction::JsonFormat),
    A(MenuAction::JsonMinify),
    Sep,
    A(MenuAction::XmlValidate),
    A(MenuAction::XmlFormat),
    Sep,
    A(MenuAction::YamlValidate),
];
const CLEAN_ITEMS: &[Item] = &[
    A(MenuAction::SortLines),
    A(MenuAction::SortLinesDesc),
    A(MenuAction::SortLinesNatural),
    A(MenuAction::SortLinesIgnoringCase),
    A(MenuAction::UniqueLines),
    A(MenuAction::TrimTrailing),
];
const CASE_ITEMS: &[Item] = &[
    A(MenuAction::UpperCase),
    A(MenuAction::LowerCase),
    Sep,
    A(MenuAction::TitleCase),
    A(MenuAction::CamelCase),
    A(MenuAction::PascalCase),
    A(MenuAction::SnakeCase),
    A(MenuAction::KebabCase),
    A(MenuAction::ConstantCase),
];
const CONVERT_ITEMS: &[Item] = &[
    A(MenuAction::Base64Encode),
    A(MenuAction::Base64Decode),
    A(MenuAction::UrlEncode),
    A(MenuAction::UrlDecode),
    Sep,
    A(MenuAction::TimestampUtc),
    A(MenuAction::TimestampLocal),
    Sep,
    A(MenuAction::InsertUuid),
];
const LINE_ENDING_ITEMS: &[Item] = &[A(MenuAction::ToLf), A(MenuAction::ToCrLf)];
/// Also the status bar's indentation menu (#194).
pub const INDENT_ITEMS: &[Item] = &[
    A(MenuAction::IndentDefault),
    Sep,
    A(MenuAction::IndentSpaces),
    A(MenuAction::IndentTabs),
    Sep,
    A(MenuAction::IndentWidth2),
    A(MenuAction::IndentWidth4),
    A(MenuAction::IndentWidth8),
    Sep,
    A(MenuAction::IndentToSpaces),
    A(MenuAction::IndentToTabs),
    Sep,
    A(MenuAction::IndentSettings),
];
const COMPARE_ITEMS: &[Item] = &[
    A(MenuAction::CompareTabs),
    A(MenuAction::CompareSaved),
    A(MenuAction::CompareCommitted),
    A(MenuAction::CompareClipboard),
    A(MenuAction::CompareFile),
];
const MACRO_ITEMS: &[Item] = &[
    A(MenuAction::RecordMacro),
    A(MenuAction::PlayMacro),
    A(MenuAction::PlayMacroTimes),
    Sep,
    A(MenuAction::SaveMacro),
    A(MenuAction::PlaySavedMacro),
    A(MenuAction::DeleteSavedMacro),
];
const RECIPE_ITEMS: &[Item] = &[
    A(MenuAction::RunRecipe),
    A(MenuAction::NewRecipe),
    A(MenuAction::EditRecipe),
    A(MenuAction::CopyExampleRecipe),
    A(MenuAction::SaveRecipe),
    A(MenuAction::OpenRecipesFolder),
];
const EXTENSION_ITEMS: &[Item] = &[
    #[cfg(feature = "extension-code")]
    A(MenuAction::RunExtensionCommand),
    A(MenuAction::ManageExtensions),
    A(MenuAction::InstallExtensionFolder),
    A(MenuAction::InstallExtensionFile),
    A(MenuAction::OpenExtensionsFolder),
];
const TOOLS_ITEMS: &[Item] = &[
    Sub("menu-format", FORMAT_ITEMS),
    Sub("menu-clean-lines", CLEAN_ITEMS),
    Sub("menu-case", CASE_ITEMS),
    Sub("menu-convert", CONVERT_ITEMS),
    Sub("menu-line-endings", LINE_ENDING_ITEMS),
    Sub("menu-indentation", INDENT_ITEMS),
    A(MenuAction::ChooseLanguage),
    A(MenuAction::OpenLink),
    Sep,
    Sub("menu-compare", COMPARE_ITEMS),
    Sub("menu-macros", MACRO_ITEMS),
    Sub("menu-recipes", RECIPE_ITEMS),
    Sep,
    Sub("menu-extensions", EXTENSION_ITEMS),
    A(MenuAction::VimMode),
    Sep,
    A(MenuAction::ExportSettings),
    A(MenuAction::ImportSettings),
];
const FOLDING_ITEMS: &[Item] = &[
    A(MenuAction::Fold),
    A(MenuAction::Unfold),
    A(MenuAction::UnfoldAll),
];
/// Panes, and moving focus between them and the window's other regions
/// (#548 moved Focus Next/Previous Region here from the View menu).
const PANES_ITEMS: &[Item] = &[
    A(MenuAction::SplitEditor),
    A(MenuAction::SplitDown),
    A(MenuAction::ClosePane),
    Sep,
    A(MenuAction::FocusNextPane),
    A(MenuAction::FocusPrevPane),
    Sep,
    A(MenuAction::FocusNextRegion),
    A(MenuAction::FocusPrevRegion),
];
/// The parts of the window shown or hidden (#548): the toolbar, the
/// folder sidebar, the outline and the minimap; then what is drawn in the
/// text besides itself (#1130).
const SHOW_ITEMS: &[Item] = &[
    A(MenuAction::Toolbar),
    A(MenuAction::FolderSidebar),
    A(MenuAction::Outline),
    A(MenuAction::Minimap),
    Sep,
    A(MenuAction::InvisibleCharacters),
    A(MenuAction::IndentGuides),
    A(MenuAction::ColumnGuide),
];
const ZOOM_ITEMS: &[Item] = &[
    A(MenuAction::ZoomIn),
    A(MenuAction::ZoomOut),
    A(MenuAction::ZoomReset),
];
/// View, regrouped to 15 entries (#548): Show holds the window's parts and marks,
/// Panes the focus commands.
const VIEW_ITEMS: &[Item] = &[
    A(MenuAction::CommandPalette),
    Sep,
    A(MenuAction::MarkdownSource),
    A(MenuAction::MarkdownSplit),
    A(MenuAction::MarkdownPreview),
    Sep,
    A(MenuAction::StructuredView),
    A(MenuAction::WordWrap),
    A(MenuAction::CheckSpelling),
    A(MenuAction::DistractionFree),
    A(MenuAction::RevealInSidebar),
    A(MenuAction::LogFollow),
    A(MenuAction::CompareIgnoreWhitespace),
    Sub("menu-folding", FOLDING_ITEMS),
    Sep,
    Sub("menu-show", SHOW_ITEMS),
    Sub("menu-panes", PANES_ITEMS),
    Sep,
    Sub("menu-zoom", ZOOM_ITEMS),
];
const LINE_ITEMS: &[Item] = &[
    A(MenuAction::IndentLines),
    A(MenuAction::OutdentLines),
    A(MenuAction::ToggleComment),
    Sep,
    A(MenuAction::DuplicateLine),
    A(MenuAction::DeleteLine),
    A(MenuAction::JoinLines),
    Sep,
    A(MenuAction::MoveLineUp),
    A(MenuAction::MoveLineDown),
];
const CURSOR_ITEMS: &[Item] = &[
    A(MenuAction::AddCursorAbove),
    A(MenuAction::AddCursorBelow),
    A(MenuAction::AddCursorsToLineEnds),
    Sep,
    A(MenuAction::SelectNextOccurrence),
    A(MenuAction::SkipOccurrence),
    A(MenuAction::SelectAllOccurrences),
    Sep,
    A(MenuAction::InsertAtCursors),
];
const MARKDOWN_ITEMS: &[Item] = &[
    A(MenuAction::MdBold),
    A(MenuAction::MdItalic),
    A(MenuAction::MdCode),
    A(MenuAction::MdLink),
    Sep,
    A(MenuAction::MdHeading),
    A(MenuAction::MdBullet),
    A(MenuAction::MdNumbered),
    A(MenuAction::MdTask),
    A(MenuAction::MdQuote),
];
const BOOKMARK_ITEMS: &[Item] = &[
    A(MenuAction::ToggleBookmark),
    A(MenuAction::NextBookmark),
    A(MenuAction::PrevBookmark),
    A(MenuAction::GoToBookmark),
    Sep,
    A(MenuAction::ClearBookmarks),
];
/// Navigation (#471): the Go to commands, then the spelling errors and
/// the changes since the last commit (#466).
const GO_TO_ITEMS: &[Item] = &[
    A(MenuAction::GotoAnything),
    A(MenuAction::GoToLine),
    A(MenuAction::GoToHeading),
    A(MenuAction::GoToMatchingBracket),
    A(MenuAction::SelectInsideBrackets),
    Sep,
    A(MenuAction::NextSpellingError),
    A(MenuAction::PrevSpellingError),
    Sep,
    A(MenuAction::NextChange),
    A(MenuAction::PrevChange),
    A(MenuAction::StageChange),
    A(MenuAction::DiscardChange),
];
/// Go To in the Mac App Store build: without Stage Change.
const GO_TO_STORE_ITEMS: &[Item] = &[
    A(MenuAction::GotoAnything),
    A(MenuAction::GoToLine),
    A(MenuAction::GoToHeading),
    A(MenuAction::GoToMatchingBracket),
    A(MenuAction::SelectInsideBrackets),
    Sep,
    A(MenuAction::NextSpellingError),
    A(MenuAction::PrevSpellingError),
    Sep,
    A(MenuAction::NextChange),
    A(MenuAction::PrevChange),
    A(MenuAction::DiscardChange),
];
/// Edit, regrouped to 17 entries (#471 G1).
const EDIT_ITEMS: &[Item] = &[
    A(MenuAction::Undo),
    A(MenuAction::Redo),
    Sep,
    A(MenuAction::Cut),
    A(MenuAction::Copy),
    A(MenuAction::Paste),
    Sep,
    A(MenuAction::SelectAll),
    Sub("menu-cursors", CURSOR_ITEMS),
    Sep,
    A(MenuAction::Find),
    A(MenuAction::FindNext),
    A(MenuAction::FindPrev),
    A(MenuAction::Replace),
    A(MenuAction::FindInFolder),
    Sep,
    Sub("menu-go-to", GO_TO_ITEMS),
    Sub("menu-bookmarks", BOOKMARK_ITEMS),
    Sep,
    A(MenuAction::CompleteWord),
    Sub("menu-lines", LINE_ITEMS),
    Sub("menu-markdown", MARKDOWN_ITEMS),
];

/// How a check item shows its state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    /// On or off (Word Wrap).
    Toggle,
    /// One of a group (Markdown mode, line endings).
    Radio,
}

impl MenuAction {
    /// Whether the menus show this command with a checkmark.
    pub fn check(self) -> Option<Check> {
        match self {
            Self::WordWrap
            | Self::Toolbar
            | Self::Minimap
            | Self::InvisibleCharacters
            | Self::IndentGuides
            | Self::ColumnGuide
            | Self::VimMode
            | Self::Outline
            | Self::FolderSidebar
            | Self::StructuredView
            | Self::PinTab
            | Self::DistractionFree
            | Self::CheckSpelling
            | Self::LogFollow
            | Self::CompareIgnoreWhitespace => Some(Check::Toggle),
            Self::MarkdownSource
            | Self::MarkdownSplit
            | Self::MarkdownPreview
            | Self::ToLf
            | Self::ToCrLf
            | Self::IndentDefault
            | Self::IndentSpaces
            | Self::IndentTabs
            | Self::IndentWidth2
            | Self::IndentWidth4
            | Self::IndentWidth8 => Some(Check::Radio),
            _ => None,
        }
    }
}

/// What the shell says about a command this frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemState {
    pub enabled: bool,
    /// For check items: whether the mark shows.
    pub checked: bool,
    /// The label's message id (changes for Record/Stop Recording Macro).
    pub label_id: &'static str,
}

fn has_checks(items: &[Item]) -> bool {
    items
        .iter()
        .any(|i| matches!(i, A(a) if a.check().is_some()))
}

/// The File menu's own items (without Settings, updates and Quit, which
/// macOS keeps in the app menu). Print… ends them in a group of its own
/// (G1 on #468; Export as PDF… joins it before Print…), only where
/// printing exists (macOS and Windows so far).
// The native macOS File menu (and its test) take this build's items.
#[cfg(any(target_os = "macos", test))]
fn file_items() -> Vec<Item> {
    file_items_for(text3_app::STORE)
}

/// The File menu's own items for a store build or not (`store`: no Export as PDF… in
/// the Mac App Store build, #687).
fn file_items_for(store: bool) -> Vec<Item> {
    let mut file = FILE_ITEMS.to_vec();
    if prints() {
        file.push(Sep);
        if exports_with(true, store && cfg!(target_os = "macos")) {
            file.push(A(MenuAction::ExportPdf));
        }
        file.push(A(MenuAction::Print));
    }
    file
}

/// Edit's items for a store build or not: the Mac App Store build has no
/// Stage Change (it needs the `git` program, which the sandbox does not
/// give; #929, ADR 0008).
fn edit_items_for(store: bool) -> Vec<Item> {
    let mut items = EDIT_ITEMS.to_vec();
    if store && cfg!(target_os = "macos") {
        for item in &mut items {
            if matches!(item, Sub("menu-go-to", _)) {
                *item = Sub("menu-go-to", GO_TO_STORE_ITEMS);
            }
        }
    }
    items
}

/// Whether the support purchase (#1262) is offered: a store build with a
/// store to buy from. Without one nothing of it shows.
pub fn purchases() -> bool {
    // Never the real store in a test, also in a store build's.
    #[cfg(test)]
    return TEST_PURCHASES.get().unwrap_or(false);
    #[cfg(not(test))]
    return text3_app::STORE && text3_platform::store::present();
}

#[cfg(test)]
thread_local! {
    /// A test's stand-in for [`purchases`] on its own thread.
    static TEST_PURCHASES: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// [`purchases`] is `on` on this thread until the guard drops.
#[cfg(test)]
pub struct TestPurchases(());

#[cfg(test)]
impl TestPurchases {
    pub fn set(on: bool) -> Self {
        TEST_PURCHASES.set(Some(on));
        Self(())
    }
}

#[cfg(test)]
impl Drop for TestPurchases {
    fn drop(&mut self) {
        TEST_PURCHASES.set(None);
    }
}

/// Help's items before About, which macOS keeps in the app menu (#1100),
/// with Support Text³… last where it is offered (#1262).
fn help_items() -> Vec<Item> {
    let mut help = HELP_ITEMS.to_vec();
    if purchases() {
        help.extend([Sep, A(MenuAction::Support)]);
    }
    help
}

/// Help's items before About, which macOS keeps in the app menu (#1100).
const HELP_ITEMS: &[Item] = &[
    A(MenuAction::Help),
    A(MenuAction::KeyboardShortcuts),
    A(MenuAction::ReportProblem),
];

/// The top-level menus in order, with their title ids. The File menu's
/// tail depends on the build (store builds have no update check).
fn top_level() -> Vec<(&'static str, Vec<Item>)> {
    top_level_for(text3_app::STORE)
}

/// [`top_level`] for a store build or not (`store`: no Check for
/// Updates…, and on macOS no Export as PDF…). The wiki is checked against
/// the menus of the builds it describes, store-hidden items included
/// (#689).
fn top_level_for(store: bool) -> Vec<(&'static str, Vec<Item>)> {
    let mut file = file_items_for(store);
    file.extend([Sep, A(MenuAction::Settings)]);
    if !store {
        file.push(A(MenuAction::CheckUpdates));
    }
    file.extend([Sep, A(MenuAction::Quit)]);
    let mut help = help_items();
    // Support Text³… sits with About, above it.
    if !purchases() {
        help.push(Sep);
    }
    help.push(A(MenuAction::About));
    vec![
        ("menu-file", file),
        ("menu-edit", edit_items_for(store)),
        ("menu-view", VIEW_ITEMS.to_vec()),
        ("menu-tools", TOOLS_ITEMS.to_vec()),
        ("menu-window", WINDOW_ITEMS.to_vec()),
        ("menu-help", help),
    ]
}

/// A label with a leading check column: the mark, or a transparent one of
/// the same width, so labels line up and nothing moves when it appears.
fn with_check(ui: &egui::Ui, text: &str, mark: Option<bool>) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let color = ui.visuals().text_color();
    if let Some(on) = mark {
        let c = if on {
            color
        } else {
            egui::Color32::TRANSPARENT
        };
        job.append("✓", 0.0, egui::TextFormat::simple(font.clone(), c));
        job.append(" ", 0.0, egui::TextFormat::simple(font.clone(), color));
    }
    job.append(text, 0.0, egui::TextFormat::simple(font, color));
    job
}

pub fn draw_items(
    ui: &mut egui::Ui,
    items: &[Item],
    label: Label<'_>,
    state: &dyn Fn(MenuAction) -> ItemState,
    keymap: &Keymap,
    chosen: &mut Option<MenuAction>,
) {
    let column = has_checks(items);
    for item in items {
        match *item {
            Sep => {
                ui.separator();
            }
            Sub(title, sub) => {
                let text = label(title);
                let button = egui::containers::menu::SubMenuButton::new(with_check(
                    ui,
                    &text,
                    column.then_some(false),
                ));
                let (r, open) = button.ui(ui, |ui| {
                    ui.set_min_width(200.0);
                    draw_items(ui, sub, label, state, keymap, chosen);
                });
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MenuItem, true, &text));
                // Screen readers hear whether the submenu is open (#471).
                let expanded = open.is_some();
                ui.ctx().accesskit_node_builder(r.id, |n| {
                    n.set_has_popup(egui::accesskit::HasPopup::Menu);
                    n.set_expanded(expanded);
                });
            }
            A(action) => {
                let st = state(action);
                let text = label(st.label_id);
                let mark = action
                    .check()
                    .map(|_| st.checked)
                    .or(column.then_some(false));
                let mut button = egui::Button::new(with_check(ui, &text, mark));
                if let Some(s) = action.shortcut(keymap) {
                    button = button.shortcut_text(ui.ctx().format_shortcut(&s));
                }
                let r = ui.add_enabled(st.enabled, button);
                let (role, checked) = match action.check() {
                    Some(Check::Toggle) => (egui::Role::MenuItemCheckBox, Some(st.checked)),
                    Some(Check::Radio) => (egui::Role::MenuItemRadio, Some(st.checked)),
                    None => (egui::Role::MenuItem, None),
                };
                r.widget_info(|| match checked {
                    Some(c) => egui::WidgetInfo::selected(role, st.enabled, c, &text),
                    None => egui::WidgetInfo::labeled(role, st.enabled, &text),
                });
                if r.clicked() {
                    *chosen = Some(action);
                    ui.close();
                }
            }
        }
    }
}

/// Draw the in-window menu bar. Returns the chosen action, if any, and
/// whether a menu is open.
pub fn in_window(
    ui: &mut egui::Ui,
    label: Label<'_>,
    state: &dyn Fn(MenuAction) -> ItemState,
    keymap: &Keymap,
) -> (Option<MenuAction>, bool) {
    let mut chosen = None;
    let mut shown = false;
    let menus = top_level();
    let titles: Vec<String> = menus.iter().map(|(t, _)| label(t)).collect();
    // Alt+letter chords bound to a command (custom or preset) stay theirs.
    let bound: Vec<egui::Key> = MenuAction::ALL
        .iter()
        .filter_map(|a| a.shortcut(keymap))
        .filter(|s| s.modifiers.alt && !s.modifiers.ctrl && !s.modifiers.command)
        .map(|s| s.logical_key)
        .collect();
    let open = alt_menu_key(ui.ctx(), &access_keys(&titles), &bound);
    egui::MenuBar::new().ui(ui, |ui| {
        for (i, (_, items)) in menus.iter().enumerate() {
            let r = ui.menu_button(titles[i].as_str(), |ui| {
                ui.set_min_width(220.0);
                draw_items(ui, items, label, state, keymap, &mut chosen);
            });
            // Menus show focus by their highlight, not a ring (#438).
            crate::theme::focus_ring_at(ui.ctx(), r.response.id, crate::theme::RingAt::None);
            let popup = egui::Popup::default_response_id(&r.response);
            if open == Some(i) {
                egui::Popup::open_id(ui.ctx(), popup);
                ui.ctx().request_repaint();
            }
            shown |= egui::Popup::is_id_open(ui.ctx(), popup);
        }
    });
    (chosen, shown)
}

/// Each menu's access key (Windows/Linux Alt+letter): the first letter of
/// its title not taken by an earlier menu, lower-cased.
fn access_keys(titles: &[String]) -> Vec<Option<char>> {
    let mut used = Vec::new();
    titles
        .iter()
        .map(|t| {
            let k = t
                .chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .find(|c| !used.contains(c));
            used.extend(k);
            k
        })
        .collect()
}

/// Takes an Alt+letter press (Alt without Ctrl, so AltGr text on Windows
/// still types) out of this frame's input and returns the menu it names.
/// The chord's text event is dropped too: Alt+letter never inserts text.
fn alt_menu_key(ctx: &egui::Context, keys: &[Option<char>], bound: &[egui::Key]) -> Option<usize> {
    ctx.input_mut(|i| {
        let mut hit = None;
        let mut chord = false;
        i.events.retain(|e| match e {
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } if modifiers.alt && !modifiers.ctrl && !modifiers.command && !bound.contains(key) => {
                let name = key.name();
                let mut chars = name.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) if c.is_alphanumeric() => {
                        chord = true;
                        let c = c.to_ascii_lowercase();
                        if hit.is_none() {
                            hit = keys.iter().position(|k| *k == Some(c));
                        }
                        false
                    }
                    _ => true,
                }
            }
            egui::Event::Text(_) if chord || (i.modifiers.alt && !i.modifiers.ctrl) => false,
            _ => true,
        });
        hit
    })
}

#[cfg(target_os = "macos")]
pub use native::NativeMenu;

#[cfg(target_os = "macos")]
mod native {
    use std::sync::mpsc::{Receiver, channel};

    use muda::accelerator::{Key, KeyAccelerator, Modifiers, NamedKey};
    use std::cell::RefCell;

    use muda::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

    use super::{Item, ItemState, Label, MenuAction};

    /// A command's native item, plain or with a checkmark.
    enum Native {
        Plain(MenuItem),
        Check(CheckMenuItem),
    }

    impl Native {
        /// muda 0.22 ignores `None` on macOS (#652): the item is marked
        /// instead, and [`text3_platform::clear_marked_menu_keys`] empties
        /// every marked item afterwards.
        fn set_key_accelerator(&self, a: Option<KeyAccelerator>) {
            let a = a.or_else(|| Some(clear_mark()));
            let _ = match self {
                Self::Plain(i) => i.set_key_accelerator(a),
                Self::Check(i) => i.set_key_accelerator(a),
            };
        }
    }

    /// What marks an item whose key equivalent is to be emptied.
    fn clear_mark() -> KeyAccelerator {
        KeyAccelerator::new(
            Modifiers::SHIFT | Modifiers::ALT | Modifiers::CONTROL | Modifiers::META,
            Key::Character(text3_platform::MENU_CLEAR_MARK.to_string()),
        )
    }

    struct Entry {
        action: MenuAction,
        item: Native,
        /// What the item shows now: the menu is only touched when the
        /// shell's state differs (no Objective-C calls on idle frames).
        shown: RefCell<Option<ItemState>>,
    }

    /// The macOS menu bar. Keep alive for the lifetime of the app.
    pub struct NativeMenu {
        _menu: Menu,
        items: Vec<Entry>,
        /// Chosen commands, and whether by their keyboard shortcut.
        rx: Receiver<(MenuAction, bool)>,
    }

    /// Shortcuts as logical keys (the character a key produces), as macOS
    /// expects: physical key codes break punctuation shortcuts on non-US
    /// layouts (e.g. "=" is Shift+0 on Finnish keyboards).
    fn accelerator(action: MenuAction, keymap: &super::Keymap) -> Option<KeyAccelerator> {
        match keymap.binding(action.id()) {
            // The menu runs the first item with a key: a command that
            // leaves its chord to another shows none.
            super::Binding::Default if action.yields(keymap) => None,
            super::Binding::Default => default_accelerator(action),
            super::Binding::None => None,
            super::Binding::Chord(c) => chord_accelerator(&c),
        }
    }

    fn chord_accelerator(c: &super::Chord) -> Option<KeyAccelerator> {
        let mut m = Modifiers::empty();
        if c.mods.command {
            m |= Modifiers::META;
        }
        if c.mods.ctrl {
            m |= Modifiers::CONTROL;
        }
        if c.mods.alt {
            m |= Modifiers::ALT;
        }
        if c.mods.shift {
            m |= Modifiers::SHIFT;
        }
        let named = |n| Some(Key::Named(n));
        let key = match c.key.as_str() {
            "ArrowUp" => named(NamedKey::ArrowUp),
            "ArrowDown" => named(NamedKey::ArrowDown),
            "ArrowLeft" => named(NamedKey::ArrowLeft),
            "ArrowRight" => named(NamedKey::ArrowRight),
            "Tab" => named(NamedKey::Tab),
            "Enter" => named(NamedKey::Enter),
            "Escape" => named(NamedKey::Escape),
            "Backspace" => named(NamedKey::Backspace),
            "Delete" => named(NamedKey::Delete),
            "Home" => named(NamedKey::Home),
            "End" => named(NamedKey::End),
            "PageUp" => named(NamedKey::PageUp),
            "PageDown" => named(NamedKey::PageDown),
            "F1" => named(NamedKey::F1),
            "F2" => named(NamedKey::F2),
            "F3" => named(NamedKey::F3),
            "F4" => named(NamedKey::F4),
            "F5" => named(NamedKey::F5),
            "F6" => named(NamedKey::F6),
            "F7" => named(NamedKey::F7),
            "F8" => named(NamedKey::F8),
            "F9" => named(NamedKey::F9),
            "F10" => named(NamedKey::F10),
            "F11" => named(NamedKey::F11),
            "F12" => named(NamedKey::F12),
            "Plus" => Some(Key::Character("+".into())),
            "Minus" => Some(Key::Character("-".into())),
            "Equals" => Some(Key::Character("=".into())),
            "Comma" => Some(Key::Character(",".into())),
            "Period" => Some(Key::Character(".".into())),
            "Slash" => Some(Key::Character("/".into())),
            "Semicolon" => Some(Key::Character(";".into())),
            "OpenBracket" => Some(Key::Character("[".into())),
            "CloseBracket" => Some(Key::Character("]".into())),
            "Space" => Some(Key::Character(" ".into())),
            k if k.len() == 1 => Some(Key::Character(k.to_ascii_lowercase())),
            _ => None,
        }?;
        Some(KeyAccelerator::new(m, key))
    }

    fn default_accelerator(action: MenuAction) -> Option<KeyAccelerator> {
        let cmd = Modifiers::META;
        let cmd_shift = Modifiers::META | Modifiers::SHIFT;
        let ch = |c: &str| Key::Character(c.into());
        let (m, k) = match action {
            MenuAction::New => (cmd, ch("n")),
            MenuAction::Open => (cmd, ch("o")),
            MenuAction::Save => (cmd, ch("s")),
            MenuAction::SaveAs => (cmd_shift, ch("s")),
            MenuAction::SaveAll => (cmd | Modifiers::ALT, ch("s")),
            MenuAction::OpenRecent => (cmd_shift, ch("e")),
            MenuAction::Quit => (cmd, ch("q")),
            MenuAction::Undo => (cmd, ch("z")),
            MenuAction::Redo => (cmd_shift, ch("z")),
            MenuAction::Cut => (cmd, ch("x")),
            MenuAction::Copy => (cmd, ch("c")),
            MenuAction::Paste => (cmd, ch("v")),
            MenuAction::SelectAll => (cmd, ch("a")),
            MenuAction::DuplicateLine => (
                Modifiers::ALT | Modifiers::SHIFT,
                Key::Named(NamedKey::ArrowDown),
            ),
            MenuAction::DeleteLine => (cmd_shift, ch("k")),
            MenuAction::GoToLine => (cmd, ch("l")),
            MenuAction::SplitEditor => (cmd, ch("\\")),
            MenuAction::GoToHeading => (cmd_shift, ch("o")),
            MenuAction::GoToMatchingBracket => (cmd, ch("j")),
            MenuAction::SelectInsideBrackets => (cmd_shift, ch("j")),
            MenuAction::Print => (cmd, ch("p")),
            MenuAction::GotoAnything => (cmd, ch("t")),
            MenuAction::SelectNextOccurrence => (cmd, ch("d")),
            MenuAction::SkipOccurrence => (cmd_shift, ch("d")),
            MenuAction::SelectAllOccurrences => (cmd_shift, ch("l")),
            MenuAction::ToggleComment => (cmd, ch("/")),
            MenuAction::CompleteWord => (Modifiers::CONTROL, ch(" ")),
            MenuAction::MdBold => (cmd, ch("b")),
            MenuAction::MdItalic => (cmd, ch("i")),
            MenuAction::MdCode => (cmd, ch("e")),
            MenuAction::MdLink => (cmd, ch("k")),
            MenuAction::IndentLines => (cmd, ch("]")),
            MenuAction::OutdentLines => (cmd, ch("[")),
            MenuAction::RecordMacro => (cmd_shift, ch("r")),
            MenuAction::PlayMacro => (cmd_shift, ch("m")),
            MenuAction::AddCursorAbove => (cmd | Modifiers::ALT, Key::Named(NamedKey::ArrowUp)),
            MenuAction::AddCursorBelow => (cmd | Modifiers::ALT, Key::Named(NamedKey::ArrowDown)),
            MenuAction::MoveLineUp => (Modifiers::ALT, Key::Named(NamedKey::ArrowUp)),
            MenuAction::MoveLineDown => (Modifiers::ALT, Key::Named(NamedKey::ArrowDown)),
            MenuAction::CloseTab => (cmd, ch("w")),
            MenuAction::ReopenTab => (cmd_shift, ch("t")),
            MenuAction::NextTab => (Modifiers::CONTROL, Key::Named(NamedKey::Tab)),
            MenuAction::FocusNextRegion => (Modifiers::empty(), Key::Named(NamedKey::F6)),
            MenuAction::ToggleBookmark => (cmd, Key::Named(NamedKey::F2)),
            MenuAction::NextBookmark => (Modifiers::empty(), Key::Named(NamedKey::F2)),
            MenuAction::PrevBookmark => (Modifiers::SHIFT, Key::Named(NamedKey::F2)),
            MenuAction::DistractionFree if cfg!(target_os = "macos") => {
                (cmd | Modifiers::CONTROL | Modifiers::SHIFT, ch("f"))
            }
            MenuAction::DistractionFree => (Modifiers::empty(), Key::Named(NamedKey::F11)),
            MenuAction::NextSpellingError => (cmd, ch(";")),
            MenuAction::PrevSpellingError => (cmd_shift, ch(";")),
            MenuAction::FocusPrevRegion => (Modifiers::SHIFT, Key::Named(NamedKey::F6)),
            MenuAction::PrevTab => (
                Modifiers::CONTROL | Modifiers::SHIFT,
                Key::Named(NamedKey::Tab),
            ),
            MenuAction::MoveTabLeft => (
                Modifiers::CONTROL | Modifiers::SHIFT,
                Key::Named(NamedKey::PageUp),
            ),
            MenuAction::MoveTabRight => (
                Modifiers::CONTROL | Modifiers::SHIFT,
                Key::Named(NamedKey::PageDown),
            ),
            MenuAction::Find => (cmd, ch("f")),
            MenuAction::FindNext => (cmd, ch("g")),
            MenuAction::FindPrev => (cmd_shift, ch("g")),
            MenuAction::Replace => (cmd | Modifiers::ALT, ch("f")),
            MenuAction::Settings => (cmd, ch(",")),
            MenuAction::ZoomIn => (cmd, ch("+")),
            MenuAction::ZoomOut => (cmd, ch("-")),
            MenuAction::ZoomReset => (cmd, ch("0")),
            MenuAction::CommandPalette => (cmd_shift, ch("p")),
            MenuAction::FindInFolder => (cmd_shift, ch("f")),
            MenuAction::FolderSidebar => (cmd_shift, ch("b")),
            MenuAction::MarkdownSplit => (cmd_shift, ch("v")),
            MenuAction::MarkdownSource | MenuAction::MarkdownPreview | MenuAction::ExportPdf => {
                return None;
            }
            MenuAction::JsonValidate
            | MenuAction::JsonFormat
            | MenuAction::JsonMinify
            | MenuAction::SortLines
            | MenuAction::SortLinesDesc
            | MenuAction::SortLinesNatural
            | MenuAction::SortLinesIgnoringCase
            | MenuAction::TitleCase
            | MenuAction::CamelCase
            | MenuAction::PascalCase
            | MenuAction::SnakeCase
            | MenuAction::KebabCase
            | MenuAction::ConstantCase
            | MenuAction::JoinLines
            | MenuAction::UniqueLines
            | MenuAction::TrimTrailing
            | MenuAction::UpperCase
            | MenuAction::LowerCase
            | MenuAction::Base64Encode
            | MenuAction::Base64Decode
            | MenuAction::UrlEncode
            | MenuAction::UrlDecode
            | MenuAction::TimestampUtc
            | MenuAction::TimestampLocal
            | MenuAction::InsertUuid
            | MenuAction::ToLf
            | MenuAction::ToCrLf
            | MenuAction::GoToBookmark
            | MenuAction::ClearBookmarks
            | MenuAction::CheckSpelling
            | MenuAction::InsertAtCursors
            | MenuAction::MdHeading
            | MenuAction::MdBullet
            | MenuAction::MdNumbered
            | MenuAction::MdTask
            | MenuAction::MdQuote
            | MenuAction::OpenFolder
            | MenuAction::RevealInSidebar
            | MenuAction::LogFollow
            | MenuAction::CompareIgnoreWhitespace
            | MenuAction::IndentDefault
            | MenuAction::IndentSpaces
            | MenuAction::IndentTabs
            | MenuAction::IndentWidth2
            | MenuAction::IndentWidth4
            | MenuAction::IndentWidth8
            | MenuAction::IndentToSpaces
            | MenuAction::IndentToTabs
            | MenuAction::IndentSettings
            | MenuAction::ChooseLanguage
            | MenuAction::OpenLink
            | MenuAction::CompareTabs
            | MenuAction::StructuredView
            | MenuAction::ReopenWithEncoding
            | MenuAction::SaveWithEncoding
            | MenuAction::Fold
            | MenuAction::Unfold
            | MenuAction::UnfoldAll
            | MenuAction::CheckUpdates
            | MenuAction::LocalHistory
            | MenuAction::ClearHistory
            | MenuAction::OpenLog
            | MenuAction::PinTab
            | MenuAction::UnpinTab
            | MenuAction::OpenLanguagesFolder
            | MenuAction::OpenExtensionsFolder
            | MenuAction::InstallExtensionFolder
            | MenuAction::InstallExtensionFile
            | MenuAction::ManageExtensions
            | MenuAction::ExportSettings
            | MenuAction::ImportSettings
            | MenuAction::WordWrap
            | MenuAction::Minimap
            | MenuAction::InvisibleCharacters
            | MenuAction::IndentGuides
            | MenuAction::ColumnGuide
            | MenuAction::VimMode
            | MenuAction::About
            // No key on the Mac (#1100).
            | MenuAction::Help
            | MenuAction::KeyboardShortcuts
            | MenuAction::ReportProblem
            | MenuAction::Support
            | MenuAction::XmlValidate
            | MenuAction::XmlFormat
            | MenuAction::YamlValidate
            | MenuAction::Revert
            | MenuAction::CloseOthers
            | MenuAction::CloseAll
            | MenuAction::CopyPath
            | MenuAction::Reveal
            | MenuAction::RenameFile
            | MenuAction::CompareSaved
            | MenuAction::CompareClipboard
            | MenuAction::CompareCommitted
            | MenuAction::NextChange
            | MenuAction::PrevChange
            | MenuAction::StageChange
            | MenuAction::DiscardChange
            | MenuAction::CompareFile
            | MenuAction::PlayMacroTimes
            | MenuAction::SaveMacro
            | MenuAction::PlaySavedMacro
            | MenuAction::DeleteSavedMacro
            | MenuAction::RunRecipe
            | MenuAction::NewRecipe
            | MenuAction::EditRecipe
            | MenuAction::CopyExampleRecipe
            | MenuAction::SaveRecipe
            | MenuAction::OpenRecipesFolder
            | MenuAction::SplitDown
            | MenuAction::ClosePane
            | MenuAction::FocusNextPane
            | MenuAction::FocusPrevPane
            | MenuAction::AddCursorsToLineEnds
            | MenuAction::Toolbar
            | MenuAction::Outline => return None,
            #[cfg(feature = "extension-code")]
            MenuAction::RunExtensionCommand => return None,
        };
        Some(KeyAccelerator::new(m, k))
    }

    impl NativeMenu {
        /// Build and install the menu bar. Call once the app has started.
        /// `wake` is called from the menu callback to repaint the UI.
        pub fn install(
            label: Label<'_>,
            keymap: &super::Keymap,
            wake: impl Fn() + Send + Sync + 'static,
        ) -> Option<Self> {
            let mut items: Vec<Entry> = Vec::new();
            let mut make = |action: MenuAction| -> Box<dyn muda::IsMenuItem> {
                let text = label(action.label_id());
                let (item, boxed): (Native, Box<dyn muda::IsMenuItem>) = if action.check().is_some()
                {
                    let i = CheckMenuItem::with_id(action.id(), text, true, false, None);
                    (Native::Check(i.clone()), Box::new(i))
                } else {
                    let i = MenuItem::with_id(action.id(), text, true, None);
                    (Native::Plain(i.clone()), Box::new(i))
                };
                item.set_key_accelerator(accelerator(action, keymap));
                items.push(Entry {
                    action,
                    item,
                    shown: RefCell::new(None),
                });
                boxed
            };
            fn section(
                list: &[Item],
                label: Label<'_>,
                make: &mut dyn FnMut(MenuAction) -> Box<dyn muda::IsMenuItem>,
            ) -> Vec<Box<dyn muda::IsMenuItem>> {
                list.iter()
                    .filter_map(|i| -> Option<Box<dyn muda::IsMenuItem>> {
                        Some(match i {
                            Item::A(a) => make(*a),
                            Item::Sep => Box::new(PredefinedMenuItem::separator()),
                            Item::Sub(title, sub) => {
                                let children = section(sub, label, make);
                                let refs: Vec<&dyn muda::IsMenuItem> =
                                    children.iter().map(|b| b.as_ref()).collect();
                                Box::new(Submenu::with_items(label(title), true, &refs).ok()?)
                            }
                        })
                    })
                    .collect()
            }
            let mut make_one = |a: MenuAction| make(a);

            let hide = label("app-hide");
            let hide_others = label("app-hide-others");
            let show_all = label("app-show-all");
            let about = make_one(MenuAction::About);
            let settings = make_one(MenuAction::Settings);
            // The store build has no update check (the App Store updates it).
            let updates = (!text3_app::STORE).then(|| make_one(MenuAction::CheckUpdates));
            let quit = make_one(MenuAction::Quit);
            let sep = || PredefinedMenuItem::separator();
            let (s1, s2, s3) = (sep(), sep(), sep());
            let hide_item = PredefinedMenuItem::hide(Some(&hide));
            let hide_others_item = PredefinedMenuItem::hide_others(Some(&hide_others));
            let show_all_item = PredefinedMenuItem::show_all(Some(&show_all));
            let mut app_refs: Vec<&dyn muda::IsMenuItem> =
                vec![about.as_ref(), &s1, settings.as_ref()];
            if let Some(u) = &updates {
                app_refs.push(u.as_ref());
            }
            app_refs.extend([
                &s2 as &dyn muda::IsMenuItem,
                &hide_item,
                &hide_others_item,
                &show_all_item,
                &s3,
                quit.as_ref(),
            ]);
            let app = Submenu::with_items("Text³", true, &app_refs).ok()?;
            let minimize = label("window-minimize");
            let zoom = label("window-zoom");
            let mut menus: Vec<Submenu> = Vec::new();
            // The two menus macOS is told about.
            let (mut window, mut help) = (None, None);
            for (title, list) in super::top_level() {
                // File's settings, update and quit items and Help's About
                // live in the app menu.
                let list: Vec<Item> = match title {
                    "menu-file" => super::file_items(),
                    "menu-help" => super::help_items(),
                    _ => list,
                };
                let mut children = section(&list, label, &mut make_one);
                if title == "menu-window" {
                    children.push(Box::new(PredefinedMenuItem::separator()));
                    children.push(Box::new(PredefinedMenuItem::minimize(Some(&minimize))));
                    children.push(Box::new(PredefinedMenuItem::maximize(Some(&zoom))));
                }
                let refs: Vec<&dyn muda::IsMenuItem> =
                    children.iter().map(|b| b.as_ref()).collect();
                let submenu = Submenu::with_items(label(title), true, &refs).ok()?;
                match title {
                    "menu-window" => window = Some(submenu.clone()),
                    "menu-help" => help = Some(submenu.clone()),
                    _ => {}
                }
                menus.push(submenu);
            }
            let (window, help) = (window?, help?);
            let mut top: Vec<&dyn muda::IsMenuItem> = vec![&app];
            top.extend(menus.iter().map(|m| m as &dyn muda::IsMenuItem));
            let menu = Menu::with_items(&top).ok()?;
            menu.init_for_nsapp();
            // Commands without a shortcut were marked, not left empty.
            text3_platform::clear_marked_menu_keys();
            window.set_as_windows_menu_for_nsapp();
            // Gives it the system's search field and Cmd+?.
            help.set_as_help_menu_for_nsapp();

            let (tx, rx) = channel();
            MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
                if let Some(a) = MenuAction::from_id(e.id().as_ref()) {
                    let _ = tx.send((a, text3_platform::menu_chosen_by_key()));
                    wake();
                }
            })));
            Some(Self {
                _menu: menu,
                items,
                rx,
            })
        }

        /// Apply a (changed) keymap to the menu items' shortcuts.
        pub fn apply_keymap(&self, keymap: &super::Keymap) {
            for e in &self.items {
                e.item.set_key_accelerator(accelerator(e.action, keymap));
            }
            text3_platform::clear_marked_menu_keys();
        }

        /// Remove all shortcuts (while the user records a new one).
        pub fn clear_shortcuts(&self) {
            for e in &self.items {
                e.item.set_key_accelerator(None);
            }
            text3_platform::clear_marked_menu_keys();
        }

        /// Commands chosen since the last call, each with whether its
        /// keyboard shortcut chose it.
        pub fn poll(&self) -> Vec<(MenuAction, bool)> {
            let chosen: Vec<(MenuAction, bool)> = self.rx.try_iter().collect();
            // macOS flips a check item's mark itself when it is chosen;
            // forget what it shows so the next update sets the real state.
            for e in &self.items {
                if chosen.iter().any(|(a, _)| *a == e.action) {
                    e.shown.replace(None);
                }
            }
            chosen
        }

        /// Bring the items in line with the shell's state, touching only
        /// those that changed.
        pub fn update(&self, state: &dyn Fn(MenuAction) -> ItemState, label: Label<'_>) {
            for e in &self.items {
                let want = state(e.action);
                if e.shown.borrow().as_ref() == Some(&want) {
                    continue;
                }
                let before = e.shown.replace(Some(want.clone()));
                let text_changed = before
                    .as_ref()
                    .map_or(want.label_id != e.action.label_id(), |b| {
                        b.label_id != want.label_id
                    });
                match &e.item {
                    Native::Plain(i) => {
                        i.set_enabled(want.enabled);
                        if text_changed {
                            i.set_text(label(want.label_id));
                        }
                    }
                    Native::Check(i) => {
                        i.set_enabled(want.enabled);
                        i.set_checked(want.checked);
                        if text_changed {
                            i.set_text(label(want.label_id));
                        }
                    }
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::super::{Keymap, MenuAction};
        use super::accelerator;
        use text3_app::keymap::Preset;

        #[test]
        fn bracket_commands_have_native_keys_and_keep_existing_bindings() {
            let go = MenuAction::GoToMatchingBracket;
            let inside = MenuAction::SelectInsideBrackets;
            let mut own = Keymap::default();
            assert!(accelerator(go, &own).is_some());
            assert!(accelerator(inside, &own).is_some());
            own.read_line("key.edit.join-lines", "Mod+J");
            assert!(accelerator(go, &own).is_none());
            assert!(accelerator(inside, &own).is_some());
            let npp = Keymap {
                preset: Preset::NotepadPlusPlus,
                ..Keymap::default()
            };
            assert!(accelerator(go, &npp).is_none(), "Join Lines has Mod+J");
        }

        /// The native menu runs the first item with a key, so a command
        /// that yields its chord (#1100, #1192) shows none there either.
        #[test]
        fn a_chord_already_bound_leaves_the_native_item_without_a_key() {
            let all = MenuAction::SelectAllOccurrences;
            let mut own = Keymap::default();
            assert!(accelerator(all, &own).is_some());
            own.read_line("key.edit.join-lines", "Mod+Shift+L");
            assert!(accelerator(all, &own).is_none());
            assert!(accelerator(MenuAction::JoinLines, &own).is_some());

            let mut npp = Keymap {
                preset: Preset::NotepadPlusPlus,
                ..Keymap::default()
            };
            assert!(accelerator(all, &npp).is_none());
            assert!(accelerator(MenuAction::DeleteLine, &npp).is_some());
            npp.read_line("key.edit.delete-line", "");
            assert!(accelerator(all, &npp).is_some(), "the chord is free");

            // Help has no key on the Mac, bound F1 or not.
            assert!(accelerator(MenuAction::Help, &Keymap::default()).is_none());
            own.read_line("key.edit.join-lines", "F1");
            assert!(accelerator(MenuAction::Help, &own).is_none());
            assert!(accelerator(MenuAction::JoinLines, &own).is_some());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{access_keys, alt_menu_key};

    fn frame(
        events: Vec<egui::Event>,
        keys: &[Option<char>],
        bound: &[egui::Key],
    ) -> (Option<usize>, Vec<egui::Event>) {
        let ctx = egui::Context::default();
        ctx.begin_pass(egui::RawInput {
            events,
            ..Default::default()
        });
        let hit = alt_menu_key(&ctx, keys, bound);
        let left = ctx.input(|i| i.events.clone());
        ctx.end_pass().textures_delta.clear();
        (hit, left)
    }

    fn key(k: egui::Key, mods: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: mods,
        }
    }

    /// #889: on a Finnish or German Mac `[` is Option+8, so Cmd+Option+[
    /// arrives as the digit key and never matches a bracket chord. The
    /// macOS Notepad++ Fold and Unfold chords are letters and match.
    #[test]
    fn mac_fold_chords_are_reachable_on_finnish_layout() {
        use text3_app::keymap::{Chord, Preset};
        let mods = egui::Modifiers {
            alt: true,
            mac_cmd: true,
            command: true,
            ..Default::default()
        };
        let shortcut = |id: &str| {
            let (_, s) = Preset::NotepadPlusPlus
                .overrides_for(true)
                .iter()
                .find(|o| o.0 == id)
                .unwrap();
            super::chord_to_egui(&Chord::parse(s).unwrap()).unwrap()
        };
        let consumed = |ev: egui::Event, sc: &egui::KeyboardShortcut| {
            let ctx = egui::Context::default();
            ctx.begin_pass(egui::RawInput {
                events: vec![ev],
                ..Default::default()
            });
            let hit = ctx.input_mut(|i| i.consume_shortcut(sc));
            ctx.end_pass().textures_delta.clear();
            hit
        };
        // The old chord: a Finnish Cmd+Option+8 is the Num8 key.
        let old = egui::KeyboardShortcut::new(mods, egui::Key::OpenBracket);
        assert!(!consumed(key(egui::Key::Num8, mods), &old));
        let with_shift = egui::Modifiers {
            shift: true,
            ..mods
        };
        let fold = shortcut("view.fold");
        let unfold = shortcut("view.unfold");
        assert!(consumed(key(egui::Key::F, with_shift), &fold));
        assert!(consumed(key(egui::Key::U, with_shift), &unfold));
    }

    #[test]
    fn menus_get_the_first_free_letter_of_their_title() {
        let t = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            access_keys(&t(&["File", "Edit", "View", "Tools", "Window", "Help"])),
            [
                Some('f'),
                Some('e'),
                Some('v'),
                Some('t'),
                Some('w'),
                Some('h')
            ]
        );
        // Finnish: Tiedosto, Muokkaa, Näytä, Työkalut, Ikkuna, Ohje.
        assert_eq!(
            access_keys(&t(&[
                "Tiedosto",
                "Muokkaa",
                "Näytä",
                "Työkalut",
                "Ikkuna",
                "Ohje"
            ])),
            [
                Some('t'),
                Some('m'),
                Some('n'),
                Some('y'),
                Some('i'),
                Some('o')
            ]
        );
    }

    #[test]
    fn alt_letter_opens_its_menu_and_types_nothing() {
        let alt = egui::Modifiers::ALT;
        let keys = [Some('f'), Some('e')];
        let (hit, left) = frame(
            vec![key(egui::Key::F, alt), egui::Event::Text("f".into())],
            &keys,
            &[],
        );
        assert_eq!(hit, Some(0));
        assert!(left.is_empty(), "{left:?}");
        // No menu with that letter: still nothing typed.
        let (hit, left) = frame(
            vec![key(egui::Key::Q, alt), egui::Event::Text("q".into())],
            &keys,
            &[],
        );
        assert_eq!(hit, None);
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn bound_chords_altgr_text_and_alt_arrows_pass_through() {
        let alt = egui::Modifiers::ALT;
        let keys = [Some('f')];
        // A user shortcut on Alt+F keeps it.
        let (hit, left) = frame(vec![key(egui::Key::F, alt)], &keys, &[egui::Key::F]);
        assert_eq!((hit, left.len()), (None, 1));
        // AltGr on Windows is Ctrl+Alt: "€" is typed.
        let altgr = egui::Modifiers {
            alt: true,
            ctrl: true,
            ..Default::default()
        };
        let (hit, left) = frame(
            vec![key(egui::Key::E, altgr), egui::Event::Text("€".into())],
            &keys,
            &[],
        );
        assert_eq!((hit, left.len()), (None, 2));
        // Alt+Up (Move Line Up) is not a letter.
        let (_, left) = frame(vec![key(egui::Key::ArrowUp, alt)], &keys, &[]);
        assert_eq!(left.len(), 1);
    }

    /// Title Case (en-US, docs/UX.md rule 5): words start with a capital
    /// letter, except short articles, conjunctions and prepositions inside.
    fn title_case(label: &str) -> bool {
        const SMALL: &[&str] = &[
            "a", "an", "the", "and", "or", "nor", "but", "as", "at", "by", "for", "in", "of", "on",
            "to", "up", "via", "with", "from", "into",
        ];
        let words: Vec<&str> = label.split_whitespace().collect();
        words.iter().enumerate().all(|(n, w)| {
            let core = w.trim_matches(|c: char| !c.is_alphanumeric());
            let Some(first) = core.chars().next() else {
                return true;
            };
            let inner = n > 0 && n + 1 < words.len();
            if inner && SMALL.contains(&core.to_lowercase().as_str()) {
                return core.chars().all(char::is_lowercase);
            }
            !first.is_alphabetic() || first.is_uppercase() || core == "macOS"
        })
    }

    #[test]
    fn menu_labels_are_title_case() {
        let l10n = text3_i18n::Localizer::new(&["en-US"]).unwrap();
        let mut ids: Vec<&str> = MenuAction::ALL.iter().map(|a| a.label_id()).collect();
        fn subs<'a>(items: &[Item], ids: &mut Vec<&'a str>)
        where
            'static: 'a,
        {
            for item in items {
                if let Item::Sub(label, inner) = item {
                    ids.push(label);
                    subs(inner, ids);
                }
            }
        }
        for (label, items) in top_level() {
            ids.push(label);
            subs(&items, &mut ids);
        }
        ids.extend(["menu-stop-macro", "menu-record-macro"]);
        let bad: Vec<String> = ids
            .iter()
            .map(|id| l10n.get(id))
            // Written in the style they name (#1134).
            .filter(|l| !["camelCase", "snake_case", "kebab-case"].contains(&l.as_str()))
            .filter(|l| !title_case(l))
            .collect();
        assert!(bad.is_empty(), "not Title Case: {bad:?}");
        assert!(title_case("Compare with Saved Version"));
        assert!(!title_case("Compare With saved version"));
    }
    use super::*;

    /// #687: only the Mac App Store sandbox hides Export as PDF. The
    /// Microsoft Store MSIX is also built with `--features store` and
    /// keeps it wherever Text³ prints.
    #[test]
    fn only_the_mac_app_store_hides_export_as_pdf() {
        assert!(exports_with(true, false));
        assert!(!exports_with(true, true));
        assert!(!exports_with(false, false));
        assert_eq!(
            text3_app::MAC_STORE,
            text3_app::STORE && cfg!(target_os = "macos")
        );
        if !cfg!(target_os = "macos") {
            assert_eq!(exports(), prints());
            assert_eq!(
                MenuAction::ExportPdf.available(),
                prints(),
                "Export as PDF is in the menu wherever Print… is"
            );
        }
    }

    fn walk_menu(menu: &str, items: &[Item], depth: usize, out: &mut Vec<MenuAction>) {
        // Menus are at most two levels: top level and one submenu (#188).
        assert!(depth <= 1, "submenu inside a submenu");
        let entries = items.iter().filter(|i| !matches!(i, Item::Sep)).count();
        // Top level at most 20, submenus at most 10; Edit at most 17
        // (#471); File at most 22 with Export as PDF… and Print… (#468;
        // with Settings, Updates and Quit). The next addition to File
        // regroups it; any other goes back to design review.
        let max = match (depth, menu) {
            (0, "menu-edit") => 17,
            // Regrouped for the toolbar (#548): UX rule 3's 15.
            (0, "menu-view") => 15,
            (0, "menu-file") => 22,
            (0, _) => 20,
            // Go To holds both bracket commands (#1196, G1 review): the one
            // submenu over 10, within UX rule 3's 15.
            _ if items
                .iter()
                .any(|i| matches!(i, Item::A(MenuAction::SelectInsideBrackets))) =>
            {
                11
            }
            _ => 10,
        };
        assert!(entries <= max, "{entries} entries in {menu} at one level");
        for i in items {
            match i {
                Item::A(a) => out.push(*a),
                Item::Sub(_, sub) => walk_menu(menu, sub, depth + 1, out),
                Item::Sep => {}
            }
        }
    }

    /// #468 (D46): where Text³ prints, Mod+P prints and Go to Anything is
    /// Mod+T in both presets; elsewhere Mod+P stays Go to Anything. No two
    /// commands share a chord either way.
    #[test]
    fn print_and_goto_anything_keys() {
        let chord = |s: &str| chord_to_egui(&Chord::parse(s).unwrap());
        for preset in [Preset::Default, Preset::NotepadPlusPlus] {
            let k = Keymap {
                preset,
                ..Keymap::default()
            };
            let (print, goto) = if prints() {
                (chord("Mod+P"), chord("Mod+T"))
            } else {
                (None, chord("Mod+P"))
            };
            assert_eq!(MenuAction::Print.shortcut(&k), print, "{preset:?}");
            assert_eq!(MenuAction::GotoAnything.shortcut(&k), goto, "{preset:?}");
            let mut seen: Vec<(KeyboardShortcut, MenuAction)> = Vec::new();
            for a in MenuAction::ALL {
                if let Some(s) = a.shortcut(&k) {
                    if let Some((_, b)) = seen.iter().find(|(t, _)| *t == s) {
                        panic!("{preset:?}: {a:?} and {b:?} share {s:?}");
                    }
                    seen.push((s, a));
                }
            }
        }
    }

    /// G1 (#468): Print… ends File's own items in a group of its own,
    /// before Settings; only where Text³ prints.
    #[test]
    fn print_ends_the_file_menu_where_it_exists() {
        // The native macOS File menu is built from the same items.
        let native = file_items();
        for (a, exists) in [
            (MenuAction::Print, prints()),
            (MenuAction::ExportPdf, exports()),
        ] {
            assert_eq!(native.iter().any(|i| matches!(i, A(b) if *b == a)), exists);
        }
        let (_, file) = top_level().into_iter().next().unwrap();
        let at = file.iter().position(|i| matches!(i, A(MenuAction::Print)));
        if !prints() {
            assert_eq!(at, None);
            return;
        }
        let at = at.expect("File › Print…");
        // G1 (#468, #537): … Show in … · sep · Export as PDF… · Print… · sep.
        let first = if exports() {
            assert!(matches!(file[at - 1], A(MenuAction::ExportPdf)));
            at - 1
        } else {
            at
        };
        assert!(matches!(file[first - 1], Sep));
        assert!(matches!(file[first - 2], A(MenuAction::Reveal)));
        assert!(matches!(file[at + 1], Sep));
        assert!(matches!(file[at + 2], A(MenuAction::Settings)));
    }

    /// G1 on #468 (finding 1): File › Print…, its palette entry and Mod+P
    /// come and go together (on Linux with GTK 3), and a command this
    /// machine lacks has no shortcut, not even the user's own, so its key
    /// is never dead.
    #[test]
    fn print_item_palette_entry_and_key_go_together() {
        let k = Keymap::default();
        let in_file = file_items()
            .iter()
            .any(|i| matches!(i, A(MenuAction::Print)));
        assert_eq!(in_file, prints());
        assert_eq!(MenuAction::Print.available(), prints(), "palette");
        assert_eq!(MenuAction::Print.shortcut(&k).is_some(), prints());
        let p = chord_to_egui(&Chord::parse("Mod+P").unwrap());
        let goto = MenuAction::GotoAnything.shortcut(&k);
        assert_eq!(
            goto == p,
            !prints(),
            "Mod+P is Go to Anything without Print"
        );

        let mut own = Keymap::default();
        own.custom.insert(
            MenuAction::Print.id().to_owned(),
            Some(Chord::parse("Mod+Shift+F12").unwrap()),
        );
        assert!(MenuAction::Print.shortcut_if(&own, true).is_some());
        assert_eq!(MenuAction::Print.shortcut_if(&own, false), None);
    }

    /// The Mac App Store build's Edit menu has Discard Change but no Stage
    /// Change (#929, ADR 0008).
    #[test]
    fn store_menu_has_no_stage_change() {
        fn has(items: &[Item], a: MenuAction) -> bool {
            items.iter().any(|i| match i {
                A(x) => *x == a,
                Sub(_, sub) => has(sub, a),
                _ => false,
            })
        }
        let normal = edit_items_for(false);
        assert!(has(&normal, MenuAction::StageChange));
        if cfg!(target_os = "macos") {
            let store = edit_items_for(true);
            assert!(!has(&store, MenuAction::StageChange));
            assert!(has(&store, MenuAction::DiscardChange));
        }
    }

    /// #1100: Help's order; on macOS its menu is the same without About,
    /// which is in the app menu, and without a trailing separator.
    #[test]
    fn help_menu_order_and_about_last() {
        let (title, help) = top_level().pop().unwrap();
        assert_eq!(title, "menu-help");
        assert!(matches!(
            help.as_slice(),
            [
                A(MenuAction::Help),
                A(MenuAction::KeyboardShortcuts),
                A(MenuAction::ReportProblem),
                Sep,
                A(MenuAction::About)
            ]
        ));
        assert!(matches!(
            HELP_ITEMS,
            [
                A(MenuAction::Help),
                A(MenuAction::KeyboardShortcuts),
                A(MenuAction::ReportProblem)
            ]
        ));
        let l10n = text3_i18n::Localizer::new(&["en-US"]).unwrap();
        for (a, label) in [
            (MenuAction::Help, "Text³ Help"),
            (MenuAction::KeyboardShortcuts, "Keyboard Shortcuts"),
            (MenuAction::ReportProblem, "Report a Problem"),
        ] {
            assert_eq!(l10n.get(a.label_id()), label);
            assert!(MenuAction::ALL.contains(&a), "palette");
        }
    }

    #[test]
    fn menus_are_short_one_level_deep_and_complete() {
        let mut seen = Vec::new();
        for (menu, items) in top_level() {
            walk_menu(menu, &items, 0, &mut seen);
        }
        let mut sorted: Vec<&str> = seen.iter().map(|a| a.id()).collect();
        sorted.sort_unstable();
        let n = sorted.len();
        sorted.dedup();
        assert_eq!(n, sorted.len(), "a command appears twice");
        // Merged into Pin Tab (a check item); still in the palette.
        assert!(!seen.contains(&MenuAction::UnpinTab));
        for a in [
            MenuAction::ClearHistory,
            MenuAction::ToLf,
            MenuAction::RecordMacro,
            MenuAction::SaveWithEncoding,
            MenuAction::ToggleComment,
        ] {
            assert!(seen.contains(&a), "{a:?} missing from the menus");
        }
    }
    use text3_app::keymap::{Keymap, Preset};

    #[test]
    fn notepadpp_import_maps_to_menu_commands() {
        use text3_app::npp_shortcuts::{INTERNAL_COMMANDS, SCINTILLA_COMMANDS};
        for (n, id) in INTERNAL_COMMANDS.iter().chain(SCINTILLA_COMMANDS) {
            assert!(MenuAction::from_id(id).is_some(), "{n} -> {id}");
        }
    }

    #[test]
    fn notepadpp_import_applies_overrides() {
        let xml = r#"<NotepadPlus><InternalCommands>
            <Shortcut id="42010" Ctrl="yes" Alt="no" Shift="no" Key="68"/>
            <Shortcut id="41006" Ctrl="no" Alt="no" Shift="no" Key="0"/>
            <Shortcut id="43002" Ctrl="no" Alt="no" Shift="no" Key="114"/>
            <Shortcut id="42016" Ctrl="yes" Alt="yes" Shift="no" Key="85"/>
            <Shortcut id="42017" Ctrl="yes" Alt="yes" Shift="no" Key="85"/>
            </InternalCommands></NotepadPlus>"#;
        let import = text3_app::npp_shortcuts::parse(xml.as_bytes()).unwrap();
        assert_eq!(import.entries.len(), 5);
        let mut keymap = Keymap::default();
        let conflicts = apply_import(&mut keymap, &import.entries);
        let sc = |a: MenuAction| a.shortcut(&keymap);
        let chord = |s: &str| chord_to_egui(&Chord::parse(s).unwrap());
        assert_eq!(sc(MenuAction::DuplicateLine), chord("Mod+D"));
        // Mod+D selected the next occurrence by default; it moved.
        assert_eq!(sc(MenuAction::SelectNextOccurrence), None);
        assert_eq!(sc(MenuAction::Save), None);
        assert_eq!(sc(MenuAction::FindNext), chord("F3"));
        // Untouched commands keep their defaults.
        assert_eq!(sc(MenuAction::Open), chord("Mod+O"));
        // Upper and lower case both got Mod+Alt+U from the file.
        assert_eq!(conflicts, 1);
        assert_eq!(sc(MenuAction::UpperCase), chord("Mod+Alt+U"));
        assert_eq!(sc(MenuAction::LowerCase), chord("Mod+Alt+U"));
        // Settings round-trip keeps the imported overrides.
        let mut back = Keymap::default();
        for line in keymap.encode().lines() {
            let (k, v) = line.split_once('=').unwrap();
            back.read_line(k, v);
        }
        assert_eq!(back, keymap);
    }

    /// Saved shortcut overrides name commands by id: Split Editor keeps
    /// its old id as Split Right, and every pane command has a label.
    #[test]
    fn pane_commands_keep_ids_and_have_labels() {
        assert_eq!(MenuAction::SplitEditor.command_id(), "view.split-editor");
        let mut keymap = Keymap::default();
        keymap.read_line("key.view.split-editor", "Mod+Alt+J");
        assert_eq!(
            MenuAction::SplitEditor.shortcut(&keymap),
            chord_to_egui(&Chord::parse("Mod+Alt+J").unwrap())
        );
        let en = include_str!("../../../locales/en-US/main.ftl");
        for a in [
            MenuAction::SplitEditor,
            MenuAction::SplitDown,
            MenuAction::ClosePane,
            MenuAction::FocusNextPane,
            MenuAction::FocusPrevPane,
            MenuAction::FocusNextRegion,
            MenuAction::FocusPrevRegion,
        ] {
            assert_eq!(MenuAction::from_id(a.command_id()), Some(a));
            let id = a.label_id();
            assert!(en.contains(&format!("\n{id} = ")), "{id} missing");
        }
    }

    /// No two commands share a default shortcut in any preset, on the
    /// platform the tests run on (CI covers macOS, Windows and Linux).
    #[test]
    fn default_shortcuts_are_unique() {
        for preset in [Preset::Default, Preset::NotepadPlusPlus] {
            let keymap = Keymap {
                preset,
                ..Keymap::default()
            };
            let mut seen: Vec<(KeyboardShortcut, MenuAction)> = Vec::new();
            for a in MenuAction::ALL {
                if let Some(s) = a.shortcut(&keymap) {
                    if let Some((_, other)) = seen.iter().find(|(k, _)| *k == s) {
                        panic!("{preset:?}: {a:?} and {other:?} share {s:?}");
                    }
                    seen.push((s, a));
                }
            }
        }
    }

    #[test]
    fn matching_bracket_is_a_palette_and_shortcut_command() {
        let action = MenuAction::GoToMatchingBracket;
        assert!(MenuAction::ALL.contains(&action));
        assert_eq!(MenuAction::from_id(action.id()), Some(action));
        assert_eq!(action.label_id(), "edit-go-to-matching-bracket");
        let shortcut = action.shortcut(&Keymap::default()).unwrap();
        assert_eq!(shortcut.logical_key, Key::J);
        assert_eq!(shortcut.modifiers, Modifiers::COMMAND);
        let select = MenuAction::SelectInsideBrackets;
        assert!(MenuAction::ALL.contains(&select));
        assert_eq!(MenuAction::from_id(select.id()), Some(select));
        assert_eq!(select.label_id(), "edit-select-inside-brackets");
        let shortcut = select.shortcut(&Keymap::default()).unwrap();
        assert_eq!(shortcut.logical_key, Key::J);
        assert_eq!(
            shortcut.modifiers,
            Modifiers::COMMAND.plus(Modifiers::SHIFT)
        );
        // Ctrl+J is Join Lines in the Notepad++ preset, which keeps it.
        let npp = Keymap {
            preset: Preset::NotepadPlusPlus,
            ..Keymap::default()
        };
        assert_eq!(action.shortcut(&npp), None);
        let join = KeyboardShortcut::new(Modifiers::COMMAND, Key::J);
        assert_eq!(MenuAction::JoinLines.shortcut(&npp), Some(join));
        let mut own = Keymap::default();
        own.custom
            .insert("view.zoom-in".into(), Some(Chord::parse("Mod+J").unwrap()));
        assert_eq!(action.shortcut(&own), None, "existing binding keeps J");
        own.custom.insert(
            "view.zoom-out".into(),
            Some(Chord::parse("Mod+Shift+J").unwrap()),
        );
        assert_eq!(
            select.shortcut(&own),
            None,
            "existing binding keeps Shift+J"
        );
    }

    /// Edit › Complete Word (#465, placed by #471): at the top level
    /// directly before Lines ▸, which holds Toggle Line Comment; real
    /// Ctrl+Space by default on every platform, Ctrl+Enter in the
    /// Notepad++ preset (its Word Completion), and Notepad++'s own
    /// shortcut imports.
    #[test]
    fn complete_word_sits_before_lines_with_ctrl_space() {
        let at = EDIT_ITEMS
            .iter()
            .position(|i| matches!(i, A(MenuAction::CompleteWord)))
            .unwrap();
        assert!(matches!(EDIT_ITEMS[at + 1], Sub("menu-lines", _)));
        assert!(
            !EDIT_ITEMS
                .iter()
                .any(|i| matches!(i, A(MenuAction::ToggleComment)))
        );
        let at = LINE_ITEMS
            .iter()
            .position(|i| matches!(i, A(MenuAction::OutdentLines)))
            .unwrap();
        assert!(matches!(LINE_ITEMS[at + 1], A(MenuAction::ToggleComment)));
        let s = MenuAction::CompleteWord
            .shortcut(&Keymap::default())
            .unwrap();
        assert_eq!(s, KeyboardShortcut::new(Modifiers::CTRL, Key::Space));
        assert!(!s.modifiers.command && !s.modifiers.mac_cmd, "real Ctrl");
        let npp = Keymap {
            preset: Preset::NotepadPlusPlus,
            ..Keymap::default()
        };
        assert_eq!(
            MenuAction::CompleteWord.shortcut(&npp),
            Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter))
        );
        assert!(
            text3_app::npp_shortcuts::INTERNAL_COMMANDS.contains(&(50001, "edit.complete-word"))
        );
    }
}

#[cfg(test)]
mod in_window_tests {
    use super::*;
    use egui::accesskit::{HasPopup, Node, Role, Toggled};
    use egui::{Event, PointerButton, Pos2};

    struct Bar {
        ctx: egui::Context,
        time: f64,
        keymap: Keymap,
        /// Real en-US labels instead of the message ids.
        en: Option<text3_i18n::Localizer>,
    }

    fn state(a: MenuAction) -> ItemState {
        ItemState {
            enabled: true,
            checked: matches!(a, MenuAction::WordWrap | MenuAction::MarkdownSplit),
            label_id: a.label_id(),
        }
    }

    impl Bar {
        fn new() -> Self {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            Self {
                ctx,
                time: 0.0,
                keymap: Keymap::default(),
                en: None,
            }
        }

        fn english() -> Self {
            Self {
                en: Some(text3_i18n::Localizer::new(&["en-US"]).unwrap()),
                ..Self::new()
            }
        }

        fn frame(&mut self, events: Vec<Event>) -> Vec<(egui::accesskit::NodeId, Node)> {
            self.time += 0.1;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1000.0, 800.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let keymap = &self.keymap;
            let en = &self.en;
            let mut out = self.ctx.run_ui(input, |ui| {
                let label = |id: &str| match en {
                    Some(l) => l.get(id),
                    None => id.to_owned(),
                };
                in_window(ui, &label, &state, keymap);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap().nodes
        }

        fn click(&mut self, at: Pos2) -> Vec<(egui::accesskit::NodeId, Node)> {
            self.frame(vec![Event::PointerMoved(at)]);
            self.frame(vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }]);
            self.frame(vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }]);
            self.frame(Vec::new())
        }
    }

    fn find<'a>(nodes: &'a [(egui::accesskit::NodeId, Node)], label: &str) -> &'a Node {
        nodes
            .iter()
            .map(|(_, n)| n)
            .find(|n| n.label().is_some_and(|l| l.ends_with(label)))
            .unwrap_or_else(|| panic!("no menu node {label}"))
    }

    fn center(n: &Node) -> Pos2 {
        let b = n.bounds().unwrap();
        Pos2::new(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
    }

    /// Check and radio items carry their state, submenus say they open a
    /// menu, and a submenu stays open while the pointer crosses the item
    /// below its title on the way to it (#188).
    #[test]
    fn view_menu_states_and_submenu() {
        let mut bar = Bar::new();
        let nodes = bar.frame(Vec::new());
        let nodes = bar.click(center(find(&nodes, "menu-view")));
        let wrap = find(&nodes, "view-word-wrap");
        assert_eq!(wrap.role(), Role::MenuItemCheckBox);
        assert_eq!(wrap.toggled(), Some(Toggled::True));
        let spelling = find(&nodes, "view-check-spelling");
        assert_eq!(
            spelling.role(),
            Role::MenuItemCheckBox,
            "spell check is a toggle"
        );
        let focus_mode = find(&nodes, "view-distraction-free");
        assert_eq!(focus_mode.toggled(), Some(Toggled::False));
        let split = find(&nodes, "view-markdown-split");
        assert_eq!(split.role(), Role::MenuItemRadio);
        assert_eq!(split.toggled(), Some(Toggled::True));
        let folding = find(&nodes, "menu-folding");
        assert_eq!(folding.has_popup(), Some(HasPopup::Menu));
        // Hover the submenu title: the submenu opens.
        let title = folding.bounds().unwrap();
        let start = Pos2::new(title.x1 as f32 - 4.0, ((title.y0 + title.y1) / 2.0) as f32);
        bar.frame(vec![Event::PointerMoved(start)]);
        let nodes = bar.frame(Vec::new());
        let unfold_all = find(&nodes, "view-unfold-all");
        // Move diagonally down-right towards the submenu, over the next
        // item of the parent menu.
        let target = center(unfold_all);
        let mut last = Vec::new();
        for step in 1..=4 {
            let t = step as f32 / 4.0;
            let p = start + (target - start) * t;
            last = bar.frame(vec![Event::PointerMoved(p)]);
        }
        assert!(
            last.iter()
                .any(|(_, n)| n.label().is_some_and(|l| l.ends_with("view-unfold-all"))),
            "the submenu closed on the way to it"
        );
        // View › Show (#548): the window's parts, the toolbar first.
        let mut bar = Bar::new();
        let nodes = bar.frame(Vec::new());
        let nodes = bar.click(center(find(&nodes, "menu-view")));
        let show = find(&nodes, "menu-show");
        assert_eq!(show.has_popup(), Some(HasPopup::Menu));
        let title = show.bounds().unwrap();
        let at = Pos2::new(title.x1 as f32 - 4.0, ((title.y0 + title.y1) / 2.0) as f32);
        bar.frame(vec![Event::PointerMoved(at)]);
        let shown = bar.frame(Vec::new());
        let toolbar = find(&shown, "view-toolbar");
        assert_eq!(toolbar.role(), Role::MenuItemCheckBox);
        assert_eq!(toolbar.toggled(), Some(Toggled::False), "hidden by default");
        let outline = find(&shown, "view-outline");
        assert_eq!(outline.toggled(), Some(Toggled::False));
        assert!(toolbar.bounds().unwrap().y0 < outline.bounds().unwrap().y0);
    }

    /// Edit › Go To (#471): a submenu that opens on hover, exposes its
    /// expanded state and holds Go to Line… by its English name.
    #[test]
    fn edit_go_to_submenu_holds_go_to_line() {
        let mut bar = Bar::english();
        let nodes = bar.frame(Vec::new());
        let nodes = bar.click(center(find(&nodes, "Edit")));
        let go_to = find(&nodes, "Go To");
        assert_eq!(go_to.has_popup(), Some(HasPopup::Menu));
        assert_eq!(go_to.is_expanded(), Some(false), "closed at first");
        let title = go_to.bounds().unwrap();
        let at = Pos2::new(title.x1 as f32 - 4.0, ((title.y0 + title.y1) / 2.0) as f32);
        bar.frame(vec![Event::PointerMoved(at)]);
        let nodes = bar.frame(Vec::new());
        let line = find(&nodes, "Go to Line…");
        assert_eq!(line.role(), Role::MenuItem);
        let bracket = find(&nodes, "Go to Matching Bracket");
        assert_eq!(bracket.role(), Role::MenuItem);
        assert!(bracket.bounds().unwrap().y0 > line.bounds().unwrap().y0);
        let inside = find(&nodes, "Select Inside Brackets");
        assert_eq!(inside.role(), Role::MenuItem);
        assert!(inside.bounds().unwrap().y0 > bracket.bounds().unwrap().y0);
        assert_eq!(find(&nodes, "Go To").is_expanded(), Some(true));
        find(&nodes, "Next Spelling Error");
    }

    /// Edit › Lines (#471, #478): opened on hover, its items are shown
    /// top to bottom in LINE_ITEMS order, Toggle Line Comment right after
    /// Outdent Lines, with a gap where each separator is.
    #[test]
    fn edit_lines_submenu_shows_its_items_in_order() {
        let mut bar = Bar::new();
        let nodes = bar.frame(Vec::new());
        let nodes = bar.click(center(find(&nodes, "menu-edit")));
        let lines = find(&nodes, "menu-lines");
        assert_eq!(lines.has_popup(), Some(HasPopup::Menu));
        let title = lines.bounds().unwrap();
        let at = Pos2::new(title.x1 as f32 - 4.0, ((title.y0 + title.y1) / 2.0) as f32);
        bar.frame(vec![Event::PointerMoved(at)]);
        let nodes = bar.frame(Vec::new());
        assert_eq!(find(&nodes, "menu-lines").is_expanded(), Some(true));
        let mut last: Option<(f64, f64)> = None;
        let mut after_sep = false;
        let mut shown = Vec::new();
        for item in LINE_ITEMS {
            let A(action) = item else {
                after_sep = true;
                continue;
            };
            let node = find(&nodes, action.label_id());
            assert_eq!(node.role(), Role::MenuItem, "{}", action.label_id());
            let b = node.bounds().unwrap();
            assert!(b.x0 >= title.x1 - 8.0, "in the submenu, not in Edit");
            if let Some((y0, y1)) = last {
                assert!(b.y0 > y0, "{} below the item before", action.label_id());
                if after_sep {
                    assert!(b.y0 > y1 + 1.0, "{}: separator gap", action.label_id());
                }
            }
            last = Some((b.y0, b.y1));
            after_sep = false;
            shown.push(*action);
        }
        assert_eq!(
            shown,
            [
                MenuAction::IndentLines,
                MenuAction::OutdentLines,
                MenuAction::ToggleComment,
                MenuAction::DuplicateLine,
                MenuAction::DeleteLine,
                MenuAction::JoinLines,
                MenuAction::MoveLineUp,
                MenuAction::MoveLineDown,
            ]
        );
    }
}

/// The user wiki (docs/wiki) checked against the menus, shortcuts and
/// settings (#358).
#[cfg(test)]
#[path = "wiki_check.rs"]
mod wiki_check;
