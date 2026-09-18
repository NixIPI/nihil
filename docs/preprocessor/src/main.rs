/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

//! mdBook preprocessor for Nihil's data layer and its decision corpus.
//!
//! Two directives are expanded here.
//!
//! `{{#data <name>}}` becomes a table rendered from `docs/data/<name>.toml`.
//! Those TOML files are the single source of truth for every enumeration in the
//! specification: the book renders them here and the NixOS module reads the same
//! files. Nothing that appears in the data layer is ever hand-written into a
//! chapter.
//!
//! `{{#quote <key>}}` becomes a quote rendered from `docs/corpus/*.toml`, with
//! the provenance the corpus records for it. A quotation exists in one place, so
//! a chapter cannot drift from the decision it cites — the same argument as the
//! data layer, applied to evidence.
//!
//! A missing data file, or a key nothing defines, is a hard error. The
//! specification must not build with a table silently absent or a quote silently
//! gone.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

/// Where an enumeration came from.
///
/// The specification records the provenance of everything it asserts, and the
/// data layer is no exception: an enumeration is a decision, not a fact of
/// nature. A **Derived** enumeration has no words of its own to quote and says
/// so with `class` and `confidence`; everything else names a corpus key, and the
/// quote comes from there.
#[derive(Deserialize)]
struct Provenance {
    /// `Q-` and six hex digits, naming the decision in `docs/corpus/`.
    key: Option<String>,
    /// `Derived`, for provenance that quotes nothing.
    class: Option<String>,
    /// `confirmed` or `unopposed`.
    confidence: Option<String>,
    /// Refused: a quote belongs in the corpus, where it can be checked against
    /// the conversation it came from.
    quote: Option<toml::Value>,
}

/// One enumeration in the data layer.
#[derive(Deserialize)]
struct DataFile {
    /// Caption rendered above the table.
    title: Option<String>,
    /// Prose rendered between the caption and the table.
    description: Option<String>,
    /// Where this enumeration came from. Required: nothing in the
    /// specification asserts anything without saying where it came from.
    provenance: Provenance,
    /// Entry keys, in display order.
    columns: Vec<String>,
    /// Column headings. Defaults to `columns` when absent.
    headers: Option<Vec<String>>,
    #[serde(default)]
    entry: Vec<BTreeMap<String, toml::Value>>,
}

/// One use of a decision in the book, as the corpus records it.
#[derive(Deserialize, Clone)]
struct Quotation {
    key: String,
    class: String,
    confidence: String,
    excerpt: String,
}

#[derive(Deserialize)]
struct CorpusEntry {
    #[serde(default, rename = "quote")]
    quotes: Vec<Quotation>,
}

#[derive(Deserialize)]
struct CorpusFile {
    #[serde(default, rename = "entry")]
    entries: Vec<CorpusEntry>,
}

fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("supports") {
        // Every renderer is supported.
        std::process::exit(0);
    }

    let input: Value = serde_json::from_reader(std::io::stdin().lock())
        .expect("nihil-mdbook: malformed preprocessor input");

    let root = input
        .get(0)
        .and_then(|ctx| ctx.get("root"))
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .expect("nihil-mdbook: preprocessor context has no root");

    let mut book = input
        .get(1)
        .cloned()
        .expect("nihil-mdbook: preprocessor input has no book");

    let sources = Sources {
        data: root.join("data"),
        corpus: corpus(&root.join("corpus")),
    };
    walk(&mut book, &sources);

    serde_json::to_writer(std::io::stdout().lock(), &book)
        .expect("nihil-mdbook: failed to emit book");
}

struct Sources {
    data: PathBuf,
    corpus: BTreeMap<String, Quotation>,
}

/// Every quotation the corpus defines, by key.
fn corpus(dir: &Path) -> BTreeMap<String, Quotation> {
    let mut quotes = BTreeMap::new();
    let Ok(listing) = std::fs::read_dir(dir) else {
        // A book with nothing quoted yet is not an error.
        return quotes;
    };
    for item in listing.flatten() {
        let path = item.path();
        if path.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        let raw = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("nihil-mdbook: cannot read {}: {e}", path.display()));
        let file: CorpusFile = toml::from_str(&raw)
            .unwrap_or_else(|e| panic!("nihil-mdbook: cannot parse {}: {e}", path.display()));
        for entry in file.entries {
            for quote in entry.quotes {
                quotes.insert(quote.key.clone(), quote);
            }
        }
    }
    quotes
}

/// Recursively rewrite every chapter's content.
fn walk(node: &mut Value, sources: &Sources) {
    match node {
        Value::Object(map) => {
            if let Some(Value::String(content)) = map.get_mut("content") {
                *content = expand(content, sources);
            }
            for (_, v) in map.iter_mut() {
                walk(v, sources);
            }
        }
        Value::Array(items) => {
            for item in items.iter_mut() {
                walk(item, sources);
            }
        }
        _ => {}
    }
}

/// Replace every directive in one chapter.
fn expand(content: &str, sources: &Sources) -> String {
    const DATA: &str = "{{#data ";
    const QUOTE: &str = "{{#quote ";
    const CLOSE: &str = "}}";

    let mut out = String::with_capacity(content.len());
    let mut rest = content;

    loop {
        let next = [DATA, QUOTE]
            .iter()
            .filter_map(|open| rest.find(open).map(|at| (at, *open)))
            .min_by_key(|(at, _)| *at);
        let Some((start, open)) = next else { break };

        let after = &rest[start + open.len()..];
        let Some(end) = after.find(CLOSE) else {
            break;
        };
        let name = after[..end].trim();

        out.push_str(&rest[..start]);
        out.push_str(&match open {
            DATA => render(name, sources),
            _ => quotation(name, sources),
        });
        rest = &after[end + CLOSE.len()..];
    }

    out.push_str(rest);
    out
}

/// Render one data file as a markdown table.
fn render(name: &str, sources: &Sources) -> String {
    let path = sources.data.join(format!("{name}.toml"));
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("nihil-mdbook: cannot read {}: {e}", path.display()));
    let data: DataFile = toml::from_str(&raw)
        .unwrap_or_else(|e| panic!("nihil-mdbook: cannot parse {}: {e}", path.display()));

    let headers = data.headers.unwrap_or_else(|| data.columns.clone());
    assert_eq!(
        headers.len(),
        data.columns.len(),
        "nihil-mdbook: {}: headers and columns differ in length",
        path.display()
    );

    let mut out = String::new();

    if let Some(title) = &data.title {
        out.push_str(&format!("**{title}**\n\n"));
    }
    if let Some(description) = &data.description {
        out.push_str(&format!("{description}\n\n"));
    }

    out.push_str(&provenance(&data.provenance, sources, &path));

    out.push_str(&format!("| {} |\n", headers.join(" | ")));
    out.push_str(&format!(
        "|{}|\n",
        headers.iter().map(|_| "---").collect::<Vec<_>>().join("|")
    ));

    for entry in &data.entry {
        let cells: Vec<String> = data
            .columns
            .iter()
            .map(|key| match entry.get(key) {
                Some(toml::Value::String(s)) => escape(s),
                Some(toml::Value::Array(items)) => items
                    .iter()
                    .map(|v| match v {
                        toml::Value::String(s) => escape(s),
                        other => escape(&other.to_string()),
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
                Some(other) => escape(&other.to_string()),
                None => String::new(),
            })
            .collect();
        out.push_str(&format!("| {} |\n", cells.join(" | ")));
    }

    out
}

/// Render a data file's provenance: a cited quotation, or a Derived marker.
fn provenance(p: &Provenance, sources: &Sources, path: &Path) -> String {
    if p.quote.is_some() {
        panic!(
            "nihil-mdbook: {}: [provenance] carries a quote of its own; \
             quotes live in docs/corpus and are cited by key",
            path.display()
        );
    }
    match (&p.key, &p.class, &p.confidence) {
        (Some(key), None, None) => quotation(key, sources),
        (None, Some(class), Some(confidence)) => attribution(class, confidence, None),
        _ => panic!(
            "nihil-mdbook: {}: [provenance] must name a corpus key, or give a \
             class and confidence for provenance that quotes nothing",
            path.display()
        ),
    }
}

/// Render one quotation from the corpus.
///
/// The shape is what the theme recognises as provenance: a blockquote whose
/// final paragraph is an attribution line beginning with an em dash. The theme
/// underlines everything above it and mirrors the whole block into the per-page
/// appendix when the reader switches modes.
fn quotation(key: &str, sources: &Sources) -> String {
    let quote = sources.corpus.get(key).unwrap_or_else(|| {
        panic!("nihil-mdbook: {key} is cited here but no entry in docs/corpus defines it")
    });

    let mut out = String::new();
    // A quote is verbatim: it cannot be rewritten to suit the renderer, and
    // real quotes contain things like `<subject>` that markdown would take for
    // an HTML tag and swallow. Escaping is mechanical and changes no words.
    for line in escape_html(&quote.excerpt).lines() {
        if line.is_empty() {
            out.push_str(">\n");
        } else {
            out.push_str(&format!("> {line}\n"));
        }
    }
    out.push_str(">\n");
    out.push_str(&attribution(&quote.class, &quote.confidence, Some(key)));
    out
}

fn attribution(class: &str, confidence: &str, key: Option<&str>) -> String {
    match key {
        Some(key) => format!("> — {class} · {confidence} · {key}\n\n"),
        None => format!("> — {class} · {confidence}\n\n"),
    }
}

/// Render verbatim text so markdown reproduces it exactly.
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Keep cell content from breaking the surrounding table.
///
/// Cells are authored markdown rather than verbatim text, so angle brackets are
/// left alone — put them in backticks, where they are already literal.
fn escape(cell: &str) -> String {
    cell.replace('|', "\\|").replace('\n', " ")
}
