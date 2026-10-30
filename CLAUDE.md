<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# CLAUDE.md

Rules for any Claude working in this repository, assuming no prior context.
Read this file completely before taking any action.

## What Nihil is

A tiling Wayland compositor in which the compositor *is* the policy enforcement
point. Isolation is the ground state, not a layer on top of it: a subject's
namespace starts empty and contains only what policy declared into it.

`ENOENT`, not `EACCES`. The file is not denied; it does not exist.

## Before you change anything

**A session that starts without context reads first and changes nothing.** Read
this file, `PLAN.md`, and the parts of the book the work touches. Then tell the
user what you understand and what the specification does not answer, and wait
for an explicit OK. This applies to files as much as to git: until that OK, the
working tree is not yours to edit.

If reading that much is disproportionate to the change, the change is too small
for an expensive model — run it on a cheap one instead. That is the point of the
rule rather than a side effect of it: nobody does meaningful work on Nihil with
a small model, so a session that started on a one-line fix cannot drift into
building something real without having read the specification first.

## The documentation model

**This project is specification-first. The book in `docs/` is not documentation
of the code. The code is an implementation of the book.**

Nihil must be 100% derivable from `docs/`. If you need a fact in order to write
code and that fact is not in the book, **that is a specification gap**. Raise it
with the user. Do not fill it silently, and do not record it only in the code.

`PLAN.md` carries build order, crate selection and milestones — project
management, expected to go stale. If the plan needs something the specification
does not already imply, that is a specification gap, not a plan entry.

### Hard rules

1. **Never invent a requirement.** Every normative statement in the book derives
   from a recorded human decision. If no decision exists, ask for one.

2. **Never write a requirement without provenance.** Every requirement block
   carries a provenance marker and, where one exists, a quote cited from the
   decision corpus by key. See *The decision corpus* below.

3. **Never give AI content a `Q-` key.** A `Q-` is the user's own words. The
   text of an option they chose is the assistant's and carries `O-`. Material
   the user *sent* is not automatically material the user *wrote* — a pasted summary, a brief carried from another
   session, a document generated elsewhere. None of it may be given a `Q-` key,
   whatever message it arrived in. Where the book needs a fact that exists only
   in such material, put the fact to the user as a statement and record their
   acceptance as a **Derived** entry.

4. **A confidence note needs a record.** *confirmed* means the user answered and
   agreed, and the answer is named in the corpus entry. The statement recorded
   is **the text the user actually read**, not a better version written
   afterwards — a derived entry whose statement was revised after the fact
   claims agreement to words nobody saw, which the tooling cannot detect and
   only care prevents. Where nothing was
   answered, the confidence is *unopposed* at best — and where the user has not
   met the statement at all, it is not Derived, it is a question you have not
   asked yet. The `derive` command enforces this by refusing a statement with no
   accepting record; the rule is here so nobody writes one believing it true.

   **A recorded statement is never edited, even when part of it is later shown
   false.** Cut the false part instead: `nihil-corpus cut` records an excerpt of
   the statement with that part marked `[...]`, checked against the statement the
   way a quotation's excerpt is, and the Derived index shows the excerpt with a
   note that the cut is a correction. The statement stays as the author read it.
   The same command cuts a quotation whose shown text has gone false or stale,
   checked against its entry; the entry's words are never touched.

5. **The latest statement governs.** Where a decision was restated later, write
   the book from the later statement. Positions get revised and names get
   settled after the thing they name was first described; an early framing is
   not evidence against a clearer one an hour on.

6. **Never present derived content as stated.** Three classes, always distinct:

   - **Stated** — the user's own words, quoted verbatim. Square brackets are for
     editorial clarification only and must not change meaning.
   - **Selected** — the user chose among options the assistant authored. Quote
     the option text and attribute it as *selected*, never as stated.
   - **Derived** — inferred by the assistant and accepted. Note whether it was
     explicitly confirmed or accepted without objection.

   Misattributing **Selected** or **Derived** as **Stated** is the most serious
   error possible in this repository. The provenance system exists precisely
   because an AI wrote the prose; falsifying it destroys the reason for the
   format.

7. **Quotes are corrected for mechanics and for nothing else.** Source material
   is written quickly; a permanent record should not make its author look
   careless for that. This is the Hansard rule — correct grammar, never meaning.

   | Silent | Marked | Never |
   |---|---|---|
   | Subject–verb agreement | Inserted words — `[create a]` | Rewriting sentence structure |
   | Typos, transpositions | Elision — `[...]` | Substituting a "better" word |
   | Articles clearly intended | Pronouns with an offscreen referent — `[the keeper]` | Smoothing voice or register |
   | Sentence capitalisation, terminal punctuation | | Reordering clauses, merging statements |

   Informality survives: contractions, arrows, ampersands, sentence fragments,
   deliberate split infinitives, the author's spelling and the author's
   terminology all stay exactly as written. **Terminology is meaning, not
   mechanics** — never normalise a quote's vocabulary to a term the book settled
   on later.

   **Typography is voice.** Dash style and spacing, straight versus typographic
   quotes, arrow notation, capitalisation of terms — none of it is corrected.
   An author who writes tight em-dashes—like this—is quoted that way, and a
   quote is never reflowed to match the surrounding prose. Punctuation
   normalisation was considered and rejected; the only punctuation that changes
   is punctuation that is *wrong*, such as a semicolon joining a dependent
   phrase.

   Note that a **Selected** quote is the assistant's own option text, so its
   typography is authentic as written. Only **Stated** quotes carry the author's
   typography, and only those are at risk from this mistake.

   **The test is not "is this better writing?"** — that always answers yes, and
   answering it repeatedly is how an assistant sands someone's voice into its
   own house style one defensible edit at a time. The test is **"would the
   author recognise this as their own sentence?"** If there is any doubt, leave
   it alone.

   Where a mechanical fix would change what was decided — a missing "not", or
   "should" where "shall" was plainly meant — **quote it as-is** and let the
   derived requirement carry the meaning. The gap between the two is then
   visible rather than papered over, which is what the two-layer format is for.

8. **Never hand-write a table that exists in `docs/data/`.** Those TOML files are
   the single source of truth for every enumeration. The book renders them and
   the NixOS module reads the same files. Insert `{{#data <name>}}` instead.

9. **Requirement IDs are `N-<area>-<6 hex>`.** The hex is the identity: allocate
   it randomly and check it for uniqueness across the whole book. The area label
   is mutable and decorative — tooling matches on the hex alone. A retired hex is
   never reused: retired identifiers are listed in `docs/data/retired.toml`, and
   the lint and `nihil-corpus` refuse any hex on that list.

   **A commitment is `C-<6 hex>`**, with no area label: a promise the project
   makes to somebody outside it rather than something an implementer builds. The
   prefix carries the classification.

   **An option the user chose is `O-<6 hex>`.** Its words are the assistant's,
   so it never carries a `Q-`. Where a typed answer picks an option and explains
   the choice, extract both: the option as `O-`, the reasoning as `Q-`.

   **A derived statement is `D-<6 hex>`**, recorded in the corpus rather than
   defined in a chapter, and cited the way a quotation is.

   **All five prefixes — `N-`, `C-`, and the corpus's `Q-`, `O-` and `D-` —
   draw from one pool**, so matching on six digits alone stays unambiguous
   everywhere.

   Method chapters carry no identifiers: they describe how the book is written,
   not what Nihil does. Commitments are the exception and live in the disclosure
   chapter.

10. **Every page carries the footer notice**, applied by the theme:
   `Documentation assisted by AI—fact-check from the quotes and the code.
   · © Jaxxen & Nihil Contributors · AGPLv3`. Do not remove or override it.

11. **Superseded requirements leave their chapter.** They move to the Changelog
   chapter carrying their ID, their original text, what replaced them, and the
   provenance of the decision that changed them.

   **Until Nihil first runs, this rule is suspended.** A replaced requirement is
   removed from its chapter rather than superseded, its identifier is listed in
   `docs/data/retired.toml`, and the Changelog stays empty. The same holds for
   commitments: a replaced commitment is removed and retired, and a fixed flaw's
   Changelog entry waits until Nihil runs too. Supersession through the
   Changelog begins once Nihil runs.

## The decision corpus

**Never write a quote into a chapter.** Quotes live in `docs/corpus/`, one TOML
file per conversation — `root.toml` is the root design conversation — and the
book cites one by key:

```
{{#quote Q-4e1a9b}}
```

A data file cites one the same way, with `key = "Q-4e1a9b"` in its
`[provenance]` block. **Derived** provenance quotes nothing, so it stays in the
data file as `class` and `confidence`.

The corpus holds **exactly what the book cites**: every key the book names has an
entry, and every entry is cited by something. `nihil-corpus check` proves both
directions, reads nothing but the repository, and runs in CI.

### Extracting

Entries arrive with the part that cites them, in the same commit, and are
extracted rather than typed:

```
nihil-corpus find --archive <conversation.jsonl> --grep "<phrase>"
nihil-corpus add  --corpus docs/corpus/root.toml --archive <conversation.jsonl> \
    --time <timestamp> --question "<the question answered>" \
    --class Stated --excerpt <file> [--fixes <file>] [--chose "<label>"]
```

The archive is a conversation export. It lives outside the repository, is never
committed, and holds far more than the author's words. **Ask the user for its
path. Never guess it, and never read anything else outside the repository.**

An entry is one message or one answer, kept whole, holding only the author's
words and the questions and options they answered. A quotation is one use of an
entry: the excerpt as the page shows it, its class, its confidence and its key.
One entry can carry several quotations, and a typed answer that picked an option
backs a Stated quote of the author's words and a Selected quote of the option.

### Excerpt rules

All of these are checked mechanically, and `add` refuses an excerpt that breaks
them:

- **Every cut is marked `[...]`** — including one at the start or the end.
- **A silent grammar fix is recorded** as a `[[entry.fix]]`. Its `from` must
  appear exactly once in the entry, so a fix names one place.
- **A bracket that replaces words is a fix too** — `[services.desktopManager]`
  for `programs`. A bracket that only adds words, such as `[create a]`, covers
  nothing and needs no fix.
- **`(Recommended)` is not text.** The extractor lifts it into
  `recommended = true`, so it is never quoted and never needs a mark. A tag
  carrying words of its own — `(Recommended for v1)` — is reasoning: it stays in
  the option's text and is quoted or cut like anything else.
- **Stated comes from the author's own words; Selected from an option they
  chose.** Where a typed answer picked an option by number, `--chose` records
  which option that was.
- **Keys are `Q-<6 hex>`**, from the same pool as requirement identifiers, so
  matching on the hex alone stays unambiguous. Never reuse a retired key.

A quote from a decision with no corpus entry must name its source in its
attribution line, or the build fails.

**A derived statement is recorded with `nihil-corpus derive`**, against the
answer that accepted it:

```
nihil-corpus derive --corpus docs/corpus/<file>.toml --archive <conversation.jsonl> \
    --time <timestamp> --question "<the question answered>" \
    --chose "<the option that accepted it>" --statement <file>
```

It records the statement as the user read it, so `verify` can prove the
acceptance happened rather than taking the assistant's word for it.

`nihil-corpus verify --corpus <file> --archive <file>` rebuilds every entry from
its archive and compares. Run it whenever an archive is at hand; CI cannot.

**A book that builds is not a book whose quotes were checked.** The preprocessor
renders what the corpus says and stops only at a key nothing defines, so a quote
that no longer matches its entry builds cleanly. `./ci.sh` runs every job the
pipeline defines, this check included; run it before proposing any commit.

## Commits

**Never commit, push, or open a merge request without an explicit OK from the
user. Never infer permission from context, from a plan, or from a prior OK.**

Writing and editing files is ordinary work. The git operations are gated.

**Never run `git commit` at all — the user runs it.** Commits are signed with a
hardware security key, so a commit you create is unsigned and has to be amended.
The same holds for anything that creates or rewrites a signed object:
`git commit --amend`, `git tag -s`, `git rebase`, `git cherry-pick`, `git merge`.

Instead, propose the commit in full and hand it over:

1. Run the lints and confirm what is staged — or will be — is exactly what you
   intend.
2. Give the **subject** and **body** in one fenced block the user can copy
   verbatim, trailer included.
3. Where a multi-line message risks shell quoting, also write it to a file in
   the scratchpad and give the `git commit -F <file>` command.

A proposal is not permission. The user decides whether and when to run it.

"Specification changes land before code, in their own commit" is an **ordering**
rule. It is not authority to create either commit.

### Subject format

```
scope[(sub[, sub]...)][, scope...][!]: imperative lowercase summary
```

- Valid scopes are listed in `docs/data/scopes.toml`; CI lints against it.
- Specification changes use `docs(<area>)`. Bare `docs` is the book's machinery
  — theme, preprocessor, `SUMMARY.md`, the Method chapter.
- The documents at the repository root have sub-scopes of their own:
  `docs(claude)`, `docs(contributing)`, `docs(plan)`, `docs(readme)` and
  `docs(security)`. A change to the rules is not a change to the book.
- One scope may carry several sub-scopes, in one pair of parentheses, and a
  scope appears at most once in each form: `docs(claude, contributing)`, never
  `docs(claude), docs(contributing)`. CI checks the scope; the sub-scope is
  convention.
- `!` immediately before the colon marks a breaking change. The Changelog
  chapter remains the authoritative record of what broke and why.
- Imperative mood, lowercase, no trailing period.

Examples:

```
flake: update inputs
git: add .artifacts to .gitignore
docs(isolation): require CLONE_NEWIPC for every subject
docs(claude, contributing): scope the root documents
isolation(cgroups): adjust default memory limit
compositor, renderer, shell: enhance HDR functionality
config!: rename configuredBy values
```

### Attribution

AI-assisted commits end with exactly one trailer:

```
Co-authored-by: Claude <noreply@anthropic.com>
```

No session links, no chat URLs, no other trailers. The repository is
self-contained by design; the quotes in the book and the code are the sources of
truth, and a link that rots is worse than no link.

## License enforcement

Before creating any source file and before staging or committing:

1. Every source file must begin with an SPDX block using the correct syntax for
   the language:

   `.rs` and `.nix`:

   ```
   /* SPDX-License-Identifier: AGPL-3.0-or-later
    * Copyright (C) 2026 Jaxxen
    */
   ```

   `.sh`:

   ```
   # SPDX-License-Identifier: AGPL-3.0-or-later
   # Copyright (C) 2026 Jaxxen
   ```

   `.md`:

   ```
   <!-- SPDX-License-Identifier: AGPL-3.0-or-later
     -- Copyright (C) 2026 Jaxxen
     -->
   ```

   All other file types: use the appropriate multi-line comment syntax for the
   language. Fall back to repeated single-line comments only if the language has
   no multi-line comment form.

2. If the file has a shebang, the SPDX block goes on lines 2–4, not line 1.

3. `Cargo.toml` packages must include `license = "AGPL-3.0-or-later"` under
   `[package]`. No file header.

4. `README.md` is exempt from the header. It gets a `## License` section at the
   bottom pointing to `LICENSE`.

5. The `LICENSE` file itself is exempt.

6. Before committing, scan all staged source files for the SPDX identifier. Flag
   any file missing it and stop — do not proceed with the commit.
