<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Post-v1

*Being written part by part.* This chapter records what has been deliberately
deferred past v1 rather than declined. Entries arrive as the decisions that
defer them are taken, so its absence of an item is not evidence that the item
was rejected — see [Non-goals](non-goals.md) for what was.

## Virtualized subjects

{{#quote Q-3809da}}

A subject is already a unit with a declared world, a lifetime and a keeper that
constructs it. Backing that unit with a virtual machine instead of a namespace
changes what enforces the boundary without changing what declares it, which is
why it fits the model rather than contending with it — and it answers the one
threat the [threat model](../foundations/threat-model.md) puts out of scope by
construction, since a shared kernel is no longer shared.

Headless operation follows from the same seam. Nothing in the model requires a
subject to have a display, and a Nihil with none becomes a way of running
declared, isolated workloads rather than a desktop.

Neither is in v1.

## Content-addressed subject artifacts

{{#quote Q-c6f26b}}

A subject's artifact is built with an ordinary builder, so its store path
depends on how it was built as well as on what it contains, and a compiler
update can move every subject without changing any of them — the cost
[The policy compiler](../configuration/compiler.md#the-subject-artifact) states
and the generation model absorbs. A content-addressed derivation's path depends
on its output alone, which would make a subject's identity exactly a statement
of what it is made of.

The condition is maturity in practice rather than a label. Flakes and
`nix-command` are still called experimental and are settled everywhere; content
addressing is called the same thing and still has correctness bugs open on its
path to stabilisation. When it is as settled as the two it is measured against,
it replaces the builder without changing anything a subject declares.

Not in v1.
