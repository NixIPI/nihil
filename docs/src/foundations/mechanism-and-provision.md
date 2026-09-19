<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Mechanism and provision

Two words divide everything Nihil gives a subject, and the division is the one
the rest of the book is organised around.

{{#quote O-991048}}

**N-model-8d33df** — Mechanism is what Nihil constructs so that a subject can
exist at all: its keeper, its namespaces and its cgroup. Mechanism is not
declarable, and policy cannot remove it.

**N-model-fff9ed** — Provision is everything mounted, connected or exposed into
a subject. Provision is entirely declarable, down to and including the runtime
closure.

The line between them is not a judgement about importance. It is the line
between what a subject *is* and what a subject *has*. A subject with no
provision at all is still a subject: it has a keeper, a set of namespaces and a
cgroup, and it can be started, listed, frozen and torn down. It simply has
nothing inside it, which is the ground state the [Thesis](thesis.md) describes
rather than a broken configuration.

Neither word implies a minimum. There is no floor beneath which provision cannot
go, and [`zero`](../policy/zero.md) reaches all the way down — a subject may be
declared with no closure, no display and no filesystem beyond what mechanism
itself requires. Naming the two halves this way is what keeps that possible to
say: a term implying an unremovable baseline would have made the most locked-down
configuration Nihil supports unspeakable in its own vocabulary.

The split also settles where a question belongs. If the answer is "Nihil builds
it because a subject cannot exist otherwise", it is mechanism and it is
specified in [Isolation](../isolation/index.md). If the answer is "because
somebody declared it", it is provision and it is specified in
[Provision](../provision/index.md).
