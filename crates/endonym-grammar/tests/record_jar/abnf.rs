//! Registries generated from the record-jar ABNF of RFC 5646 section 3.1.1 (Figure 3) read back into their records and fields, and registries broken in one place refused where they break.

use endonym_grammar::record_jar::{ParseErrorKind, parse_record_jar};
use proptest::{collection::vec, option, prelude::*, sample::select};

/// How a generated line ends, with `LF` or `CRLF`, which the grammar both reads as a line end.
#[derive(Debug, Clone, Copy)]
enum LineEnd {
    /// A line feed alone.
    Lf,
    /// A carriage return and a line feed.
    Crlf,
}

/// What separates two words of a generated field body.
#[derive(Debug, Clone)]
enum Gap {
    /// Spaces on one line, read as written.
    Spaces(usize),
    /// A fold, made of spaces, a line end and the spaces that indent the next line, which reads as one space.
    Fold {
        /// Spaces before the line end.
        before: usize,
        /// The line end the fold breaks the body at.
        line_end: LineEnd,
        /// Spaces that indent the folded line, at least one.
        after: usize,
    },
}

/// A generated field.
#[derive(Debug, Clone)]
struct Field {
    /// The field name, letters and digits with dashes inside, up to ten characters long.
    name: String,
    /// Spaces before the colon.
    before_colon: usize,
    /// Spaces after the colon.
    after_colon: usize,
    /// The first word of the body; `None` for an empty body.
    first: Option<String>,
    /// The later words of the body, each with the gap before it.
    rest: Vec<(Gap, String)>,
    /// How the field's last line ends.
    line_end: LineEnd,
}

/// A generated registry of records of fields, each separator line ending with `CRLF` or `LF`.
#[derive(Debug, Clone)]
struct Registry {
    /// One to four records in text order, each its one to four fields in text order.
    records: Vec<Vec<Field>>,
    /// How the `%%` line between each two adjacent records ends, one fewer than the records.
    separators: Vec<LineEnd>,
}

/// A field of a rendered registry, where it is and what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Rendered<'a> {
    /// Byte offset of the field name.
    offset: usize,
    /// The field name as written.
    name: &'a str,
    /// Byte offset of the body.
    body_offset: usize,
    /// The body from its first word through its last, folds included.
    body: String,
    /// The body with each fold read as one space, as the grammar unfolds it.
    unfolded: String,
}

impl LineEnd {
    /// The characters that end the line.
    const fn text(self) -> &'static str {
        match self {
            LineEnd::Lf => "\n",
            LineEnd::Crlf => "\r\n",
        }
    }
}

impl Gap {
    /// The gap as the text holds it, a fold with its line end and indent.
    fn written(&self) -> String {
        match self {
            Gap::Spaces(count) => " ".repeat(*count),
            Gap::Fold { before, line_end, after } => format!("{}{}{}", " ".repeat(*before), line_end.text(), " ".repeat(*after)),
        }
    }

    /// The gap as the unfolded body holds it, where a fold becomes one space.
    fn unfolded(&self) -> String {
        match self {
            Gap::Spaces(count) => " ".repeat(*count),
            Gap::Fold { .. } => " ".to_owned(),
        }
    }
}

impl Field {
    /// The body joined with `gap`, each gap written by it.
    fn body(&self, gap: impl Fn(&Gap) -> String) -> String {
        let mut body = String::new();
        body.extend(self.first.as_deref());
        for (between, word) in &self.rest {
            body.push_str(&gap(between));
            body.push_str(word);
        }
        body
    }
}

impl Registry {
    /// The registry as text, and each of its fields as rendered there.
    fn render(&self) -> (String, Vec<Rendered<'_>>) {
        let mut text = String::new();
        let mut rendered = Vec::new();
        for (index, record) in self.records.iter().enumerate() {
            if let Some(separator) = index.checked_sub(1).and_then(|separator| self.separators.get(separator)) {
                text.push_str("%%");
                text.push_str(separator.text());
            }
            for field in record {
                let offset = text.len();
                text.push_str(&field.name);
                text.push_str(&" ".repeat(field.before_colon));
                text.push(':');
                text.push_str(&" ".repeat(field.after_colon));
                let body_offset = text.len();
                let body = field.body(Gap::written);
                text.push_str(&body);
                text.push_str(field.line_end.text());
                rendered.push(Rendered {
                    offset,
                    name: &field.name,
                    body_offset,
                    body,
                    unfolded: field.body(Gap::unfolded),
                });
            }
        }
        (text, rendered)
    }
}

/// Either line end, `LF` or `CRLF`.
fn line_end() -> impl Strategy<Value = LineEnd> {
    prop_oneof![Just(LineEnd::Lf), Just(LineEnd::Crlf)]
}

/// Gaps between two words.
fn gap() -> impl Strategy<Value = Gap> {
    prop_oneof![
        (1..3_usize).prop_map(Gap::Spaces),
        (0..2_usize, line_end(), 1..3_usize).prop_map(|(before, line_end, after)| Gap::Fold { before, line_end, after }),
    ]
}

/// Fields of the form `field-name field-sep field-body CRLF`, the body's words of any character from U+0021 on.
fn field() -> impl Strategy<Value = Field> {
    let word = "[!-~\\x{e9}\\x{3b1}\\x{4e2d}]{1,8}";
    (
        "[a-zA-Z0-9]([a-zA-Z0-9-]{0,8}[a-zA-Z0-9])?",
        0..2_usize,
        0..2_usize,
        option::of((word, vec((gap(), word), 0..4))),
        line_end(),
    )
        .prop_map(|(name, before_colon, after_colon, body, line_end)| {
            let (first, rest) = body.map_or((None, Vec::new()), |(first, rest)| (Some(first), rest));
            Field {
                name,
                before_colon,
                after_colon,
                first,
                rest,
                line_end,
            }
        })
}

/// Registries of one to four records, each of one to four fields.
fn registry() -> impl Strategy<Value = Registry> {
    vec(vec(field(), 1..5), 1..5).prop_flat_map(|records| {
        let separators = records.len().saturating_sub(1);
        (Just(records), vec(line_end(), separators)).prop_map(|(records, separators)| Registry { records, separators })
    })
}

/// A generated registry, one of its fields with a body, and that field's index among the rendered fields.
fn registry_with_body() -> impl Strategy<Value = (Registry, usize)> {
    registry()
        .prop_filter("a field with a body", |registry| {
            registry.records.iter().flatten().any(|field| field.first.is_some())
        })
        .prop_flat_map(|registry| {
            let with_body: Vec<usize> = registry
                .records
                .iter()
                .flatten()
                .enumerate()
                .filter(|(_, field)| field.first.is_some())
                .map(|(index, _)| index)
                .collect();
            (Just(registry), select(with_body))
        })
}

/// The error kind and offset parsing `text` gives, if it fails.
fn refusal(text: &str) -> Option<(usize, ParseErrorKind)> {
    parse_record_jar(text).err().map(|error| (error.offset(), error.kind()))
}

/// `text` split at byte `at`, a failure of the property when `at` is off a character boundary.
fn split(text: &str, at: usize) -> Result<(&str, &str), TestCaseError> {
    text.split_at_checked(at)
        .ok_or_else(|| TestCaseError::fail(format!("byte {at} is off a character boundary")))
}

proptest! {
    #[test]
    fn a_generated_registry_reads_back_into_its_records_and_fields(generated in registry()) {
        let (text, rendered) = generated.render();
        let records = parse_record_jar(&text).map_err(|error| TestCaseError::fail(error.to_string()))?;
        let read: Vec<Vec<Rendered>> = records
            .map(|record| {
                record
                    .fields()
                    .map(|field| Rendered {
                        offset: field.offset(),
                        name: field.name(),
                        body_offset: field.body().offset(),
                        body: field.body().as_str().to_owned(),
                        unfolded: field.body().to_string(),
                    })
                    .collect()
            })
            .collect();
        prop_assert_eq!(read.iter().map(Vec::len).collect::<Vec<_>>(), generated.records.iter().map(Vec::len).collect::<Vec<_>>());
        prop_assert_eq!(read.into_iter().flatten().collect::<Vec<_>>(), rendered);
    }

    #[test]
    fn a_space_ending_the_line_of_a_body_is_refused_where_it_is((generated, index) in registry_with_body()) {
        let (text, rendered) = generated.render();
        let field = &rendered[index];
        let end = field.body_offset + field.body.len();
        let (head, tail) = split(&text, end)?;
        let broken = format!("{head} {tail}");
        prop_assert_eq!(refusal(&broken), Some((end, ParseErrorKind::TrailingSpace)));
    }

    #[test]
    fn a_tab_in_a_body_is_refused_where_it_is((generated, index) in registry_with_body()) {
        let (text, rendered) = generated.render();
        let field = &rendered[index];
        let at = field.body_offset + field.body.chars().next().map_or(0, char::len_utf8);
        let (head, tail) = split(&text, at)?;
        let broken = format!("{head}\t{tail}");
        prop_assert_eq!(refusal(&broken), Some((at, ParseErrorKind::InvalidCharacter('\t'))));
    }

    #[test]
    fn a_registry_without_its_last_line_end_is_refused_at_its_end(generated in registry()) {
        let (text, _) = generated.render();
        let cut = text
            .strip_suffix("\r\n")
            .or_else(|| text.strip_suffix('\n'))
            .ok_or_else(|| TestCaseError::fail("a rendered registry ends with a line end"))?;
        prop_assert_eq!(refusal(cut), Some((cut.len(), ParseErrorKind::MissingLineEnd)));
    }

    #[test]
    fn a_blank_line_where_a_field_starts_is_refused_there(
        (generated, index) in registry().prop_flat_map(|registry| {
            let count = registry.records.iter().map(Vec::len).sum::<usize>();
            (Just(registry), 0..count)
        })
    ) {
        let (text, rendered) = generated.render();
        let at = rendered[index].offset;
        let (head, tail) = split(&text, at)?;
        let broken = format!("{head}\n{tail}");
        prop_assert_eq!(refusal(&broken), Some((at, ParseErrorKind::BlankLine)));
    }
}
