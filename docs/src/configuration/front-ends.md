<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Front-ends and the interchange format

A front-end is whatever writes Nihil's policy for somebody — the NixOS module,
NixIPI, a Terraform provider, an administrator with an editor — and this chapter
is the agreement every one of them makes with Nihil. It says what a front-end
hands over, what it may name and how, and what Nihil promises in return.

## Every platform, secured as granularly

{{#quote Q-a89db0}}

{{#quote Q-433801}}

That is the standard, and it rules out the easy answer. Tiers written in the
NixOS module and flattened there would give NixOS the whole of the policy
language and every other platform a flat file written by hand; the same security
would cost strictly more to express everywhere but one place. The design meets
the standard by giving every producer the same compiler rather than the same
output format.

**N-config-d65fd9** — A producer other than the NixOS module hands policy to the
compiler as interchange: a JSON document carrying policy in its
[tiers](../policy/tiers.md), which the compiler merges. The NixOS module imports
the compiler's modules directly and needs no interchange.

The NixOS module is the exception because it already speaks the compiler's
language. Everything else — HCL, a provider written in Go, a text editor — can
emit JSON, and JSON is what a Nix evaluation can read with nothing in between.
Either way the merge is the same code, which is what
[the compiler](compiler.md) is built to guarantee.

## The contract

{{#quote O-5db887}}

**N-config-aaa246** — The contract between front-ends and Nihil is a published,
versioned JSON Schema for the interchange, and the compiler flake, which is the
schema's only implementation. The fixtures the compiler is tested against are
tests: they are not part of the contract and carry no compatibility promise.

A published conformance corpus was considered and set aside because it cannot do
what its name says. Front-ends differ in their input language, so a corpus
shared between them can only hold interchange documents and what they compile
to — which tests the compiler, not the front-end. The mistake a front-end can
actually make is to emit a valid document that says something its user did not
mean, and no corpus can catch that. What it can be given is a fast verdict on
validity, which the compiler's [check](compiler.md#checking-without-building)
provides without building anything.

Conformance is therefore enforced rather than tested. Every compile refuses a
document the schema or an assertion rejects, so an emitter that drifts from the
contract finds out the first time it is used, and there is no second
implementation of the rules for it to drift towards.

## Programs are named by locked flake references

{{#quote O-4c330b}}

**N-config-c1612a** — The interchange names every program by a locked flake
reference. A reference that is not locked is refused.

A store path would be the obvious thing to put in a JSON document, and it is the
one thing that cannot work. A path in JSON is a string and nothing more; Nix
records a path as a reference only when it arrived as an input, so a subject
compiled from a bare string would have a closure that
[lacks the program it names](../foundations/identity.md#the-derivation-is-the-subjects-compiled-policy).
A flake reference is evaluated by the compiler instead, so the program arrives
as a derivation carrying everything Nix needs to record it.

Locking is what keeps that evaluation pure. For a flake kept in Git — `github:`,
`gitlab:`, `git+https:` — a commit revision is the whole lock, so a front-end
that is not Nix needs to produce nothing more exotic than a commit hash, and a
forge's own Terraform provider can resolve a branch to one. A flake served as a
tarball needs a `narHash` as well, which only Nix computes, so a front-end
naming one needs Nix at authoring time. An unlocked reference is refused by pure
evaluation itself, which makes the rule a property of the compiler rather than
a check somebody has to remember to write.

## Group membership is declared

{{#quote O-d5c196}}

**N-config-3d29e0** — Group membership is part of the interchange. The NixOS
module fills it from `config.users.users`; every other front-end states it.
Neither Nihil nor its compiler resolves a group on any platform.

On NixOS, membership was always a declaration, so taking it from the same
configuration that declares the users costs nothing. Elsewhere the host's own
answer is not trustworthy enough to compile against: `/etc/group` is incomplete
wherever groups come from a directory service, and a `group` tier resolved
against a partial list would grant or withhold without a single error. Declaring
membership moves that knowledge to whoever already holds it — the provider that
manages the directory, or the administrator who manages the machine.

The price is the one the quoted option names. Off NixOS the list is maintained
by somebody, and a stale list is wrong in silence. It is the same price every
declarative system pays for a fact it does not own, and it is paid by the party
able to pay it.
