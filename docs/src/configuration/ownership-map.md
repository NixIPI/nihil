<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# The ownership map

The ownership map is the one piece of Nihil's configuration that cannot be
owned by the system it describes. Everything else in this part is read from a
path that a `configuredBy` value decided; the map is where those values live,
so its own location and owner have to be fixed rather than declared.

## Where it lives

{{#quote O-4d9928}}

**N-config-98afea** — The ownership map is `/etc/nihil/ownership.conf`. It is
root-owned, and it lists each submodule's owner and nothing else.

**N-config-0b9eea** — The NixOS module generates the map. On other platforms it
is written by hand, and Nihil requires nothing else in order to know where to
read each submodule from.

Holding nothing but owners is what keeps the file from becoming a second
configuration system. The temptation with a root-owned file that Nihil reads
early is to put other early-needed things in it; everything that goes in,
however, is something a platform without the NixOS module must now hand-write
correctly, and something whose own trust class nobody declared. A map of
exactly eight lines is a map somebody can write from the documentation in a
minute and get right.

It has to be, because nothing checks one written by hand:
[Nihil does not repeat a builder's checks](compiler.md#what-nihil-does-not-check),
and a hand-written map never met a builder. What keeps that from mattering is
that the map names owners and nothing else. It cannot move an authority
submodule off its root-owned path, so a wrong line in it is a nuisance to
whoever wrote it rather than a way in.

## Why it is not itself owned

A map that could be owned by a submodule would need a map to say who owned it.
The recursion is not a curiosity: every design that lets ownership be configured
by the thing being owned has the same hole at the bottom of it, and the only way
to close one is to stop somewhere that is fixed. Nihil stops at a root-owned
file at a fixed path, because root is the one authority the session user cannot
become.

A per-user override that could only narrow ownership was considered and refused
for that reason — the override would itself be a configuration file whose trust
class needs deciding, which is the recursion the map exists to stop.

## The non-NixOS bootstrap

This file is what makes [Nix, not NixOS](../foundations/identity.md) a
practical position rather than a slogan. Nihil needs a Nix store because subject
identity is a store path, and it needs to know who writes each submodule;
`/etc/nihil/ownership.conf` is the second of those, and it is a text file with
one line per submodule. There is no NixOS module to emulate, no activation
script to reimplement, and nothing else a port has to provide.

What the platform *does* still owe is a root-owned path for the authority
submodules to land at, which is the [trust class](trust-classes.md)'s
requirement rather than the map's. The map says who writes `policy`; the class
says where the result must be.
