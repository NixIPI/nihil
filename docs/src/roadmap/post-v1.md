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
