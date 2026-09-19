<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Lifetimes

What Nihil builds for a subject is expensive to build and cheap to keep. What
runs beside it is the other way round. The lifetimes follow that difference
rather than a single rule.

## The keeper lives for the session

{{#quote O-dea4fc}}

**N-model-5312ab** — A subject's keeper, namespaces, cgroup and runtime
directory are created on first launch and live until the session ends.

The cost is the reason. A keeper is under a megabyte, dominated by its mount
table rather than by the process, so keeping one is close to free — and keeping
it is what makes a relaunch a `setns` rather than several hundred bind mounts.
It is also what preserves the runtime directory across relaunches, so
single-instance registration and everything else living there survives closing
the last window.

## Helpers start when they are needed

**N-model-e7d832** — A subject's XWayland and its `dbus-daemon` start on first
need and are torn down when their last consumer closes, without disturbing the
subject's namespaces or its runtime directory.

An idle XWayland costs more than every keeper in a session combined, which is
the whole reason the two halves are governed differently. Cost follows use: a
subject declared with `x11` that never starts an X11 client never pays for one,
and a subject that used one this morning is not still paying for it tonight.

The rule has one deliberate exception. Nihil's own connection to a subject's bus
— the one it holds to own the portal name — is not counted toward that bus's
consumers, or the count would never reach zero and lazy teardown would never
fire.

## Manual control

{{#quote Q-9c5648}}

**N-model-247159** — A subject's lifetime is inspectable and terminable from the
control socket. Listing subjects and tearing one down are available without
ending the session.

Session-lived means *until the session ends or you say otherwise*. Nothing about
the model requires a subject to persist once you are finished with it, and the
verb exists for exactly the case where it has accumulated something you would
rather discard — a stale generation after a rebuild, a subject holding a file
grant you want revoked, a program you would rather start clean.

## What does not survive

Grants derived from a live user gesture live in the keeper and nowhere else. A
portal permission answered *for session* lasts the keeper's lifetime, is held in
memory, and is never written to disk; it is gone at logout and gone at teardown.
[Permission prompts](../session/prompts.md) specifies the answers themselves;
what matters here is that the keeper's lifetime is the longest any of them can
last, so tearing a subject down revokes every runtime grant it holds in one act.
