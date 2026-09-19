<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Non-subjects

Two kinds of thing run in a Nihil session without being subjects, and neither is
an oversight: Nihil's own surfaces, and everything that was already running as
you. Policy is written about subjects, so neither receives anything from it.

## Compositor-internal

{{#derived D-be1f5b}}

**N-model-725d9e** — Nihil's own surfaces — the lock screen, the greeter, the
launcher and the bar — are not subjects. They hold no namespace and no Wayland
connection, and run as code inside Nihil's process. Policy does not grant to
them.

{{#quote O-0503a2}}

The reasoning is the same every time it comes up. Nihil already knows the
workspaces, the subjects, the focus and the outputs; a client drawing the bar
would need `foreign-toplevel`, a control-socket query and `layer-shell` purely
to learn what Nihil already has — which would make the bar the one subject able
to enumerate everything you run. Drawing it internally costs an implementation
and buys the absence of that capability entirely. The same argument puts the
lock screen inside Nihil, where it never has to hand authentication material to
a client, and [Shell](../shell/index.md) is where the consequences are worked
out.

## Session-external

{{#derived D-578acc}}

**N-model-0abe32** — Processes running as the session user outside any subject —
systemd `--user` units, SSH sessions, system services — are not subjects and
receive nothing from policy.

{{#quote Q-57bb7b}}

**N-model-c8c697** — A subject's runtime directory and Wayland listener live in
its pinned mount namespace and are not reachable from the host namespace. A
session-external process can neither enumerate subjects nor connect to one's
listener.

This is enforcement rather than convention, and it closes a hole that would
otherwise be wide open. The socket *is* the identity, so a host-visible listener
would let any process running as you connect to it and become that subject — not
impersonate it, become it, since there is nothing else to check. Pinning the
directory means the path does not exist outside the namespace that holds it.

A session-external process is not powerless. It runs as you, it can read
everything you can read, and [the threat model](threat-model.md) says plainly
that Nihil does not defend against it. What it cannot do is reach into a
subject, which is the one thing it would gain by being here.

## Services that run as subjects

A program that would normally be a systemd user service can be run as a subject
instead, and then it is a subject like any other rather than a third class.

{{#quote Q-4a5f91}}

{{#quote Q-c55baa}}

**N-model-892f6d** — Nihil is not a service manager. A service supervisor
outside Nihil starts a subject and waits on it through the control socket, and
nothing in that path is specific to systemd.

The division of labour is what keeps both halves simple. Supervision — restart
policy, ordering, socket activation, readiness — is a solved problem with
several good implementations, and Nihil reimplementing any of it would be a
worse version of something already installed. What only Nihil can do is
construct the subject, so that is all it does. A supervisor asks for a subject
and blocks until it is up; whether the supervisor is systemd, s6 or something
else is not Nihil's concern and must not become one.

Headless subjects make this more than a convenience: a subject with no display
still gets a keeper, namespaces, a cgroup and a private home, which is what the
[appliance case](../guides/appliance.md) is built from.
