<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Contributing

## Read this first: the specification is the source

Nihil is **specification-first**. Its book is not documentation of the code —
the code is an implementation of the book. Anything Nihil does should be
derivable from the specification, and anything that is not is a gap in the
specification rather than a detail left to the implementation.

The book lives in the [NixIPI spec](https://gitlab.com/nixipi/nixipi-spec), at
`books/nihil/`, with the books of the other NixIPI programs and the decision
corpus they all quote. This repository pins a revision of it.

This has one practical consequence that shapes every contribution:

> **A behavior change lands as a specification amendment first, in the NixIPI
> spec, before the code that implements it.**

If you need a fact in order to write code and it is not in the book, do not
decide it in the code. Raise it, get it into the specification, then implement
it. `PLAN.md` carries build order and crate selection — project management,
expected to go stale — and anything the plan needs that the specification does
not already imply is a specification gap.

## Writing the book

Every requirement in the book carries the decision it rests on: the author's own
words, an option they chose, or a statement they confirmed, never confused with
one another. How the book is written, quoted and checked is set out in the
NixIPI spec's `AGENTS.md` and in the book's Method part, and changes to it are
proposed there.

## The data layer

The book's data layer is the single source of truth for every enumeration —
capabilities, device classes, portals, limits, prerequisites and the rest. The
book renders it, and Nihil's NixOS module reads the same tables through the JSON
copies in the pinned spec, `books/nihil/data/*.json`. Never hand-write one of
those tables in code.

## Building

```
nix run                # serve the book at the pinned revision on localhost:3000
nix build .#book       # the same build CI runs
nix develop            # formatters and lints
./ci.sh                # every job the pipeline defines
./scripts/lint-all.sh  # the lints on their own
```

## Commits

```
scope[(sub[, sub]...)][, scope...][!]: imperative lowercase summary
```

Every scope must appear in the book's commit-scope table,
`books/nihil/data/scopes.kdl` in the NixIPI spec; CI lints against it. Code
takes the scope of the area it implements, and the documents at the repository
root are `docs` with a sub-scope of their own, such as `docs(contributing)`.
`all` is for a commit that touches the whole repository. Several sub-scopes go
in one pair of parentheses, and a scope appears at most once in each form. `!`
before the colon marks a breaking change, with the book's Changelog as the
authoritative record of what broke and why.

```
flake: update inputs
docs(agents, contributing): scope the root documents
isolation(cgroups): adjust default memory limit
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

[`AGENTS.md`](AGENTS.md) carries the rules a coding assistant must follow in
this repository, including a hard rule that committing, pushing and opening
merge requests always require explicit human approval and are never inferred.
