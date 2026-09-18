/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

//! Where the book cites the corpus.
//!
//! A chapter cites a quotation with `{{#quote Q-xxxxxx}}`, and a data file's
//! `[provenance]` block names a key instead of carrying a quote of its own.
//! Both are collected here, so the check can prove that every key the book cites
//! exists and that every quotation in the corpus is cited by something.

use std::path::{Path, PathBuf};

/// One place the book names a key.
pub struct Citation {
    pub key: String,
    pub file: PathBuf,
}

/// A quote written into a chapter by hand, rather than cited from the corpus.
pub struct HandWritten {
    pub file: PathBuf,
    pub attribution: String,
}

pub struct Scan {
    pub citations: Vec<Citation>,
    pub derived: Vec<Citation>,
    pub hand_written: Vec<HandWritten>,
}

pub fn scan(root: &Path) -> Result<Scan, String> {
    let mut scan = Scan {
        citations: Vec::new(),
        derived: Vec::new(),
        hand_written: Vec::new(),
    };

    for file in markdown(&root.join("docs/src"))? {
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        for key in directives(&text) {
            scan.citations.push(Citation {
                key,
                file: file.clone(),
            });
        }
        for key in named(&text, "{{#derived ") {
            scan.derived.push(Citation {
                key,
                file: file.clone(),
            });
        }
        for line in text.lines() {
            // The theme recognises provenance by its attribution line. One in a
            // chapter's source is a quote somebody typed there, since a cited
            // quotation is rendered at build time and never appears in source.
            if line.starts_with("> —") {
                scan.hand_written.push(HandWritten {
                    file: file.clone(),
                    attribution: line.trim_start_matches("> ").to_string(),
                });
            }
        }
    }

    let data = root.join("docs/data");
    if let Ok(listing) = std::fs::read_dir(&data) {
        for item in listing {
            let file = item.map_err(|e| format!("{}: {e}", data.display()))?.path();
            if file.extension().and_then(|e| e.to_str()) != Some("toml") {
                continue;
            }
            let text =
                std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            let parsed: toml::Value = toml::from_str(&text)
                .map_err(|e| format!("{}: cannot parse: {e}", file.display()))?;
            let Some(provenance) = parsed.get("provenance") else {
                return Err(format!("{}: no [provenance] block", file.display()));
            };

            let key = provenance.get("key").and_then(toml::Value::as_str);
            let class = provenance.get("class").and_then(toml::Value::as_str);

            if provenance.get("quote").is_some() {
                return Err(format!(
                    "{}: [provenance] carries a quote of its own; quotes live in the corpus",
                    file.display()
                ));
            }
            // An enumeration is a decision, and every decision the book rests on
            // is recorded: `Q-` for one the author stated or chose, `D-` for one
            // the assistant inferred and the author accepted. A class with no
            // key claims agreement without saying where it was given.
            let _ = class;
            match key {
                Some(key) if key.starts_with("D-") => scan.derived.push(Citation {
                    key: key.to_string(),
                    file: file.clone(),
                }),
                Some(key) => scan.citations.push(Citation {
                    key: key.to_string(),
                    file: file.clone(),
                }),
                None => {
                    return Err(format!(
                        "{}: [provenance] must name a corpus key — Q- for a decision \
                         quoted, D- for one inferred and accepted",
                        file.display()
                    ))
                }
            }
        }
    }

    Ok(scan)
}

/// Every `{{#quote <key>}}` in a chapter.
pub fn directives(text: &str) -> Vec<String> {
    named(text, "{{#quote ")
}

/// Every occurrence of one directive, with whatever it names.
pub fn named(text: &str, open: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(open) {
        let after = &rest[at + open.len()..];
        let Some(end) = after.find("}}") else { break };
        keys.push(after[..end].trim().to_string());
        rest = &after[end + 2..];
    }
    keys
}

fn markdown(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let listing = match std::fs::read_dir(dir) {
        Ok(listing) => listing,
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    for item in listing {
        let path = item.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.is_dir() {
            files.extend(markdown(&path)?);
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}
