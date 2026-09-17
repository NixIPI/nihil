/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

//! mdBook preprocessor for Nihil's data layer.
//!
//! Replaces `{{#data <name>}}` in any chapter with a table rendered from
//! `docs/data/<name>.toml`. Those TOML files are the single source of truth for
//! every enumeration in the specification: the book renders them here and the
//! NixOS module reads the same files. Nothing that appears in the data layer is
//! ever hand-written into a chapter.
//!
//! A missing or malformed data file is a hard error. The specification must not
//! build with a table silently absent.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

/// Where an enumeration came from.
///
/// The specification records the provenance of everything it asserts, and the
/// data layer is no exception: an enumeration is a decision, not a fact of
/// nature. `quote` is absent for a **Derived** entry, which by definition has no
/// words of its own to quote.
#[derive(Deserialize)]
struct Provenance {
    /// `Stated`, `Selected` or `Derived`.
    class: String,
    /// `confirmed` or `unopposed`.
    confidence: String,
    /// The author's words, or the option text that was selected.
    quote: Option<String>,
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

    let data_dir = root.join("data");
    walk(&mut book, &data_dir);

    serde_json::to_writer(std::io::stdout().lock(), &book)
        .expect("nihil-mdbook: failed to emit book");
}

/// Recursively rewrite every chapter's content.
fn walk(node: &mut Value, data_dir: &Path) {
    match node {
        Value::Object(map) => {
            if let Some(Value::String(content)) = map.get_mut("content") {
                *content = expand(content, data_dir);
            }
            for (_, v) in map.iter_mut() {
                walk(v, data_dir);
            }
        }
        Value::Array(items) => {
            for item in items.iter_mut() {
                walk(item, data_dir);
            }
        }
        _ => {}
    }
}

/// Replace every `{{#data <name>}}` directive in one chapter.
fn expand(content: &str, data_dir: &Path) -> String {
    const OPEN: &str = "{{#data ";
    const CLOSE: &str = "}}";

    let mut out = String::with_capacity(content.len());
    let mut rest = content;

    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let Some(end) = after.find(CLOSE) else {
            break;
        };

        out.push_str(&rest[..start]);
        out.push_str(&render(after[..end].trim(), data_dir));
        rest = &after[end + CLOSE.len()..];
    }

    out.push_str(rest);
    out
}

/// Render one data file as a markdown table.
fn render(name: &str, data_dir: &Path) -> String {
    let path = data_dir.join(format!("{name}.toml"));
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

    // Provenance, in the shape the theme recognises: a blockquote whose final
    // paragraph is an attribution line beginning with an em dash.
    out.push_str(&provenance(&data.provenance));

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

/// Render a provenance block.
///
/// The theme recognises a blockquote whose final paragraph starts with an em
/// dash as provenance, underlines everything above it, and mirrors the whole
/// block into the per-page appendix when the reader switches modes.
fn provenance(p: &Provenance) -> String {
    let mut out = String::new();

    if let Some(quote) = &p.quote {
        // A quote is verbatim: it cannot be rewritten to suit the renderer, and
        // real quotes contain things like `<subject>` that markdown would take
        // for an HTML tag and swallow. Escaping is mechanical and changes no
        // words.
        for line in escape_html(quote).lines() {
            out.push_str(&format!("> {line}\n"));
        }
        out.push_str(">\n");
    }

    out.push_str(&format!("> — {} · {}\n\n", p.class, p.confidence));
    out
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
