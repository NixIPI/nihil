/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

//! `nihil-corpus` — extract the decisions the book quotes, and check them.
//!
//! The book is written from decisions a person made, and every quote in it says
//! which decision it came from. The corpus is where those decisions live: one
//! TOML file per conversation, holding exactly what the book cites.
//!
//! Three things happen here.
//!
//! * `find` locates a message or an answer in a conversation archive, so a
//!   writer can see what is available to quote.
//! * `add` copies that message or answer into the corpus, checks the excerpt
//!   against it, and hands back the key the book cites.
//! * `check` proves, without any archive at all, that every quote in the book
//!   still matches the entry it claims. This is what CI runs, where the archives
//!   do not exist and never will.
//!
//! `verify` is the fourth, for a writer who holds the archive: it rebuilds every
//! entry from it and compares, so a corpus that drifted from its source cannot
//! go unnoticed.

mod archive;
mod book;
mod check;
mod corpus;
mod matching;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use corpus::{Entry, Fix, Quotation};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("check");
    let flags = flags(&args[args.len().min(1)..]);

    let result = match command {
        "check" => check::run(&root(&flags)),
        "find" => find(&flags),
        "add" => add(&flags),
        "derive" => derive(&flags),
        "cut" => cut(&flags),
        "verify" => verify(&flags),
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            return;
        }
        other => Err(format!("unknown command {other:?}\n\n{USAGE}")),
    };

    if let Err(problem) = result {
        eprintln!("nihil-corpus: {problem}");
        std::process::exit(1);
    }
}

const USAGE: &str = "\
nihil-corpus <command> [options]

  check   [--root <dir>]
          Check every quote in the book against the corpus. Needs no archive.

  find    --archive <file> [--grep <text>] [--answers] [--messages]
          List what a conversation archive holds, to find what to quote.

  add     --corpus <file> --archive <file> --time <timestamp>
          [--question <text>] --class Stated|Selected [--confidence <note>]
          --excerpt <file> [--fixes <file>] [--chose <label>]
          Copy one message or answer into the corpus and record a quotation of
          it. Prints the key the book should cite.

  derive  --corpus <file> --archive <file> --time <timestamp>
          [--question <text>] [--chose <label>] [--confidence <note>]
          --statement <file>
          Record a statement the assistant inferred and the author accepted,
          against the answer that accepted it. Prints the key the book cites.

  cut     --corpus <file> --key <key> --excerpt <file>
          Stop showing the part of a record that was later shown false or has
          gone stale, by cutting it as [...]. For a derived statement the
          excerpt is checked against the statement; for a quotation, against
          its entry. The recorded words are never edited.

  verify  --corpus <file> --archive <file>
          Rebuild every entry from the archive and compare.";

fn root(flags: &Flags) -> PathBuf {
    flags
        .one("root")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

// ---------------------------------------------------------------------- find

fn find(flags: &Flags) -> Result<(), String> {
    let path = flags.need("archive")?;
    let wanted = flags.one("grep").map(str::to_lowercase);
    let only_answers = flags.has("answers");
    let only_messages = flags.has("messages");

    for record in archive::read(&path)? {
        if only_answers && !record.is_answer() {
            continue;
        }
        if only_messages && record.is_answer() {
            continue;
        }
        if let Some(wanted) = &wanted {
            let haystack = format!(
                "{} {} {} {}",
                record.question,
                record.text,
                record.chosen.join(" "),
                record
                    .options
                    .iter()
                    .map(|o| format!("{} {}", o.label, o.description))
                    .collect::<Vec<_>>()
                    .join(" ")
            )
            .to_lowercase();
            if !haystack.contains(wanted) {
                continue;
            }
        }
        println!("{}", record.summary());
    }
    Ok(())
}

// ----------------------------------------------------------------------- add

fn add(flags: &Flags) -> Result<(), String> {
    let corpus_path = PathBuf::from(flags.need("corpus")?);
    let archive_path = flags.need("archive")?;
    let time = flags.need("time")?;
    let class = flags.need("class")?;
    let confidence = flags
        .one("confidence")
        .unwrap_or("confirmed")
        .to_string();
    let excerpt = std::fs::read_to_string(flags.need("excerpt")?)
        .map_err(|e| format!("cannot read the excerpt: {e}"))?;
    let excerpt = excerpt.strip_suffix('\n').unwrap_or(&excerpt).to_string();

    let fixes = match flags.one("fixes") {
        Some(path) => read_fixes(Path::new(path))?,
        None => Vec::new(),
    };

    let fresh = built(&archive_path, &time, flags.one("question"), flags.all("chose"))?;
    let mut file = corpus::load(&corpus_path)?;

    // An entry already in the corpus must still be what the archive says, or
    // one of the two has been edited by hand.
    let index = {
        let entries = &mut file.entries;
        let position: Option<usize> = entries
            .iter()
            .position(|e| e.time == fresh.time && e.question == fresh.question);
        match position {
            Some(index) => {
                let existing = &entries[index];
                let mut rebuilt = fresh.clone();
                rebuilt.fixes = existing.fixes.clone();
                rebuilt.quotes = existing.quotes.clone();
                if *existing != rebuilt {
                    return Err(format!(
                        "{}: the entry at {time} no longer matches the archive",
                        corpus_path.display()
                    ));
                }
                index
            }
            None => {
                // A round of questions shares one timestamp, so an entry is
                // found by what it answers as well as by when it was sent.
                let (when, asked) = (fresh.time, fresh.question.clone());
                entries.push(fresh);
                entries.sort_by(|a, b| {
                    a.time
                        .to_string()
                        .cmp(&b.time.to_string())
                        .then_with(|| a.question.cmp(&b.question))
                });
                entries
                    .iter()
                    .position(|e| e.time == when && e.question == asked)
                    .ok_or("the new entry went missing")?
            }
        }
    };

    for fix in fixes {
        if !file.entries[index].fixes.contains(&fix) {
            file.entries[index].fixes.push(fix);
        }
    }

    // An option's text is the assistant's prose that the author picked out of a
    // list, so it is marked apart from words the author wrote themselves.
    let prefix = if class == "Selected" { "O-" } else { "Q-" };
    let key = format!("{prefix}{}", allocate(&corpus_path, &file)?);
    let quotation = Quotation {
        key: key.clone(),
        class,
        confidence,
        excerpt,
    };
    check::quotation(&file.entries[index], &quotation)
        .map_err(|problem| format!("the excerpt was not written: {problem}"))?;
    file.entries[index].quotes.push(quotation);

    corpus::save(&corpus_path, &file)?;
    println!("{key}");
    Ok(())
}

/// The entry an archive record makes, before anything the book adds to it.
fn built(
    archive_path: &str,
    time: &str,
    question: Option<&str>,
    chose: Vec<&str>,
) -> Result<Entry, String> {
    let records = archive::read(archive_path)?;
    let mut matching: Vec<_> = records
        .into_iter()
        .filter(|record| record.time.starts_with(time))
        .filter(|record| match question {
            Some(question) => record.question == question,
            None => true,
        })
        .collect();

    if matching.is_empty() {
        return Err(format!("{archive_path} holds nothing at {time}"));
    }
    if matching.len() > 1 {
        let listed: Vec<String> = matching.iter().map(|r| r.summary()).collect();
        return Err(format!(
            "{time} names several records; add --question to say which:\n  {}",
            listed.join("\n  ")
        ));
    }

    let record = matching.remove(0);
    let mut chosen = record.chosen;
    for label in chose {
        // A typed answer that picked an option by number needs a person to say
        // which option that was; the archive only holds the number.
        if !chosen.iter().any(|c| c == label) {
            chosen.push(label.to_string());
        }
    }

    Ok(Entry {
        time: record
            .time
            .parse()
            .map_err(|e| format!("{}: not a timestamp: {e}", record.time))?,
        question: record.question,
        chosen,
        text: record.text,
        options: record.options,
        fixes: Vec::new(),
        quotes: Vec::new(),
    })
}

// -------------------------------------------------------------------- derive

/// Record a statement the assistant inferred and the author accepted.
///
/// Nobody said it, so there is nothing to excerpt and nothing to match. What
/// makes it checkable instead is the answer that accepted it: the record is
/// named here, so `verify` can prove the acceptance happened and was not
/// assumed. The statement itself is the assistant's prose, kept so that what
/// the author agreed to is legible years later.
fn derive(flags: &Flags) -> Result<(), String> {
    let corpus_path = PathBuf::from(flags.need("corpus")?);
    let archive_path = flags.need("archive")?;
    let time = flags.need("time")?;
    let confidence = flags.one("confidence").unwrap_or("confirmed").to_string();
    let statement = std::fs::read_to_string(flags.need("statement")?)
        .map_err(|e| format!("cannot read the statement: {e}"))?;
    let statement = statement.trim_end_matches('\n').to_string();
    let chose = flags.one("chose").unwrap_or_default().to_string();

    // The accepting answer must exist, or the record stands for nothing.
    let record = built(&archive_path, &time, flags.one("question"), Vec::new())?;
    if !chose.is_empty() && !record.chosen.contains(&chose) && !record.text.contains(&chose) {
        return Err(format!(
            "{time} records no choice of {chose:?}; it answered with {:?}",
            if record.chosen.is_empty() {
                record.text.clone()
            } else {
                record.chosen.join(" + ")
            }
        ));
    }

    let mut file = corpus::load(&corpus_path)?;
    let key = format!("D-{}", allocate(&corpus_path, &file)?);
    file.derived.push(corpus::Derived {
        key: key.clone(),
        confidence,
        statement,
        time: record.time,
        question: record.question,
        chose,
        excerpt: String::new(),
    });
    file.derived.sort_by(|a, b| {
        a.time
            .to_string()
            .cmp(&b.time.to_string())
            .then_with(|| a.key.cmp(&b.key))
    });

    corpus::save(&corpus_path, &file)?;
    println!("{key}");
    Ok(())
}

// ----------------------------------------------------------------------- cut

/// Stop showing part of a record without editing it.
///
/// A derived statement is the record of what the author accepted, and an
/// entry is the record of what they said or chose; neither changes. What
/// changes is what the book shows: an excerpt with the part later shown false,
/// or gone stale, cut and marked. The same check that admitted the record
/// admits the cut, so a cut can never hide an edit.
fn cut(flags: &Flags) -> Result<(), String> {
    let corpus_path = PathBuf::from(flags.need("corpus")?);
    let key = flags.need("key")?;
    let excerpt = std::fs::read_to_string(flags.need("excerpt")?)
        .map_err(|e| format!("cannot read the excerpt: {e}"))?;
    let excerpt = excerpt.strip_suffix('\n').unwrap_or(&excerpt).to_string();

    let mut file = corpus::load(&corpus_path)?;
    if key.starts_with("D-") {
        let derived = file
            .derived
            .iter_mut()
            .find(|d| d.key == key)
            .ok_or_else(|| format!("{}: no derived statement {key}", corpus_path.display()))?;
        check::derived_excerpt(&excerpt, &derived.statement)
            .map_err(|problem| format!("the excerpt was not written: {problem}"))?;
        derived.excerpt = excerpt;
    } else {
        let (entry, at) = file
            .entries
            .iter_mut()
            .find_map(|entry| {
                let at = entry.quotes.iter().position(|q| q.key == key)?;
                Some((entry, at))
            })
            .ok_or_else(|| format!("{}: no quotation {key}", corpus_path.display()))?;
        let mut quote = entry.quotes[at].clone();
        quote.excerpt = excerpt;
        check::quotation(entry, &quote)
            .map_err(|problem| format!("the excerpt was not written: {problem}"))?;
        entry.quotes[at] = quote;
    }

    corpus::save(&corpus_path, &file)?;
    println!("{key}");
    Ok(())
}

#[derive(serde::Deserialize)]
struct FixFile {
    #[serde(default, rename = "fix")]
    fixes: Vec<Fix>,
}

fn read_fixes(path: &Path) -> Result<Vec<Fix>, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let file: FixFile =
        toml::from_str(&raw).map_err(|e| format!("{}: cannot parse: {e}", path.display()))?;
    Ok(file.fixes)
}

/// A key nothing else in the book is using.
///
/// Six hex digits, from the same pool as requirement identifiers, so matching on
/// the hex alone stays unambiguous across the whole book. A retired key is never
/// reused, which is why taken keys are read from the corpus rather than counted.
fn allocate(corpus_path: &Path, pending: &corpus::Corpus) -> Result<String, String> {
    let root = corpus_path
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .unwrap_or(Path::new("."));

    let mut taken: Vec<String> = check::hexes_in_book(root)?;
    taken.extend(check::retired_hexes(root)?);
    let collect = |file: &corpus::Corpus, taken: &mut Vec<String>| {
        for entry in &file.entries {
            for quote in &entry.quotes {
                taken.push(hex_of(&quote.key));
            }
        }
        for derived in &file.derived {
            taken.push(hex_of(&derived.key));
        }
    };
    for file in corpus::load_all(root)?.values() {
        collect(file, &mut taken);
    }
    collect(pending, &mut taken);

    let mut seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E3779B97F4A7C15);

    for _ in 0..10_000 {
        // SplitMix64: a whole dependency to draw six hex digits would be silly.
        seed = seed.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^= z >> 31;
        let hex = format!("{:06x}", z & 0xFF_FFFF);
        if !taken.contains(&hex) {
            return Ok(hex);
        }
    }
    Err("could not find an unused key".into())
}

fn hex_of(key: &str) -> String {
    key.rsplit('-').next().unwrap_or_default().to_string()
}

// -------------------------------------------------------------------- verify

fn verify(flags: &Flags) -> Result<(), String> {
    let corpus_path = PathBuf::from(flags.need("corpus")?);
    let archive_path = flags.need("archive")?;
    let file = corpus::load(&corpus_path)?;
    let entries = &file.entries;
    let records = archive::read(&archive_path)?;

    let mut problems = Vec::new();
    for entry in entries {
        let stamp = entry.time.to_string();
        let found = records.iter().find(|record| {
            let same_time = record
                .time
                .parse::<toml::value::Datetime>()
                .map(|t| t.to_string() == stamp)
                .unwrap_or(false);
            same_time && record.question == entry.question
        });
        let Some(record) = found else {
            problems.push(format!("{stamp}: the archive holds no such record"));
            continue;
        };
        if record.text != entry.text || record.options != entry.options {
            problems.push(format!("{stamp}: the entry differs from the archive"));
        }
        for label in &record.chosen {
            if !entry.chosen.contains(label) {
                problems.push(format!("{stamp}: the archive records a choice of {label:?}"));
            }
        }
        for quote in &entry.quotes {
            if let Err(problem) = check::quotation(entry, quote) {
                problems.push(format!("{}: {problem}", quote.key));
            }
        }
    }

    // A derived statement has nothing to reproduce, but the answer that accepted
    // it must be in the archive: an acceptance nobody can find is an assertion.
    for derived in &file.derived {
        let stamp = derived.time.to_string();
        let found = records.iter().find(|record| {
            let same_time = record
                .time
                .parse::<toml::value::Datetime>()
                .map(|t| t.to_string() == stamp)
                .unwrap_or(false);
            same_time && record.question == derived.question
        });
        let Some(record) = found else {
            problems.push(format!(
                "{}: the archive holds no answer at {stamp} accepting it",
                derived.key
            ));
            continue;
        };
        if !derived.chose.is_empty()
            && !record.chosen.contains(&derived.chose)
            && !record.text.contains(&derived.chose)
        {
            problems.push(format!(
                "{}: the archive records no choice of {:?}",
                derived.key, derived.chose
            ));
        }
    }

    if problems.is_empty() {
        println!(
            "corpus: {} entries and {} derived statements reproduce {}",
            entries.len(),
            file.derived.len(),
            archive_path
        );
        return Ok(());
    }
    Err(problems.join("\n  "))
}

// --------------------------------------------------------------------- flags

struct Flags(BTreeMap<String, Vec<String>>);

fn flags(args: &[String]) -> Flags {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut i = 0;
    while i < args.len() {
        if let Some(name) = args[i].strip_prefix("--") {
            let value = args.get(i + 1).filter(|v| !v.starts_with("--"));
            match value {
                Some(value) => {
                    map.entry(name.to_string()).or_default().push(value.clone());
                    i += 2;
                }
                None => {
                    map.entry(name.to_string()).or_default();
                    i += 1;
                }
            }
            continue;
        }
        i += 1;
    }
    Flags(map)
}

impl Flags {
    fn one(&self, name: &str) -> Option<&str> {
        self.0.get(name)?.first().map(String::as_str)
    }
    fn all(&self, name: &str) -> Vec<&str> {
        self.0
            .get(name)
            .map(|values| values.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }
    fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }
    fn need(&self, name: &str) -> Result<String, String> {
        self.one(name)
            .map(str::to_string)
            .ok_or_else(|| format!("--{name} is required\n\n{USAGE}"))
    }
}
