<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Trust classes

A submodule's owner says who writes it, and its trust class says what that
authority is worth — which owners are legal in the first place, where the
artifact lands, and what happens when the file is not there. Ownership is
declarable; the class is not.

## Eight submodules

{{#data submodules}}

**N-config-7d3d37** — There are eight configuration submodules: `policy`,
`lock`, `greeter`, `keybinds`, `bar`, `layout`, `theme` and `monitors`. Subject
declarations and the grants attached to them are one submodule, not two.

Keeping subjects and grants together is the only part of that list that had a
real alternative, and the reason to reject it is that the split does not
survive contact with the schema. `policy.<subject>.paths` is a statement about a
subject; a file declaring which subjects exist and a second file declaring what
each may reach would have every grant naming something defined elsewhere, under
a different owner, checked by nothing that can see both. Two authority units
that must agree are worse than one, and the agreement is exactly where a
security property would be lost.

## Two classes

{{#quote O-3ec35a}}

The option quoted above is cut in two places. It listed `subjects` as a fourth
authority submodule, which the answer quoted with the table above merged into
`policy` in the same round. It also named `$nixipi` as the one provider an
authority submodule accepts, and the later decision that `configuredBy` is an
[open producer set](ownership.md#an-open-producer-set) admits any provider,
since a provider writes to whatever path the trust class dictates. The
classification itself is unchanged.

**N-config-c6e4f7** — Every submodule belongs to exactly one trust class.
Authority submodules — `policy`, `lock` and `greeter` — accept only `$system`,
`root` or a `$<provider>` as owner, never a user, and their artifact always
lands at a root-owned path. Preference submodules accept any owner, and their
artifact lands in that owner's configuration directory.

**N-config-b80bf6** — An illegal owner on an authority submodule is a build
error naming the class.

The division is between configuration that decides what a program may reach and
configuration that decides what the session looks like. The first is a security
artifact: it must be written by somebody the user cannot overrule, and it must
live where the session user cannot rewrite it after the build validated it. The
second is nobody's business but the person sitting at the machine, and requiring
an activation step to change a keybind would be a cost paid daily for nothing.

Notice what the class does *not* do. It does not make a preference submodule
less carefully read, and it does not make an authority submodule harder to
write; it decides which owners the build will accept and which directory the
result is read from. Everything else about the two is the same, which is what
keeps the rule small enough to hold in your head while writing a configuration.

## Trust chrome carries its own appearance

{{#quote O-4af08b}}

**N-config-39c78b** — `lock` and `greeter` each carry their own appearance as
part of their own authority-class submodule, and portal prompts and trust
indicators are styled from `lock`'s values. `theme` covers session chrome only
and is preference class.

This is the classification doing work it would be easy to get wrong. The lock
screen and the prompts are the surfaces a user has to be able to trust the look
of — they are how you tell a real authentication prompt from a drawn one — so
their appearance is part of an authority submodule and cannot be restyled by a
preference file. Putting them in `theme` would have made the one thing that must
not be spoofable configurable by anybody who can write to a home directory.

The cost is that a prompt does not automatically match a session theme somebody
chose, and a deliberate one: [Trust chrome](../shell/trust-chrome.md) works out
what the surfaces look like and why they are styled from `lock` rather than
fixed in the binary.
