<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Contributing

## Read this first: the specification is the source

Nihil is **specification-first**. The book in [`docs/`](docs/) is not
documentation of the code — the code is an implementation of the book. Anything
Nihil does should be derivable from the specification, and anything that is not
is a gap in the specification rather than a detail left to the implementation.

This has one practical consequence that shapes every contribution:

> **A behaviour change lands as a specification amendment first, in its own
> commit, before the code that implements it.**

If you need a fact in order to write code and it is not in the book, do not
decide it in the code. Raise it, get it into the specification, then implement
it. `PLAN.md` carries build order and crate selection — project management,
expected to go stale — and anything the plan needs that the specification does
not already imply is a specification gap.

## Provenance

Every normative requirement in the book carries an identifier and a **provenance
marker** recording where the decision came from. The prose is AI-assisted; the
decisions are not, and the markers exist so a reader can tell which is which.

| Class | Meaning |
|---|---|
| **Stated** | The author's own words, quoted verbatim. Square brackets clarify without changing meaning. |
| **Selected** | The author chose among options someone else wrote. The option text is quoted and attributed as *selected*. |
| **Derived** | Inferred and then accepted. A confidence note records whether it was confirmed explicitly or accepted without objection. |

**Do not write a requirement without provenance, and never present a Selected or
Derived requirement as Stated.** That misattribution is the most serious error
possible in this repository — the whole format exists to make the difference
legible, and falsifying it destroys the reason for having it.

**A confidence note needs a record.** *Confirmed* means the author was asked and
agreed, and the corpus entry names that answer; *unopposed* means they were told
and did not object. Neither is written on an impression, and every enumeration
in the data layer names a key for the same reason.

**AI content never carries a `Q-` key.** That mark means a person wrote these
words, so an option's text — the assistant's prose, chosen over its neighbours —
carries `O-` instead. Material an author *sent* is not automatically material
they *wrote*: a pasted summary or a brief carried over from elsewhere
gets no key, whatever message it arrived in. Where the book needs a fact that
exists only there, the fact is put to the author and their acceptance recorded
as Derived. And where a decision was restated later, the later statement
governs.

### Quoting

Quotes are corrected **for mechanics and for nothing else** — the Hansard rule:
correct grammar, never meaning. Subject–verb agreement, typos and sentence
punctuation are fixed silently. Inserted words and elisions are marked with
`[ ]` and `[...]`. Sentence structure, word choice, register, clause order and
the author's own terminology are never touched, because terminology is meaning
rather than mechanics.

The test is not *"is this better writing?"* — that always answers yes, and
answering it repeatedly is how one voice becomes another. The test is **"would
the author recognise this as their own sentence?"** If there is doubt, leave it.

Where a mechanical fix would change what was decided, quote it as-is and let the
derived requirement carry the meaning. The gap between the two should be
visible.

Requirement identifiers are `N-<area>-<6 hex>`. The hex is the identity:
allocated randomly, unique across the whole book, never reused. The area label
is mutable and decorative, so tooling matches on the hex alone.

Four other prefixes share that pool. `O-<6 hex>` is the text of an **option**
the author chose: their decision, the assistant's words, which is why it is
never a `Q-`. `C-<6 hex>` is a **commitment** — a
promise the project makes to somebody outside it, such as a vulnerability
reporter, rather than something an implementer builds. `D-<6 hex>` is a
**derived statement**, recorded in the corpus against the answer that accepted
it. `Q-<6 hex>` is the author's own words. One pool means matching on six digits alone is
unambiguous anywhere in the repository.

## The decision corpus

Quotes are not written into chapters. Each one is an excerpt of a decision
recorded in [`docs/corpus/`](docs/corpus/), one TOML file per conversation, and
the book cites it by key — `{{#quote Q-4e1a9b}}` in a chapter, or
`key = "Q-4e1a9b"` in a data file's `[provenance]`. Derived provenance quotes
nothing and carries its class and confidence directly.

The corpus holds exactly what the book cites, and `nihil-corpus check` proves it
both ways: no key without an entry, no entry without a citation. It also checks
each excerpt against the entry it came from — through the silent fixes the entry
records, with every cut marked `[...]`, including at the start or the end.

The conversations themselves are never committed. They hold tool output, file
contents and a great deal that nobody decided, so what ships is the corpus
extracted from them. `nihil-corpus verify` re-reads an archive and compares, for
whoever holds one; the check in CI needs no archive at all.

A quote from a decision that has no corpus entry must name its source in its
attribution, or the build fails. A statement nobody said — inferred and then
accepted — is recorded with `nihil-corpus derive` and cited the same way.

## The data layer

`docs/data/*.toml` is the single source of truth for every enumeration —
capabilities, device classes, portals, limits, prerequisites and the rest. The
book renders them and the NixOS module reads the same files.

**Never hand-write a table that exists in the data layer.** Write
`{{#data <name>}}` and let the preprocessor render it.

## Building

```
nix run .#docs         # serve with live reload on localhost:3000
nix build .#book       # the same build CI runs
nix develop            # mdbook, cargo, formatters, lints
./ci.sh                # every job the pipeline defines, deploying aside
./scripts/lint-all.sh  # the lints on their own
```

mdBook warnings fail the build. An unclosed tag that swallows a table cell is
silent corruption in a document the code is built from.

**A book that builds is not a book whose quotes were checked.** The preprocessor
renders what the corpus says and stops only at a key nothing defines; whether an
excerpt still matches the decision behind it is `nihil-corpus check`, which
`./ci.sh` and CI both run.

## Commits

```
scope[(sub[, sub]...)][, scope...][!]: imperative lowercase summary
```

Every scope must appear in [`docs/data/scopes.toml`](docs/data/scopes.toml); CI
lints against it. Specification changes use `docs(<area>)` — bare `docs` is the
book's own machinery, and the documents at the repository root have sub-scopes
of their own, such as `docs(contributing)`. Several sub-scopes go in one pair of
parentheses, and a scope appears at most once in each form. `!` before the colon marks a breaking change, with the
Changelog chapter as the authoritative record of what broke and why.

```
flake: update inputs
docs(isolation): require CLONE_NEWIPC for every subject
docs(claude, contributing): scope the root documents
compositor, renderer, shell: enhance HDR functionality
config!: rename configuredBy values
```

No merge-request description template. Let the code and CI do the talking; say
what you want to say.

AI-assisted commits carry exactly one trailer and no session links:

```
Co-authored-by: Claude <noreply@anthropic.com>
```

## Licensing

AGPL-3.0-or-later. Every source file carries an SPDX identifier; `README.md`,
`LICENSE` and Cargo manifests are exempt. CI enforces this.

## Working with an AI assistant

[`CLAUDE.md`](CLAUDE.md) carries the rules a coding assistant must follow in this
repository, including the provenance discipline above and a hard rule that
committing, pushing and opening merge requests always require explicit human
approval and are never inferred.
