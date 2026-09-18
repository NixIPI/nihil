/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

//! The check CI runs.
//!
//! It holds no archive and never will, so everything it proves is proved from
//! the repository alone: that each quote still matches the entry it names, that
//! the class the book claims is the class the entry supports, and that the book
//! and the corpus cover each other exactly — no quote citing a key that does not
//! exist, and no entry sitting in the corpus uncited.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::book;
use crate::corpus::{self, Entry, Quotation};
use crate::matching;

pub fn run(root: &Path) -> Result<(), String> {
    let files = corpus::load_all(root)?;
    let scan = book::scan(root)?;
    let mut problems: Vec<String> = Vec::new();

    // --- the corpus is well formed ----------------------------------------
    let mut quotations: BTreeMap<String, (&str, &Entry, &Quotation)> = BTreeMap::new();
    let mut derivations: BTreeMap<String, &str> = BTreeMap::new();
    let mut requirement_hexes: BTreeSet<String> = hexes_in_book(root)?.into_iter().collect();

    for (name, file) in &files {
        for entry in &file.entries {
            for option in &entry.options {
                if option.description.starts_with("(Recommended) ")
                    || option.label.ends_with(" (Recommended)")
                {
                    problems.push(format!(
                        "{name}: option {:?} still carries the recommendation tag in its text",
                        option.label
                    ));
                }
            }
            for fix in &entry.fixes {
                if !matching::fix_applies(entry, fix) {
                    problems.push(format!(
                        "{name}: fix {:?} matches nothing in its entry",
                        fix.from
                    ));
                }
            }
            for quote in &entry.quotes {
                // The prefix says whose words these are. `Q-` is the author's
                // own; `O-` is the text of an option they chose, which the
                // assistant wrote. Keeping them in one namespace would file AI
                // prose under the same mark as a person's sentence.
                let prefix = match quote.class.as_str() {
                    "Selected" => "O-",
                    _ => "Q-",
                };
                if !well_formed(&quote.key, prefix) {
                    problems.push(format!(
                        "{name}: {:?} is not a {} key; a {} quotation carries {prefix}",
                        quote.key, prefix, quote.class
                    ));
                }
                let hex = quote.key.rsplit('-').next().unwrap_or_default().to_string();
                if !requirement_hexes.insert(hex.clone()) {
                    problems.push(format!(
                        "{name}: {} reuses a hex already spoken for in the book",
                        quote.key
                    ));
                }
                if quotations
                    .insert(quote.key.clone(), (name, entry, quote))
                    .is_some()
                {
                    problems.push(format!("{name}: {} is defined twice", quote.key));
                }
                if let Err(problem) = quotation(entry, quote) {
                    problems.push(format!("{name}: {}: {problem}", quote.key));
                }
            }
        }

        // --- derived statements are well formed ------------------------------
        //
        // A derived statement quotes nobody, so there is nothing to match. What
        // is checked is that it has an identity nothing else holds, a
        // confidence the book knows how to render, and the statement the author
        // actually accepted — an empty one would make the key stand for nothing.
        for derived in &file.derived {
            if !well_formed(&derived.key, "D-") {
                problems.push(format!("{name}: {:?} is not a derived key", derived.key));
            }
            let hex = derived.key.rsplit('-').next().unwrap_or_default().to_string();
            if !requirement_hexes.insert(hex) {
                problems.push(format!(
                    "{name}: {} reuses a hex already spoken for in the book",
                    derived.key
                ));
            }
            if !matches!(derived.confidence.as_str(), "confirmed" | "unopposed") {
                problems.push(format!(
                    "{name}: {}: unknown confidence {:?}",
                    derived.key, derived.confidence
                ));
            }
            if derived.statement.trim().is_empty() {
                problems.push(format!(
                    "{name}: {}: records no statement, so the key stands for nothing",
                    derived.key
                ));
            }
            if derivations.insert(derived.key.clone(), name.as_str()).is_some() {
                problems.push(format!("{name}: {} is defined twice", derived.key));
            }
        }
    }

    // --- the book and the corpus cover each other -------------------------
    let mut cited: BTreeSet<String> = BTreeSet::new();
    for citation in &scan.citations {
        cited.insert(citation.key.clone());
        if !quotations.contains_key(&citation.key) {
            problems.push(format!(
                "{}: cites {}, which no entry defines",
                citation.file.display(),
                citation.key
            ));
        }
    }
    for (key, (name, _, _)) in &quotations {
        if !cited.contains(key) {
            problems.push(format!("{name}: {key} is cited by nothing"));
        }
    }

    let mut used: BTreeSet<String> = BTreeSet::new();
    for citation in &scan.derived {
        used.insert(citation.key.clone());
        if !derivations.contains_key(&citation.key) {
            problems.push(format!(
                "{}: cites {}, which no derived entry defines",
                citation.file.display(),
                citation.key
            ));
        }
    }
    for (key, name) in &derivations {
        if !used.contains(key) {
            problems.push(format!("{name}: {key} is cited by nothing"));
        }
    }

    // --- a quote written by hand says where it came from -------------------
    for quote in &scan.hand_written {
        let fields: Vec<&str> = quote.attribution.split('·').map(str::trim).collect();
        let source = fields.get(2).copied().unwrap_or_default();
        if source.is_empty() {
            problems.push(format!(
                "{}: a quote written by hand names no source: {:?}",
                quote.file.display(),
                quote.attribution
            ));
        } else if well_formed(source, "Q-") || well_formed(source, "O-") {
            problems.push(format!(
                "{}: {source} belongs in the corpus, so quote it with {{{{#quote {source}}}}}",
                quote.file.display(),
            ));
        }
    }

    if !problems.is_empty() {
        return Err(problems.join("\n  "));
    }
    println!(
        "corpus: ok ({} quotations, {} derived, across {} file(s), all cited)",
        quotations.len(),
        derivations.len(),
        files.len()
    );
    Ok(())
}

/// One quotation against the entry it was taken from.
pub fn quotation(entry: &Entry, quote: &Quotation) -> Result<(), String> {
    if !matches!(quote.confidence.as_str(), "confirmed" | "unopposed") {
        return Err(format!("unknown confidence {:?}", quote.confidence));
    }

    // Typography is voice. The author writes tight em dashes, so a spaced one in
    // their own words is evidence of tampering rather than a stylistic slip.
    if quote.class == "Stated" {
        if let Some(where_) = matching::spaced_em_dash(&quote.excerpt) {
            return Err(format!("spaced em dash in a Stated quote: {where_:?}"));
        }
    }

    let sources = matching::sources(entry, quote)?;
    let mut refusals = Vec::new();
    for source in sources {
        let fixed = matching::apply(&source, &entry.fixes)?;
        match matching::check(&quote.excerpt, &fixed) {
            Ok(()) => return Ok(()),
            Err(problem) => refusals.push(problem),
        }
    }
    Err(refusals
        .into_iter()
        .next()
        .unwrap_or_else(|| "the entry offers nothing to quote".into()))
}

/// Every hex already spoken for by an identifier in the book.
///
/// Requirements, commitments and the derived statements a chapter cites all draw
/// from one pool, so that matching on the six digits alone stays unambiguous
/// anywhere in the book. A hex found here is taken, whatever wears it.
pub fn hexes_in_book(root: &Path) -> Result<Vec<String>, String> {
    let mut hexes = Vec::new();
    collect(&root.join("docs/src"), &mut hexes)?;
    Ok(hexes)
}

/// The identifier prefixes a chapter spends a hex on.
///
/// Requirements and commitments are defined in chapters, so a chapter is where
/// their hexes are claimed. A derived statement is defined in the corpus and
/// only cited in a chapter, exactly as a quotation is, so its hex is counted
/// from the corpus — counting it here as well would make every derived
/// statement collide with itself.
const PREFIXES: [&str; 2] = ["N-", "C-"];

fn collect(dir: &Path, hexes: &mut Vec<String>) -> Result<(), String> {
    let listing = match std::fs::read_dir(dir) {
        Ok(listing) => listing,
        Err(_) => return Ok(()),
    };
    for item in listing {
        let path = item.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.is_dir() {
            collect(&path, hexes)?;
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for (at, _) in text.char_indices() {
            let rest = &text[at..];
            let Some(prefix) = PREFIXES.iter().find(|p| rest.starts_with(**p)) else {
                continue;
            };
            let after = &rest[prefix.len()..];
            // A requirement carries a mutable area label between its prefix and
            // its identity; a commitment or a derived statement does not.
            let digits = match *prefix {
                "N-" => match after.find('-') {
                    Some(dash) => &after[dash + 1..],
                    None => continue,
                },
                _ => after,
            };
            let hex: String = digits.chars().take(6).collect();
            if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit() && !c.is_uppercase()) {
                hexes.push(hex);
            }
        }
    }
    Ok(())
}

fn well_formed(key: &str, prefix: &str) -> bool {
    let Some(hex) = key.strip_prefix(prefix) else {
        return false;
    };
    hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit() && !c.is_uppercase())
}
