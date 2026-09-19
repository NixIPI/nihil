<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Namespace operations and the keeper

There is a kernel constraint at the centre of Nihil's process architecture, and
the keeper exists because of it rather than as a design preference.

`unshare(CLONE_NEWUSER)` and `setns()` into a user namespace both require a
single-threaded caller. Nihil is multithreaded and cannot stop being — wgpu, the
event loop and libseat each need their own threads — so Nihil can never perform
either operation. Not "should not": cannot.

## Every namespace operation happens in the keeper

{{#quote O-2ddac3}}

**N-isolation-b8c9a4** — Every namespace operation happens in the keeper. Nihil
forks and execs a helper that creates the subject's namespaces and then remains
as its keeper, single-threaded, holding `CAP_SYS_ADMIN` in its own user
namespace. Nihil never calls `setns`.

**N-isolation-ee53f1** — Later mutations of a subject's namespaces — a
portal-granted file, a hotplugged device — are requests sent to that subject's
keeper over a control pipe, with the file descriptor attached.

The helper becoming the keeper rather than exiting is what makes this one
mechanism instead of two. A generic helper forked per operation would have to
re-enter the namespace every time, which means `setns`, which means a
single-threaded caller again — so the process that already holds the namespaces
and is already single-threaded is the natural place for the work to land. It is
also the only place: nothing else in the session can enter those namespaces
without the same constraint applying.

## The keeper is PID 1

{{#derived D-2e8f77}}

**N-isolation-55c677** — The keeper is PID 1 in its subject's PID namespace and
implements init semantics: it reaps orphaned children, forwards signals to the
processes it started, and handles `SIGTERM` explicitly.

PID 1 is not an honorific. The kernel ignores signals with default dispositions
when they are sent to PID 1, so a keeper that does not install a handler cannot
be asked to stop; and orphans reparent to it rather than to the host's init, so
a keeper that does not reap accumulates zombies for the life of the session.
Being PID 1 is also what stops the first launched process exiting from taking
every other process in the subject with it, which is the reason the keeper holds
the position rather than the program.

**N-isolation-e513cc** — The keeper sets `PR_SET_PDEATHSIG` on itself after
exec. Nihil does not set it on the keeper's behalf.

`PR_SET_PDEATHSIG` fires when the *creating thread* exits, not when the creating
process does. Set from multithreaded Nihil it would fire whenever the thread
that happened to perform the fork finished, which is unrelated to whether Nihil
is still running — so the keeper sets it on itself, where the thread that
matters is the only one there is.

## Why this is a blast radius and not a boundary

The keeper runs third-party namespace construction outside the process holding
the framebuffer, the input stream and every subject's socket. That is worth
doing, and it is not a privilege boundary in the kernel's sense: the keeper runs
as the session user, as Nihil does. [The threat model](threat-model.md) states
this plainly, and the reason it can be stated plainly is that nothing in the
design depends on the keeper being trusted less than Nihil is.
