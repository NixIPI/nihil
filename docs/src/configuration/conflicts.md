<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Conflict resolution

One owner per submodule removes almost every conflict a configuration system
normally has to resolve, and leaves exactly one. This chapter is about the one
that is left, and about why the others cannot arise.

## There is no conflict between owners

Two producers cannot both write one submodule, because a submodule has one
`configuredBy` value and that value names one author. A machine running
home-manager, a provider and a hand-editing administrator has no merge to
perform between them: each submodule is read from the single path its class and
its owner decide, and the others were never consulted. There is no precedence
rule between producers because there is no situation in which two of them have
both been read.

This is worth stating plainly because it is the usual source of unexplainable
desktop behaviour. A setting that is written in three places and read from
whichever one happened to be found first is a setting nobody can reason about;
naming an owner per submodule is how that class of problem is removed rather
than resolved.

## Authority beats preference

What remains is the case where two *different* submodules, of different
classes, say something about the same thing — a binding declared in `keybinds`
that `policy` also declares as a [lock trigger](../lifecycle/lock.md), for
instance.

{{#derived D-120da8}}

**N-config-3cd82a** — Where an authority submodule and a preference submodule
both declare the same setting, the authority value applies.

The alternative is not a different precedence but a defeated product. A
preference file is writable by the session user; if it could override a value an
authority submodule set, then every authority value would be advisory and the
class distinction would buy nothing. Authority winning is what makes the
[trust classes](trust-classes.md) mean anything at the moment they are actually
tested.

## The losing value is reported four ways

{{#quote Q-2c1f93}}

**N-config-63e752** — A preference value that loses to an authority value is
dropped, logged at startup, named by `nihilctl explain` alongside the submodule
that won, and notified on startup and on reload.

Dropping is the easy half. The reporting is the half that decides whether the
rule is a security property or a mystery: a keybind that does nothing, with no
message anywhere, is indistinguishable from a broken configuration and will be
debugged by editing the file that was already ignored. Four surfaces sound like
three too many until you ask where each one is read — the log after the fact,
`explain` when you go looking, the notification when you are not looking, and
the dropped value itself in the behaviour you noticed.

The notification is the one a guardrail-averse design would normally refuse, and
it is admitted here for a reason that does not apply to the cases it is refused
in. [Unconfined subjects](../foundations/unconfined.md) rejects a warning that
fires on nearly every desktop, because a signal everybody sees is a signal
nobody reads. An overridden preference is the opposite: it fires only where a
configuration actually contradicts itself, the person seeing it is the person
who can fix it, and it is fixed once.
