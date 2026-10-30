<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Provenance

The prose in this book is AI-written. The decisions are not. Provenance is how a
reader tells which is which, on every page, without taking anyone's word for it.

{{#data provenance-classes}}

Every quotation lives in `docs/corpus/`, one file per conversation, and a chapter
cites it by key rather than carrying the words. A quotation therefore exists in
exactly one place and cannot drift from the decision behind it — the same
argument the data layer makes about enumerations, applied to evidence.

## What may be quoted

A `Q-` key names the author's own words, and nothing else may wear one.

The text of an option they chose is evidence too, and it is kept apart under its
own mark. An option is the assistant's prose: written as one of several
alternatives, argued for and against, and then picked. Filing it beside a
sentence the author typed would put AI writing under the mark that means a
person said this — the same error as quoting a pasted brief, one step subtler.
So an option carries an `O-` key and is indexed separately.

{{#quote Q-c5bd48}}

Where a typed answer picks an option and then explains the choice, that is two
pieces of evidence and two entries: the option under `O-`, and the reasoning the
author typed under `Q-`. Neither stands in for the other.

The rule has one edge that is easy to miss. Material the author *sent* is not
automatically material the author *wrote*: a pasted summary, a document
generated elsewhere, a brief carried over from another session. Those are AI
content arriving in a human's message, and they are not quotable.

{{#quote Q-929676}}

**AI content is never given a `Q-` key.** Where the book needs a fact that exists
only in such material, the fact is put to the author as a statement, and what is
recorded is their acceptance of it — a [derived statement](identifiers.md) with
its confidence, not a quotation of words nobody chose.

This is not a formality. The provenance system exists precisely because an AI
wrote the prose; quoting that prose back as though the author had said it would
destroy the reason for the format while appearing to honour it.

## Confidence is evidence, not tone

A **Derived** statement carries a confidence note, and the note is a claim about
what happened: *confirmed* means the author was asked and agreed, *unopposed*
means they were told and did not object. Neither may be written on the strength
of the assistant's impression.

{{#quote O-dcdddd}}

**A confidence of *confirmed* requires the answer that confirmed it**, named in
the corpus entry, where `nihil-corpus verify` can find it in the archive. This
is why a derived statement is recorded against an accepting answer rather than
written into a chapter: an inference the assistant asserts and then marks as
agreed is not provenance, it is the assistant grading its own work.

Every enumeration in the data layer names a key for the same reason. A table
that asserted **Derived · confirmed** and nothing else claimed the author's
agreement while recording nowhere that it was given.

## The latest statement governs

{{#quote Q-78f441}}

**Where a decision was restated later, the later statement governs.** A
conversation is not a specification: positions are revised, names are settled
after the thing they name has been described, and an early framing is often
superseded by a clearer one an hour later. The book carries what was decided in
the end, and the corpus records the decision that ended it.

Where an earlier quotation is still the right evidence but uses a name the
project settled differently later, the superseded name is bracketed and the
replacement recorded as a fix — the quote keeps its own vocabulary, and the
reader is not taught a name that no longer exists. What is never done is
rewriting the words to match what the book settled on afterwards.

## When a record goes stale

{{#quote Q-e92e90}}

{{#quote O-35494c}}

**A record is never edited, and the book never shows what it no longer stands
behind.** Where part of a cited record was later shown false, or has simply gone
stale, the book shows an excerpt with that part cut and marked `[...]`, and the
record keeps every word.

Both halves are needed, and they pull against each other. A derived statement is
evidence of what the author accepted, and an entry is evidence of what they said
or chose; rewriting either would claim agreement to words nobody saw. Showing it
whole would publish something false under the author's confirmation. The cut
does neither: the corpus still holds the statement as it was read, and the page
shows only the part the book still rests on.

A cut is held to the rule every excerpt is. It must match the record with every
omission marked, so it can remove words and can never change one — the check
that admitted the record is the check that admits the cut. For a derived
statement the index says that the cut is a correction; a quotation's cut looks
like any other, which is the cost the option above names, and the entry is there
for anybody who wants what was taken out.

## What this chapter does not carry

No identifiers. Method describes how the book is written rather than what Nihil
does, so nothing here is addressed to an implementer. Requirements, commitments
and the keys that name decisions are described in
[Requirement identifiers](identifiers.md).
