<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Thesis

Nihil's claim is one sentence: the compositor is the policy enforcement point,
and isolation is the ground state rather than a layer over it. Everything else
in this book is that sentence worked out.

The claim is worth stating carefully, because the obvious reading of it is
wrong. Nihil is not a compositor with a sandbox attached. It is a compositor
that will not construct a world for a program until policy says what belongs in
it, and the world it then constructs contains that and nothing else.

## Absence, not denial

{{#derived D-b8506a}}

**N-model-03d3c0** — Where policy has not declared something into a subject, the
subject meets absence rather than refusal. The kernel returns `ENOENT` rather
than `EACCES`, and the same semantic holds at the protocol layer: a Wayland
global a subject may not bind is not in its registry at all.

This is the difference between a system that says no and a system in which the
question does not arise. A denied program knows what it was denied, can
enumerate the shape of the policy by probing, and can report the refusal to
whoever wrote it. A program in an empty world has nothing to report. It is not
being watched; there is nothing there.

The practical consequence runs through every later chapter. Path grants need no
deny-list, because nothing is present that was not granted. Symlink escape is
not defended against but structurally absent, because a link resolves in the
namespace it is read from. Filesystem denials produce no audit event, because
the kernel never consults Nihil to produce one — which is a real cost, and
[Diagnostics](../control/diagnostics.md) is where it is paid.

## The compositor is the enforcement point

{{#derived D-c78903}}

**N-model-d48be3** — Policy is enforced by the compositor itself. Nihil does not
delegate enforcement to a sandbox engine, a supervisor or a broker running
beside it, and there is no component a subject can reach that is able to grant
what Nihil did not.

The Wayland compositor is already the privilege boundary for display and input.
A client cannot read another client's surfaces, take focus or read the clipboard
without the compositor's cooperation; that boundary exists whether or not
anybody designed it as a security mechanism. Nihil extends the boundary it
already holds to filesystem, process, device and IPC policy rather than adding a
second mechanism alongside it.

Doing it the other way round is the usual arrangement and it is the source of
the usual problems. A sandbox that starts outside the display server has to
negotiate its way back in — a socket to proxy, an identity to attest, a portal
to broker — and every one of those is a seam. Nihil has no such seam because it
never left.

## One record, every enforcement point

{{#derived D-0bf671}}

**N-model-924500** — A subject's policy record is the single source every
enforcement point reads: the mount namespace it is built from, the Wayland
globals it may bind, the portals it may call, the devices bound into it and the
control verbs it may use. No component of Nihil can grant what the record does
not.

One record is what makes the claim checkable rather than aspirational. A design
with two sources of truth has a third thing — the reconciliation between them —
and that third thing is where the bugs live.

## Identity is assigned, never inferred

{{#derived D-c61146}}

**N-model-d99240** — Nihil creates each subject's Wayland listening socket and
knows which subject it belongs to, so identity is assigned at spawn rather than
inferred at connect. Nihil does not use `SO_PEERCRED`, `/proc` attestation or
PID lookup to decide who a client is.

Every attested identity is a race: the thing being attested can exit, and its
identifier can be reused, between the attestation and the decision made on it.
Assigned identity has no such window, because the socket a client connected to
*is* the answer. This is the technique `wp_security_context_v1` standardises for
external sandbox engines; Nihil is its own sandbox engine, so it needs the
technique rather than the protocol.

## Nothing configured can weaken it

{{#quote Q-315e62}}

**N-model-7dbb9d** — No configuration Nihil reads may widen a subject's
isolation. The interface is configurable and scriptable; the boundary is not
reachable from anything that configures it, so a mistake in a shell, a widget or
a keybind table cannot produce a grant.

This is the sub-thesis, and it is the reason the shell is native and the control
surface has no widening verb. It sets the standard those chapters are judged
against: a beautiful desktop that someone assembled from examples they did not
read is a normal thing to want, and wanting it should not cost anything.

## The name

{{#derived D-c61afd}}

Nihil is Latin for nothing. The name is the model: a subject's world is empty
until policy declares into it, and what was never declared is not refused but
absent.
