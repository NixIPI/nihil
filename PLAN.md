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
| I — Foundations | written |
| II — Configuration | not started |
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
| XIV — Non-goals and roadmap | accepted costs written; post-v1 holds one entry |
| XV — Changelog | not started |
| XVI — Method | provenance, identifiers and security disclosure written |
