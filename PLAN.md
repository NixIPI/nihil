<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Build plan

Build order, crate selection and milestones. This document is expected to go
stale; the specification is not.

**If this plan needs something the specification does not already imply, that is
a specification gap.** Record it in the book first.

## Status

Stub. The plan is derived from the specification and fills in as parts of the
book are completed.

## External setup

Not carried by this repository:

- **Cloudflare Pages** — deploys need `CF_PAGES_PROJECT`, `CLOUDFLARE_API_TOKEN`
  and `CLOUDFLARE_ACCOUNT_ID` as GitLab CI variables. The Cloudflare
  configuration itself is to be managed as code in the private `nixipi/dotdev`
  repository rather than through the console.
- **GitHub mirror** — `nixipi/nihil` on GitLab is primary; GitHub is a mirror
  for visibility only.

## The decision corpus

The book is written from a decision corpus rather than from conversation memory.
Compaction paraphrases and drops exact wording, and a paraphrased quote presented
as **Stated** is the worst failure possible here. `CLAUDE.md` carries the rules
for writing and extracting; this is the state of the work.

**Settled.** One TOML file per conversation under `docs/corpus/`, holding exactly
what the book cites — every entry cited, every cited key defined. Entries are
extracted with `nihil-corpus`, arrive in the same commit as the part that cites
them, and are checked by `nihil-corpus check`, which reads nothing but the
repository and so can run in CI. `docs/corpus/root.toml` covers the root design
conversation.

**Scope.** Situational, not standing policy. The conversations documented for v1
are the maintainer's own, committed from one machine. Future contributors are not
expected to commit conversation corpora: a quote from a decision with no corpus
entry names its source in its attribution instead.

**The archives** live outside the repository and are never committed. A session
that needs to extract asks for the path to the one it needs, and reads nothing
else outside the repository.

**Fidelity defects in the quotes, now repaired.** Every quote the book carried
was re-extracted from the archive and checked against it:

- Counterpoint clauses that had been dropped unmarked are back. Most options
  ended with a deliberate trade-off, which made each one read as one-sided when
  it was written balanced.
- The `limits` option label is a hyphen again, not an em-dash.
- The `device-classes` quote came from a round that was never answered. It now
  quotes the option that was actually chosen, whose wording differs.
- The ownership quote has its backticks and italics back, with
  `[services.desktopManager]` recorded as a replacement of `programs`.

**Security disclosure, done.** `method/security.md` specifies the process and
carries six commitments; `SECURITY.md` is the reporter-facing document and is
included verbatim as the chapter after it, so the key exists in exactly one
place. The book's source now reaches the repository root for that one file.

**Two identifier schemes were added.** `C-<6 hex>` names a commitment the
project makes to somebody outside it; `D-<6 hex>` names a statement the
assistant inferred and the author accepted, recorded in the corpus against the
answer that accepted it. Both draw from the pool `N-` and `Q-` already share.
`nihil-corpus derive` records the second kind, and the preprocessor renders it.

**The three indexes are generated**, not written: requirements, commitments, and
every decision the book cites.

**Every enumeration now names a key.** Four of them asserted `Derived` with a
bare confidence note and no record of any confirmation; all four have been put
to the author and carry `D-` keys. A data file that names no key is refused.

**Subject identity is a derivation, which the policy compiler now owes.** Part I
settles that a subject's identity is a store path of its own: the compiler emits
one derivation per declared subject, whose content is that subject's compiled
policy and whose closure is therefore exactly what its namespace is built from.
Two consequences for build order — the compiler cannot be specified without it,
and the lock file's per-subject entries are these paths. A store path is program
identity, not subject identity, and several subjects may declare one program.

**Nihil depends on Nix, not NixOS.** Subject identity is a store path on every
platform Nihil runs on. What varies by platform is who writes the configuration,
which is Part II's concern.

## Specification progress

| Part | Status |
|---|---|
| I — Foundations | written; `N-model-f694bd` replaced by `N-model-f26149` |
| II — Configuration | written |
| III — Policy | not started |
| IV — Isolation | not started |
| V — Provision | not started |
| VI — Session services | not started |
| VII — Compositor | not started |
| VIII — Shell | not started |
| IX — Renderer | not started |
| X — Lifecycle | not started |
| XI — Control and diagnostics | not started |
| XII — Reference | the three indexes generate; the rest not started |
| XIII — Guides | not started |
| XIV — Non-goals and roadmap | accepted costs written; post-v1 holds two entries |
| XV — Changelog | not started |
| XVI — Method | provenance, identifiers, retirement and security disclosure written |

## Part II — Configuration

Written. Every chapter is specified, from the root conversation and from the
one that wrote the part, whose corpus is `docs/corpus/configuration.toml`.

**The policy compiler is a Nix flake, driven by a shipped `nihil-policy`
command.** The flake carries the tier merge and every assertion in
`lib.evalModules` modules, and the NixOS module imports the same modules. Every
other front-end hands over JSON interchange naming programs by locked flake
references, with group membership declared. The compile is pure on every
platform, runs as an explicit step, can check a document without building, and
mints each subject with nixpkgs' `writeText`. For build order this makes the
compiler a Nix codebase, with the command a thin wrapper around it.

**Part I changed while this was written.** `N-model-f694bd` explained a
subject's closure by a reference scan over every path its text names, which is
not how Nix behaves: only inputs the output names are recorded. It was removed
and replaced by `N-model-f26149`, and the compiler carries the obligation that
makes the replacement true.

**Until Nihil first runs, a replaced requirement is removed rather than
superseded**, and the Changelog stays empty. Removed identifiers are listed in
`docs/data/retired.toml`; the identifier lint and `nihil-corpus` refuse any hex
on the list. `CLAUDE.md` rule 11 and the Method chapter carry the rule.

**Dead tags are cut, not edited.** A cited record whose displayed text was later
shown false or has gone stale keeps its recorded words; `nihil-corpus cut`
records an excerpt with the dead part marked `[...]`, checked against the
statement or entry exactly as the original was. The Derived index adds a note
that a derived cut is a correction. Ten records are cut so far: `D-1bac7b`,
`D-6c6d18`, `D-e5b9cc`, `D-d84a83`, `O-3ec35a`, `O-dbd02e`, `O-83c864`,
`O-db7e35`, `O-aa773d` and `Q-2c4801`. `CLAUDE.md` rule 4 carries the rule.

**Three decisions made after Part II was drafted are written in.** Commitments
follow the design-phase rule, so a fixed flaw's Changelog entry waits until Nihil
runs. The compiler validates every authority submodule — `lock` and `greeter`
as well as `policy` — and keeps its name. Off NixOS, Nihil checks the host
prerequisites when the session starts, because the pure compile cannot see the
host; that requirement, `N-system-4d58b1`, sits in the compiler chapter until
the System prerequisites chapter is written and can take it.

**Terraform is a reserved provider, as NixIPI is, under four names.**
`$terraform`, `$opentofu`, `$tofu` and `$tf` are one owner, and each fails the
build as unimplemented in v1. `$system-manager` is reserved too, because
system-manager already exists and does part of what NixIPI would. Reserved
providers are an enumeration in `docs/data/reserved-providers.toml`.

**Nihil does not repeat a builder's checks.** `N-config-1eda66`: everything a
builder asserts about a configuration is asserted only there, and one written
past its builder is checked by nothing. The author's reason is startup time and
not invoking code before anyone has authenticated. A hand-written ownership map
naming a reserved provider is therefore refused by nothing — and moves nothing,
since an authority submodule is read from its root-owned path whatever the map
names.

**Off NixOS, Nihil checks the host after PAM accepts the user.**
`N-system-4d58b1`: each prerequisite checked, each kernel feature probed, the
kernel version read, and the session refused with the condition named. Probing
matters because a version is a proxy: Landlock can be compiled out or left off
the LSM list on a kernel new enough to have it.

**Ownership decides who asserts, not platform.** Under `$system`, which is the
default on NixOS, the module provides a submodule's options, asserts them and
compiles them in the system build. Under any other owner — on NixOS as much as
off it — the owner's own compile step does. Requirements that said *off NixOS*
now say *not `$system`-owned*.

**The policy's owner sets the builder's nixpkgs.** `N-config-0c3e48`: a
subject is built with `writeText` from the nixpkgs its policy's owner sets, in
its flake or in an option of its own, and the compiler supplies none. Under
`$system` that is the system's nixpkgs; an owner that sets none fails to
compile.

**Certainty decides who checks the host.** What a build can determine with
absolute certainty from what the configuration declares, the build asserts and
Nihil does not check again; everything else Nihil checks after PAM accepts the
user, and the compiled output names what the build left unsettled. No build
asserts anything about the kernel: Nihil probes it after every login.
`prerequisites.toml` says, per condition, who checks it.

Two answers given on the way were overturned and are not cited: "Nihil checks
every host prerequisite on every platform", and "wherever the build did not
assert them, iff these things can be checked in a nix build". The second is the
question the certainty rule answers.

**For Part III — Policy:** the compiled output has to carry the list of host
conditions the build left unsettled. What carries it — the lock, most likely —
is the lock file chapter's to say.

**For Part X — Lifecycle:** where that refusal is shown. The user has
authenticated and the session will not start, so the condition has to be named
somewhere they can read it. Not yet asked.

**Stated since, waiting for their parts.** Each was said in the conversation
whose corpus is `docs/corpus/nixipi-root.toml`, and is quoted when the part
that needs it is written:

- **Defense in depth (Parts IV, V and VIII).** Every file encrypted at rest with
  age, readable only by authorized subjects and declared age admins. A subject
  could be provisioned an age key only it can read, or each new-subject
  operation could require user verification with a FIDO2 credential. The file
  manager and file portals would require user verification to read, and rage's
  file mounting may help. This ties Nihil to age-plugin-fido2-rk.
- **The GPU off NixOS (Parts V and IX).** Graphical programs built from nixpkgs
  look for drivers at `/run/opengl-driver`, which only NixOS provides. Nihil has
  to resolve that to be usable off NixOS, for its subjects and for itself, and
  it is likely a row in `prerequisites.toml`.
- **A minimal Nihil.** A smaller Nihil compiled from a subset of the
  requirements rather than a fork. The book needs a way to name that subset,
  which belongs to Acta's support for several books.
- **The code as state (Method).** The book is the source and the code is
  compiled from it, so the code can be recompiled from the book alone as
  implementers change.

**The book moves to NixIPI-Spec**, with Acta's and the age plugin's, once Acta
supports several books. This repository then keeps the code and pins the spec,
and the Method chapter takes the code-as-state reasoning in that move.

## Next: Part III — Policy

The compiler chapter hands Part III the lock file: what it records for each
subject and how Nihil reads it. Tiers, `zero`, closures, reload, handlers and
workspace constraints are decided in the root conversation and need quoting
rather than asking — but read the chapters Part II just wrote first, because
tiers are now merged by the compiler's modules rather than by the NixOS module
alone.

### A new corpus file must be staged before `./ci.sh` passes

`nix flake check` builds from the flake source, which for a git repository is
the tracked files only — so an untracked `docs/corpus/<conversation>.toml` is
invisible to the corpus check and every citation of it reports as undefined. The
same holds for a new file in `docs/data/`. `git add` the file; the check then
passes. Nothing else about it is staged or committed.
