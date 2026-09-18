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
    let mut requirement_hexes: BTreeSet<String> = hexes_in_book(root)?.into_iter().collect();

    for (name, entries) in &files {
        for entry in entries {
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
                if !well_formed(&quote.key) {
                    problems.push(format!("{name}: {:?} is not a corpus key", quote.key));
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
        } else if well_formed(source) {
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
        "corpus: ok ({} quotations across {} file(s), all cited)",
        quotations.len(),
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

/// Every hex already spoken for by a requirement identifier.
pub fn hexes_in_book(root: &Path) -> Result<Vec<String>, String> {
    let mut hexes = Vec::new();
    collect(&root.join("docs/src"), &mut hexes)?;
    Ok(hexes)
}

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
        let mut rest = text.as_str();
        while let Some(at) = rest.find("N-") {
            rest = &rest[at + 2..];
            let Some(dash) = rest.find('-') else { break };
            let hex: String = rest[dash + 1..].chars().take(6).collect();
            if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit() && !c.is_uppercase()) {
                hexes.push(hex);
            }
        }
    }
    Ok(())
}

fn well_formed(key: &str) -> bool {
    let Some(hex) = key.strip_prefix("Q-") else {
        return false;
    };
    hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit() && !c.is_uppercase())
}
