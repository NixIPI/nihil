<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Threat model

What Nihil defends against, what it does not, and where the boundary sits. Every
other chapter assumes this one, and a claim made anywhere in this book that
exceeds what is written here is a mistake in that chapter rather than a stronger
guarantee.

## In scope

**N-model-9a3536** — Nihil's threat model covers a program the user chose to run
reaching beyond what policy declared into it: reading files outside its scope,
enumerating what else the user runs, watching another program's surfaces or
input, reaching network or devices it has no business touching, or persisting
access it was never granted.

{{#derived D-504795}}

These are one threat wearing several coats. In each case a subject obtains
something nobody declared into it, and the answer is always the same: it is not
denied, it is absent.

## Out of scope

**N-model-b904de** — Code already executing as the session user, outside any
subject, is out of scope. Nihil isolates subjects from one another and from what
policy did not grant them; it does not defend against something that is already
you.

{{#quote O-424f8a}}

Such a process has the real home directory, the session bus, and every file the
user can write. Nihil raises the cost of moving laterally between subjects. It
does not pretend to contain an attacker who has already arrived.

This is why Nihil ships no privileged component ([N-model-29870a](unconfined.md))
— and why the useful mitigation is to run less beside the session rather than to
add a trusted process inside it:

{{#quote Q-2b8c31}}

## Where the boundary is

{{#quote O-d7d77f}}

**N-model-5cce90** — The isolation boundary is the shared kernel rather than a
hypervisor. Nihil is a trust-scoping mechanism, not a hostile-code sandbox.
Genuinely hostile code belongs under a virtual machine.

That sentence is the most misread claim a project like this makes, so it is
stated where it cannot be missed. Namespaces give a subject a world containing
only what was declared; they do not give the kernel a second chance at a bug in
`mount` or `nf_tables`.

## Nihil itself is trusted

**N-model-d7ae1e** — A compromise of the compositor is a compromise of every
subject. Third-party code — PAM modules, namespace construction — runs outside
the process holding the framebuffer, the input stream and every subject's
socket.

{{#derived D-16ca98}}

The forked PAM helper and the keeper exist for this reason and no other. Neither
is a privilege boundary in the kernel's sense; both are blast radius.

## Accepted widening: nested namespaces

{{#quote Q-0b6206}}

**N-model-2d7c78** — Subjects may create nested user namespaces by default, and
policy may deny it per subject. The widening of kernel attack surface this
causes is accepted rather than mitigated.

{{#derived D-a4fe31}}

Nesting cannot widen policy: a nested namespace rearranges what is already in
the subject's mount namespace, which holds only what was bound into it. What it
widens is the kernel surface reachable from inside a subject, and no
compositor-level policy can close that. It is permitted because Chromium,
Electron and Steam build their own sandboxes this way, and it is deniable
because the subject most likely to be the adversary is often the one that needs
it least.

## Someone at the keyboard

{{#quote O-be08c1}}

**N-model-ceeb5b** — Physical access while the session is locked is in scope,
including a subject attempting to drive the lock through injected input. Local
code execution as the session user is not in scope, before or after the lock.

A lock screen answers a person, not a process. The one attack in this area that
a compositor is uniquely able to stop is a subject typing at the lock on the
person's behalf, which is why the lock consumes only physical devices.
