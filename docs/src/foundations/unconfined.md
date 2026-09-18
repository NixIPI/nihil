<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Unconfined subjects

Every other chapter in this part describes what a subject is given. This one
describes giving a subject everything.

A model with no way out is a model people work around rather than with: a
terminal that cannot see the process table is a terminal replaced by one running
outside Nihil, where no policy reaches it at all. The escape is therefore part
of the specification rather than a gap in it — declared, visible, and narrow
enough that taking one thing does not take the rest.

## Declared one axis at a time

{{#quote O-7ddce4}}

**N-model-211298** — Isolation is escaped one axis at a time. Nihil defines no
single option that opts a subject out of isolation as a whole, and no axis
implies another.

**N-model-4b714a** — The axes are `unconfined.filesystem`,
`unconfined.processTable` and `unconfined.network`. Each is declared per subject
and defaults to absent.

{{#data unconfined-axes}}

The name is the [threat model](threat-model.md)'s own word, which is the point
of it: a subject holding an axis is unconfined in exactly that respect and
confined in every other. The sub-keys name what the subject gets rather than
which namespace was skipped, so the line says what it does without knowing how
Nihil does it.

## What an axis does not do

{{#quote O-29c18d}}

**N-model-414292** — An unconfined axis waives kernel isolation only. It grants
no Wayland capability: screen capture, clipboard reading, foreign-toplevel
listing and input injection remain separately declared capabilities.

The compositor boundary is Nihil's own, and it is the one boundary that holds
whatever policy says about namespaces. A shell with every axis set still cannot
read your clipboard without the capability that grants it.

## `processTable` is not a narrow axis

{{#quote Q-1860a5}}

The grant runs one way. A subject holding `unconfined.processTable` can see and
read the others; the others gain nothing and cannot see it. That is worth saying
plainly, because the axis is usually taken for something as ordinary as `top`.

{{#quote O-99cef0}}

**N-model-e5ab85** — `unconfined.processTable` transitively grants read access
to every other subject's files, through `/proc/<pid>/root`. Every surface that
names the axis states this.

Closing it would need each subject's user namespace to be owned by a UID the
session user does not control, which is a privileged component:

{{#quote Q-2b8c31}}

**N-model-29870a** — Nihil ships no setuid helper and no privileged daemon.
Where a boundary cannot be closed without one, the boundary is documented rather
than closed.

## How an unconfined subject is surfaced

{{#quote Q-1a9181}}

**N-model-35aa50** — A subject holding any unconfined axis carries a marker on
its window and on its bar icon. The bar shows an icon for every running subject
regardless of whether it has a window, so a headless unconfined subject is
visible too.

**N-model-1623b7** — `nihilctl explain` and the session log name every
unconfined axis a subject holds.

{{#quote Q-4035ab}}

{{#quote Q-d61cf5}}

**N-model-b0f6fa** — No build warning and no session notification is emitted for
an unconfined axis. The declaration in the configuration is the developer-facing
signal, and the marker is the user-facing one.

This is the general rule rather than an exception made for this chapter: a build
message names a condition of the host that Nihil cannot enforce and nobody
chose, never a line of policy somebody wrote deliberately.

This is a deliberate rejection of the obvious guardrail. A warning that fires on
nearly every desktop — almost everyone declares an unconfined terminal — is a
warning nobody reads, and it arrives in a Nix build already full of output that
has nothing to do with Nihil. What survives is the line of configuration itself:
it is read once, by the person who writes it, and it says what it does.
