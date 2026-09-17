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

> I'm inverting how documentation will work. Not "plan -> build & document along
> the way", but "[create a] comprehensive document specifying everything about
> Nihil -> build Nihil off of what the docs say it is". The primary distinction
> is to not document the code, but to code the document.
>
> — Stated · confirmed

**This is a specification, not *traditional* documentation.** The code is an
implementation of the book rather than the book being a description of the code,
and a behaviour change lands here first — in its own commit — before anything
implements it.

> Nihil itself should be 100% derivable from the documentation.
>
> — Stated · confirmed

That is a testable claim rather than an aspiration. The test: could a competent
implementer who has never seen the conversations behind this book build a
conformant Nihil from these pages alone? Anything Nihil does that is *not*
derivable from the specification is a gap in the specification, not a detail
left to the implementation.

## Provenance

> Human quotes will be documented; RFC 2119 statements will be derived from said
> quotes and resolutions in a conversation and be documented alongside.
>
> — Stated · confirmed

Every requirement carries an identifier and a marker recording where its
decision came from. The prose is AI-written; the decisions are not, and the
markers exist so a reader can tell which is which.

{{#data provenance-classes}}

Requirement identifiers are `N-<area>-<6 hex>`. The hex is the identity —
allocated randomly, unique across the whole book, never reused. The area label
is mutable and decorative, so tooling matches on the hex alone and a requirement
that moves between chapters keeps its identity.

> What about a toggle that the reader can select, with quotes showing by default
> and a button that switches the docs to appendix-quoting mode where linked
> quotes are in superscript [X]?
>
> — Stated · confirmed

The switch in the menu bar does exactly that. Inline is the default, because
unavoidable provenance is the point of the format; reference mode exists for
reading the specification as prose, and your choice is remembered.

## Honesty

> I think honesty is important here and we should have a page at the end that
> explains how this format of documentation is working; and in small, fine text
> at the bottom of each page we should have a notice of "Documentation assisted
> by AI—fact-check from the quotes and the code."
>
> — Stated · confirmed

That page is [Method](method/index.md). The notice is at the foot of this one
and every other, and it means what it says: **the quotes and the code are the
sources of truth.** Where the prose around a quote disagrees with the quote, the
prose is wrong.

## Status

Pre-implementation. The specification is written part by part; every chapter not
yet written says so plainly and carries no requirements.
