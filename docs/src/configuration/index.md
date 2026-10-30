<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Configuration

Nihil reads its configuration from files somebody else wrote, and the first
question about any of them is who was allowed to write it. This part answers
that question and nothing else: what the units of configuration are, who may
own one, where its artifact lands, how the two classes of unit behave when they
disagree, and what happens when the file a named owner was supposed to write is
not there.

Nothing in this part says what may be declared. [Policy](../policy/index.md) is
where grants are specified; this part settles the authority a declaration was
made under, which has to be fixed before the content of one means anything. A
grant written by somebody who was not entitled to write it is not a weaker
grant — it is not a grant at all.

The shape of the answer is one sentence: **every submodule has exactly one
owner, and its trust class decides what that ownership is worth.** Ownership is
how Nihil reaches platforms that have no NixOS module to read, and the trust
class is why reaching them costs nothing on the side that does.

This page carries no requirements of its own. Every normative statement in this
part lives in the chapter that decides it, so there is exactly one place to look
for each.

{{#index chapters}}
