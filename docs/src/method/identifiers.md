<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Requirement identifiers

The book spends identifiers on five kinds of thing, and all five draw from one
pool of six hexadecimal digits.

This chapter carries no identifiers of its own. Method describes how the book is
written rather than what Nihil does, so there is nothing here for an implementer
to satisfy — the one exception is the commitment, which is normative on the
project and lives in [Security disclosure](security.md).

| Prefix | Names | Defined in | Indexed by |
|---|---|---|---|
| `N-<area>-<hex>` | A requirement a conformant Nihil must satisfy | A chapter | [Nihil requirement index](../reference/requirements.md) |
| `C-<hex>` | A commitment the project makes to someone outside it | A chapter | [Commitment index](../reference/commitments.md) |
| `Q-<hex>` | The author's own words | `docs/corpus/` | [Quote index](../reference/quotes.md) |
| `O-<hex>` | The text of an option they chose | `docs/corpus/` | [Option index](../reference/options.md) |
| `D-<hex>` | A statement inferred and then accepted | `docs/corpus/` | [Derived index](../reference/derived.md) |

## The hex is the identity

{{#quote Q-9f5298}}

**A requirement identifier is `N-<area>-<6 hex>`.** The hex is allocated
randomly, is unique across the whole book, and is never reused once retired. The
area label is mutable and decorative; tooling matches on the hex alone.

Areas are the enumeration in [`areas`](../reference/enumerations.md), and a
requirement that moves between chapters keeps its identity while its label may
be corrected. A reference carrying a stale label is a repair, not a different
requirement — the identifier lint reports it as exactly that.

## Commitments

A requirement is something an implementer builds. A commitment is something the
project promises to somebody who is not building anything — a vulnerability
reporter, for the whole of its use so far. It is still normative, it can still
be superseded, and so it still needs an identity.

{{#quote Q-22e1f5}}

**A commitment identifier is `C-<6 hex>`,** with no area label. The prefix
carries the classification, so a commitment names no part of the system.

{{#quote Q-905854}}

Shaped like a corpus key rather than like a requirement, and for the same
reason: there is one kind of commitment, and `areas` describes parts of Nihil
rather than promises about the project. Commitments live in
[Security disclosure](security.md), and one that changes is retired or
superseded exactly as a requirement is — [Retirement](#retirement) says which.

## Options

An option's text is the assistant's prose that the author selected over the
alternatives beside it. The choice is theirs and the words are not, so the words
are marked as what they are.

**An option quotation is `O-<6 hex>`**, recorded in the corpus like any other
and rendered on the page as a quotation attributed *Selected*. A typed answer
that both picks an option and explains why produces two entries — the option
under `O-`, the author's reasoning under `Q-` — because they are evidence of
different things.

## Derived statements

Not everything the book asserts was said by anybody. Where the assistant
inferred something and the author accepted it, the provenance class is
**Derived**, and there is nothing to quote — which used to mean there was
nothing to cite either.

{{#quote Q-925711}}

**A derived statement is recorded in the corpus file of the conversation that
accepted it,** as `D-<6 hex>`, carrying the statement as it was put to the
author, its confidence, and the answer that accepted it. A chapter cites it by
key with the derived directive, which renders provenance and no words of its
own.

The record is what makes the class checkable. `nihil-corpus verify` can prove
that the accepting answer exists in the archive; without it, a Derived marker
is an assertion that the author agreed, made by the party claiming agreement.

## One pool

{{#quote O-8c7560}}

**All five prefixes draw from one pool of six hexadecimal digits.** No hex is
spent twice, whatever wears it, and a retired one is never reused.

Matching on six digits therefore stays unambiguous anywhere in the repository —
in the book, in the corpus, in a commit message, in a grep. This is the whole
reason the pool is shared, and it is enforced mechanically rather than by care:
the identifier lint and `nihil-corpus check` both refuse a collision.

## Retirement

{{#quote Q-a0c134}}

**Until Nihil first runs, a replaced requirement is removed rather than
superseded,** and the [Changelog](../changelog/index.md) stays empty. From then
on, a superseded requirement moves to the Changelog carrying its identifier, its
original text, what replaced it and the decision that did.

A specification still being designed is revised faster than a changelog can
usefully record, and an entry describing a requirement nothing was ever built
against is history about nothing. Once Nihil runs, a changed requirement is a
changed behaviour somebody can observe, and recording that is what the
Changelog is for.

{{#quote O-5028e0}}

**Commitments follow the same rule.** A replaced commitment is removed and
retired rather than superseded, and a fixed flaw's Changelog entry waits until
Nihil runs too.

One rule for every identifier is worth more than the exception it forgoes. The
exception would have been easy to argue — a commitment is made to people who
exist whether or not Nihil runs — and it would have meant a Changelog that was
empty for one kind of statement and open for another, with the line between
them to be argued every time. The cost is the one the option names: a reporter
credited before Nihil runs is credited in the advisory and nowhere else.

**A removed identifier is listed, and its hex is never allocated again.**

{{#data retired}}

The option quoted with the table opens *As above*: it extends the option offered
before it, which set out the rule stated at the head of this section — standing
until Nihil first runs, a replaced requirement removed rather than superseded,
and the rule recorded here and in `CLAUDE.md`.

The list is what keeps *never reused* true once the book no longer carries an
identifier. Allocation draws at random from the shared pool, and a hex that
appears nowhere is a hex the next draw may return; listing it keeps it spent.
The identifier lint and `nihil-corpus` both refuse a listed hex, so a later
search for a retired identifier cannot land on something new wearing its
digits.

## The indexes

{{#quote Q-27e5b5}}

**The book carries five indexes:** requirements, commitments, the author's own
words, the options they chose, and the statements nobody said. Each is generated at
build time from the book and the corpus rather than maintained by hand. Quoted
decisions and derived statements are indexed apart, because one is evidence of
what a person said and the other is not.

{{#quote O-db7e35}}

The argument is the data layer's, applied once more. An index is a statement
about the whole book, and a statement about the whole book that is maintained
beside the book is a statement that will eventually be false.
