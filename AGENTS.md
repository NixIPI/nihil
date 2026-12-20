<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# AGENTS.md

Rules for any agent working in this repository, assuming no prior context. Read
this file completely before taking any action.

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

## The specification

**This project is specification-first. The book is not documentation of the
code. The code is an implementation of the book.**

The book is in the NixIPI spec, `github.com/nixipi/nixipi-spec`, at
`books/nihil/`, beside the decision corpus every NixIPI book quotes. Writing the
book, quoting a decision and allocating an identifier follow that repository's
`AGENTS.md`, and happen there, never here.

Nihil must be 100% derivable from its book. If you need a fact in order to write
code and that fact is not in the book, **that is a specification gap**. Raise it
with the user. Do not fill it silently, and do not record it only in the code.
A behavior change lands in the NixIPI spec before the commit that implements it
here.

`flake.lock` pins the NixIPI spec. `nix flake check` builds Nihil's book at that
revision, and `nix run` serves it. Move the pin with `nix flake update
nixipi-spec` once the spec change the code needs is pushed. In the dev shell,
`$NIXIPI_SPEC` is the pinned spec, and the data layer the code reads is its
`books/nihil/data/*.json`.

`PLAN.md` carries build order, crate selection and milestones — project
management, expected to go stale. If the plan needs something the specification
does not already imply, that is a specification gap, not a plan entry. The
book's own progress is tracked in the NixIPI spec's `PLAN.md`.

## Commits

**Never commit, push, or open a pull request without an explicit OK from the
user. Never infer permission from context, from a plan, or from a prior OK.**

Writing and editing files is ordinary work. The git operations are gated.

**Never run `git commit` at all — the user runs it.** Commits are signed with a
hardware security key, so a commit you create is unsigned and has to be amended.
The same holds for anything that creates or rewrites a signed object:
`git commit --amend`, `git tag -s`, `git rebase`, `git cherry-pick`, `git merge`.

Instead, propose the commit in full and hand it over:

1. Run `./ci.sh` and confirm what is staged — or will be — is exactly what you
   intend.
2. Give the **subject** and **body** in one fenced block the user can copy
   verbatim, trailer included.

A proposal is not permission. The user decides whether and when to run it.

"Specification changes land before code, in their own commit" is an **ordering**
rule. It is not authority to create either commit.

### Subject format

```
scope[(sub[, sub]...)][, scope...][!]: imperative lowercase summary
```

- Valid scopes are listed in the book's commit-scope table,
  `books/nihil/data/scopes.kdl` in the NixIPI spec; CI lints against the pinned
  revision's JSON copy.
- Code takes the scope of the area it implements: `isolation(cgroups)`.
- The documents at the repository root are `docs` with a sub-scope of their own:
  `docs(agents)`, `docs(contributing)`, `docs(plan)`, `docs(readme)`,
  `docs(security)` and `docs(changelog)`.
- `all` is for a commit that touches the whole repository.
- One scope may carry several sub-scopes, in one pair of parentheses, and a
  scope appears at most once in each form: `docs(agents, contributing)`, never
  `docs(agents), docs(contributing)`. CI checks the scope; the sub-scope is
  convention.
- `!` immediately before the colon marks a breaking change. The book's Changelog
  remains the authoritative record of what broke and why.
- Imperative mood, lowercase, no trailing period.

Examples:

```
flake: update inputs
git: add .artifacts to .gitignore
docs(agents, contributing): scope the root documents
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

6. `reuse lint` checks the whole tree. `REUSE.toml` annotates the files without
   a header, and `LICENSES/AGPL-3.0-or-later.txt` links to `LICENSE`.

7. Before committing, scan all staged source files for the SPDX identifier. Flag
   any file missing it and stop — do not proceed with the commit.

## Hosting

`github.com/nixipi/nihil` is canonical. Every hosting step is outward-facing and
is confirmed with the user first.
