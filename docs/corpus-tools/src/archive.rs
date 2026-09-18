/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

//! Reading a conversation archive.
//!
//! The archive is never committed: it holds tool output, file contents and the
//! assistant's own drafts, and only a small part of it is the author speaking.
//! What this module takes from it is exactly what the corpus is allowed to
//! hold — the author's messages, and the questions and options they answered.
//!
//! Everything the harness inserted is left behind: slash commands and their
//! output, interruptions, and task notifications. None of it was ever written
//! by the author.

use serde_json::Value;

use crate::corpus::Opt;

/// One message or one answer, as it stands in the archive.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub time: String,
    pub question: String,
    pub chosen: Vec<String>,
    pub text: String,
    pub options: Vec<Opt>,
}

impl Record {
    pub fn is_answer(&self) -> bool {
        !self.question.is_empty()
    }

    /// A short line for `find`, so a writer can spot the message to cite.
    pub fn summary(&self) -> String {
        let source = if self.is_answer() {
            format!("answer to {:?}", trim(&self.question, 60))
        } else {
            "message".to_string()
        };
        let said = if self.text.is_empty() {
            format!("picked {}", self.chosen.join(" + "))
        } else {
            trim(&self.text, 80)
        };
        format!("{}  {source}  {said}", self.time)
    }
}

fn trim(text: &str, width: usize) -> String {
    let flat: String = text.chars().map(|c| if c == '\n' { ' ' } else { c }).collect();
    if flat.chars().count() <= width {
        flat
    } else {
        let head: String = flat.chars().take(width).collect();
        format!("{head}…")
    }
}

pub fn read(path: &str) -> Result<Vec<Record>, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let mut records = Vec::new();

    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let item: Value = match serde_json::from_str(line) {
            Ok(item) => item,
            // A partially written last line is normal in a live archive.
            Err(_) => continue,
        };
        if item.get("type").and_then(Value::as_str) != Some("user") {
            continue;
        }
        if item.get("isMeta").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let time = match item.get("timestamp").and_then(Value::as_str) {
            Some(time) => time.to_string(),
            None => continue,
        };

        if let Some(result) = item.get("toolUseResult") {
            records.extend(answers(&time, result));
            continue;
        }
        if let Some(text) = message(&item) {
            records.push(Record {
                time,
                question: String::new(),
                chosen: Vec::new(),
                text,
                options: Vec::new(),
            });
        }
    }

    Ok(records)
}

/// The author's own typing, or nothing.
fn message(item: &Value) -> Option<String> {
    let content = item.get("message")?.get("content")?;
    let text = match content {
        Value::String(text) => text.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|block| block.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => return None,
    };
    let trimmed = text.trim();
    if trimmed.is_empty() || harness(trimmed) {
        return None;
    }
    Some(text)
}

/// Text the harness wrote into the conversation, which the author did not.
fn harness(text: &str) -> bool {
    text.starts_with("<command-name>")
        || text.starts_with("<local-command-stdout>")
        || text.starts_with("<task-notification>")
        || text.starts_with("<system-reminder>")
        || text.starts_with("[Request interrupted by user")
}

/// One record per question answered.
///
/// A question the author skipped has no answer and so has no record: the corpus
/// holds decisions, and skipping one decided nothing.
fn answers(time: &str, result: &Value) -> Vec<Record> {
    let (Some(questions), Some(answers)) = (
        result.get("questions").and_then(Value::as_array),
        result.get("answers").and_then(Value::as_object),
    ) else {
        return Vec::new();
    };

    let mut records = Vec::new();
    for question in questions {
        let Some(asked) = question.get("question").and_then(Value::as_str) else {
            continue;
        };
        let Some(answer) = answers.get(asked) else {
            continue;
        };

        // Labels are matched against the answer before the recommendation tag
        // is taken off them, because the answer carries the label as offered.
        let offered: Vec<(String, Opt)> = question
            .get("options")
            .and_then(Value::as_array)
            .map(|options| options.iter().map(option).collect())
            .unwrap_or_default();

        let given: Vec<String> = match answer {
            Value::String(text) => vec![text.clone()],
            Value::Array(items) => items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect(),
            _ => continue,
        };

        let mut chosen = Vec::new();
        let mut typed = Vec::new();
        for value in given {
            match offered.iter().find(|(label, _)| *label == value) {
                Some((_, option)) => chosen.push(option.label.clone()),
                None => typed.push(value),
            }
        }

        records.push(Record {
            time: time.to_string(),
            question: asked.to_string(),
            chosen,
            text: typed.join("\n\n"),
            options: offered.into_iter().map(|(_, option)| option).collect(),
        });
    }
    records
}

/// One option, with the recommendation tag lifted out of its text.
fn option(value: &Value) -> (String, Opt) {
    let field = |name: &str| {
        value
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let offered = field("label");
    let mut label = offered.clone();
    let mut description = field("description");
    let mut recommended = false;

    // Exactly the bare tag comes out and becomes a flag. A tag carrying words
    // of its own — "(Recommended for v1)" — is reasoning, so it stays where the
    // author read it and is quoted or cut like any other text.
    if let Some(rest) = description.strip_prefix("(Recommended) ") {
        description = rest.to_string();
        recommended = true;
    } else if let Some(rest) = label.strip_suffix(" (Recommended)") {
        label = rest.to_string();
        recommended = true;
    } else if description.starts_with("(Recommended") {
        recommended = true;
    }

    (
        offered,
        Opt {
            label,
            description,
            preview: field("preview"),
            recommended,
        },
    )
}
