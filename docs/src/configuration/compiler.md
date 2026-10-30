<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# The policy compiler

The policy compiler turns a declaration into subjects: it merges the tiers,
checks everything that can be checked before anything runs, and mints one
derivation per declared subject together with the lock that names them. It is a
Nix flake, and the only part of it that is not is the command that runs it.

## Assertions written once

{{#quote Q-f908b6}}

{{#quote O-77ba97}}

**N-config-512187** — The policy compiler is a Nix flake. Modules evaluated with
`lib.evalModules` carry the tier merge and every assertion, and the flake's
outputs are one derivation per declared subject and the lock.

**N-config-9e878c** — The NixOS module imports the compiler's modules, so policy
declared on NixOS is merged and checked by the same code as policy from every
other front-end.

The merge is a pure transformation over attribute sets, and the module system is
already that engine: typed options, priorities, and an `assertions` idiom whose
messages people already know how to read. Writing the merge anywhere else would
mean a second implementation of security semantics beside the one the NixOS
module needs regardless, and two implementations of one algorithm drift. Here
there is one, and a policy that builds on NixOS builds identically from any
[front-end](front-ends.md) by construction rather than by discipline.

The cost is stated in the option quoted above. Nix is the language the merge is
written in, so it is tested by evaluating fixtures against expected results
rather than in a unit-test framework — the fixtures that
[stay tests](front-ends.md#the-contract) rather than becoming part of the
contract.

## Every authority submodule

{{#quote O-24a280}}

{{#quote Q-cbdf76}}

**N-config-45fcba** — The compiler compiles and validates every authority
submodule — `policy`, `lock` and `greeter` — through the same modules and the
same compile step. Nothing an authority submodule holds reaches Nihil
unvalidated.

The alternative was a compiler for `policy` alone, with `lock` and `greeter`
checked by Nihil when it read them. That would have put an error in the lock
screen's configuration in front of the greeter, and left one
[trust class](trust-classes.md) with two validation paths. Compiling all three
makes the class the unit: what is authority is compiled, on every platform, by
whoever wrote it, before anything runs.

The name stays. What `lock` and `greeter` declare is policy in the sense that
matters here — configuration the session user cannot overrule — so a policy
compiler that compiles them is not doing a second job.

## The command

**N-config-b2c994** — A shipped `nihil-policy` command drives the flake. It
invokes Nix, renders assertion failures, and installs the lock; it decides
nothing about policy.

A flake builds, and there its reach ends. Placing the lock at its root-owned
path is activation rather than build, so something outside the flake has to do
it on every platform the NixOS module does not already cover — and a
multi-step root procedure written in documentation is the procedure that gets
copied wrong. The command is that something, and it is kept deliberately thin:
everything it could get wrong about policy is in the flake, where it has exactly
one implementation.

## The subject artifact

{{#derived D-fd86cd}}

**N-config-bf153d** — A subject's derivation takes every path its policy
declares as an input, and names each of them in its output.

This is the condition [Identity and state](../foundations/identity.md) rests on,
stated as an obligation on the one component able to meet it. Nix records as a
reference only an input whose path appears in the output, so a program named in
the compiled text without being taken as an input would be absent from the
subject's closure while the policy read correctly — and the failure would arrive
as a loader `ENOENT`, which Nihil's own design makes indistinguishable from
correct absence. [Locked flake references](front-ends.md#programs-are-named-by-locked-flake-references)
are what make the condition easy to meet: every program arrives as a derivation,
and taking it as an input is what using it does.

{{#quote Q-54b224}}

{{#derived D-d84a83}}

{{#quote Q-62f592}}

{{#derived D-7f0829}}

**N-config-0c3e48** — The subject artifact is built with nixpkgs' `writeText`
from the nixpkgs its policy's owner sets, in the owner's flake or in an option
of the owner's own; the compiler supplies none. Under `$system`, the system's
nixpkgs is the one set. A policy whose owner sets no nixpkgs fails to compile.

The builder is an input to the subject's derivation and is not named in its
output, so it is not a reference: the namespace holds what policy declared and
not the shell that wrote it down. What the builder does affect is the path. A
subject's store path is a function of its interchange, the compiler, *and the
owner's nixpkgs*, and an update to that nixpkgs that changes bash or stdenv
repoints every subject exactly as a policy edit would — the running generation
drains and the next launch builds a new one, as
[generations](../foundations/identity.md#generations) already describe.

Under `$system` that cost is close to nothing, because the same nixpkgs builds
the programs: anything that changes the builder changes nearly every program
built with stdenv, and those subjects would have repointed anyway. An owner that
pins a nixpkgs of its own pays a repoint when it moves that pin, which the
generation model absorbs without any mechanism of its own. A builder with no such dependency exists, and waits on
[its own maturity](../roadmap/post-v1.md#content-addressed-subject-artifacts)
rather than on this design.

## Pure on every platform

{{#derived D-6c6d18}}

**N-config-1d1cb9** — The compile never evaluates impurely. Where the command
compiles, it stages the policy source into the store as a locked flake input;
with every program a locked reference and group membership declared, every
input to evaluation is locked.

A subject's store path is its identity, and purity is what makes that identity
provable: with every input locked, the path is a function of what went in, and
nothing about the host at the moment of the build can move it. Staging costs the
author nothing, because it happens inside the one compile step they already run
— a hand-written policy is read exactly as written, and read purely.

## Checking the host

{{#quote Q-9f1c11}}

{{#derived D-a5a2bc}}

**N-system-4d58b1** — A condition of the host is checked by whichever side can
be certain of it. What a build can determine with absolute certainty from what
the configuration declares, the build asserts, and Nihil does not check it
again. Every other host condition is checked by Nihil, and the compiled output
names the conditions the build left unsettled.

The division follows the configuration rather than a fixed list. Users declared
outright in `users.users` are something a build can read; users sourced from a
directory are not, and the same condition — who is in a group — lands on the
other side of the line. That is why the build has to say what it left: Nihil
cannot tell from the condition alone whether somebody already settled it, and
re-deriving the answer would mean reading the configuration it
[does not test](#what-nihil-does-not-check).

{{#derived D-3d6b2c}}

Which side each of the twenty prerequisites falls on is listed in
[Prerequisites and assertions](../reference/enumerations.md#prerequisites-and-assertions).

{{#quote O-aa773d}}

Off NixOS the line is at one end. The compile is pure and sees nothing of the
host, so there is no build that could be certain of anything about it, and every
host condition is Nihil's. Conditions on policy itself are a different matter
on every platform: the compiler asserts those wherever it runs, because they are
facts about the document.

{{#quote O-681c49}}

{{#quote Q-4356f2}}

{{#quote Q-e77f5b}}

**N-system-4c7f26** — No build asserts anything about the kernel. On every
platform Nihil probes each kernel feature it depends on and reads the running
kernel's version.

{{#quote Q-fee614}}

{{#quote Q-1cbe62}}

The kernel is the one part of a system no build can be certain of, for three
reasons that do not depend on how carefully it was declared. Evaluation holds a
kernel's version and not its configuration — NixOS itself replaces its
required-kernel-config assertions with an empty list for the kernels nixpkgs
builds, because reading the real configuration would mean importing from a
derivation. The kernel a configuration declares is not certainly the one
running, since switching to a new configuration replaces everything except the
kernel that booted. And some of what matters exists only on a running kernel:
which security modules are active is settled at boot.

So a version is a proxy, and the check that means something is the probe. A
kernel can be new enough and still have Landlock compiled out or left off the
active list, and the failure that guards against is the quiet one — a grant the
kernel does not enforce, in a session that looks correct.

{{#quote Q-f86338}}

**N-system-986f23** — Nihil's host checks run once PAM has accepted the user
and never before. A failed check refuses the session with the condition named.

Nothing runs on anybody's behalf before authentication, and these checks are no
exception. A failure therefore arrives after a successful login, and where the
condition is shown to somebody who has authenticated into a session that will
not start belongs to [Greeter](../lifecycle/greeter.md).

## Who compiles

{{#quote O-f40ca1}}

**N-config-125613** — Where a submodule is `$system`-owned, its compile is part
of the system build. Under any other owner it is an explicit step run by whoever
writes it — root by hand, or a provider's apply step — on NixOS as much as off
it. Nihil reads only the lock and never builds.

A compile at session start would make logging in depend on a Nix build
succeeding, and put a policy error in front of the greeter, the worst place to
meet one. A service that recompiles on write would be a privileged daemon whose
job is to run builds. An explicit step puts the error in front of the person who
caused it, at the moment they cause it, and keeps Nihil out of the business of
building anything.

## Checking without building

{{#quote O-4b9d1e}}

**N-config-183afe** — The command can check a document without realising any
derivation. The check evaluates the schema, the merge and every assertion, and
is the compile's own evaluation stopped before the build rather than a separate
validator. It does not run the [closure check](../policy/closures.md).

Compiling realises every program a document names, which can mean fetching or
building a browser in order to learn that a group name is misspelled. The check
answers the question a front-end author or a CI job is actually asking, and it
maps onto the split a Terraform provider already has: the plan checks, the
apply compiles.

Being the same evaluation stopped early is what makes it safe to have. A
separate validator would be a second implementation of the rules, able to pass a
document the compile refuses; this one cannot, because there is only one
evaluation. What it cannot see is whatever needs the build, which is why the
closure check stays with the compile.

## What Nihil does not check

{{#quote Q-a5a365}}

{{#derived D-adda0f}}

**N-config-1eda66** — Nihil does not repeat a builder's checks. Everything a
builder asserts about a configuration is asserted only there, and a
configuration written past its builder is checked by nothing.

What Nihil still does when it reads is not a second validation. A file it cannot
parse is [malformed](missing-config.md), which is a fact about whether the file
can be read at all, and the host checks above are facts about the machine.
Neither asks whether a readable configuration is a correct one. That question —
a reserved name, an illegal owner, two tiers that disagree — was the builder's,
and `nix flake check`, `nix build`, `tofu validate` and `tofu plan` are where it
gets answered.

{{#quote Q-7f797c}}

The rule is a choice rather than a limitation, and the quoted reason is the
whole of it. Running the compiler's flake at startup would put a Nix evaluation
between a user and their session every time, and it would have Nihil executing
whatever a configuration reaches before anyone has authenticated — the greeter
is Nihil, so *startup* is before login.

Leaving the check out is safe because of where authority configuration is read
from. A provider's name never selects a path: an authority submodule is read
from its root-owned path whatever the [ownership map](ownership-map.md) names,
so a reserved or illegal owner written into a map by hand cannot move what Nihil
reads. Only root can write past the builder, and what root gets by doing so is
an unchecked configuration of root's own.

## What the compiler produces

One derivation per declared subject, each of which is that subject's
[identity](../foundations/identity.md), and the lock that names them. What the
lock records and how Nihil reads it are specified in
[The lock file](../policy/lock-file.md); what this chapter guarantees is that
every path it names was minted here, from locked inputs, by the one
implementation of the rules.
