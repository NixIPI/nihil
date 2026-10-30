<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Identity and state

A subject has to be identifiable before anything can be enforced about it, and
identifiable in a way that nothing running in the session can influence. This
chapter says what a subject's identity is, and why its persistent state is kept
under something else.

## Identity is a store path of the subject's own

A program's identity is its store path: immutable, fixed before anything runs,
and exact. A subject needs an identity with the same properties, and
[Subjects](subjects.md) rules out reusing the program's — several subjects may
declare one program.

{{#quote Q-d3a292}}

{{#derived D-51b4c1}}

**N-model-a28d40** — A subject's identity is a store path of its own. The policy
compiler builds one derivation per declared subject, so two subjects declaring
the same program are two different paths.

{{#quote Q-9a2ffa}}

The declared name is fixed at build time and is one of the inputs determining
that path, so nothing here rests on trusting a name at runtime. What Nihil reads
is a path whose content and existence were settled before the session started,
in a store that is root-owned and read-only — which is the property the design
actually depends on. A subject's identity cannot be authored, altered or forged
by anything running as the session user, and that is what makes it usable as the
key every enforcement point reads.

## The derivation is the subject's compiled policy

{{#derived D-1bac7b}}

{{#derived D-fd86cd}}

**N-model-f26149** — A subject's derivation is its compiled policy, and the
namespace is built from the closure of that path. The derivation takes every
path its policy declares as an input and names each of them in its output, so
the closure of a subject's identity is exactly the set of paths its policy
declared.

Both halves of that condition are needed. Nix records as a reference only an
input whose path appears in the output: a path the text names without the
derivation having taken it as an input is not recorded, and neither is an input
the text never names. A compiled policy can therefore read correctly while its
closure lacks the program it names, which is why the
[compiler](../configuration/compiler.md) is required to take each declared path
as an input rather than write it in as text. The first derived statement above
was accepted with a clause explaining the closure by a reference scan over
everything a text names. That is not how Nix behaves, so the clause is cut from
it wherever the book shows it; the second statement records why, and the
requirement states the condition that does hold.

Identity and closure are therefore the same path by construction rather than by
assertion. This closes a hazard that a separate identity would have left open:
declaring one path and building the namespace from another produces a subject
whose program is not present in the world it runs in, and the failure arrives as
a loader `ENOENT` — the one error Nihil's own design makes indistinguishable
from correct absence. There is no way to express that mistake here, because
there is only one path.

It also gives [closure verification](../policy/closures.md) something concrete
to verify against, and gives the [lock file](../policy/lock-file.md) something
meaningful to log: a subject's hash is a complete statement of what that subject
is made of.

## Two subjects that are one path

{{#quote Q-8a1acc}}

{{#quote Q-f4ac61}}

**N-model-9e3769** — Two declared subjects that resolve to one subject store
path are a build error naming both, and the resolution is to give one of them a
distinct name.

Because the declared name is one of the inputs determining the path, two
subjects with distinct names cannot collide. The assertion is the guard on that
reasoning rather than a routine failure: it fires when a declaration was
duplicated rather than named, and stopping the build is better than silently
serving one subject where two were written.

## Nix, not NixOS

{{#quote Q-c999d0}}

**N-model-e39c2d** — Nihil requires a Nix store on every platform it runs on. It
does not require NixOS: who writes the configuration varies by platform, as
[Ownership](../configuration/ownership.md) describes, but what Nihil reads does
not.

The store is doing security work here and not merely packaging work. An
identity that a session-user process can rewrite is not an identity, and on a
system without a store there is nothing else with the same properties to hand.
Requiring Nix is the price of a subject identity that cannot be forged, and it
is a smaller price than the alternative designs charge.

## Identity and state

{{#derived D-8d0ffe}}

{{#quote Q-3e367f}}

**N-model-7dc43d** — The private home is a declarable option under
`policy.<subject>`, keyed on the subject's declared name by default. Two
subjects of one program do not share a home unless they were declared to.

The two are related rather than separate. The declared name is one of the inputs
determining the identity, and it is also the key the state is kept under, so
state depends on a part of identity rather than on the whole of it. That is
exactly the property wanted: the path changes whenever anything the subject was
built from changes, including its own policy, while the name does not — so
editing a subject's policy makes a new generation without moving its profile.

## Generations

{{#quote O-7608c7}}

{{#quote Q-67cdde}}

**N-model-14f717** — A rebuild repoints a subject's declaration at a new store
path. The old keeper keeps serving the processes launched from the old path, a
new launch creates a keeper for the new one, and the old subject is cleaned up
when its last process exits or when it is killed explicitly.

Any rebuild touching a subject's policy or its program makes a new generation of
that subject, and the running generation keeps serving until it drains. This is
the NixOS generation model applied to a running session, and it is what lets you
rebuild the program you are working on without restarting Nihil.

{{#quote O-0dd862}}

Two live generations share a name, so they share a private home, and the
application's own profile lock decides what happens — which is what happens on
any system today when a second instance starts. Nihil's part is to make the
message actionable by saying which generation holds it.

{{#quote O-25d34a}}

**N-model-08e77c** — A subject with more than one live generation is addressed
as `<name>@<short-hash>`, where the hash is the prefix of its subject store
path. A bare name resolves to the newest generation.

The address is the identity, shortened. Nothing has to invent a numbering scheme
that means anything only within one session, and the thing you type is a prefix
of the thing Nihil logged.
