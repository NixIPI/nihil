/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

//! mdBook preprocessor for Nihil's data layer and its decision corpus.
//!
//! Four directives are expanded here.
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
//! `{{#derived <key>}}` becomes the provenance of a statement the assistant
//! inferred and the author accepted. It quotes nobody, so the block is the
//! attribution alone; the key is what makes an inference citable, indexable and
//! supersedable rather than an unattributed assertion in the prose.
//!
//! `{{#index <which>}}` becomes one of the book's three indexes — requirements,
//! commitments, or the decisions behind every quotation. Each is a statement
//! about the whole book, so each is collected from the book itself rather than
//! maintained by hand beside it.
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

/// One statement the assistant inferred and the author accepted.
///
/// It quotes nobody, so the page shows provenance and nothing else. The
/// statement itself lives in the corpus, where it can be checked against the
/// answer that accepted it.
#[derive(Deserialize, Clone)]
struct Derivation {
    key: String,
    confidence: String,
    /// The statement as the author read it before accepting it. A derived block
    /// renders provenance and no words, so the index is where a reader can see
    /// what was actually agreed to.
    #[serde(default)]
    statement: String,
    /// The part of the statement the book still stands behind, where part of
    /// it was later shown false. The index shows this in the statement's place.
    #[serde(default)]
    excerpt: String,
}

#[derive(Deserialize)]
struct CorpusFile {
    #[serde(default, rename = "entry")]
    entries: Vec<CorpusEntry>,
    #[serde(default, rename = "derived")]
    derived: Vec<Derivation>,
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

    let (quotes, derived) = corpus(&root.join("corpus"));
    let sources = Sources {
        data: root.join("data"),
        corpus: quotes,
        derived,
        index: survey(&book, &root.join("data")),
    };
    walk(&mut book, &sources, "");

    serde_json::to_writer(std::io::stdout().lock(), &book)
        .expect("nihil-mdbook: failed to emit book");
}

struct Sources {
    data: PathBuf,
    corpus: BTreeMap<String, Quotation>,
    derived: BTreeMap<String, Derivation>,
    index: Index,
}

/// Where every identifier in the book is defined, and where every quote is used.
///
/// Collected before anything is expanded, because an index is a statement about
/// the whole book and a chapter cannot see past itself. Nothing here is written
/// by hand: an index of what the book contains is exactly the kind of list that
/// rots the moment it is maintained separately from the thing it indexes.
#[derive(Default)]
struct Index {
    /// Requirements, as `(identifier, statement, chapter, path)`.
    requirements: Vec<(String, String, String, String)>,
    /// Commitments, in the same shape.
    commitments: Vec<(String, String, String, String)>,
    /// For each corpus key, the chapters citing it as `(chapter, path)`.
    citations: BTreeMap<String, Vec<(String, String)>>,
    /// For each part index's path, its chapters as `(chapter, path, opening)`.
    chapters: BTreeMap<String, Vec<(String, String, String)>>,
}

/// Every quotation and derived statement the corpus defines, by key.
fn corpus(dir: &Path) -> (BTreeMap<String, Quotation>, BTreeMap<String, Derivation>) {
    let mut quotes = BTreeMap::new();
    let mut derived = BTreeMap::new();
    let Ok(listing) = std::fs::read_dir(dir) else {
        // A book with nothing quoted yet is not an error.
        return (quotes, derived);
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
        for statement in file.derived {
            derived.insert(statement.key.clone(), statement);
        }
    }
    (quotes, derived)
}

/// Read the whole book before any of it is rewritten.
fn survey(book: &Value, data: &Path) -> Index {
    let mut index = Index::default();
    gather(book, &mut index, data);
    index.requirements.sort();
    index.commitments.sort();
    index
}

fn gather(node: &Value, index: &mut Index, data: &Path) {
    match node {
        Value::Object(map) => {
            let content = map.get("content").and_then(Value::as_str);
            let path = map.get("path").and_then(Value::as_str);
            let name = map.get("name").and_then(Value::as_str);
            if let (Some(content), Some(path), Some(name)) = (content, path, name) {
                for (id, statement) in definitions(content, "N-") {
                    index
                        .requirements
                        .push((id, statement, name.to_string(), path.to_string()));
                }
                for (id, statement) in definitions(content, "C-") {
                    index
                        .commitments
                        .push((id, statement, name.to_string(), path.to_string()));
                }
                // A chapter cites a key directly, and again through every
                // enumeration it renders: the table carries its own provenance,
                // and the page showing the table is the page resting on it.
                let mut keys = cited(content);
                for table in named(content, "{{#data ") {
                    if let Some(key) = data_key(&data.join(format!("{table}.toml"))) {
                        keys.push(key);
                    }
                }
                for key in keys {
                    index
                        .citations
                        .entry(key)
                        .or_default()
                        .push((name.to_string(), path.to_string()));
                }

                // A part index lists the chapters under it. SUMMARY.md already
                // says what those are, so the list is taken from the book
                // rather than written a second time beside it.
                let under: Vec<(String, String, String)> = map
                    .get("sub_items")
                    .and_then(Value::as_array)
                    .map(|items| items.iter().filter_map(chapter_entry).collect())
                    .unwrap_or_default();
                if !under.is_empty() {
                    index.chapters.insert(path.to_string(), under);
                }
            }
            for (_, v) in map.iter() {
                gather(v, index, data);
            }
        }
        Value::Array(items) => {
            for item in items {
                gather(item, index, data);
            }
        }
        _ => {}
    }
}

/// One chapter under a part index, as `(name, path, opening sentence)`.
///
/// The line beside each chapter is the chapter's own opening sentence rather
/// than a description kept next to the list, so a part index cannot drift from
/// what its chapters say and a chapter that is not written yet says so itself.
fn chapter_entry(item: &Value) -> Option<(String, String, String)> {
    let chapter = item.get("Chapter")?;
    let name = chapter.get("name").and_then(Value::as_str)?;
    let path = chapter.get("path").and_then(Value::as_str)?;
    let content = chapter.get("content").and_then(Value::as_str).unwrap_or("");
    Some((name.to_string(), path.to_string(), opening(content)))
}

/// A chapter's first sentence, as its own page opens.
///
/// The licence header and the title are skipped; what is left is the first
/// paragraph, and a paragraph's first sentence is as much of it as belongs
/// beside a link. Every chapter is therefore written so that its opening
/// sentence stands alone, which is a discipline worth having anyway.
fn opening(content: &str) -> String {
    let mut paragraph = String::new();
    let mut in_comment = false;
    for line in content.lines() {
        let line = line.trim();
        if in_comment {
            in_comment = !line.ends_with("-->");
            continue;
        }
        if line.starts_with("<!--") {
            in_comment = !line.ends_with("-->");
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            if paragraph.is_empty() {
                continue;
            }
            break;
        }
        if !paragraph.is_empty() {
            paragraph.push(' ');
        }
        paragraph.push_str(line);
    }

    // A sentence ends at a full stop followed by a space, which is the only
    // form that occurs in an opening line. A paragraph holding no such break
    // is one sentence already.
    match paragraph.find(". ") {
        Some(at) => paragraph[..=at].to_string(),
        None => paragraph,
    }
}

/// Every identifier a chapter defines, with the statement that follows it.
///
/// A definition is a bolded identifier at the head of a requirement block, which
/// is the same shape the identifier lint matches on. What follows it on that
/// line is the statement, so the index can say what a requirement requires
/// rather than only where it lives.
fn definitions(content: &str, prefix: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let lines: Vec<&str> = content.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let Some(rest) = trimmed.strip_prefix("**") else {
            continue;
        };
        if !rest.starts_with(prefix) {
            continue;
        }
        let Some(close) = rest.find("**") else { continue };
        let id = &rest[..close];
        if !identifier(id, prefix) {
            continue;
        }
        // A requirement is one paragraph, and the source is hard-wrapped, so the
        // statement runs to the blank line rather than to the end of the line
        // the identifier happens to sit on.
        let mut statement = rest[close + 2..]
            .trim_start()
            .trim_start_matches(['—', '-', ':'])
            .trim()
            .to_string();
        for continued in lines.iter().skip(at + 1) {
            if continued.trim().is_empty() {
                break;
            }
            statement.push(' ');
            statement.push_str(continued.trim());
        }
        found.push((id.to_string(), statement));
    }
    found
}

/// `N-<area>-<6 hex>`, or `C-<6 hex>` — the identity is the hex either way.
fn identifier(id: &str, prefix: &str) -> bool {
    let Some(rest) = id.strip_prefix(prefix) else {
        return false;
    };
    let hex = match prefix {
        "N-" => match rest.rsplit_once('-') {
            Some((area, hex)) if !area.is_empty() => hex,
            _ => return false,
        },
        _ => rest,
    };
    hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit() && !c.is_uppercase())
}

/// Every corpus key a chapter cites directly.
fn cited(content: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for open in ["{{#quote ", "{{#derived "] {
        keys.extend(named(content, open));
    }
    keys
}

/// Whatever one directive names, wherever it appears.
fn named(content: &str, open: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = content;
    while let Some(at) = rest.find(open) {
        let after = &rest[at + open.len()..];
        let Some(end) = after.find("}}") else { break };
        found.push(after[..end].trim().to_string());
        rest = &after[end + 2..];
    }
    found
}

/// The key an enumeration's provenance names, if the file is readable.
fn data_key(path: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(path).ok()?;
    let parsed: toml::Value = toml::from_str(&raw).ok()?;
    parsed
        .get("provenance")?
        .get("key")?
        .as_str()
        .map(str::to_string)
}

/// Recursively rewrite every chapter's content.
fn walk(node: &mut Value, sources: &Sources, here: &str) {
    match node {
        Value::Object(map) => {
            let here = map
                .get("path")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| here.to_string());
            if let Some(Value::String(content)) = map.get_mut("content") {
                *content = expand(content, sources, &here);
            }
            for (_, v) in map.iter_mut() {
                walk(v, sources, &here);
            }
        }
        Value::Array(items) => {
            for item in items.iter_mut() {
                walk(item, sources, here);
            }
        }
        _ => {}
    }
}

/// Replace every directive in one chapter.
fn expand(content: &str, sources: &Sources, here: &str) -> String {
    const DATA: &str = "{{#data ";
    const QUOTE: &str = "{{#quote ";
    const DERIVED: &str = "{{#derived ";
    const INDEX: &str = "{{#index ";
    const CLOSE: &str = "}}";

    let mut out = String::with_capacity(content.len());
    let mut rest = content;

    loop {
        let next = [DATA, QUOTE, DERIVED, INDEX]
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
            QUOTE => quotation(name, sources),
            DERIVED => derivation(name, sources),
            _ => index(name, sources, here),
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
    if p.class.is_some() || p.confidence.is_some() {
        panic!(
            "nihil-mdbook: {}: [provenance] carries a class or confidence of its \
             own; both belong to the corpus entry the key names, where the answer \
             that accepted them is recorded too",
            path.display()
        );
    }
    match &p.key {
        // A derived enumeration quotes nobody, but it is still something the
        // author accepted, and the corpus records which answer accepted it.
        Some(key) if key.starts_with("D-") => derivation(key, sources),
        Some(key) => quotation(key, sources),
        None => panic!(
            "nihil-mdbook: {}: [provenance] must name a corpus key — Q- for a \
             decision quoted, D- for one inferred and accepted. A class and \
             confidence alone assert that the author agreed without recording \
             where they did",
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

/// Render one derived statement's provenance.
///
/// Derived provenance quotes nothing — the statement is the requirement the page
/// has already made — so the block is the attribution alone. The key is what
/// makes it citable and indexable, and what lets it be superseded like anything
/// else the book asserts.
fn derivation(key: &str, sources: &Sources) -> String {
    let statement = sources.derived.get(key).unwrap_or_else(|| {
        panic!("nihil-mdbook: {key} is cited here but no entry in docs/corpus defines it")
    });
    attribution("Derived", &statement.confidence, Some(key))
}

/// Render one of the book's indexes.
///
/// Three lists, all of them statements about the whole book: what it requires,
/// what the project commits to, and which decision every quotation came from.
/// None of them is written by hand.
fn index(which: &str, sources: &Sources, here: &str) -> String {
    match which {
        "requirements" => listing(&sources.index.requirements, here, "Requirement"),
        "commitments" => listing(&sources.index.commitments, here, "Commitment"),
        "quotes" => quote_listing(sources, here),
        "options" => option_listing(sources, here),
        "derived" => derived_listing(sources, here),
        "chapters" => chapter_listing(sources, here),
        other => panic!("nihil-mdbook: {other:?} is not an index this book keeps"),
    }
}

/// The chapters of the part this page introduces.
fn chapter_listing(sources: &Sources, here: &str) -> String {
    let Some(rows) = sources.index.chapters.get(here) else {
        panic!("nihil-mdbook: {here:?} has no chapters under it to list");
    };
    let mut out = String::new();
    for (name, path, opening) in rows {
        let link = format!("[{name}]({})", relative(here, path));
        if opening.is_empty() {
            out.push_str(&format!("- {link}\n"));
        } else {
            out.push_str(&format!("- {link} — {opening}\n"));
        }
    }
    out.push('\n');
    out
}

fn listing(rows: &[(String, String, String, String)], here: &str, heading: &str) -> String {
    if rows.is_empty() {
        return format!("*No {} is defined yet.*\n\n", heading.to_lowercase());
    }
    let mut out = format!("| {heading} | Statement | Chapter |\n|---|---|---|\n");
    for (id, statement, chapter, path) in rows {
        out.push_str(&format!(
            "| `{id}` | {} | [{chapter}]({}) |\n",
            escape(statement),
            relative(here, path)
        ));
    }
    out.push('\n');
    out
}

/// Every statement the assistant inferred and the author accepted.
///
/// Kept apart from the quotations deliberately: a quote is something a person
/// said, and a derived statement is something nobody said. Listing them together
/// would blur exactly the line the provenance system exists to draw.
fn derived_listing(sources: &Sources, here: &str) -> String {
    if sources.derived.is_empty() {
        return "*No derived statement is recorded yet.*\n\n".to_string();
    }
    let mut out = String::from("| Key | Confidence | Statement | Cited by |\n|---|---|---|---|\n");
    for statement in sources.derived.values() {
        out.push_str(&format!(
            "| `{}` | {} | {} | {} |\n",
            statement.key,
            statement.confidence,
            // A statement is recorded text rather than authored markdown — it
            // is the wording the author read and agreed to, and adding
            // backticks to it afterwards would change what the record claims
            // they accepted. So its angle brackets are escaped here, as a
            // quotation's are, rather than left to the cell rule.
            shown(statement),
            cited_by(sources, &statement.key, here)
        ));
    }
    out.push('\n');
    out
}

/// What the index shows of one derived statement.
///
/// Where part of a statement was later shown false, the corpus keeps the words
/// the author accepted and the book stops standing behind the false part: the
/// excerpt is shown with its cuts marked, and the cell says why they are there,
/// so a reader never mistakes a correction for a cut made for length.
fn shown(statement: &Derivation) -> String {
    if statement.excerpt.is_empty() {
        return escape(&escape_html(&statement.statement));
    }
    format!(
        "{} *Cut where later shown false; the statement as accepted is kept whole in the corpus.*",
        escape(&escape_html(&statement.excerpt))
    )
}

/// The author's own words, and only those.
fn quote_listing(sources: &Sources, here: &str) -> String {
    listing_of(sources, here, "Q-", "*No decision is quoted yet.*")
}

/// The options the author chose, whose words the assistant wrote.
fn option_listing(sources: &Sources, here: &str) -> String {
    listing_of(sources, here, "O-", "*No option is cited yet.*")
}

fn listing_of(sources: &Sources, here: &str, prefix: &str, empty: &str) -> String {
    let rows: Vec<&Quotation> = sources
        .corpus
        .values()
        .filter(|q| q.key.starts_with(prefix))
        .collect();
    if rows.is_empty() {
        return format!("{empty}\n\n");
    }
    let mut out = String::from("| Key | Confidence | Cited by |\n|---|---|---|\n");
    for quote in rows {
        out.push_str(&format!(
            "| `{}` | {} | {} |\n",
            quote.key,
            quote.confidence,
            cited_by(sources, &quote.key, here)
        ));
    }
    out.push('\n');
    out
}

/// The chapters naming one key, each linked once.
fn cited_by(sources: &Sources, key: &str, here: &str) -> String {
    let Some(places) = sources.index.citations.get(key) else {
        return String::new();
    };
    let mut seen: Vec<String> = Vec::new();
    for (chapter, path) in places {
        let link = format!("[{chapter}]({})", relative(here, path));
        if !seen.contains(&link) {
            seen.push(link);
        }
    }
    seen.join(", ")
}

/// A link from the chapter holding the index to the chapter being indexed.
///
/// mdBook resolves a chapter's links against its own path, and the indexes sit a
/// directory down from the book root, so the depth of the citing chapter decides
/// how far back the link has to reach.
fn relative(here: &str, there: &str) -> String {
    let depth = here.split('/').count().saturating_sub(1);
    format!("{}{there}", "../".repeat(depth))
}

fn attribution(class: &str, confidence: &str, key: Option<&str>) -> String {
    match key {
        Some(key) => format!("> — {class} · {confidence} · {key}\n\n"),
        None => format!("> — {class} · {confidence}\n\n"),
    }
}

/// Render verbatim text so markdown reproduces it exactly.
///
/// Angle brackets outside a code span would be taken for an HTML tag and
/// swallowed, so they are escaped. Inside one they must not be: markdown already
/// reproduces a code span literally, and an entity written there is escaped
/// again and reaches the reader as `&lt;subject&gt;` instead of `<subject>`.
/// A quote that names `policy.<subject>.nestedNamespaces` in backticks is
/// ordinary, so this is the common case rather than the exotic one.
fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if chars[i] == '`' {
            // A span opens with a run of backticks and closes with a run of the
            // same length. An unterminated run is not a span at all.
            let fence = chars[i..].iter().take_while(|c| **c == '`').count();
            let mut j = i + fence;
            let close = loop {
                if j >= chars.len() {
                    break None;
                }
                if chars[j] == '`' {
                    let run = chars[j..].iter().take_while(|c| **c == '`').count();
                    if run == fence {
                        break Some(j);
                    }
                    j += run;
                    continue;
                }
                j += 1;
            };
            if let Some(close) = close {
                out.extend(&chars[i..close + fence]);
                i = close + fence;
                continue;
            }
        }
        match chars[i] {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
        i += 1;
    }
    out
}

/// Keep cell content from breaking the surrounding table.
///
/// Cells are authored markdown rather than verbatim text, so angle brackets are
/// left alone — put them in backticks, where they are already literal.
fn escape(cell: &str) -> String {
    cell.replace('|', "\\|").replace('\n', " ")
}
