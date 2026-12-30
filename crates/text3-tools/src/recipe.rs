//! Recipes (#955, design #927): a recipe is a named, versioned chain of
//! Smart Actions that turns text into text. It is data, never code: no
//! scripts, paths, network or expressions. This module holds the schema,
//! the validator and a pure runner; there is no UI and no file access.
//!
//! File format (`*.t3recipe.json`, UTF-8):
//!
//! ```json
//! {"version":1,"name":"Decode and tidy","steps":[
//!   {"id":"convert.base64_decode"},
//!   {"id":"json.format","args":{"indent":4}},
//!   {"id":"lines.sort","args":{"descending":true}}]}
//! ```
//!
//! Step ids are stable and never renamed or reused; see [`STEP_IDS`] and
//! docs/SMART_TOOLS.md. Unknown ids, unknown or ill-typed arguments, a
//! newer `version`, more than [`MAX_STEPS`] steps or a file over
//! [`MAX_FILE_BYTES`] reject the whole recipe before anything runs.

use crate::case::Style;
use crate::json::{self, Node};
use crate::{Newline, convert};

/// Newest schema version this build reads.
pub const VERSION: u32 = 1;
/// Most steps in one recipe.
pub const MAX_STEPS: usize = 32;
/// Largest recipe file, in bytes.
pub const MAX_FILE_BYTES: usize = 64 * 1024;
/// Largest intermediate or final text a run may hold, in bytes.
pub const MAX_INTERMEDIATE_BYTES: usize = 64 * 1024 * 1024;
/// Longest recipe name, in characters.
pub const MAX_NAME_CHARS: usize = 100;

/// Every step id a recipe may use. Stable: ids are never renamed or reused.
/// Random UUIDs are left out on purpose (a recipe must be repeatable).
pub const STEP_IDS: &[&str] = &[
    "convert.base64_encode",
    "convert.base64_decode",
    "convert.url_encode",
    "convert.url_decode",
    "convert.timestamp",
    "json.format",
    "json.minify",
    "lines.sort",
    "lines.unique",
    "lines.remove_empty",
    "lines.reverse",
    "lines.trim_trailing",
    "lines.convert_newlines",
    "text.upper_case",
    "text.lower_case",
    "indent.convert",
    "lines.sort_natural",
    "lines.sort_ignoring_case",
    "text.title_case",
    "text.camel_case",
    "text.pascal_case",
    "text.snake_case",
    "text.kebab_case",
    "text.constant_case",
];

/// One step with its typed arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Base64Encode,
    Base64Decode,
    UrlEncode,
    UrlDecode,
    /// Unix time <-> ISO 8601, always in UTC.
    Timestamp,
    JsonFormat {
        indent: u8,
        tabs: bool,
    },
    JsonMinify,
    SortLines {
        descending: bool,
    },
    /// Numbers by value, without regard to case.
    SortLinesNatural,
    SortLinesIgnoringCase,
    UniqueLines,
    RemoveEmptyLines,
    ReverseLines,
    TrimTrailing,
    ConvertNewlines {
        to: Newline,
    },
    UpperCase,
    LowerCase,
    /// Every name in a case style.
    Case(Style),
    ConvertIndentation {
        to_tabs: bool,
        indent: u8,
        tab: u8,
    },
}

impl Step {
    /// The stable id of this step.
    pub fn id(&self) -> &'static str {
        match self {
            Step::Base64Encode => STEP_IDS[0],
            Step::Base64Decode => STEP_IDS[1],
            Step::UrlEncode => STEP_IDS[2],
            Step::UrlDecode => STEP_IDS[3],
            Step::Timestamp => STEP_IDS[4],
            Step::JsonFormat { .. } => STEP_IDS[5],
            Step::JsonMinify => STEP_IDS[6],
            Step::SortLines { .. } => STEP_IDS[7],
            Step::UniqueLines => STEP_IDS[8],
            Step::RemoveEmptyLines => STEP_IDS[9],
            Step::ReverseLines => STEP_IDS[10],
            Step::TrimTrailing => STEP_IDS[11],
            Step::ConvertNewlines { .. } => STEP_IDS[12],
            Step::UpperCase => STEP_IDS[13],
            Step::LowerCase => STEP_IDS[14],
            Step::ConvertIndentation { .. } => STEP_IDS[15],
            Step::SortLinesNatural => STEP_IDS[16],
            Step::SortLinesIgnoringCase => STEP_IDS[17],
            Step::Case(Style::Title) => STEP_IDS[18],
            Step::Case(Style::Camel) => STEP_IDS[19],
            Step::Case(Style::Pascal) => STEP_IDS[20],
            Step::Case(Style::Snake) => STEP_IDS[21],
            Step::Case(Style::Kebab) => STEP_IDS[22],
            Step::Case(Style::Constant) => STEP_IDS[23],
        }
    }

    /// Whether [`Self::apply`] puts in line breaks of its own: the other
    /// steps keep or take theirs from the text or their arguments.
    pub fn needs_newline(&self) -> bool {
        matches!(self, Step::JsonFormat { .. })
    }

    /// Apply this step. Pure: the same text gives the same result.
    /// `newline` is used only when [`Self::needs_newline`].
    pub fn apply(&self, text: &str, newline: &str) -> Result<String, StepFailure> {
        let converts = matches!(
            self,
            Step::Base64Encode
                | Step::Base64Decode
                | Step::UrlEncode
                | Step::UrlDecode
                | Step::Timestamp
        );
        if converts && text.len() > convert::LIMIT {
            return Err(StepFailure::Convert(convert::ConvertError::TooLarge));
        }
        Ok(match self {
            Step::Base64Encode => convert::base64_encode(text),
            Step::Base64Decode => convert::base64_decode(text)?,
            Step::UrlEncode => convert::url_encode(text),
            Step::UrlDecode => convert::url_decode(text)?,
            Step::Timestamp => convert::convert_timestamp(text, true, &|_| 0)?,
            Step::JsonFormat { indent, tabs } => {
                let unit = if *tabs {
                    "\t".to_owned()
                } else {
                    " ".repeat(usize::from(*indent))
                };
                json::format(text, &unit, newline)?
            }
            Step::JsonMinify => json::minify(text)?,
            Step::SortLines { descending } => crate::sort_lines(text, *descending),
            Step::SortLinesNatural => crate::sort_lines_natural(text),
            Step::SortLinesIgnoringCase => crate::sort_lines_ignoring_case(text),
            Step::UniqueLines => crate::unique_lines(text),
            Step::RemoveEmptyLines => crate::remove_empty_lines(text),
            Step::ReverseLines => crate::reverse_lines(text),
            Step::TrimTrailing => crate::trim_trailing_whitespace(text),
            Step::ConvertNewlines { to } => crate::convert_newlines(text, *to),
            Step::UpperCase => crate::upper_case(text),
            Step::LowerCase => crate::lower_case(text),
            Step::Case(style) => crate::case::convert(text, *style),
            Step::ConvertIndentation {
                to_tabs,
                indent,
                tab,
            } => {
                crate::convert_indentation(text, *to_tabs, usize::from(*indent), usize::from(*tab))
            }
        })
    }
}

/// A validated recipe. Only [`parse`] makes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    pub name: String,
    pub steps: Vec<Step>,
}

/// Why a recipe file was rejected. Nothing ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecipeError {
    /// More than [`MAX_FILE_BYTES`].
    TooLarge,
    /// Not JSON.
    Malformed,
    /// Not the shape `{"version","name","steps"}`; `field` names the place.
    Shape {
        field: &'static str,
    },
    /// `version` is not 1..=[`VERSION`].
    Version(u64),
    TooManySteps,
    /// Step `index` (1-based) uses an id this build does not have.
    UnknownStep {
        index: usize,
        id: String,
    },
    /// Step `index` has an argument its action does not take.
    UnknownArg {
        index: usize,
        arg: String,
    },
    /// Step `index` has a missing, mistyped or out-of-range argument.
    BadArg {
        index: usize,
        arg: &'static str,
    },
}

impl RecipeError {
    /// Fluent message key for the UI (slice 2 supplies the strings).
    pub fn code(&self) -> &'static str {
        match self {
            RecipeError::UnknownStep { .. } => "recipe-error-unknown-step",
            _ => "recipe-error-invalid",
        }
    }
}

/// Why a step failed while running.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepFailure {
    Convert(convert::ConvertError),
    Json(json::JsonError),
}

impl From<convert::ConvertError> for StepFailure {
    fn from(e: convert::ConvertError) -> Self {
        StepFailure::Convert(e)
    }
}
impl From<json::JsonError> for StepFailure {
    fn from(e: json::JsonError) -> Self {
        StepFailure::Json(e)
    }
}

/// Why a run produced no text. The input is never changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunError {
    /// Step `step` (1-based, with its id) failed.
    Step {
        step: usize,
        id: &'static str,
        failure: StepFailure,
    },
    /// A result passed [`MAX_INTERMEDIATE_BYTES`] after step `step`.
    TooLarge {
        step: usize,
        id: &'static str,
    },
    Cancelled,
}

impl RunError {
    /// Fluent message key for the UI.
    pub fn code(&self) -> &'static str {
        match self {
            RunError::Cancelled => "recipe-cancelled",
            _ => "recipe-error-step-failed",
        }
    }
}

/// Run every step in order on every text of `inputs`, the selections of
/// one document; an empty one stays empty. Before a step that needs a line
/// break, `newline` is asked for the document's with the texts as they are
/// by then. `cancelled` is polled before each step; the inputs are only
/// borrowed, so any error leaves them untouched.
pub fn run(
    recipe: &Recipe,
    inputs: &[String],
    newline: &dyn Fn(&[String]) -> &'static str,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<String>, RunError> {
    let mut texts = inputs.to_vec();
    for (i, step) in recipe.steps.iter().enumerate() {
        let newline = if step.needs_newline() {
            newline(&texts)
        } else {
            ""
        };
        for (text, input) in texts.iter_mut().zip(inputs) {
            if input.is_empty() {
                continue;
            }
            if cancelled() {
                return Err(RunError::Cancelled);
            }
            *text = step
                .apply(text, newline)
                .map_err(|failure| RunError::Step {
                    step: i + 1,
                    id: step.id(),
                    failure,
                })?;
            if text.len() > MAX_INTERMEDIATE_BYTES {
                return Err(RunError::TooLarge {
                    step: i + 1,
                    id: step.id(),
                });
            }
        }
    }
    Ok(texts)
}

/// The recipe file for `steps` under `name`, as [`parse`] reads it
/// (#957). The caller keeps to [`MAX_NAME_CHARS`] and [`MAX_STEPS`].
pub fn file_text(name: &str, steps: &[Step]) -> String {
    let steps: Vec<String> = steps.iter().map(step_text).collect();
    format!(
        "{{\n  \"version\": {VERSION},\n  \"name\": {},\n  \"steps\": [\n    {}\n  ]\n}}\n",
        json::encode_string(name),
        steps.join(",\n    ")
    )
}

fn step_text(step: &Step) -> String {
    let word = |tabs: bool| if tabs { "tabs" } else { "spaces" };
    let args = match step {
        Step::JsonFormat { tabs: true, .. } => r#""tabs": true"#.to_owned(),
        Step::JsonFormat { indent, .. } => format!(r#""indent": {indent}"#),
        Step::SortLines { descending } => format!(r#""descending": {descending}"#),
        Step::ConvertNewlines { to } => {
            let to = if *to == Newline::CrLf { "crlf" } else { "lf" };
            format!(r#""to": "{to}""#)
        }
        Step::ConvertIndentation {
            to_tabs,
            indent,
            tab,
        } => format!(
            r#""to": "{}", "indent": {indent}, "tab": {tab}"#,
            word(*to_tabs)
        ),
        _ => return format!(r#"{{ "id": "{}" }}"#, step.id()),
    };
    format!(r#"{{ "id": "{}", "args": {{ {args} }} }}"#, step.id())
}

type Members = Vec<(String, Node)>;

fn object(n: Node) -> Option<Members> {
    // `Node` implements Drop, so members cannot be moved out by pattern.
    let mut n = n;
    match &mut n {
        Node::Object(m) => Some(std::mem::take(m)),
        _ => None,
    }
}

fn key(raw: &str) -> String {
    json::decode_string(raw)
}

fn scalar(n: &Node) -> Option<&str> {
    match n {
        Node::Scalar(s) => Some(s),
        _ => None,
    }
}

fn string_of(n: &Node) -> Option<String> {
    scalar(n)
        .filter(|s| s.starts_with('"'))
        .map(json::decode_string)
}

fn uint_of(n: &Node) -> Option<u64> {
    scalar(n).and_then(|s| s.parse().ok())
}

fn bool_of(n: &Node) -> Option<bool> {
    match scalar(n)? {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Typed access to one step's arguments; unknown ones are caught by
/// [`Args::finish`].
struct Args {
    index: usize,
    items: Vec<(String, Node)>,
}

impl Args {
    fn take(&mut self, name: &str) -> Option<Node> {
        let p = self.items.iter().position(|(k, _)| k == name)?;
        Some(self.items.swap_remove(p).1)
    }
    fn flag(&mut self, name: &'static str, default: bool) -> Result<bool, RecipeError> {
        match self.take(name) {
            None => Ok(default),
            Some(n) => bool_of(&n).ok_or(RecipeError::BadArg {
                index: self.index,
                arg: name,
            }),
        }
    }
    fn small(&mut self, name: &'static str, default: u8, max: u8) -> Result<u8, RecipeError> {
        let bad = RecipeError::BadArg {
            index: self.index,
            arg: name,
        };
        match self.take(name) {
            None => Ok(default),
            Some(n) => uint_of(&n)
                .filter(|v| (1..=u64::from(max)).contains(v))
                .map(|v| v as u8)
                .ok_or(bad),
        }
    }
    fn finish(self) -> Result<(), RecipeError> {
        match self.items.into_iter().next() {
            Some((arg, _)) => Err(RecipeError::UnknownArg {
                index: self.index,
                arg,
            }),
            None => Ok(()),
        }
    }
}

fn step_from(index: usize, node: Node) -> Result<Step, RecipeError> {
    let shape = RecipeError::Shape { field: "steps" };
    let mut members = object(node).ok_or(shape.clone())?;
    let mut id = None;
    let mut args = None;
    for (k, v) in members.drain(..) {
        match key(&k).as_str() {
            "id" if id.is_none() => id = Some(string_of(&v).ok_or(shape.clone())?),
            "args" if args.is_none() => args = Some(object(v).ok_or(shape.clone())?),
            _ => return Err(shape),
        }
    }
    let id = id.ok_or(shape)?;
    let mut a = Args {
        index,
        items: args
            .unwrap_or_default()
            .into_iter()
            .map(|(k, v)| (key(&k), v))
            .collect(),
    };
    let step = match id.as_str() {
        "convert.base64_encode" => Step::Base64Encode,
        "convert.base64_decode" => Step::Base64Decode,
        "convert.url_encode" => Step::UrlEncode,
        "convert.url_decode" => Step::UrlDecode,
        "convert.timestamp" => Step::Timestamp,
        "json.format" => Step::JsonFormat {
            indent: a.small("indent", 2, 8)?,
            tabs: a.flag("tabs", false)?,
        },
        "json.minify" => Step::JsonMinify,
        "lines.sort" => Step::SortLines {
            descending: a.flag("descending", false)?,
        },
        "lines.unique" => Step::UniqueLines,
        "lines.remove_empty" => Step::RemoveEmptyLines,
        "lines.reverse" => Step::ReverseLines,
        "lines.trim_trailing" => Step::TrimTrailing,
        "lines.convert_newlines" => {
            let bad = RecipeError::BadArg { index, arg: "to" };
            let to = match a.take("to").as_ref().and_then(string_of).as_deref() {
                Some("lf") => Newline::Lf,
                Some("crlf") => Newline::CrLf,
                _ => return Err(bad),
            };
            Step::ConvertNewlines { to }
        }
        "text.upper_case" => Step::UpperCase,
        "text.lower_case" => Step::LowerCase,
        "lines.sort_natural" => Step::SortLinesNatural,
        "lines.sort_ignoring_case" => Step::SortLinesIgnoringCase,
        "text.title_case" => Step::Case(Style::Title),
        "text.camel_case" => Step::Case(Style::Camel),
        "text.pascal_case" => Step::Case(Style::Pascal),
        "text.snake_case" => Step::Case(Style::Snake),
        "text.kebab_case" => Step::Case(Style::Kebab),
        "text.constant_case" => Step::Case(Style::Constant),
        "indent.convert" => {
            let to_tabs = match a.take("to").as_ref().and_then(string_of).as_deref() {
                Some("tabs") => true,
                Some("spaces") => false,
                _ => return Err(RecipeError::BadArg { index, arg: "to" }),
            };
            Step::ConvertIndentation {
                to_tabs,
                indent: a.small("indent", 4, 16)?,
                tab: a.small("tab", 4, 16)?,
            }
        }
        _ => return Err(RecipeError::UnknownStep { index, id }),
    };
    a.finish()?;
    Ok(step)
}

/// Read and validate a recipe file. Whole-file rules first (size, JSON,
/// version, step count), then each step; the first problem is reported.
pub fn parse(src: &str) -> Result<Recipe, RecipeError> {
    if src.len() > MAX_FILE_BYTES {
        return Err(RecipeError::TooLarge);
    }
    let root = json::tree(src).map_err(|_| RecipeError::Malformed)?;
    let mut top = object(root).ok_or(RecipeError::Shape { field: "root" })?;
    let (mut version, mut name, mut steps) = (None, None, None);
    for (k, v) in top.drain(..) {
        match key(&k).as_str() {
            "version" if version.is_none() => version = Some(v),
            "name" if name.is_none() => name = Some(v),
            "steps" if steps.is_none() => steps = Some(v),
            _ => return Err(RecipeError::Shape { field: "root" }),
        }
    }
    let version = version
        .as_ref()
        .and_then(uint_of)
        .ok_or(RecipeError::Shape { field: "version" })?;
    if !(1..=u64::from(VERSION)).contains(&version) {
        return Err(RecipeError::Version(version));
    }
    let name = name
        .as_ref()
        .and_then(string_of)
        .filter(|n| !n.trim().is_empty() && n.chars().count() <= MAX_NAME_CHARS)
        .ok_or(RecipeError::Shape { field: "name" })?;
    let mut steps = steps.ok_or(RecipeError::Shape { field: "steps" })?;
    let list = match &mut steps {
        Node::Array(a) => std::mem::take(a),
        _ => return Err(RecipeError::Shape { field: "steps" }),
    };
    if list.len() > MAX_STEPS {
        return Err(RecipeError::TooManySteps);
    }
    let steps = list
        .into_iter()
        .enumerate()
        .map(|(i, n)| step_from(i + 1, n))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Recipe { name, steps })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_cancel() -> bool {
        false
    }

    /// [`super::run`] on one text in a document with `newline` breaks.
    fn run(
        recipe: &Recipe,
        input: &str,
        newline: &'static str,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<String, RunError> {
        let inputs = [input.to_owned()];
        super::run(recipe, &inputs, &|_| newline, cancelled).map(|mut t| t.remove(0))
    }

    fn recipe(steps: &str) -> String {
        format!(r#"{{"version":1,"name":"t","steps":[{steps}]}}"#)
    }

    /// Every kind of step is read back as it was written (#957).
    #[test]
    fn a_written_recipe_parses_back_to_the_same_steps() {
        let steps = [
            Step::Base64Encode,
            Step::Base64Decode,
            Step::UrlEncode,
            Step::UrlDecode,
            Step::Timestamp,
            Step::JsonFormat {
                indent: 8,
                tabs: false,
            },
            // The indentation of a tab step is not written.
            Step::JsonFormat {
                indent: 2,
                tabs: true,
            },
            Step::JsonMinify,
            Step::SortLines { descending: true },
            Step::SortLines { descending: false },
            Step::UniqueLines,
            Step::RemoveEmptyLines,
            Step::ReverseLines,
            Step::TrimTrailing,
            Step::ConvertNewlines { to: Newline::Lf },
            Step::ConvertNewlines { to: Newline::CrLf },
            Step::SortLinesNatural,
            Step::SortLinesIgnoringCase,
            Step::Case(Style::Title),
            Step::Case(Style::Camel),
            Step::Case(Style::Pascal),
            Step::Case(Style::Snake),
            Step::Case(Style::Kebab),
            Step::Case(Style::Constant),
            Step::UpperCase,
            Step::LowerCase,
            Step::ConvertIndentation {
                to_tabs: true,
                indent: 16,
                tab: 1,
            },
            Step::ConvertIndentation {
                to_tabs: false,
                indent: 3,
                tab: 8,
            },
        ];
        let name = "a \"quoted\" \\ näme";
        let back = parse(&file_text(name, &steps)).unwrap();
        assert_eq!(back.name, name);
        assert_eq!(back.steps, steps);
    }

    #[test]
    fn chain_decodes_formats_and_sorts() {
        // base64 of {"b":1,"a":2}\n -> formatted -> lines sorted descending
        let input = convert::base64_encode("{\"b\":1,\"a\":2}");
        let r = parse(
            r#"{"version":1,"name":"Chain","steps":[
              {"id":"convert.base64_decode"},
              {"id":"json.format","args":{"indent":1}},
              {"id":"lines.sort","args":{"descending":true}}]}"#,
        )
        .unwrap();
        assert_eq!(r.name, "Chain");
        assert_eq!(r.steps.len(), 3);
        let out = run(&r, &input, "\n", &no_cancel).unwrap();
        assert_eq!(out, "}\n{\n \"b\": 1,\n \"a\": 2");
    }

    #[test]
    fn every_registry_id_parses_with_defaults_or_required_args() {
        for id in STEP_IDS {
            let args = match *id {
                "lines.convert_newlines" => r#","args":{"to":"lf"}"#,
                "indent.convert" => r#","args":{"to":"tabs"}"#,
                _ => "",
            };
            let r = parse(&recipe(&format!(r#"{{"id":"{id}"{args}}}"#))).unwrap();
            assert_eq!(r.steps[0].id(), *id);
        }
    }

    #[test]
    fn rejects_unknown_step_and_arg() {
        let e = parse(&recipe(
            r#"{"id":"convert.base64_decode"},{"id":"shell.run"}"#,
        ));
        assert_eq!(
            e,
            Err(RecipeError::UnknownStep {
                index: 2,
                id: "shell.run".into()
            })
        );
        assert_eq!(e.unwrap_err().code(), "recipe-error-unknown-step");
        let e = parse(&recipe(r#"{"id":"lines.sort","args":{"path":"/etc"}}"#));
        assert_eq!(
            e,
            Err(RecipeError::UnknownArg {
                index: 1,
                arg: "path".into()
            })
        );
        // Args on a step that takes none.
        assert!(matches!(
            parse(&recipe(r#"{"id":"json.minify","args":{"x":1}}"#)),
            Err(RecipeError::UnknownArg { .. })
        ));
    }

    #[test]
    fn rejects_bad_arg_types_and_ranges() {
        for s in [
            r#"{"id":"json.format","args":{"indent":"2"}}"#,
            r#"{"id":"json.format","args":{"indent":0}}"#,
            r#"{"id":"json.format","args":{"indent":9}}"#,
            r#"{"id":"json.format","args":{"indent":-1}}"#,
            r#"{"id":"json.format","args":{"indent":2.5}}"#,
            r#"{"id":"lines.sort","args":{"descending":"yes"}}"#,
            r#"{"id":"lines.convert_newlines"}"#,
            r#"{"id":"lines.convert_newlines","args":{"to":"cr"}}"#,
            r#"{"id":"indent.convert","args":{"to":"tabs","indent":{"a":[1]}}}"#,
        ] {
            assert!(
                matches!(parse(&recipe(s)), Err(RecipeError::BadArg { .. })),
                "{s}"
            );
        }
    }

    #[test]
    fn rejects_versions_limits_and_shape() {
        let v = |n: &str| format!(r#"{{"version":{n},"name":"t","steps":[]}}"#);
        assert_eq!(parse(&v("2")), Err(RecipeError::Version(2)));
        assert_eq!(parse(&v("0")), Err(RecipeError::Version(0)));
        assert!(parse(&v("1")).is_ok());
        assert!(matches!(
            parse(&v(r#""1""#)),
            Err(RecipeError::Shape { .. })
        ));

        let step = r#"{"id":"text.upper_case"},"#;
        let n = |k: usize| recipe(step.repeat(k).trim_end_matches(','));
        assert!(parse(&n(MAX_STEPS)).is_ok());
        assert_eq!(parse(&n(MAX_STEPS + 1)), Err(RecipeError::TooManySteps));

        let big = format!(
            r#"{{"version":1,"name":"{}","steps":[]}}"#,
            "x".repeat(MAX_FILE_BYTES)
        );
        assert_eq!(parse(&big), Err(RecipeError::TooLarge));

        for bad in [
            r#"{"version":1,"name":"","steps":[]}"#,
            r#"{"version":1,"steps":[]}"#,
            r#"{"version":1,"name":"t"}"#,
            r#"{"version":1,"name":"t","steps":{}}"#,
            r#"{"version":1,"name":"t","steps":[],"extra":1}"#,
            r#"{"version":1,"version":1,"name":"t","steps":[]}"#,
            r#"{"version":1,"name":"t","steps":[5]}"#,
            r#"{"version":1,"name":"t","steps":[{"args":{}}]}"#,
            r#"{"version":1,"name":"t","steps":[{"id":"json.minify","run":"x"}]}"#,
            r#"[]"#,
        ] {
            assert!(
                matches!(parse(bad), Err(RecipeError::Shape { .. })),
                "{bad}"
            );
        }
        for s in ["", "{", "not json", r#"{"version":1,}"#] {
            assert_eq!(parse(s), Err(RecipeError::Malformed), "{s:?}");
        }
        assert_eq!(parse("{").unwrap_err().code(), "recipe-error-invalid");
    }

    #[test]
    fn deep_nesting_is_rejected_without_overflow() {
        let deep = format!("{}{}", "[".repeat(50_000), "]".repeat(50_000));
        let s = format!(r#"{{"version":1,"name":"t","steps":[{deep}]}}"#);
        assert!(parse(&s).is_err());
        let args = format!(
            r#"{{"id":"json.format","args":{{"indent":{}{}}}}}"#,
            "[".repeat(10_000),
            "]".repeat(10_000)
        );
        assert!(matches!(
            parse(&recipe(&args)),
            Err(RecipeError::BadArg { .. })
        ));
    }

    #[test]
    fn failing_step_reports_it_and_leaves_input_alone() {
        let r = parse(&recipe(
            r#"{"id":"text.upper_case"},{"id":"json.format"},{"id":"lines.sort"}"#,
        ))
        .unwrap();
        let input = String::from("not json");
        let e = run(&r, &input, "\n", &no_cancel).unwrap_err();
        assert!(matches!(
            e,
            RunError::Step {
                step: 2,
                id: "json.format",
                failure: StepFailure::Json(_)
            }
        ));
        assert_eq!(e.code(), "recipe-error-step-failed");
        assert_eq!(input, "not json");

        let r = parse(&recipe(r#"{"id":"convert.base64_decode"}"#)).unwrap();
        assert!(matches!(
            run(&r, "***", "\n", &no_cancel),
            Err(RunError::Step {
                step: 1,
                failure: StepFailure::Convert(_),
                ..
            })
        ));
    }

    #[test]
    fn cancellation_runs_nothing_and_empty_recipe_is_identity() {
        let r = parse(&recipe(r#"{"id":"text.upper_case"}"#)).unwrap();
        let e = run(&r, "a", "\n", &|| true).unwrap_err();
        assert_eq!(e, RunError::Cancelled);
        assert_eq!(e.code(), "recipe-cancelled");
        let empty = parse(&recipe("")).unwrap();
        assert_eq!(run(&empty, "a\r\nb", "\n", &no_cancel).unwrap(), "a\r\nb");
    }

    #[test]
    fn line_ending_and_text_steps() {
        let r = parse(&recipe(
            r#"{"id":"lines.unique"},{"id":"lines.trim_trailing"},{"id":"lines.convert_newlines","args":{"to":"crlf"}},{"id":"text.lower_case"}"#,
        ))
        .unwrap();
        assert_eq!(run(&r, "B \nB \nA", "\n", &no_cancel).unwrap(), "b\r\na");
    }

    #[test]
    fn remove_empty_lines_step() {
        let r = parse(&recipe(r#"{"id":"lines.remove_empty"}"#)).unwrap();
        assert_eq!(
            run(&r, "a\n\n  \t \nb\r\nc", "\n", &no_cancel).unwrap(),
            "a\nb\r\nc"
        );
    }

    #[test]
    fn reverse_lines_step() {
        let r = parse(&recipe(r#"{"id":"lines.reverse"}"#)).unwrap();
        assert_eq!(r.steps[0].id(), "lines.reverse");
        assert_eq!(run(&r, "a\nb\nc\n", "\n", &no_cancel).unwrap(), "c\nb\na\n");
        assert_eq!(
            run(&r, "a\r\nb\r\nc", "\n", &no_cancel).unwrap(),
            "c\r\nb\r\na"
        );
    }

    #[test]
    fn timestamp_step_is_utc() {
        let r = parse(&recipe(r#"{"id":"convert.timestamp"}"#)).unwrap();
        assert_eq!(
            run(&r, "0", "\n", &no_cancel).unwrap(),
            "1970-01-01T00:00:00Z"
        );
    }
}
