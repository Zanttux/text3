//! Localization resource checks run in CI: every locale parses, has no
//! duplicate IDs, contains only messages that exist in en-US, and uses the
//! same variables as en-US. Missing translations are listed, not failed,
//! except for en-US which must be complete by definition.

#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};

use fluent_bundle::FluentResource;
use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement};
use text3_i18n::{FALLBACK, build_bundle, source, tags};

fn messages(source: &str) -> BTreeMap<String, BTreeSet<String>> {
    let res = FluentResource::try_new(source.to_owned()).unwrap();
    let mut out = BTreeMap::new();
    for entry in res.entries() {
        if let Entry::Message(m) = entry {
            let mut vars = BTreeSet::new();
            if let Some(p) = &m.value {
                collect_vars(p, &mut vars);
            }
            let dup = out.insert(m.id.name.to_owned(), vars);
            assert!(dup.is_none(), "duplicate message id {}", m.id.name);
        }
    }
    out
}

fn collect_vars(p: &Pattern<&str>, vars: &mut BTreeSet<String>) {
    for el in &p.elements {
        if let PatternElement::Placeable { expression } = el {
            collect_expr(expression, vars);
        }
    }
}

fn collect_expr(e: &Expression<&str>, vars: &mut BTreeSet<String>) {
    match e {
        Expression::Inline(i) => collect_inline(i, vars),
        Expression::Select { selector, variants } => {
            collect_inline(selector, vars);
            for v in variants {
                collect_vars(&v.value, vars);
            }
        }
    }
}

fn collect_inline(i: &InlineExpression<&str>, vars: &mut BTreeSet<String>) {
    match i {
        InlineExpression::VariableReference { id } => {
            vars.insert(id.name.to_owned());
        }
        InlineExpression::Placeable { expression } => collect_expr(expression, vars),
        _ => {}
    }
}

/// The packed resources (build.rs, #310, #1326) read as the exact text of
/// every locales/*/main.ftl but its comments, and every folder there is
/// shipped.
#[test]
fn embedded_locales_are_the_files_in_locales() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
    let mut folders: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    folders.sort();
    let mut shipped: Vec<&str> = tags().collect();
    shipped.sort_unstable();
    assert_eq!(folders, shipped);
    for tag in tags() {
        let file = std::fs::read_to_string(dir.join(tag).join("main.ftl")).unwrap();
        let lines = file.split_inclusive('\n');
        let want: String = lines.filter(|l| !l.starts_with('#')).collect();
        assert!(source(tag).unwrap() == want, "{tag}");
    }
    assert_eq!(source("xx-XX"), None);
}

#[test]
fn all_locales_parse_and_match_canonical_messages() {
    let canonical = messages(&source(FALLBACK).unwrap());
    assert!(!canonical.is_empty());
    for tag in tags() {
        let text = source(tag).unwrap();
        build_bundle(tag, text.as_str()).unwrap_or_else(|e| panic!("{e:?}"));
        let msgs = messages(&text);
        for (id, vars) in &msgs {
            let expected = canonical
                .get(id)
                .unwrap_or_else(|| panic!("{tag}: `{id}` does not exist in {FALLBACK}"));
            assert_eq!(vars, expected, "{tag}: `{id}` uses different variables");
        }
        let missing: Vec<_> = canonical
            .keys()
            .filter(|k| !msgs.contains_key(*k))
            .collect();
        if !missing.is_empty() {
            eprintln!("{tag}: {} untranslated: {missing:?}", missing.len());
        }
    }
}

#[test]
fn every_message_formats_without_errors_in_every_locale() {
    use fluent_bundle::FluentArgs;
    let canonical = messages(&source(FALLBACK).unwrap());
    for tag in tags() {
        let bundle = build_bundle(tag, source(tag).unwrap()).unwrap();
        for (id, vars) in &canonical {
            let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) else {
                continue;
            };
            // Exercise plural branches with several counts.
            for n in [0, 1, 2, 5, 22] {
                let mut args = FluentArgs::new();
                for v in vars {
                    args.set(v.as_str(), n);
                }
                let mut errors = Vec::new();
                let text = bundle.format_pattern(pattern, Some(&args), &mut errors);
                assert!(errors.is_empty(), "{tag}: `{id}` with {n}: {errors:?}");
                assert!(!text.trim().is_empty(), "{tag}: `{id}` is empty");
            }
        }
    }
}

/// The literal text of a pattern, nested select variants included
/// (placeables such as `{ "," }` and variables are left out).
fn texts(p: &Pattern<&str>, out: &mut Vec<String>) {
    for el in &p.elements {
        match el {
            PatternElement::TextElement { value } => out.push((*value).to_owned()),
            PatternElement::Placeable { expression } => {
                if let Expression::Select { variants, .. } = expression {
                    for v in variants {
                        texts(&v.value, out);
                    }
                }
                // A text right after a placeable starts with what follows it.
                out.push("\u{0}".to_owned());
            }
        }
    }
}

/// docs/UX.md rule 5 for en-US: curly quotes, no shortcuts or paths inside
/// strings, no space before a percent sign.
#[test]
fn en_us_follows_the_wording_rules() {
    let res = FluentResource::try_new(source(FALLBACK).unwrap()).unwrap();
    let mut bad = Vec::new();
    for entry in res.entries() {
        let Entry::Message(m) = entry else { continue };
        let Some(p) = &m.value else { continue };
        let mut parts = Vec::new();
        texts(p, &mut parts);
        let joined = parts.concat();
        let id = m.id.name;
        if joined.contains(['\'', '"']) {
            bad.push(format!("{id}: straight quote"));
        }
        for key in ["Ctrl+", "Cmd+", "Shift+", "Alt+", "⌘", "⇧"] {
            if joined.contains(key) {
                bad.push(format!("{id}: shortcut {key}"));
            }
        }
        if joined.contains("docs/") || joined.contains(".md") || joined.contains("~/") {
            bad.push(format!("{id}: path"));
        }
        if joined.contains("\u{0} %") {
            bad.push(format!("{id}: space before %"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
