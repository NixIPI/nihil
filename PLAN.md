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
book are completed. The book's own progress, and what each part not yet written
owes, are tracked in the NixIPI spec's `PLAN.md`.

- [x] The book moved to the NixIPI spec, at `books/nihil/`, with its corpus and
      data layer in KDL; Nihil's own book tools gave way to Acta. This
      repository pins the spec, builds the book from it and lints commit scopes
      against its table.

## External setup

Not carried by this repository:

- **GitHub mirror** — `nixipi/nihil` on GitLab is primary; GitHub will be a
  mirror for visibility only, and does not exist yet.
- **Publishing the book** is the NixIPI spec's now. Nihil's book is to be
  deployed at `nihil.nixipi.dev`, which is not set up yet.

## Subject identity is a derivation

The policy compiler owes this to the build order. Part I settles that a
subject's identity is a store path of its own: the compiler emits one derivation
per declared subject, whose content is that subject's compiled policy and whose
closure is therefore exactly what its namespace is built from. Two consequences
for build order — the compiler cannot be specified without it, and the lock
file's per-subject entries are these paths. A store path is program identity,
not subject identity, and several subjects may declare one program.

**Nihil depends on Nix, not NixOS.** Subject identity is a store path on every
platform Nihil runs on. What varies by platform is who writes the configuration,
which is Part II's concern.

**The policy compiler is a Nix flake, driven by a shipped `nihil-policy`
command.** The flake carries the tier merge and every assertion in
`lib.evalModules` modules, and the NixOS module imports the same modules. For
build order this makes the compiler a Nix codebase, with the command a thin
wrapper around it.
