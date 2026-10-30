<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Missing or malformed configuration

A named owner may have written nothing, and what they wrote may not parse.
Neither is an exotic case: an ownership map is written once and the files it
points at are written later, so the gap between the two is a state every
deployment passes through.

## The class decides the failure mode

{{#quote O-5773c6}}

**N-config-040e06** — A missing or malformed authority configuration refuses
the session and reports the error.

**N-config-f61976** — A missing or malformed preference configuration falls
back to the shipped baseline and logs.

There is no safe default for what a subject may access, which is the whole of
the argument on the authority side. A policy file that cannot be read leaves
Nihil with no answer to the only question it exists to ask, and the two things
it could do instead are both worse than refusing: granting the baseline would
silently replace what somebody wrote with something they did not, and granting
nothing would present a working session in which every subject is inexplicably
empty. Refusing is the only outcome that cannot be mistaken for the
configuration having been applied.

The preference side is the same reasoning reaching the opposite conclusion. A
typo in a bar configuration is not a security event, and a machine that refuses
to start a session over one is a machine you now need a console to fix. The
shipped baseline is a working desktop, so falling back to it costs an
appearance somebody did not choose and keeps them able to log in and correct
the file.

## Malformed is not invalid

*Malformed* means Nihil cannot read the file. It does not mean that what the
file says is wrong. Whether a readable configuration is a *valid* one — legal
owners, tiers that agree, grants the schema allows — is a builder's question,
answered before the file was ever installed, and
[Nihil does not ask it again](compiler.md#what-nihil-does-not-check). The two
requirements above are therefore about files that are absent or unreadable, and
about nothing else.

## This is one rule, not two

The failure mode is not a property of the file. It is the trust class again,
applied at the moment a file is read rather than at the moment one is written,
and it answers the same way it answered about legal owners and about
conflicting values: authority is the thing that must not be defaulted, and
preference is the thing that must not be able to lock you out.

A reader who knows which class a submodule is in therefore knows what happens
when it is missing without being told separately, which is the point of having
the classes at all. What the two rules together guarantee is that a session
which starts is a session whose security configuration was read exactly as
written — and that nothing about your keybinds can prevent one from starting.
