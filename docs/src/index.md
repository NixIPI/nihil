<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Nihil

A tiling Wayland compositor in which the compositor *is* the policy enforcement
point. Isolation is not a layer on top of normal behaviour; it is the ground
state. A process's namespace does not start full and get emptied — it starts as
nothing and contains only what was declared into it.

`ENOENT`, not `EACCES`. The file is not denied; it does not exist.

## How to read this book

{{#quote Q-a431ac}}

**This is a specification, not *traditional* documentation.** The code is an
implementation of the book rather than the book being a description of the code,
and a behaviour change lands here first — in its own commit — before anything
implements it.

{{#quote Q-5c7828}}

That is a testable claim rather than an aspiration. The test: could a competent
implementer who has never seen the conversations behind this book build a
conformant Nihil from these pages alone? Anything Nihil does that is *not*
derivable from the specification is a gap in the specification, not a detail
left to the implementation.

## Provenance

{{#quote Q-cb5a0f}}

Every requirement carries an identifier and a marker recording where its
decision came from. The prose is AI-written; the decisions are not, and the
markers exist so a reader can tell which is which.

{{#data provenance-classes}}

Requirement identifiers are `N-<area>-<6 hex>`. The hex is the identity —
allocated randomly, unique across the whole book, never reused. The area label
is mutable and decorative, so tooling matches on the hex alone and a requirement
that moves between chapters keeps its identity.

No quote is written into these pages. Each one is an excerpt of a decision
recorded in the corpus, named by the `Q-` key in its attribution, and checked
against that record by CI rather than by eye.

{{#quote Q-532efb}}

So the corpus and the book cover each other exactly: every key a page cites has
an entry, and every entry is cited by a page. The conversations themselves are
not published — they hold a great deal that nobody decided — but every decision
this book rests on is there in full, kept whole, with the question it answered
and the options it was chosen from beside it.

{{#quote Q-5ee479}}

The switch in the menu bar does exactly that. Inline is the default, because
unavoidable provenance is the point of the format; reference mode exists for
reading the specification as prose, and your choice is remembered.

## Honesty

{{#quote Q-446129}}

That page is [Method](method/index.md). The notice is at the foot of this one
and every other, and it means what it says: **the quotes and the code are the
sources of truth.** Where the prose around a quote disagrees with the quote, the
prose is wrong.

Only decisions are quoted. Everything between the quotes is AI-written and
carries no provenance of its own, deliberately:

{{#quote Q-1c4980}}

## Status

Pre-implementation. The specification is written part by part; every chapter not
yet written says so plainly and carries no requirements.
