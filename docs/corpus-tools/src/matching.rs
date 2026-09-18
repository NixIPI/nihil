/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

//! Checking an excerpt against the entry it came from.
//!
//! The rule the book is written under: quotes are corrected for mechanics and
//! for nothing else, every cut is marked `[...]` — including one at the start or
//! the end — and a bracket that replaces words is recorded as a fix. This module
//! is that rule made mechanical.
//!
//! Silent fixes are applied to the entry first, so the text the excerpt is
//! measured against is the text a reader would recognise as corrected. What is
//! left may then differ from the entry only where a bracket says so.

use crate::corpus::{Entry, Fix, Quotation};

/// Every text of an entry a quotation may be drawn from.
///
/// A Stated quotation comes from the author's own words. A Selected one comes
/// from an option they picked: its label and description together, as the book
/// shows them, or either alone.
pub fn sources(entry: &Entry, quote: &Quotation) -> Result<Vec<String>, String> {
    match quote.class.as_str() {
        "Stated" => {
            if entry.text.is_empty() {
                return Err("Stated, but the entry holds no words of the author's".into());
            }
            Ok(vec![entry.text.clone()])
        }
        "Selected" => {
            if entry.chosen.is_empty() {
                return Err("Selected, but the entry records no chosen option".into());
            }
            let mut out = Vec::new();
            for label in &entry.chosen {
                let Some(option) = entry.options.iter().find(|o| &o.label == label) else {
                    return Err(format!("chosen option {label:?} is not among the options"));
                };
                if option.description.is_empty() {
                    out.push(option.label.clone());
                } else {
                    out.push(format!("{}\n\n{}", option.label, option.description));
                    out.push(option.description.clone());
                    out.push(option.label.clone());
                }
            }
            Ok(out)
        }
        other => Err(format!("unknown provenance class {other:?}")),
    }
}

/// Apply the fixes that belong to this text.
///
/// A fix that does not appear here belongs to another part of the entry and is
/// left alone. A fix that appears twice is refused: it was supposed to name one
/// place, and a fix that could land in two is a fix nobody can check.
pub fn apply(text: &str, fixes: &[Fix]) -> Result<String, String> {
    let mut out = text.to_string();
    for fix in fixes {
        match out.matches(&fix.from).count() {
            0 => continue,
            1 => out = out.replace(&fix.from, &fix.to),
            n => {
                return Err(format!(
                    "fix {:?} appears {n} times; it must name one place",
                    fix.from
                ))
            }
        }
    }
    Ok(out)
}

/// Does this fix apply anywhere in the entry?
pub fn fix_applies(entry: &Entry, fix: &Fix) -> bool {
    let mut texts = vec![entry.text.clone()];
    for option in &entry.options {
        texts.push(option.label.clone());
        texts.push(option.description.clone());
    }
    texts.iter().any(|text| text.contains(&fix.from))
}

/// Check an excerpt against one already-fixed text.
pub fn check(excerpt: &str, source: &str) -> Result<(), String> {
    let tokens = tokenize(excerpt);
    let mut furthest = 0usize;
    if walk(&tokens, 0, source, 0, false, false, &mut furthest) {
        return Ok(());
    }
    Err(format!(
        "excerpt does not match its entry; it parts company around {:?}",
        context(source, furthest)
    ))
}

#[derive(Debug)]
enum Token {
    /// Text that must appear in the entry exactly.
    Literal(String),
    /// `[...]`, which covers any amount of removed text.
    Elision,
    /// Any other bracket: text the entry holds verbatim, or words inserted for
    /// grammar, which cover nothing.
    Bracket(String),
}

fn tokenize(excerpt: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut literal = String::new();
    let bytes: Vec<char> = excerpt.chars().collect();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == '[' {
            if let Some(end) = (i + 1..bytes.len()).find(|&j| bytes[j] == ']') {
                let inner: String = bytes[i..=end].iter().collect();
                if !literal.is_empty() {
                    tokens.push(Token::Literal(std::mem::take(&mut literal)));
                }
                tokens.push(if inner == "[...]" {
                    Token::Elision
                } else {
                    Token::Bracket(inner)
                });
                i = end + 1;
                continue;
            }
        }
        literal.push(bytes[i]);
        i += 1;
    }
    if !literal.is_empty() {
        tokens.push(Token::Literal(literal));
    }
    tokens
}

/// Walk the excerpt against the source.
///
/// `skip` is set by an elision and lets the next literal start further on.
/// `slack` is set by an inserted word, which may have brought a space with it
/// that the entry never had.
///
/// A bracket is tried as the entry's own text first and as an insertion second,
/// so `[X]` the author typed and `[create a]` supplied for grammar both work
/// without the excerpt having to say which it is.
fn walk(
    tokens: &[Token],
    index: usize,
    source: &str,
    pos: usize,
    skip: bool,
    slack: bool,
    furthest: &mut usize,
) -> bool {
    *furthest = (*furthest).max(pos);
    let Some(token) = tokens.get(index) else {
        // Nothing may be dropped from the end without a mark, and an excerpt
        // that ends in one has said that the rest was dropped.
        return pos == source.len() || skip;
    };

    match token {
        Token::Elision => walk(tokens, index + 1, source, pos, true, slack, furthest),

        Token::Bracket(text) => {
            let literal = if skip {
                source[pos..].find(text.as_str()).map(|at| pos + at + text.len())
            } else if source[pos..].starts_with(text.as_str()) {
                Some(pos + text.len())
            } else {
                None
            };
            if let Some(next) = literal {
                if walk(tokens, index + 1, source, next, false, false, furthest) {
                    return true;
                }
            }
            // An insertion consumes nothing of the entry.
            walk(tokens, index + 1, source, pos, skip, true, furthest)
        }

        Token::Literal(text) => {
            // A mark stands where text was taken out, and the space around the
            // mark is the excerpt's own. `[...] the hex` may therefore sit
            // against a paragraph break in the entry, and `#1 [Add …]` against
            // no space at all.
            let beside_mark = matches!(
                tokens.get(index + 1),
                Some(Token::Bracket(_)) | Some(Token::Elision)
            );
            let mut wanted = vec![text.clone()];
            if slack || skip {
                wanted.push(text.trim_start().to_string());
            }
            if beside_mark {
                wanted.push(text.trim_end().to_string());
                if slack || skip {
                    wanted.push(text.trim().to_string());
                }
            }

            for want in wanted {
                if want.is_empty() {
                    continue;
                }
                let starts: Vec<usize> = if skip {
                    source[pos..]
                        .match_indices(&want)
                        .map(|(at, _)| pos + at)
                        .collect()
                } else {
                    let mut at = Vec::new();
                    if source[pos..].starts_with(&want) {
                        at.push(pos);
                    } else if slack {
                        // The inserted words carried a space the entry lacks.
                        let gap = source[pos..].len() - source[pos..].trim_start().len();
                        if gap > 0 && source[pos + gap..].starts_with(&want) {
                            at.push(pos + gap);
                        }
                    }
                    at
                };
                for start in starts {
                    if walk(
                        tokens,
                        index + 1,
                        source,
                        start + want.len(),
                        false,
                        false,
                        furthest,
                    ) {
                        return true;
                    }
                }
            }
            false
        }
    }
}

fn context(source: &str, pos: usize) -> String {
    let start = source[..pos.min(source.len())]
        .char_indices()
        .rev()
        .nth(30)
        .map(|(at, _)| at)
        .unwrap_or(0);
    let end = source[pos.min(source.len())..]
        .char_indices()
        .nth(40)
        .map(|(at, _)| pos + at)
        .unwrap_or(source.len());
    source[start..end].replace('\n', " ")
}

/// A spaced em dash is the assistant's typography, not the author's.
///
/// It has been introduced by accident more than once, which is why it is checked
/// mechanically rather than left to care. A dash at a line boundary is wrapping
/// rather than spacing, so only spaces and tabs count.
pub fn spaced_em_dash(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if *c != '\u{2014}' {
            continue;
        }
        let spaced = |c: Option<&char>| {
            matches!(c, Some(c) if *c == '\t' || (c.is_whitespace() && *c != '\n' && *c != '\r'))
        };
        if spaced(chars.get(i.wrapping_sub(1))) && i > 0 || spaced(chars.get(i + 1)) {
            let from = i.saturating_sub(30);
            let to = (i + 30).min(chars.len());
            return Some(chars[from..to].iter().collect::<String>().replace('\n', " "));
        }
    }
    None
}
