<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Subjects

A subject is the thing policy is written about, and everything Nihil grants,
refuses or reports is scoped to one. What exactly a subject is therefore has to
be settled before any of it means anything.

## A subject is not a program

{{#quote Q-0cb5b8}}

That decision settles what a grant attaches to, and it is easy to read as saying
that a subject *is* a program. It is not.

{{#quote Q-74d77d}}

**N-model-aed723** — A store path is the identity of a program. It is not the
identity of a subject: a subject holds many programs, and several subjects may
declare the same program.

Even a subject that looks like a single application is a set of programs. Its
closure is hundreds of store paths, it execs several of them, and the
[system provision sets](../provision/system-sets.md) put more beside them —
`/bin/sh`, a font cache, a bus daemon where one was granted. A terminal makes
this obvious; a browser is no different, only less candid about it.

{{#quote Q-7e5172}}

So the same program may back several subjects, deliberately. A general-purpose
terminal, a penetration-testing terminal and a development terminal are three
subjects with one program and three policies, separately launchable and
separately confined. This is a design goal rather than an accident of the
schema, and it is why the identity of a subject is
[a store path of its own](identity.md) rather than the program's.

## What a subject is

{{#derived D-ba8690}}

**N-model-94d6ac** — A subject is a keeper process holding a set of namespaces,
together with the policy record those namespaces were built from.

**N-model-717c0e** — The namespace set is a singleton per subject per session. A
second launch of a subject enters the existing namespaces rather than building
new ones, so two windows of one program are two processes in one namespace.

Two windows of one program sharing a namespace is correct rather than a
compromise: they are the same program with the same grants, and there is no
boundary between them worth constructing. It is also what makes launching cheap.
Namespace construction is several hundred bind mounts for a browser closure, and
it is paid once per subject per session — a relaunch is a `setns`, not a rebuild.

## Nothing below a subject is a subject

{{#quote O-dbd02e}}

**N-model-686143** — A subject gets one namespace set, and every `fork` and
`exec` below it lives there. Nihil provides no mechanism for a subject to place
a child in a different namespace.

{{#derived D-9abc7f}}

The consequence is worth stating in the plainest terms available: **everything
you run inside a subject runs as that subject.** Steam's games have Steam's
grants. A script run in a terminal has the terminal's grants. Nothing acquires
its own confinement by being launched from something confined.

This is why a terminal's declaration is the most consequential line in any Nihil
configuration. A terminal is a general-purpose execution environment, and its
grants are the grants of everything anybody types into it. A permissive terminal
does not weaken one subject; it makes most of the rest of the configuration
decorative.

It also dissolves a problem rather than solving it. Steam and its games already
share one PID namespace under this rule, so pressure-vessel's `--share-pid`
requirement is satisfied by construction and nothing in Nihil has to know what
pressure-vessel is.

## Every subject comes from policy

{{#quote O-4d14d5}}

**N-model-562e5e** — There is no undeclared subject. Every subject comes from
policy, and a control-socket request to spawn a store path with no policy record
is refused.

An earlier design carried an *undeclared* class — a program launched with no
declaration, given a minimal set of grants and a warning. It was removed once
no-sub-spawn was settled, because the two together left it with nothing to
describe: a binary run inside a terminal is the terminal, so the only thing that
could have created an undeclared subject was the control socket asking for one.
Refusing that request is simpler than specifying a second kind of subject, and
it means "every subject comes from policy" is an invariant rather than a default.
