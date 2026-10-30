/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

//! The corpus file: one TOML file per conversation, under `docs/corpus/`.
//!
//! An entry is one message or one answer, kept whole, holding only the author's
//! words and the questions and options they answered. A quotation is one use of
//! that entry in the book: an excerpt, its provenance, and the key the book
//! cites it by.
//!
//! The file is written rather than serialised, because a quotation's evidence is
//! its exact bytes. Every string is emitted as a literal block where TOML allows
//! one, so the author's text sits in the file unescaped and can be read with the
//! eye. Emitting is always followed by parsing the result back and comparing, so
//! a string that survived neither form fails loudly instead of quietly losing a
//! character.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use serde::Deserialize;

/// One message or one answer, kept whole.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// When it was sent, as the archive stored it.
    pub time: toml::value::Datetime,
    /// The question answered. Empty for a message the author simply wrote.
    #[serde(default)]
    pub question: String,
    /// Labels of the options the author picked. Several, where the question
    /// allowed several; none, where a typed answer picked nothing.
    #[serde(default)]
    pub chosen: Vec<String>,
    /// What the author typed. Empty where an answer only picked an option.
    #[serde(default)]
    pub text: String,
    /// Every option as offered, in the order offered.
    #[serde(default, rename = "option")]
    pub options: Vec<Opt>,
    /// Silent fixes applied wherever this entry is quoted.
    #[serde(default, rename = "fix")]
    pub fixes: Vec<Fix>,
    /// Every use of this entry in the book.
    #[serde(default, rename = "quote")]
    pub quotes: Vec<Quotation>,
}

/// One option as it was offered.
///
/// `recommended` carries the tag the question tool adds, so the corpus records
/// whether a choice was the recommended one without that tag sitting inside
/// text the book may quote. A tag carrying words of its own — `(Recommended for
/// v1)` — stays in the text, because those words are reasoning rather than a
/// label.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Opt {
    pub label: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub preview: String,
    #[serde(default)]
    pub recommended: bool,
}

/// A silent correction applied to the entry's text wherever it is quoted.
///
/// `from` must appear exactly once in the entry, so a fix names one place and
/// never changes text it was not meant to.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fix {
    pub from: String,
    pub to: String,
}

/// One use of an entry in the book.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Quotation {
    /// `Q-` and six hex digits, from the same pool as requirement identifiers.
    pub key: String,
    /// `Stated` or `Selected`.
    pub class: String,
    /// `confirmed` or `unopposed`.
    pub confidence: String,
    /// The quote as the book shows it, cuts marked.
    pub excerpt: String,
}

/// One statement the assistant inferred and the author accepted.
///
/// A derived statement is not a quotation: nobody said it, so there is nothing
/// for the page to show but its provenance. What the corpus records is the
/// statement as it was put to the author, the answer that accepted it, and a
/// key the book can cite — so an inference the book rests on has an identity,
/// can be indexed, and can be superseded like anything else.
///
/// The statement is never edited, even when part of it is later shown false: it
/// is the record of what the author accepted, and rewriting it would claim
/// agreement to words nobody saw. The excerpt is how the book stops standing
/// behind the false part without touching the record.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Derived {
    /// `D-` and six hex digits, from the pool the other identifiers share.
    pub key: String,
    /// `confirmed` or `unopposed`.
    pub confidence: String,
    /// The statement as the author read it, before they accepted it.
    pub statement: String,
    /// When the accepting answer was sent, as the archive stored it.
    pub time: toml::value::Datetime,
    /// The question that answer answered.
    #[serde(default)]
    pub question: String,
    /// The option the author picked to accept it, where they picked one.
    #[serde(default)]
    pub chose: String,
    /// The part of the statement the book still stands behind, where part of
    /// it was later shown false, with every cut marked `[...]`. Empty for a
    /// statement that stands whole.
    #[serde(default)]
    pub excerpt: String,
}

/// One conversation's record: what its author said, and what they accepted.
#[derive(Debug, Default, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Corpus {
    #[serde(default, rename = "entry")]
    pub entries: Vec<Entry>,
    #[serde(default, rename = "derived")]
    pub derived: Vec<Derived>,
}

/// Every corpus file under `docs/corpus/`, keyed by path.
pub fn load_all(root: &Path) -> Result<BTreeMap<String, Corpus>, String> {
    let dir = root.join("docs/corpus");
    let mut out = BTreeMap::new();
    let listing = match std::fs::read_dir(&dir) {
        Ok(listing) => listing,
        // A repository with no corpus yet is not an error: the corpus arrives
        // with the first part that cites it.
        Err(_) => return Ok(out),
    };
    for item in listing {
        let path = item.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        out.insert(name, load(&path)?);
    }
    Ok(out)
}

pub fn load(path: &Path) -> Result<Corpus, String> {
    if !path.exists() {
        return Ok(Corpus::default());
    }
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    toml::from_str(&raw).map_err(|e| format!("{}: cannot parse: {e}", path.display()))
}

/// Write a corpus file, then read it back and compare.
///
/// The comparison is the point. A corpus that cannot reproduce what went into
/// it is evidence of nothing, so a string mangled by TOML escaping must stop the
/// write rather than reach the file.
pub fn save(path: &Path, corpus: &Corpus) -> Result<(), String> {
    let rendered = render(corpus);
    let parsed: Corpus = toml::from_str(&rendered)
        .map_err(|e| format!("{}: rendered corpus does not parse: {e}", path.display()))?;
    if &parsed != corpus {
        return Err(format!(
            "{}: an entry does not read back as it was written",
            path.display()
        ));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, rendered).map_err(|e| format!("{}: {e}", path.display()))
}

fn render(corpus: &Corpus) -> String {
    let entries = &corpus.entries;
    let mut out = String::from(
        "# SPDX-License-Identifier: AGPL-3.0-or-later\n# Copyright (C) 2026 Jaxxen\n\n\
         # Decisions this book quotes, extracted from one conversation.\n\
         # Written by `nihil-corpus`; every entry is reproduced from the archive.\n",
    );

    for entry in entries {
        out.push_str("\n[[entry]]\n");
        let _ = writeln!(out, "time = {}", entry.time);
        let _ = writeln!(out, "question = {}", string(&entry.question));
        let chosen: Vec<String> = entry.chosen.iter().map(|c| string(c)).collect();
        let _ = writeln!(out, "chosen = [{}]", chosen.join(", "));
        let _ = writeln!(out, "text = {}", string(&entry.text));
        if entry.options.is_empty() {
            out.push_str("option = []\n");
        }
        if entry.fixes.is_empty() {
            out.push_str("fix = []\n");
        }

        for option in &entry.options {
            out.push_str("\n[[entry.option]]\n");
            let _ = writeln!(out, "label = {}", string(&option.label));
            let _ = writeln!(out, "description = {}", string(&option.description));
            let _ = writeln!(out, "preview = {}", string(&option.preview));
            let _ = writeln!(out, "recommended = {}", option.recommended);
        }
        for fix in &entry.fixes {
            out.push_str("\n[[entry.fix]]\n");
            let _ = writeln!(out, "from = {}", string(&fix.from));
            let _ = writeln!(out, "to = {}", string(&fix.to));
        }
        for quote in &entry.quotes {
            out.push_str("\n[[entry.quote]]\n");
            let _ = writeln!(out, "key = {}", string(&quote.key));
            let _ = writeln!(out, "class = {}", string(&quote.class));
            let _ = writeln!(out, "confidence = {}", string(&quote.confidence));
            let _ = writeln!(out, "excerpt = {}", string(&quote.excerpt));
        }
    }

    for derived in &corpus.derived {
        out.push_str("\n[[derived]]\n");
        let _ = writeln!(out, "key = {}", string(&derived.key));
        let _ = writeln!(out, "confidence = {}", string(&derived.confidence));
        let _ = writeln!(out, "statement = {}", string(&derived.statement));
        let _ = writeln!(out, "time = {}", derived.time);
        let _ = writeln!(out, "question = {}", string(&derived.question));
        let _ = writeln!(out, "chose = {}", string(&derived.chose));
        if !derived.excerpt.is_empty() {
            let _ = writeln!(out, "excerpt = {}", string(&derived.excerpt));
        }
    }
    out
}

/// Emit a string, preferring the form that keeps it readable in the file.
///
/// A literal block reproduces text exactly, which is what a quotation needs.
/// Where the text cannot sit in one — it carries `'''`, or ends in a quote —
/// the basic form escapes it instead, and the read-back comparison proves the
/// escaping lost nothing.
fn string(value: &str) -> String {
    if value.is_empty() {
        return "\"\"".to_string();
    }
    let awkward = value.contains("'''") || value.ends_with('\'');
    let controls = value
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t');

    if !value.contains('\n') && !controls {
        // Single line: a quoted string reads better than a block.
        return if value.contains('"') || value.contains('\\') || value.contains('\'') {
            basic(value, false)
        } else {
            format!("'{value}'")
        };
    }
    if awkward || controls {
        return basic(value, true);
    }
    format!("'''\n{value}'''")
}

fn basic(value: &str, multiline: bool) -> String {
    let mut out = String::new();
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' if multiline => out.push('\n'),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    if multiline {
        // Every quote is already escaped above, so the closing delimiter can
        // never be read as part of the text.
        format!("\"\"\"\n{out}\"\"\"")
    } else {
        format!("\"{out}\"")
    }
}
