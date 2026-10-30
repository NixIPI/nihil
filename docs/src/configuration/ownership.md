<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Ownership

Every unit of Nihil's configuration has exactly one owner, and the owner is
declared in the system configuration rather than discovered at runtime. This
chapter says what that declaration is, what it does and does not decide, and
which values it may take.

## `configuredBy` names the author

{{#data ownership-values}}

**N-config-aeec0d** — Every configuration submodule carries exactly one
`configuredBy` value, and the value names the author of that submodule's
configuration. Where the artifact lands is decided by the submodule's
[trust class](trust-classes.md), not by its owner.

The separation between author and location is the whole mechanism. A
configuration system that let the owner choose the path would be a system in
which naming yourself the owner of `policy` moved policy somewhere you could
write; here the two are decided by different things, and only one of them is
declarable. `configuredBy` answers *who writes this*; it never answers *where*.

## Setting what you do not own

{{#quote Q-edfad5}}

**N-config-1b1d96** — Options under a submodule are settable in the NixOS
module only where that submodule's `configuredBy` is `$system`. Setting them
under any other owner is a build error.

The system configuration remains somewhere Nihil can be configured from. Under
`$system` the NixOS module provides a submodule's options as a module always
has; what `configuredBy` adds is the ability to hand any one submodule to
somebody else without the rest following it.

Without the build error that handing-over would be advisory. A system
configuration that names `$user` as the owner of `bar` and then sets `bar.*`
beside it has said two contradictory things, and the one that would win is
whichever Nihil happened to read last. Failing the build instead means the
ownership map and the configuration can never disagree on a machine that
booted.

## Ownership decides who asserts

{{#quote Q-d63510}}

{{#derived D-0af32f}}

**N-config-ac3909** — `configuredBy` decides who asserts a submodule as well as
who writes it. Under `$system` the NixOS module provides the submodule's
options, applies its assertions and compiles it in the system build. Under any
other owner, on NixOS as much as off it, the module does none of that, and the
owner's own compile step asserts and compiles it.

The line that matters is ownership rather than platform. A NixOS machine whose
`policy` is owned by `root` or by a provider is, for that submodule, in exactly
the position of a machine with no NixOS at all: the module holds none of its
content, so it has nothing to assert and nothing to build. This is why the
chapters that follow say *not `$system`-owned* where it would be easy to say
*off NixOS* — the second is a special case of the first, and a rule written for
it alone would leave the other case to be guessed.

It is also what makes handing a submodule over a clean act. Whoever owns it
brings their own builder, and that builder is where the submodule's assertions
run; nothing is asserted twice and nothing is asserted by a party that cannot
see what it is asserting about.

{{#quote Q-c03fd9}}

**N-config-09bc86** — On NixOS, every submodule's `configuredBy` defaults to
`$system`.

A NixOS configuration that never mentions ownership is therefore configured the
way a NixOS module always has been, and built and asserted as one. Handing a
submodule to somebody else is something a configuration says explicitly, one
submodule at a time.

## The two modules

{{#quote O-ba9f41}}

**N-config-0e4bb4** — The NixOS module is `services.desktopManager.nihil`. It
holds the ownership map and every `$system`-owned submodule. The home-manager
module is `wayland.windowManager.nihil` and holds the preference submodules it
owns.

The namespaces are the conventional ones for what each module does, which
matters more than symmetry between them: a system-level module that establishes
a desktop sits where plasma6, gnome and cosmic sit, and a user-level module that
configures a window manager sits where those are found. Neither name is Nihil's
invention, and a reader who has configured any other desktop already knows where
to look.

## An open producer set

{{#quote O-f69d74}}

**N-config-db8632** — `configuredBy` is an open producer set. `$system`,
`$user`, `root`, a username and any `$<provider>` are legal values, and Nihil
does not validate the producer name: it reads from the path the trust class
dictates, whichever producer wrote the file there.

This is what makes a front-end a front-end rather than a special case. Nihil has
no list of tools it supports, no schema change per provider and nothing to
release when a new one appears; the name is there so that two producers on one
machine can tell whose file is whose and not overwrite each other. What Nihil
reads is a path, and the path was decided by the class.

`$user` is the one value resolved per session rather than at build time. It
names whichever user is running this session, so one declaration serves every
account on the machine and a multi-user system needs no per-user entry to give
each of them their own keybinds.

## Reserved providers

{{#quote O-727314}}

{{#quote Q-629c88}}

{{#quote Q-fadd88}}

**N-config-f0c7d0** — A reserved provider is a legal `configuredBy` value that
produces a build error stating that the provider is not available in this
version. NixIPI, Terraform and system-manager are reserved.

{{#data reserved-providers}}

**N-config-f6fee6** — `$terraform`, `$opentofu`, `$tofu` and `$tf` name one
provider. An owner declared under any of them is the same owner, and each is
reserved as the others are.

Reserving a name costs an error message and buys a schema that does not change
when the provider arrives. The alternative — admitting the value only once
something implements it — would make every configuration that touches ownership
part of the migration, which is a large price for the small honesty of an enum
that describes only what works today. The error is what keeps it honest in the
meantime: a configuration naming a reserved provider does not build, so nothing
is silently managed by something else.

The refusal is a build's, and only a build's.
[Nihil does not repeat a builder's checks](compiler.md#what-nihil-does-not-check),
so a reserved name written by hand into the ownership map is refused by nothing
— and gains nothing either, since a provider's name never selects a path.

The four names are one provider because they are one thing to the people who
use it. Terraform and OpenTofu share a configuration language and a provider
protocol, so a provider written for one runs under the other, and which of the
four spellings somebody reaches for says more about their habits than about
their tooling. Treating them as four owners would recreate the failure the
owner's name exists to prevent: two producers that are really one, each
believing the other's file is somebody else's. Nothing has to choose between
the spellings either, because a provider's name never selects a path — the
[trust class](trust-classes.md) does.

[system-manager](https://github.com/numtide/system-manager) is reserved because
it already exists and already does part of what NixIPI would. It configures a
Linux machine that is not NixOS from NixOS-style modules, as Home Manager does
for one user's account. Unreserved, `$system-manager` would be accepted like any
other provider name; reserved, a configuration naming it fails to build, as one
naming the other reserved providers does.
