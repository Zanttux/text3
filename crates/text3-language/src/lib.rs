//! Language detection and syntax highlighting with Tree-sitter.
//!
//! Highlighting is a pure function of the source text, safe to run on a
//! background thread and cancellable. Output spans are byte ranges with a
//! small, theme-independent [`Style`] vocabulary; the UI maps styles to
//! colours.

use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

mod chunked;
mod folds;
mod incremental;
mod layers;
mod lexer;
mod packed;
mod symbols;
pub mod user;

pub use incremental::{SpanSplice, Syntax};
use layers::{Grammar, LangConfig};
pub use symbols::{MAX_SYMBOLS, Symbol, SymbolKind};
pub use user::UserLanguage;

/// PHP's own injections plus the HTML around `<?php … ?>`, highlighted as
/// one combined HTML document.
static PHP_INJECTIONS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    format!(
        "{}\n((text) @injection.content\n (#set! injection.language \"html\")\n (#set! injection.combined))\n",
        tree_sitter_php::INJECTIONS_QUERY
    )
});

/// HTML's injections, and scripts whose tag names TypeScript, as in Vue's
/// files (`<script setup lang="ts">`, #1172). That rule comes first, so it
/// goes before the one for every script.
static HTML_INJECTIONS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    format!(
        "{}{}",
        r#"
(script_element
  (start_tag
    (attribute
      (attribute_name) @_name
      [
        (attribute_value) @injection.language
        (quoted_attribute_value (attribute_value) @injection.language)
      ]))
  (raw_text) @injection.content
  (#eq? @_name "lang")
  (#any-of? @injection.language "ts" "tsx" "typescript"))
"#,
        tree_sitter_html::INJECTIONS_QUERY
    )
});

/// The injection name the Markdown block grammar gives inline content.
const MARKDOWN_INLINE: &str = "markdown_inline";

/// Markdown's block injections. Inline content, fenced code and HTML
/// blocks must include the block node's anonymous children (its text),
/// which the upstream query leaves to the editor (Helix:
/// `include-unnamed-children`).
static MARKDOWN_INJECTIONS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    tree_sitter_md::INJECTION_QUERY_BLOCK
        .replace(
            "(#set! injection.language \"markdown_inline\"))",
            "(#set! injection.language \"markdown_inline\")\n  (#set! injection.include-children))",
        )
        .replace(
            "(code_fence_content) @injection.content)",
            "(code_fence_content) @injection.content\n  (#set! injection.include-children))",
        )
        .replace(
            "((html_block) @injection.content\n  (#set! injection.language \"html\"))",
            "((html_block) @injection.content\n  (#set! injection.language \"html\")\n  (#set! injection.include-children))",
        )
});

/// Markdown's inline injections: HTML tags with their text (see
/// [`MARKDOWN_INJECTIONS`]).
static MARKDOWN_INLINE_INJECTIONS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    tree_sitter_md::INJECTION_QUERY_INLINE.replace(
        "((html_tag) @injection.content\n  (#set! injection.language \"html\"))",
        "((html_tag) @injection.content\n  (#set! injection.language \"html\")\n  (#set! injection.include-children))",
    )
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    Bash,
    Batch,
    C,
    CMake,
    CSharp,
    Cpp,
    Css,
    Dart,
    Diff,
    Dockerfile,
    Elixir,
    Go,
    Groovy,
    Haskell,
    Html,
    Ini,
    Java,
    JavaScript,
    Json,
    Kotlin,
    Lua,
    Makefile,
    Markdown,
    ObjectiveC,
    Perl,
    Php,
    PowerShell,
    Python,
    R,
    Ruby,
    Rust,
    Scala,
    Sql,
    Swift,
    Toml,
    Tsx,
    TypeScript,
    Xml,
    Yaml,
    Zig,
}

impl Lang {
    pub const ALL: [Lang; 40] = [
        Lang::Bash,
        Lang::Batch,
        Lang::C,
        Lang::CMake,
        Lang::CSharp,
        Lang::Cpp,
        Lang::Css,
        Lang::Dart,
        Lang::Diff,
        Lang::Dockerfile,
        Lang::Elixir,
        Lang::Go,
        Lang::Groovy,
        Lang::Haskell,
        Lang::Html,
        Lang::Ini,
        Lang::Java,
        Lang::JavaScript,
        Lang::Json,
        Lang::Kotlin,
        Lang::Lua,
        Lang::Makefile,
        Lang::Markdown,
        Lang::ObjectiveC,
        Lang::Perl,
        Lang::Php,
        Lang::PowerShell,
        Lang::Python,
        Lang::R,
        Lang::Ruby,
        Lang::Rust,
        Lang::Scala,
        Lang::Sql,
        Lang::Swift,
        Lang::Toml,
        Lang::Tsx,
        Lang::TypeScript,
        Lang::Xml,
        Lang::Yaml,
        Lang::Zig,
    ];

    /// [`Self::ALL`] in the order of their names (see [`name_order`]), as
    /// the language menu lists them.
    pub const BY_NAME: [Lang; 40] = [
        Lang::Batch,
        Lang::C,
        Lang::CSharp,
        Lang::Cpp,
        Lang::CMake,
        Lang::Css,
        Lang::Dart,
        Lang::Diff,
        Lang::Dockerfile,
        Lang::Elixir,
        Lang::Go,
        Lang::Groovy,
        Lang::Haskell,
        Lang::Html,
        Lang::Ini,
        Lang::Java,
        Lang::JavaScript,
        Lang::Json,
        Lang::Kotlin,
        Lang::Lua,
        Lang::Makefile,
        Lang::Markdown,
        Lang::ObjectiveC,
        Lang::Perl,
        Lang::Php,
        Lang::PowerShell,
        Lang::Python,
        Lang::R,
        Lang::Ruby,
        Lang::Rust,
        Lang::Scala,
        Lang::Bash,
        Lang::Sql,
        Lang::Swift,
        Lang::Toml,
        Lang::Tsx,
        Lang::TypeScript,
        Lang::Xml,
        Lang::Yaml,
        Lang::Zig,
    ];

    /// Detect from the file name. Unknown files are plain text.
    pub fn from_path(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_str()?.to_ascii_lowercase();
        match name.as_str() {
            ".bashrc" | ".bash_profile" | ".zshrc" | ".profile" => return Some(Lang::Bash),
            "cargo.lock" => return Some(Lang::Toml),
            "gemfile" | "rakefile" | "podfile" | "vagrantfile" => return Some(Lang::Ruby),
            ".luacheckrc" => return Some(Lang::Lua),
            "makefile" | "gnumakefile" | "bsdmakefile" => return Some(Lang::Makefile),
            "cmakelists.txt" => return Some(Lang::CMake),
            "dockerfile" | "containerfile" => return Some(Lang::Dockerfile),
            "jenkinsfile" => return Some(Lang::Groovy),
            ".editorconfig" | ".gitconfig" | ".npmrc" => return Some(Lang::Ini),
            ".rprofile" => return Some(Lang::R),
            _ => {}
        }
        if name.starts_with("dockerfile.") || name.starts_with("containerfile.") {
            return Some(Lang::Dockerfile);
        }
        let ext = name.rsplit_once('.')?.1;
        Some(match ext {
            "sh" | "bash" | "zsh" => Lang::Bash,
            "c" | "h" => Lang::C,
            "cc" | "cpp" | "cxx" | "c++" | "hh" | "hpp" | "hxx" | "h++" | "ino" => Lang::Cpp,
            "cs" | "csx" => Lang::CSharp,
            "go" => Lang::Go,
            "html" | "htm" | "xhtml" | "vue" => Lang::Html,
            "java" => Lang::Java,
            "lua" | "luau" | "rockspec" => Lang::Lua,
            "md" | "markdown" | "mdown" | "mkd" => Lang::Markdown,
            "php" | "phtml" | "php3" | "php4" | "php5" | "php7" | "php8" | "phps" => Lang::Php,
            "ps1" | "psm1" | "psd1" => Lang::PowerShell,
            "rb" | "rake" | "gemspec" => Lang::Ruby,
            "ts" | "mts" | "cts" => Lang::TypeScript,
            "tsx" => Lang::Tsx,
            "xml" | "xsd" | "xsl" | "xslt" | "svg" | "plist" | "xaml" | "csproj" | "fsproj"
            | "vbproj" | "props" | "targets" | "resx" | "rss" | "atom" | "gpx" | "kml" => Lang::Xml,
            "css" => Lang::Css,
            "js" | "mjs" | "cjs" | "jsx" => Lang::JavaScript,
            "json" | "jsonc" | "geojson" => Lang::Json,
            "py" | "pyi" | "pyw" => Lang::Python,
            "rs" => Lang::Rust,
            "toml" => Lang::Toml,
            "yaml" | "yml" => Lang::Yaml,
            "bat" | "cmd" => Lang::Batch,
            "cmake" => Lang::CMake,
            "dart" => Lang::Dart,
            "diff" | "patch" | "rej" => Lang::Diff,
            "dockerfile" | "containerfile" => Lang::Dockerfile,
            "ex" | "exs" => Lang::Elixir,
            "groovy" | "gradle" => Lang::Groovy,
            "hs" => Lang::Haskell,
            "ini" | "cfg" | "inf" | "desktop" | "url" | "reg" => Lang::Ini,
            "kt" | "kts" => Lang::Kotlin,
            "mk" | "mak" | "make" => Lang::Makefile,
            "m" | "mm" => Lang::ObjectiveC,
            "pl" | "pm" | "pod" => Lang::Perl,
            "r" => Lang::R,
            "scala" | "sc" | "sbt" => Lang::Scala,
            "sql" => Lang::Sql,
            "swift" => Lang::Swift,
            "zig" | "zon" => Lang::Zig,
            _ => return None,
        })
    }

    /// Tree-sitter injection query: where other languages are embedded.
    fn injections_query(self) -> &'static str {
        match self {
            Lang::Html => HTML_INJECTIONS.as_str(),
            Lang::JavaScript => tree_sitter_javascript::INJECTIONS_QUERY,
            Lang::Markdown => MARKDOWN_INJECTIONS.as_str(),
            Lang::Php => PHP_INJECTIONS.as_str(),
            _ => "",
        }
    }

    /// Detect from the start of a file whose name says nothing: a shebang
    /// (`#!/usr/bin/env python3`, `#!/bin/bash`), an XML declaration or an
    /// HTML doctype. `head` is the first few hundred characters.
    pub fn from_content(head: &str) -> Option<Self> {
        let head = head.trim_start_matches('\u{feff}');
        let first = head.lines().next().unwrap_or("").trim();
        if let Some(cmd) = first.strip_prefix("#!") {
            let mut words = cmd.split_whitespace();
            let mut prog = words.next()?.rsplit('/').next()?;
            if prog == "env" {
                prog = words.find(|w| !w.starts_with('-'))?;
            }
            let prog = prog.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
            return Some(match prog {
                "sh" | "bash" | "zsh" | "dash" | "ksh" | "ash" => Lang::Bash,
                "python" | "pypy" => Lang::Python,
                "node" | "nodejs" | "deno" | "bun" => Lang::JavaScript,
                "ruby" | "jruby" => Lang::Ruby,
                "php" => Lang::Php,
                "lua" | "luajit" => Lang::Lua,
                "pwsh" | "powershell" => Lang::PowerShell,
                "perl" => Lang::Perl,
                "rscript" | "Rscript" => Lang::R,
                "elixir" => Lang::Elixir,
                "swift" => Lang::Swift,
                "dart" => Lang::Dart,
                "groovy" => Lang::Groovy,
                "make" => Lang::Makefile,
                _ => return None,
            });
        }
        let lower = first.to_ascii_lowercase();
        if lower.starts_with("<?xml") {
            return Some(Lang::Xml);
        }
        if lower.starts_with("<!doctype html") || lower.starts_with("<html") {
            return Some(Lang::Html);
        }
        if lower.starts_with("<?php") {
            return Some(Lang::Php);
        }
        None
    }

    /// Detect from a Markdown code fence info string (` ```rust `). Only the
    /// first word counts; names and common aliases are accepted.
    pub fn from_fence(info: &str) -> Option<Self> {
        let tag = info
            .split(|c: char| c.is_whitespace() || c == ',' || c == '{')
            .next()?
            .trim_start_matches('.')
            .to_ascii_lowercase();
        Some(match tag.as_str() {
            "sh" | "bash" | "shell" | "zsh" | "console" | "shellsession" => Lang::Bash,
            "c" | "h" => Lang::C,
            "cpp" | "c++" | "cxx" | "cc" | "hpp" => Lang::Cpp,
            "cs" | "csharp" | "c#" => Lang::CSharp,
            "css" => Lang::Css,
            "go" | "golang" => Lang::Go,
            "html" | "htm" | "xhtml" | "vue" => Lang::Html,
            "java" => Lang::Java,
            "lua" | "luau" => Lang::Lua,
            "md" | "markdown" => Lang::Markdown,
            "php" => Lang::Php,
            "ps1" | "powershell" | "pwsh" | "ps" => Lang::PowerShell,
            "js" | "javascript" | "jsx" | "mjs" | "cjs" | "node" => Lang::JavaScript,
            "json" | "jsonc" | "json5" | "geojson" => Lang::Json,
            "py" | "python" | "python3" | "py3" => Lang::Python,
            "rb" | "ruby" => Lang::Ruby,
            "rs" | "rust" => Lang::Rust,
            "toml" => Lang::Toml,
            "tsx" => Lang::Tsx,
            "ts" | "typescript" => Lang::TypeScript,
            "xml" | "svg" | "plist" | "xsl" | "xslt" => Lang::Xml,
            "yaml" | "yml" => Lang::Yaml,
            "bat" | "batch" | "cmd" => Lang::Batch,
            "cmake" => Lang::CMake,
            "dart" => Lang::Dart,
            "diff" | "patch" => Lang::Diff,
            "dockerfile" | "docker" | "containerfile" => Lang::Dockerfile,
            "ex" | "exs" | "elixir" => Lang::Elixir,
            "groovy" | "gradle" => Lang::Groovy,
            "hs" | "haskell" => Lang::Haskell,
            "ini" | "cfg" | "dosini" | "editorconfig" => Lang::Ini,
            "kt" | "kts" | "kotlin" => Lang::Kotlin,
            "make" | "makefile" | "mk" => Lang::Makefile,
            "objc" | "objective-c" | "objectivec" | "obj-c" | "m" => Lang::ObjectiveC,
            "pl" | "perl" | "pm" => Lang::Perl,
            "r" => Lang::R,
            "scala" | "sbt" => Lang::Scala,
            "sql" | "mysql" | "postgresql" | "postgres" | "sqlite" | "plsql" | "tsql" => Lang::Sql,
            "swift" => Lang::Swift,
            "zig" => Lang::Zig,
            _ => return None,
        })
    }

    /// The line comment prefix, if the language has one.
    pub fn line_comment(self) -> Option<&'static str> {
        match self {
            Lang::C
            | Lang::CSharp
            | Lang::Cpp
            | Lang::Dart
            | Lang::Go
            | Lang::Groovy
            | Lang::Java
            | Lang::JavaScript
            | Lang::Kotlin
            | Lang::ObjectiveC
            | Lang::Php
            | Lang::Rust
            | Lang::Scala
            | Lang::Swift
            | Lang::Tsx
            | Lang::TypeScript
            | Lang::Zig => Some("//"),
            Lang::Bash
            | Lang::CMake
            | Lang::Dockerfile
            | Lang::Elixir
            | Lang::Makefile
            | Lang::Perl
            | Lang::PowerShell
            | Lang::Python
            | Lang::R
            | Lang::Ruby
            | Lang::Toml
            | Lang::Yaml => Some("#"),
            Lang::Haskell | Lang::Lua | Lang::Sql => Some("--"),
            Lang::Ini => Some(";"),
            Lang::Batch => Some("REM"),
            Lang::Css | Lang::Diff | Lang::Html | Lang::Json | Lang::Markdown | Lang::Xml => None,
        }
    }

    /// The language's own words for word completion (#465): the word
    /// lists of a [`Self::lexer`], or the keyword tokens of a Tree-sitter
    /// grammar (its anonymous nodes made of letters, digits and `_`, such
    /// as `fn`, `match`, `true`). At least two characters, not starting
    /// with a digit, sorted and without duplicates. Markdown has none: its
    /// words are prose.
    pub fn keywords(self) -> Vec<String> {
        let ok = |w: &str| {
            w.chars().count() >= 2
                && w.chars().all(|c| c.is_alphanumeric() || c == '_')
                && !w.starts_with(|c: char| c.is_ascii_digit())
        };
        let mut out: Vec<String> = if self == Lang::Markdown {
            Vec::new()
        } else if let Some(spec) = self.lexer() {
            [spec.keywords, spec.constants, spec.types]
                .into_iter()
                .flatten()
                .filter(|w| ok(w))
                .map(|w| (*w).to_owned())
                .collect()
        } else if let Some((lang, _)) = self.grammar() {
            (0..lang.node_kind_count())
                .filter_map(|id| u16::try_from(id).ok())
                .filter(|&id| !lang.node_kind_is_named(id) && lang.node_kind_is_visible(id))
                .filter_map(|id| lang.node_kind_for_id(id))
                .filter(|w| ok(w))
                .map(str::to_owned)
                .collect()
        } else {
            Vec::new()
        };
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Display name. Language names are proper nouns and not translated.
    pub fn name(self) -> &'static str {
        match self {
            Lang::Bash => "Shell",
            Lang::C => "C",
            Lang::CSharp => "C#",
            Lang::Cpp => "C++",
            Lang::Go => "Go",
            Lang::Groovy => "Groovy",
            Lang::Html => "HTML",
            Lang::Java => "Java",
            Lang::Lua => "Lua",
            Lang::Markdown => "Markdown",
            Lang::Php => "PHP",
            Lang::PowerShell => "PowerShell",
            Lang::Ruby => "Ruby",
            Lang::Tsx => "TSX",
            Lang::TypeScript => "TypeScript",
            Lang::Xml => "XML",
            Lang::Css => "CSS",
            Lang::JavaScript => "JavaScript",
            Lang::Json => "JSON",
            Lang::Python => "Python",
            Lang::Rust => "Rust",
            Lang::Toml => "TOML",
            Lang::Yaml => "YAML",
            Lang::Batch => "Batch",
            Lang::CMake => "CMake",
            Lang::Dart => "Dart",
            Lang::Diff => "Diff",
            Lang::Dockerfile => "Dockerfile",
            Lang::Elixir => "Elixir",
            Lang::Haskell => "Haskell",
            Lang::Ini => "INI",
            Lang::Kotlin => "Kotlin",
            Lang::Makefile => "Makefile",
            Lang::ObjectiveC => "Objective-C",
            Lang::Perl => "Perl",
            Lang::R => "R",
            Lang::Scala => "Scala",
            Lang::Sql => "SQL",
            Lang::Swift => "Swift",
            Lang::Zig => "Zig",
        }
    }

    /// Whether its words are matched ignoring case (SQL): word completion
    /// then follows the case being typed (#504).
    pub fn case_insensitive(self) -> bool {
        self.lexer().is_some_and(|s| s.case_insensitive)
    }

    /// The lightweight lexer of a language whose Tree-sitter grammar is
    /// too large to bundle: no syntax tree, so no symbols and no languages
    /// injected into it.
    fn lexer(self) -> Option<&'static lexer::Spec<'static>> {
        Some(match self {
            Lang::Dart => &lexer::DART,
            Lang::Dockerfile => &lexer::DOCKERFILE,
            Lang::Elixir => &lexer::ELIXIR,
            Lang::Groovy => &lexer::GROOVY,
            Lang::Haskell => &lexer::HASKELL,
            Lang::Kotlin => &lexer::KOTLIN,
            Lang::ObjectiveC => &lexer::OBJECTIVE_C,
            Lang::Perl => &lexer::PERL,
            Lang::PowerShell => &lexer::POWERSHELL,
            Lang::R => &lexer::R,
            Lang::Scala => &lexer::SCALA,
            Lang::Sql => &lexer::SQL,
            Lang::Swift => &lexer::SWIFT,
            Lang::Zig => &lexer::ZIG,
            _ => return None,
        })
    }

    /// The grammar and its highlight query (`None` for the languages a
    /// [`Self::lexer`] colours). Some queries build on another language's
    /// (C++ on C, TypeScript on JavaScript).
    fn grammar(self) -> Option<(tree_sitter::Language, std::borrow::Cow<'static, str>)> {
        let (l, q): (tree_sitter::Language, &'static str) = match self {
            Lang::C => (packed::c()?, tree_sitter_c::HIGHLIGHT_QUERY),
            Lang::Cpp => {
                let q = format!(
                    "{}\n{}",
                    tree_sitter_cpp::HIGHLIGHT_QUERY,
                    tree_sitter_c::HIGHLIGHT_QUERY
                );
                return Some((packed::cpp()?, q.into()));
            }
            Lang::CSharp => (packed::c_sharp()?, tree_sitter_c_sharp::HIGHLIGHTS_QUERY),
            Lang::Go => (
                tree_sitter_go::LANGUAGE.into(),
                tree_sitter_go::HIGHLIGHTS_QUERY,
            ),
            Lang::Html => (
                tree_sitter_html::LANGUAGE.into(),
                tree_sitter_html::HIGHLIGHTS_QUERY,
            ),
            Lang::Java => (
                tree_sitter_java::LANGUAGE.into(),
                tree_sitter_java::HIGHLIGHTS_QUERY,
            ),
            Lang::Lua => (
                tree_sitter_lua::LANGUAGE.into(),
                tree_sitter_lua::HIGHLIGHTS_QUERY,
            ),
            Lang::Markdown => (packed::markdown()?, tree_sitter_md::HIGHLIGHT_QUERY_BLOCK),
            Lang::Php => (packed::php()?, tree_sitter_php::HIGHLIGHTS_QUERY),
            Lang::Ruby => (packed::ruby()?, tree_sitter_ruby::HIGHLIGHTS_QUERY),
            Lang::TypeScript | Lang::Tsx => {
                let q = format!(
                    "{}\n{}",
                    tree_sitter_typescript::HIGHLIGHTS_QUERY,
                    tree_sitter_javascript::HIGHLIGHT_QUERY
                );
                let l = if self == Lang::Tsx {
                    packed::tsx()?
                } else {
                    packed::typescript()?
                };
                return Some((l, q.into()));
            }
            Lang::Xml => (
                tree_sitter_xml::LANGUAGE_XML.into(),
                tree_sitter_xml::XML_HIGHLIGHT_QUERY,
            ),
            Lang::Bash => (packed::bash()?, tree_sitter_bash::HIGHLIGHT_QUERY),
            Lang::Css => (
                tree_sitter_css::LANGUAGE.into(),
                tree_sitter_css::HIGHLIGHTS_QUERY,
            ),
            Lang::JavaScript => (
                tree_sitter_javascript::LANGUAGE.into(),
                tree_sitter_javascript::HIGHLIGHT_QUERY,
            ),
            Lang::Json => (
                tree_sitter_json::LANGUAGE.into(),
                tree_sitter_json::HIGHLIGHTS_QUERY,
            ),
            Lang::Python => (
                tree_sitter_python::LANGUAGE.into(),
                tree_sitter_python::HIGHLIGHTS_QUERY,
            ),
            Lang::Rust => (packed::rust()?, tree_sitter_rust::HIGHLIGHTS_QUERY),
            Lang::Toml => (
                tree_sitter_toml_ng::LANGUAGE.into(),
                tree_sitter_toml_ng::HIGHLIGHTS_QUERY,
            ),
            Lang::Yaml => (
                tree_sitter_yaml::LANGUAGE.into(),
                tree_sitter_yaml::HIGHLIGHTS_QUERY,
            ),
            Lang::Batch => (
                tree_sitter_batch::LANGUAGE.into(),
                tree_sitter_batch::HIGHLIGHTS_QUERY,
            ),
            Lang::CMake => (
                tree_sitter_cmake::LANGUAGE.into(),
                tree_sitter_cmake::HIGHLIGHTS_QUERY,
            ),
            Lang::Diff => (
                tree_sitter_diff::LANGUAGE.into(),
                tree_sitter_diff::HIGHLIGHTS_QUERY,
            ),
            Lang::Ini => (
                tree_sitter_ini::LANGUAGE.into(),
                tree_sitter_ini::HIGHLIGHTS_QUERY,
            ),
            Lang::Makefile => (
                tree_sitter_make::LANGUAGE.into(),
                tree_sitter_make::HIGHLIGHTS_QUERY,
            ),
            Lang::Dart
            | Lang::Dockerfile
            | Lang::Elixir
            | Lang::Groovy
            | Lang::Haskell
            | Lang::Kotlin
            | Lang::ObjectiveC
            | Lang::Perl
            | Lang::PowerShell
            | Lang::R
            | Lang::Scala
            | Lang::Sql
            | Lang::Swift
            | Lang::Zig => return None,
        };
        Some((l, q.into()))
    }
}

/// Language names in menu order: case-insensitive, then as written.
pub fn name_order(a: &str, b: &str) -> std::cmp::Ordering {
    fn lower(s: &str) -> impl Iterator<Item = char> + '_ {
        s.chars().flat_map(char::to_lowercase)
    }
    lower(a).cmp(lower(b)).then_with(|| a.cmp(b))
}

/// The language a document is highlighted as: a bundled one, or one
/// from the user's `.language` files ([`user`]). Two user languages are
/// equal only when they are the same loaded file: a file read again is a
/// new language, so documents are highlighted again with its rules.
#[derive(Debug, Clone)]
pub enum Language {
    Builtin(Lang),
    User(Arc<UserLanguage>),
}

impl PartialEq for Language {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Builtin(a), Self::Builtin(b)) => a == b,
            (Self::User(a), Self::User(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl Eq for Language {}

impl From<Lang> for Language {
    fn from(l: Lang) -> Self {
        Self::Builtin(l)
    }
}

impl Language {
    /// Display name (a user language's own `name`).
    pub fn name(&self) -> &str {
        match self {
            Self::Builtin(l) => l.name(),
            Self::User(u) => u.name(),
        }
    }

    /// The line comment prefix Toggle Line Comment uses, if any.
    pub fn line_comment(&self) -> Option<&str> {
        match self {
            Self::Builtin(l) => l.line_comment(),
            Self::User(u) => u.line_comment(),
        }
    }

    /// Whether `q` (`"`, `'` or a backtick) stands around text or names in
    /// pairs in the language, so that typing one may close it.
    pub fn quotes_with(&self, q: char) -> bool {
        use Lang::*;
        match self {
            Self::Builtin(l) => match q {
                '"' => !matches!(l, Diff),
                // `'a` is a lifetime far more often than a character.
                '\'' => !matches!(l, Batch | CMake | Diff | Json | Rust),
                '`' => matches!(
                    l,
                    Bash | Go
                        | JavaScript
                        | Kotlin
                        | Perl
                        | Php
                        | R
                        | Ruby
                        | Scala
                        | Sql
                        | Swift
                        | Tsx
                        | TypeScript
                ),
                _ => false,
            },
            Self::User(u) => u.quotes_with(q),
        }
    }

    /// The bundled language, if it is one.
    pub fn builtin(&self) -> Option<Lang> {
        match self {
            Self::Builtin(l) => Some(*l),
            Self::User(_) => None,
        }
    }
}

/// Highlight categories. Capture names from grammar queries map onto these
/// by prefix (e.g. `function.method` → [`Style::Function`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Style {
    Keyword,
    String,
    Escape,
    Comment,
    Number,
    Constant,
    Function,
    Type,
    Property,
    Variable,
    Operator,
    Punctuation,
    Attribute,
    Tag,
}

/// Capture names we recognise, in the order of [`STYLES`].
const NAMES: [&str; 35] = [
    "keyword",
    "string",
    "string.special.key",
    "string.special",
    "escape",
    "comment",
    "number",
    "boolean",
    "constant",
    "function",
    "constructor",
    "type",
    "property",
    "variable.builtin",
    "variable.parameter",
    "operator",
    "punctuation",
    "attribute",
    "tag",
    "label",
    "embedded",
    // Older (nvim-treesitter style) names used by some bundled queries.
    "conditional",
    "repeat",
    "storageclass",
    "include",
    "exception",
    "preproc",
    "field",
    "parameter",
    "method",
    "float",
    "delimiter",
    // Markdown.
    "text.title",
    "text.literal",
    "text.uri",
];

const STYLES: [Style; 35] = [
    Style::Keyword,
    Style::String,
    Style::Property,
    Style::String,
    Style::Escape,
    Style::Comment,
    Style::Number,
    Style::Constant,
    Style::Constant,
    Style::Function,
    Style::Type,
    Style::Type,
    Style::Property,
    Style::Variable,
    Style::Variable,
    Style::Operator,
    Style::Punctuation,
    Style::Attribute,
    Style::Tag,
    Style::Property,
    Style::Punctuation,
    Style::Keyword,
    Style::Keyword,
    Style::Keyword,
    Style::Keyword,
    Style::Keyword,
    Style::Attribute,
    Style::Property,
    Style::Variable,
    Style::Function,
    Style::Number,
    Style::Punctuation,
    Style::Keyword,
    Style::String,
    Style::Constant,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    /// Byte range into the highlighted source.
    pub range: Range<usize>,
    pub style: Style,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HighlightError {
    #[error("highlighting was cancelled")]
    Cancelled,
    #[error("highlighting failed: {0}")]
    Failed(String),
}

/// A grammar's compiled queries, made once per process and shared by
/// every [`Highlighter`] (#573): compiling them takes milliseconds (about
/// 9 ms for Rust), and each thread kept its own copy. The lock is held only
/// to find a grammar's cell, never while one is compiled.
type Shared = Arc<std::sync::OnceLock<Option<Arc<LangConfig>>>>;
static CONFIGS: std::sync::LazyLock<std::sync::Mutex<HashMap<Grammar, Shared>>> =
    std::sync::LazyLock::new(Default::default);

/// Callers to tell once a grammar is compiled.
type Waiting = Vec<Box<dyn FnOnce() + Send>>;

/// Grammars waiting for the grammar thread, most urgent first, and who to
/// tell once each is compiled (#573).
#[derive(Default)]
struct Queue {
    order: std::collections::VecDeque<Grammar>,
    /// Grammars queued or being compiled, with the callers to tell. At
    /// most [`MAX_WAITING`] each: the preview asks for a grammar once per
    /// block per frame, all with the same repaint, so more would only
    /// repeat it.
    waiting: HashMap<Grammar, Waiting>,
    /// The grammar thread was started (with the first request).
    started: bool,
}

const MAX_WAITING: usize = 8;

impl Queue {
    /// Queue `grammars` in their order: before everything else when
    /// `urgent` (also those already queued), else after it.
    fn enqueue(&mut self, grammars: &[Grammar], urgent: bool) {
        if urgent {
            // Pushed to the front last to first, so the first is first.
            for &g in grammars.iter().rev() {
                match self.order.iter().position(|&o| o == g) {
                    Some(at) => {
                        self.order.remove(at);
                    }
                    // Being compiled now.
                    None if self.waiting.contains_key(&g) => continue,
                    None => {
                        self.waiting.insert(g, Vec::new());
                    }
                }
                self.order.push_front(g);
            }
        } else {
            for &g in grammars {
                if let std::collections::hash_map::Entry::Vacant(e) = self.waiting.entry(g) {
                    e.insert(Vec::new());
                    self.order.push_back(g);
                }
            }
        }
    }
}

static QUEUE: std::sync::LazyLock<(std::sync::Mutex<Queue>, std::sync::Condvar)> =
    std::sync::LazyLock::new(Default::default);

fn queue() -> std::sync::MutexGuard<'static, Queue> {
    QUEUE
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn shared_cell(grammar: Grammar) -> Shared {
    CONFIGS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .entry(grammar)
        .or_default()
        .clone()
}

/// `grammar`'s compiled queries, compiled first if no thread has yet
/// (another thread compiling them is waited for).
fn shared_config(grammar: Grammar) -> Option<Arc<LangConfig>> {
    shared_cell(grammar)
        .get_or_init(|| LangConfig::load(grammar).map(Arc::new))
        .clone()
}

/// `grammar`'s compiled queries if some thread has compiled them; never
/// waits for a compile.
fn loaded_config(grammar: Grammar) -> Option<Option<Arc<LangConfig>>> {
    let cell = CONFIGS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&grammar)
        .cloned()?;
    cell.get().cloned()
}

/// The grammars `grammar`'s injection query names by a fixed name (HTML
/// names JavaScript and CSS, PHP names HTML, Markdown its inline grammar
/// and HTML), and theirs, `grammar` first. Languages the text names (a
/// Markdown fence's) are not known before the text is.
fn with_injections(grammar: Grammar) -> Vec<Grammar> {
    let mut out = vec![grammar];
    let mut i = 0;
    while i < out.len() {
        let query = match out[i] {
            Grammar::Lang(l) => l.injections_query(),
            Grammar::MdInline => MARKDOWN_INLINE_INJECTIONS.as_str(),
        };
        let mut rest = query;
        while let Some(at) = rest.find("injection.language") {
            rest = &rest[at + "injection.language".len()..];
            let Some(quoted) = rest.trim_start().strip_prefix('"') else {
                continue;
            };
            let Some(name) = quoted.split('"').next() else {
                continue;
            };
            let named = if name == MARKDOWN_INLINE {
                Some(Grammar::MdInline)
            } else {
                Lang::from_fence(name)
                    .filter(|l| l.lexer().is_none())
                    .map(Grammar::Lang)
            };
            if let Some(g) = named
                && !out.contains(&g)
            {
                out.push(g);
            }
        }
        i += 1;
    }
    out
}

/// Compile `grammar` if no thread has, then tell who waits for it. A
/// panic while compiling marks the grammar as failed (no colours), so
/// its waiters are told and nobody asks for it again.
fn compile_and_tell(grammar: Grammar) {
    let cell = shared_cell(grammar);
    let compiled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        cell.get_or_init(|| LangConfig::load(grammar).map(Arc::new));
    }));
    if compiled.is_err() {
        let _ = cell.set(None);
    }
    let told = queue().waiting.remove(&grammar).unwrap_or_default();
    for f in told {
        // A panicking caller must not end the grammar thread for good.
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    }
}

/// The grammar thread: compiles queued grammars one at a time.
fn grammar_thread() {
    loop {
        let grammar = {
            let mut q = queue();
            loop {
                if let Some(g) = q.order.pop_front() {
                    break g;
                }
                q = QUEUE
                    .1
                    .wait(q)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        };
        compile_and_tell(grammar);
    }
}

/// Queue `grammars` (and the grammars their injections name) for the
/// grammar thread, `urgent` ones before the others; `ready` is called once
/// the first of them is compiled (at once if it is).
fn request(grammars: &[Grammar], urgent: bool, ready: Option<Box<dyn FnOnce() + Send>>) {
    let mut all: Vec<Grammar> = Vec::new();
    for &g in grammars {
        for g in with_injections(g) {
            if !all.contains(&g) && loaded_config(g).is_none() {
                all.push(g);
            }
        }
    }
    let mut q = queue();
    q.enqueue(&all, urgent);
    let mut ready = ready;
    if let Some(first) = all.first()
        && let Some(w) = q.waiting.get_mut(first)
        && let Some(f) = ready.take()
        && w.len() < MAX_WAITING
    {
        w.push(f);
    }
    let start = !q.started && !q.order.is_empty();
    q.started |= start;
    drop(q);
    QUEUE.1.notify_one();
    if start
        && std::thread::Builder::new()
            .name("text3-grammars".into())
            .spawn(grammar_thread)
            .is_err()
    {
        // No thread: compile here rather than never.
        queue().started = false;
        loop {
            let Some(g) = queue().order.pop_front() else {
                break;
            };
            compile_and_tell(g);
        }
    }
    if all.is_empty()
        && let Some(f) = ready
    {
        f();
    }
}

/// Have `langs`' grammars, and those their injections name, compiled on
/// the grammar thread, after anything a highlighter is waiting for: for a
/// thread that knows which languages are coming (#573). Returns at once.
pub fn prepare(langs: &[Lang]) {
    let grammars: Vec<Grammar> = langs
        .iter()
        .filter(|l| l.lexer().is_none())
        .map(|&l| Grammar::Lang(l))
        .collect();
    if !grammars.is_empty() {
        request(&grammars, false, None);
    }
}

/// Whether `lang`'s grammar and the grammars its injections name are
/// compiled (never waits; always for the languages without a grammar).
pub fn compiled(lang: Lang) -> bool {
    lang.lexer().is_some()
        || with_injections(Grammar::Lang(lang))
            .into_iter()
            .all(|g| loaded_config(g).is_some())
}

/// Reusable highlighter. Not `Sync`; keep one per worker thread. The
/// grammars' compiled queries are shared by all highlighters.
pub struct Highlighter {
    /// Grammars and queries, loaded when first needed.
    configs: HashMap<Grammar, Option<Arc<LangConfig>>>,
    /// Parser for highlighting, folding and [`Self::analyze`].
    parser: tree_sitter::Parser,
    /// Query cursor for highlighting and [`Self::analyze`].
    cursor: tree_sitter::QueryCursor,
    /// Grammars wanted but not compiled yet, while only compiled ones are
    /// used (`Some`, see [`Self::highlight_loaded`]).
    missing: Option<Vec<Grammar>>,
    /// Markdown documents from this many bytes are analysed in chunks of
    /// about the second number of bytes, at most the third (`chunked`,
    /// #575).
    md_chunks: (usize, usize, usize),
    /// In a text over the first number of bytes, an update highlights at
    /// most the second each way of the edit (`incremental::CAP_FROM`,
    /// `incremental::AROUND`, #693).
    cap: (usize, usize),
    /// Trees nested deeper than this are compared after an edit without
    /// Tree-sitter's changed ranges (`layers::DEEP`, #692).
    deep: usize,
    /// Where the last update of a large Markdown document in chunks
    /// changed its spans, for [`Syntax::span_splice`].
    spliced: Option<SpanSplice>,
    /// Memory of earlier results for the next update ([`Self::recycle`]).
    spare: chunked::Spare,
    /// Bytes analysed with trees for large block chunks (tests, #805).
    #[cfg(test)]
    big_bytes: usize,
    /// Tests: how many documents with a syntax error were parsed only from
    /// near the error on (#577).
    #[cfg(test)]
    tails: usize,
    /// Tests: how many edits were analysed without the block grammar
    /// ([`Self::analyze_paragraph`]).
    #[cfg(test)]
    paragraph_updates: usize,
}

impl std::fmt::Debug for Highlighter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Highlighter").finish_non_exhaustive()
    }
}

impl Default for Highlighter {
    fn default() -> Self {
        Self::new()
    }
}

impl Highlighter {
    pub fn new() -> Self {
        Self {
            configs: HashMap::new(),
            parser: tree_sitter::Parser::new(),
            cursor: tree_sitter::QueryCursor::new(),
            missing: None,
            md_chunks: (chunked::FROM, chunked::TARGET, chunked::MAX),
            cap: (incremental::CAP_FROM, incremental::AROUND),
            deep: layers::DEEP,
            spliced: None,
            spare: chunked::Spare::default(),
            #[cfg(test)]
            big_bytes: 0,
            #[cfg(test)]
            tails: 0,
            #[cfg(test)]
            paragraph_updates: 0,
        }
    }

    /// Analyse Markdown documents from `from` bytes in chunks of about
    /// `target` bytes, at most `max` (tests: small ones, to exercise the
    /// chunks).
    #[cfg(test)]
    pub(crate) fn set_markdown_chunks(&mut self, from: usize, target: usize, max: usize) {
        self.md_chunks = (from, target, max);
    }

    /// Cap updates of texts over `from` bytes to `around` bytes each way
    /// of the edit (tests: tiny ones, to exercise the cap).
    #[cfg(test)]
    pub(crate) fn set_cap(&mut self, from: usize, around: usize) {
        self.cap = (from, around);
    }

    /// Compare trees nested deeper than `deep` without Tree-sitter's
    /// changed ranges (tests: 0, to exercise that).
    #[cfg(test)]
    pub(crate) fn set_deep(&mut self, deep: usize) {
        self.deep = deep;
    }

    fn config(&mut self, grammar: Grammar) -> Option<Arc<LangConfig>> {
        if let Some(c) = self.configs.get(&grammar) {
            return c.clone();
        }
        let c = match &mut self.missing {
            Some(missing) => match loaded_config(grammar) {
                Some(c) => c,
                None => {
                    if !missing.contains(&grammar) {
                        missing.push(grammar);
                    }
                    return None;
                }
            },
            None => shared_config(grammar),
        };
        self.configs.insert(grammar, c.clone());
        c
    }

    /// Like [`Self::highlight`] (not cancellable), but only with grammars
    /// some thread has already compiled, so it never spends milliseconds
    /// compiling one: on a UI thread (#573). `None` when `lang`'s grammar
    /// or one injected into `source` is not compiled yet; it is then
    /// compiled on a background thread, which calls `ready` once done (ask
    /// again then). Languages without a grammar are always highlighted.
    pub fn highlight_loaded(
        &mut self,
        lang: Lang,
        source: &[u8],
        ready: impl FnOnce() + Send + 'static,
    ) -> Option<Vec<Span>> {
        self.missing = Some(Vec::new());
        let spans = self.highlight(lang, source, None);
        let missing = self.missing.take().unwrap_or_default();
        if missing.is_empty() {
            return Some(spans.unwrap_or_default());
        }
        request(&missing, true, Some(Box::new(ready)));
        None
    }

    /// The grammar an injection names: Markdown's inline grammar, or a
    /// language by its name or a common alias (as in a code fence).
    fn resolve(&mut self, name: &str) -> Option<(Grammar, Arc<LangConfig>)> {
        let grammar = if name == MARKDOWN_INLINE {
            Grammar::MdInline
        } else {
            Grammar::Lang(Lang::from_fence(name)?)
        };
        Some((grammar, self.config(grammar)?))
    }

    /// Highlight `source`, with the languages injected into it (scripts
    /// and styles in HTML, fenced code in Markdown, …), like
    /// `tree_sitter_highlight` does. Setting `cancel` to a non-zero value
    /// from another thread stops the work early with
    /// [`HighlightError::Cancelled`].
    pub fn highlight(
        &mut self,
        lang: Lang,
        source: &[u8],
        cancel: Option<&AtomicUsize>,
    ) -> Result<Vec<Span>, HighlightError> {
        if let Some(spec) = lang.lexer() {
            return lexer::lex(spec, source, cancel).map(|(spans, _)| spans);
        }
        self.analyze_fresh(lang, source, cancel)
            .map(|(_, spans)| spans)
    }

    /// Foldable line ranges of `source`, from its syntax tree. In each
    /// range, `start` is the line the fold starts on (it stays visible)
    /// and `start + 1..end` are the lines it hides. A closing bracket or
    /// tag on the node's last line stays visible. Sorted by start, at most
    /// one (the outermost) per start line. Lines are counted by `\n`.
    /// Cancellable like [`Self::highlight`].
    pub fn folds(
        &mut self,
        lang: Lang,
        source: &[u8],
        cancel: Option<&AtomicUsize>,
    ) -> Result<Vec<Range<usize>>, HighlightError> {
        if let Some(spec) = lang.lexer() {
            return lexer::lex(spec, source, cancel).map(|(_, folds)| folds);
        }
        let Some(config) = self.config(Grammar::Lang(lang)) else {
            return Err(HighlightError::Failed(format!(
                "{} query did not compile",
                lang.name()
            )));
        };
        folds::folds(&mut self.parser, &config.hc.language, lang, source, cancel)
    }

    /// Functions, types and modules declared in `source`, in document
    /// order, with their nesting depth (for Goto Anything's `@` mode).
    /// Data and markup languages have none. At most [`MAX_SYMBOLS`].
    /// Cancellable like [`Self::highlight`].
    pub fn symbols(
        &mut self,
        lang: Lang,
        source: &[u8],
        cancel: Option<&AtomicUsize>,
    ) -> Result<Vec<Symbol>, HighlightError> {
        if lang.lexer().is_some() {
            return Ok(Vec::new());
        }
        let Some(config) = self.config(Grammar::Lang(lang)) else {
            return Err(HighlightError::Failed(format!(
                "{} query did not compile",
                lang.name()
            )));
        };
        symbols::symbols(&mut self.parser, &config.hc.language, lang, source, cancel)
    }

    /// Whether every bundled grammar's query compiles (used by tests and
    /// diagnostics).
    pub fn check_all(&mut self) -> Vec<Lang> {
        let mut failed: Vec<Lang> = Lang::ALL
            .into_iter()
            .filter(|&l| l.lexer().is_none() && self.config(Grammar::Lang(l)).is_none())
            .collect();
        if self.config(Grammar::MdInline).is_none() {
            failed.push(Lang::Markdown);
        }
        failed
    }

    /// `source` highlighted by `tree_sitter_highlight` itself, every
    /// grammar loaded, as the reference for [`Self::highlight`].
    #[cfg(test)]
    pub(crate) fn reference(&mut self, lang: Lang, source: &[u8]) -> Vec<Span> {
        use tree_sitter_highlight::HighlightEvent;
        for l in Lang::ALL {
            let _ = self.config(Grammar::Lang(l));
        }
        let _ = self.config(Grammar::MdInline);
        let configs = &self.configs;
        let get = |g: Grammar| configs.get(&g).and_then(|c| c.as_ref()).map(|c| &c.hc);
        let config = get(Grammar::Lang(lang)).unwrap();
        let mut inner = tree_sitter_highlight::Highlighter::new();
        let events = inner
            .highlight(config, source, None, None, |name| {
                if name == MARKDOWN_INLINE {
                    get(Grammar::MdInline)
                } else {
                    Lang::from_fence(name).and_then(|l| get(Grammar::Lang(l)))
                }
            })
            .unwrap();
        let mut spans: Vec<Span> = Vec::new();
        let mut stack: Vec<Style> = Vec::new();
        for event in events {
            match event.unwrap() {
                HighlightEvent::HighlightStart(h) => {
                    stack.push(STYLES.get(h.0).copied().unwrap_or(Style::Variable));
                }
                HighlightEvent::HighlightEnd => {
                    stack.pop();
                }
                HighlightEvent::Source { start, end } => {
                    let Some(&style) = stack.last() else { continue };
                    match spans.last_mut() {
                        Some(last) if last.style == style && last.range.end == start => {
                            last.range.end = end;
                        }
                        _ => spans.push(Span {
                            range: start..end,
                            style,
                        }),
                    }
                }
            }
        }
        spans
    }
}

#[cfg(test)]
mod tests {
    /// Prepared languages are compiled in the order asked for; a
    /// highlighter's grammars go before them, also when already queued
    /// (#573).
    #[test]
    fn grammar_queue_order() {
        use super::{Grammar, Lang, Queue};
        let (zig, html, rust) = (
            Grammar::Lang(Lang::Zig),
            Grammar::Lang(Lang::Html),
            Grammar::Lang(Lang::Rust),
        );
        let mut q = Queue::default();
        q.enqueue(&[zig, html], false);
        q.enqueue(&[zig], false);
        assert_eq!(q.order, [zig, html]);
        q.enqueue(&[rust, html], true);
        assert_eq!(q.order, [rust, html, zig]);
        // One being compiled (taken from the queue) is not queued again.
        let taken = q.order.pop_front();
        assert_eq!(taken, Some(rust));
        q.enqueue(&[rust], true);
        q.enqueue(&[rust], false);
        assert_eq!(q.order, [html, zig]);
    }

    #[test]
    fn by_name_lists_every_language_in_name_order() {
        assert!(Lang::BY_NAME.is_sorted_by(|a, b| name_order(a.name(), b.name()).is_lt()));
        for l in Lang::ALL {
            assert!(Lang::BY_NAME.contains(&l), "{l:?}");
        }
    }

    #[test]
    fn embedded_languages_in_html() {
        let src = "<p>x</p>\n<script>const n = 42;</script>\n<style>a { color: red; }</style>\n";
        let mut h = Highlighter::new();
        let spans = h.highlight(Lang::Html, src.as_bytes(), None).unwrap();
        let at = |needle: &str| {
            let i = src.find(needle).unwrap();
            spans.iter().find(|s| s.range.contains(&i)).map(|s| s.style)
        };
        assert_eq!(
            at("const"),
            Some(Style::Keyword),
            "JavaScript inside <script>"
        );
        assert_eq!(at("42"), Some(Style::Number));
        assert!(at("color").is_some(), "CSS inside <style>");
    }

    /// `.vue` files are HTML whose script names its language (#1172).
    #[test]
    fn a_script_is_read_in_the_language_its_tag_names() {
        assert_eq!(Lang::from_path(Path::new("src/App.vue")), Some(Lang::Html));
        let mut h = Highlighter::new();
        let mut style = |tag: &str, needle: &str| {
            let src = format!("<b>it's</b>\n{tag}\ninterface A {{ b?: number }}\n</script>\n");
            let spans = h.highlight(Lang::Html, src.as_bytes(), None).unwrap();
            let i = src.find(needle).unwrap();
            spans.iter().find(|s| s.range.contains(&i)).map(|s| s.style)
        };
        for tag in [
            "<script lang=\"ts\">",
            "<script setup lang='ts'>",
            "<script lang=ts setup>",
            "<script setup lang=\"tsx\">",
            "<script lang=\"typescript\" generic=\"T\">",
        ] {
            assert_eq!(style(tag, "interface"), Some(Style::Keyword), "{tag}");
            assert_eq!(style(tag, "number"), Some(Style::Type), "{tag}");
        }
        for tag in [
            "<script>",
            "<script lang=\"js\">",
            "<script lang=\"rust\">",
            "<script type=\"ts\">",
            "<script data-lang=\"ts\">",
        ] {
            assert_eq!(style(tag, "interface"), None, "{tag}");
        }
    }

    /// The two rules for a script do not both read it.
    #[test]
    fn a_typescript_script_is_read_once() {
        let src = "<script lang=\"ts\">\nconst a: A<B> = c as D\n</script>";
        let ts = "\nconst a: A<B> = c as D\n";
        let mut h = Highlighter::new();
        let html = h.highlight(Lang::Html, src.as_bytes(), None).unwrap();
        let own = h.highlight(Lang::TypeScript, ts.as_bytes(), None).unwrap();
        let from = src.find(ts).unwrap();
        let inside = html
            .iter()
            .filter(|s| s.range.start >= from && s.range.end <= from + ts.len());
        let inside: Vec<_> = inside
            .map(|s| (s.range.start - from..s.range.end - from, s.style))
            .collect();
        let own: Vec<_> = own.iter().map(|s| (s.range.clone(), s.style)).collect();
        assert_eq!(inside, own);
    }

    #[test]
    fn php_highlights_the_html_around_it() {
        let src = "<p class=\"a\">hi</p>\n<?php echo strlen('x'); ?>\n<b>b</b>\n";
        let mut h = Highlighter::new();
        let spans = h.highlight(Lang::Php, src.as_bytes(), None).unwrap();
        let at = |needle: &str| {
            let i = src.find(needle).unwrap();
            spans.iter().find(|s| s.range.contains(&i)).map(|s| s.style)
        };
        assert_eq!(at("p class"), Some(Style::Tag), "HTML before <?php");
        assert_eq!(at("class"), Some(Style::Attribute));
        assert_eq!(at("echo"), Some(Style::Keyword));
        assert_eq!(at("'x'"), Some(Style::String));
        assert_eq!(at("b>b"), Some(Style::Tag), "HTML after ?>");
    }

    #[test]
    fn markdown_headings_inline_code_and_fenced_code() {
        let src = "# Title\n\nA `span` here.\n\n```rust\nfn f() {}\n```\n";
        let mut h = Highlighter::new();
        let spans = h.highlight(Lang::Markdown, src.as_bytes(), None).unwrap();
        let at = |needle: &str| {
            let i = src.find(needle).unwrap();
            spans.iter().find(|s| s.range.contains(&i)).map(|s| s.style)
        };
        assert_eq!(at("Title"), Some(Style::Keyword), "heading");
        assert_eq!(at("`span"), Some(Style::Punctuation), "code delimiter");
        assert_eq!(at("span`"), Some(Style::String), "inline code");
        assert_eq!(at("fn f"), Some(Style::Keyword), "Rust inside the fence");
    }

    #[test]
    fn content_detection() {
        assert_eq!(Lang::from_content("#!/bin/bash\necho"), Some(Lang::Bash));
        assert_eq!(
            Lang::from_content("#!/usr/bin/env python3\n"),
            Some(Lang::Python)
        );
        assert_eq!(
            Lang::from_content("#!/usr/bin/env -S node --flag\n"),
            Some(Lang::JavaScript)
        );
        assert_eq!(
            Lang::from_content("#!/usr/local/bin/ruby2.7"),
            Some(Lang::Ruby)
        );
        assert_eq!(Lang::from_content("#!/usr/bin/perl"), Some(Lang::Perl));
        assert_eq!(Lang::from_content("#!/usr/bin/env Rscript"), Some(Lang::R));
        assert_eq!(Lang::from_content("#!/usr/bin/awk -f"), None);
        assert_eq!(Lang::from_content("#!/usr/bin/env php\n"), Some(Lang::Php));
        assert_eq!(Lang::from_content("#!/usr/bin/env lua5.4"), Some(Lang::Lua));
        assert_eq!(
            Lang::from_content("#!/usr/bin/env pwsh"),
            Some(Lang::PowerShell)
        );
        assert_eq!(Lang::from_content("<?php\necho 1;"), Some(Lang::Php));
        assert_eq!(
            Lang::from_content("\u{feff}<?xml version=\"1.0\"?>"),
            Some(Lang::Xml)
        );
        assert_eq!(
            Lang::from_content("<!DOCTYPE html>\n<html>"),
            Some(Lang::Html)
        );
        assert_eq!(Lang::from_content("hello"), None);
    }

    #[test]
    fn fence_tags() {
        assert_eq!(Lang::from_fence("rust"), Some(Lang::Rust));
        assert_eq!(Lang::from_fence("Python title=\"x\""), Some(Lang::Python));
        assert_eq!(Lang::from_fence("js,linenos"), Some(Lang::JavaScript));
        assert_eq!(
            Lang::from_fence("{.yaml}"),
            None,
            "attribute syntax is not a tag"
        );
        assert_eq!(Lang::from_fence(".yaml"), Some(Lang::Yaml));
        assert_eq!(Lang::from_fence("c#"), Some(Lang::CSharp));
        assert_eq!(Lang::from_fence(""), None);
        assert_eq!(Lang::from_fence("mermaid"), None);
        assert_eq!(Lang::from_fence("php"), Some(Lang::Php));
        assert_eq!(Lang::from_fence("lua"), Some(Lang::Lua));
        assert_eq!(Lang::from_fence("pwsh"), Some(Lang::PowerShell));
        assert_eq!(Lang::from_fence("markdown"), Some(Lang::Markdown));
    }
    use super::*;
    use std::sync::atomic::Ordering;

    fn styles_of(lang: Lang, src: &str) -> Vec<(String, Style)> {
        Highlighter::new()
            .highlight(lang, src.as_bytes(), None)
            .unwrap()
            .into_iter()
            .map(|s| (src[s.range].to_owned(), s.style))
            .collect()
    }

    #[test]
    fn markdown_injections_include_the_text() {
        assert_eq!(
            MARKDOWN_INJECTIONS
                .matches("injection.include-children")
                .count(),
            3
        );
        assert_eq!(
            MARKDOWN_INLINE_INJECTIONS
                .matches("injection.include-children")
                .count(),
            1
        );
        // The whole fence is Rust: `()` and `{}` are punctuation.
        let src = "```rust\nfn f() {}\n```\n\n<b>x</b> and <i>y</i>\n";
        let spans = Highlighter::new()
            .highlight(Lang::Markdown, src.as_bytes(), None)
            .unwrap();
        let at = |needle: &str| {
            let i = src.find(needle).unwrap();
            spans.iter().find(|s| s.range.contains(&i)).map(|s| s.style)
        };
        assert_eq!(at("()"), Some(Style::Punctuation));
        assert_eq!(at("{}"), Some(Style::Punctuation));
        assert_eq!(at("b>x"), Some(Style::Tag), "inline HTML");
    }

    #[test]
    fn every_bundled_query_compiles() {
        assert_eq!(Highlighter::new().check_all(), Vec::<Lang>::new());
    }

    #[test]
    fn detects_by_extension_and_name() {
        assert_eq!(Lang::from_path(Path::new("/x/main.RS")), Some(Lang::Rust));
        assert_eq!(Lang::from_path(Path::new("a.yml")), Some(Lang::Yaml));
        assert_eq!(Lang::from_path(Path::new(".bashrc")), Some(Lang::Bash));
        assert_eq!(Lang::from_path(Path::new("Cargo.lock")), Some(Lang::Toml));
        assert_eq!(Lang::from_path(Path::new("notes.txt")), None);
        assert_eq!(Lang::from_path(Path::new("Makefile")), Some(Lang::Makefile));
        for (name, lang) in [
            ("run.BAT", Lang::Batch),
            ("CMakeLists.txt", Lang::CMake),
            ("deps.cmake", Lang::CMake),
            ("main.dart", Lang::Dart),
            ("fix.patch", Lang::Diff),
            ("Dockerfile", Lang::Dockerfile),
            ("Dockerfile.dev", Lang::Dockerfile),
            ("mix.exs", Lang::Elixir),
            ("Main.hs", Lang::Haskell),
            ("setup.cfg", Lang::Ini),
            (".editorconfig", Lang::Ini),
            ("build.gradle.kts", Lang::Kotlin),
            ("build.gradle", Lang::Groovy),
            ("main.groovy", Lang::Groovy),
            ("Jenkinsfile", Lang::Groovy),
            ("rules.mk", Lang::Makefile),
            ("AppDelegate.m", Lang::ObjectiveC),
            ("Tool.pm", Lang::Perl),
            ("plot.R", Lang::R),
            ("build.sbt", Lang::Scala),
            ("schema.sql", Lang::Sql),
            ("View.swift", Lang::Swift),
            ("build.zig", Lang::Zig),
        ] {
            assert_eq!(Lang::from_path(Path::new(name)), Some(lang), "{name}");
        }
        assert_eq!(Lang::from_fence("sql"), Some(Lang::Sql));
        assert_eq!(Lang::from_fence("objective-c"), Some(Lang::ObjectiveC));
        assert_eq!(Lang::from_fence("Dockerfile"), Some(Lang::Dockerfile));
        assert_eq!(Lang::from_path(Path::new("x.hpp")), Some(Lang::Cpp));
        assert_eq!(Lang::from_path(Path::new("App.tsx")), Some(Lang::Tsx));
        assert_eq!(Lang::from_path(Path::new("Gemfile")), Some(Lang::Ruby));
        assert_eq!(Lang::from_path(Path::new("index.php")), Some(Lang::Php));
        assert_eq!(Lang::from_path(Path::new("view.phtml")), Some(Lang::Php));
        assert_eq!(Lang::from_path(Path::new("init.lua")), Some(Lang::Lua));
        assert_eq!(Lang::from_path(Path::new(".luacheckrc")), Some(Lang::Lua));
        assert_eq!(
            Lang::from_path(Path::new("Build.PS1")),
            Some(Lang::PowerShell)
        );
        assert_eq!(
            Lang::from_path(Path::new("Mod.psm1")),
            Some(Lang::PowerShell)
        );
        assert_eq!(
            Lang::from_path(Path::new("README.md")),
            Some(Lang::Markdown)
        );
        assert_eq!(
            Lang::from_path(Path::new("notes.markdown")),
            Some(Lang::Markdown)
        );
    }

    /// Word completion's keywords (#465): from the grammar's keyword
    /// tokens or the lexer's lists, never Markdown prose.
    #[test]
    fn keywords_for_completion() {
        let rust = Lang::Rust.keywords();
        for w in ["fn", "match", "impl", "struct", "true"] {
            assert!(rust.iter().any(|k| k == w), "Rust {w}: {rust:?}");
        }
        assert!(
            rust.windows(2).all(|p| p[0] < p[1]),
            "sorted, no duplicates"
        );
        assert!(
            rust.iter()
                .all(|k| k.len() >= 2 && !k.contains(['!', ':', '#']))
        );
        assert!(Lang::Python.keywords().iter().any(|k| k == "def"));
        assert!(
            Lang::Kotlin.keywords().iter().any(|k| k == "fun"),
            "lexer lists"
        );
        assert!(Lang::Markdown.keywords().is_empty());
        for lang in Lang::ALL {
            let _ = lang.keywords();
        }
    }

    #[test]
    fn rust_keywords_strings_comments() {
        let s = styles_of(Lang::Rust, "fn main() { let s = \"hi\"; // note\n}");
        assert!(s.contains(&("fn".into(), Style::Keyword)), "{s:?}");
        assert!(s.contains(&("\"hi\"".into(), Style::String)), "{s:?}");
        assert!(s.contains(&("// note".into(), Style::Comment)), "{s:?}");
    }

    #[test]
    fn every_language_highlights_something() {
        let samples = [
            (Lang::Bash, "echo \"hi\" # c"),
            (Lang::Css, "a { color: red; }"),
            (Lang::JavaScript, "const x = 'y';"),
            (Lang::Json, "{\"a\": 1}"),
            (Lang::Python, "def f():\n    return 'x'"),
            (Lang::Rust, "fn f() {}"),
            (Lang::Toml, "key = \"v\""),
            (Lang::Yaml, "key: value # c"),
            (Lang::C, "int main(void) { return 0; } /* c */"),
            (Lang::Cpp, "class A { public: int x = 1; };"),
            (Lang::CSharp, "class A { string s = \"x\"; }"),
            (Lang::Go, "package main\nfunc main() { _ = \"x\" }"),
            (Lang::Html, "<p class=\"a\">hi</p><!-- c -->"),
            (Lang::Java, "class A { String s = \"x\"; }"),
            (Lang::Ruby, "def f\n  'x'\nend"),
            (Lang::TypeScript, "const x: number = 1;"),
            (Lang::Tsx, "const a = <div className=\"x\">hi</div>;"),
            (Lang::Xml, "<?xml version=\"1.0\"?><a b=\"c\">t</a>"),
            (Lang::Php, "<?php\nfunction f($a) { return 'x'; } // c\n"),
            (Lang::Lua, "local x = 'y' -- c\nfunction f() return 1 end"),
            (
                Lang::PowerShell,
                "function Get-X { param($a) Write-Host \"hi\" } # c",
            ),
            (Lang::Markdown, "# Title\n\nSome *text* and `code`.\n"),
            (Lang::Batch, "@echo off\nREM c\nset X=1\ngoto :end\n"),
            (Lang::CMake, "cmake_minimum_required(VERSION 3.20)\n# c\n"),
            (Lang::Dart, "void main() { print('x'); }"),
            (Lang::Diff, "--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+b\n"),
            (Lang::Dockerfile, "FROM alpine\nRUN echo \"x\"\n"),
            (Lang::Elixir, "defmodule A do\n  def f, do: :ok\nend\n"),
            (Lang::Haskell, "main :: IO ()\nmain = putStrLn \"x\" -- c\n"),
            (Lang::Ini, "; c\n[section]\nkey = value\n"),
            (Lang::Groovy, "def s = 'x' // c"),
            (Lang::Kotlin, "fun main() { val s = \"x\" }"),
            (Lang::Makefile, "all: main.o\n\tcc -o app main.o # c\n"),
            (Lang::ObjectiveC, "@interface A : NSObject\n@end\n"),
            (Lang::Perl, "my $x = 'y'; # c\n"),
            (Lang::R, "f <- function(x) { x + 1 } # c\n"),
            (Lang::Scala, "object A { val s = \"x\" }"),
            (Lang::Sql, "SELECT 1 FROM t; -- c\n"),
            (Lang::Swift, "let s: String = \"x\""),
            (
                Lang::Zig,
                "const std = @import(\"std\");\npub fn main() void {}\n",
            ),
        ];
        assert_eq!(samples.len(), Lang::ALL.len(), "a sample per language");
        for (lang, src) in samples {
            assert!(!styles_of(lang, src).is_empty(), "{lang:?}");
        }
    }

    #[test]
    fn malformed_and_unicode_input_does_not_panic() {
        let mut h = Highlighter::new();
        for lang in Lang::ALL {
            for src in ["", "{{{{ \"unterminated", "ä🙂\u{0}\u{FEFF}", "\r\n\r\n"] {
                let spans = h.highlight(lang, src.as_bytes(), None).unwrap();
                for s in spans {
                    assert!(
                        src.is_char_boundary(s.range.start) && src.is_char_boundary(s.range.end)
                    );
                }
            }
        }
    }

    #[test]
    fn cancellation_stops_work() {
        let flag = AtomicUsize::new(0);
        flag.store(1, Ordering::Release);
        let src = "fn f() {}\n".repeat(10_000);
        let r = Highlighter::new().highlight(Lang::Rust, src.as_bytes(), Some(&flag));
        assert_eq!(r, Err(HighlightError::Cancelled));
    }
}
