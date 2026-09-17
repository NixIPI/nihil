<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Build plan

Build order, crate selection and milestones. This document is expected to go
stale; the specification is not.

**If this plan needs something the specification does not already imply, that is
a specification gap.** Record it in the book first.

## Status

Stub. The plan is derived from the specification and fills in as parts of the
book are completed.

## External setup

Not carried by this repository:

- **Cloudflare Pages** — deploys need `CF_PAGES_PROJECT`, `CLOUDFLARE_API_TOKEN`
  and `CLOUDFLARE_ACCOUNT_ID` as GitLab CI variables. The Cloudflare
  configuration itself is to be managed as code in the private `nixipi/dotdev`
  repository rather than through the console.
- **GitHub mirror** — `nixipi/nihil` on GitLab is primary; GitHub is a mirror
  for visibility only.

## Handoff: the corpus session

The book is written from a decision corpus, not from conversation memory.
Compaction paraphrases and drops exact wording, and a paraphrased quote presented
as **Stated** is the worst failure possible here. Everything below must be
resolved by a fresh session reading the conversation export from disk.

**Scope.** The corpus is extracted from the root design conversation only. It is
situational, not standing policy: future contributors are not expected to commit
conversation corpora.

**Corpus format — undecided.** Needs a defined shape before extraction starts,
not invented mid-way. At minimum per entry: verbatim text, class, confidence,
what it settled, and a stable key requirements can reference.

**Lint scope — must change.** "Every quote must appear verbatim in the corpus"
breaks the moment a requirement comes from any other source. The workable rule:
a quote that *claims* corpus backing must match it exactly; a quote without
backing is reported as unverifiable rather than failing the build.

**Known fidelity defects in `docs/data/`**, all in **Selected** quotes, all
needing the export to fix correctly rather than from recall:

- **A hyphen became an em-dash in at least one label.** The `limits` option was
  labelled `Full set - compositor, storage, prompts` with a hyphen-minus; the
  data file has an em-dash. How many other labels were converted is unknown.
- **Counterpoint clauses were elided without `[...]`.** Most options ended with a
  deliberate tradeoff clause, which was dropped unmarked, making each option
  read as one-sided when it was written balanced.
- The invented dash joining each option's label to its description has already
  been removed; label and description are now separate paragraphs.

**Security disclosure chapter.** `method/security.md` must carry the reporting
key, its fingerprint, and the decision behind it. `SECURITY.md` at the root
already carries the key for reporters.

## Specification progress

| Part | Status |
|---|---|
| I — Foundations | not started |
| II — Configuration | not started |
| III — Policy | not started |
| IV — Isolation | not started |
| V — Provision | not started |
| VI — Session services | not started |
| VII — Compositor | not started |
| VIII — Shell | not started |
| IX — Renderer | not started |
| X — Lifecycle | not started |
| XI — Control and diagnostics | not started |
| XII — Reference | not started |
| XIII — Guides | not started |
| XIV — Non-goals and roadmap | not started |
| XV — Changelog | not started |
| XVI — Method | not started |
