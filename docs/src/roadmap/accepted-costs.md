<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Accepted costs

Everything Nihil refuses has a price. This chapter is the bill.

None of what follows is a defect or an oversight. Each cost was visible at the
moment the decision that caused it was taken, and each entry below names that
decision so a reader can weigh the trade rather than take it on trust. A
specification that lists only what a system gains is marketing.

**This chapter carries no requirements.** A cost is the consequence of a
requirement that lives in the chapter deciding the mechanism, and restating it
here as a requirement of its own would give one decision two identities.

## The process table

**System monitors do not work, and neither do GameMode or polkit.** Every
subject has its own PID namespace and its own `/proc`, so nothing can enumerate
what else you are running — including the tools you would want to.

{{#quote Q-0eee8f}}

The exception is a subject declaring
[`unconfined.processTable`](../foundations/unconfined.md), which is a different
trade with its own price.

## Input and accessibility

**No IME, so no composed input for the scripts that need one**, and **no screen
readers**: AT-SPI is a D-Bus service reaching across the boundary, and
`zwlr_virtual_keyboard_v1` stays unimplemented.

{{#quote Q-f194ef}}

Accessibility returns as a Nihil-native capability rather than as a protocol
that pierces focus. It is scheduled rather than shelved: v1's scope is
deliberately the core, and ease-of-access features follow it.

{{#quote Q-b38529}}

The cost stands recorded all the same. Accessibility added to a model after it
is built is not the same as a model designed around it, and this chapter exists
to record differences of that kind rather than to settle them.

## Session services

**A subject without `dbus.enable` has no notifications, no GTK single-instance
and no settings persistence.** The bus is per-subject and opt-in, so a subject
that never declared one has no session bus at all.

{{#quote O-e9c5fb}}

**Chromium falls back to its unencrypted `basic` secret store.** `gnome-keyring`
and `kwallet` are D-Bus services living outside the subject, and the `Secret`
portal is not in the v1 set — it is [post-v1](post-v1.md), being a keyring to
design rather than an interface to implement. A browser that cannot reach either
stores its secrets unencrypted at rest. This is a security downgrade caused by a
security decision, and it is the sharpest edge in this chapter.

{{#quote Q-e269ad}}

**One `dbus-daemon`, and up to one XWayland, per active subject.** Isolation
that holds per subject costs a process per subject.

{{#quote O-01a5bf}}

## Isolation

**No rootless containers and no sandboxed `nix build` inside a subject**, unless
that subject declares a `subuidRange`. The identity map gives one UID, which is
all Chromium, Electron and pressure-vessel need and less than Podman needs.

{{#quote O-189d57}}

**Storage limits detect rather than prevent.** A bind-mounted directory cannot be
size-capped, so the limit is measured by the keeper after the write rather than
refused before it.

{{#quote O-f75e8a}}

## Compositor

**Closing a window moves its sibling, in both layout modes.** The sibling
absorbs the freed space so that nothing you were not looking at jumps, which
means a golden spiral stops being a true spiral after its first close until you
ask for it back.

{{#quote O-91e221}}

## Configuration

**Validation before the session reaches only what is compiled.** Authority
configuration is compiled, and fails before anything runs, on every platform. A
preference file is read when the session starts and checked then, falling back
to the shipped baseline if it does not parse.

{{#quote O-5773c6}}

**What no build can be certain of is met at login.** That is the kernel on every
platform, and off NixOS every condition of the host, since the compile is pure
and sees none of it. A kernel that cannot enforce a declared grant is discovered
after authenticating rather than when the policy naming that grant was written.

{{#quote O-aa773d}}

**A configuration written past its builder is checked by nothing.** Nihil does
not repeat a builder's checks, so a file that no build, check or plan ever saw
is read exactly as it stands.

{{#quote Q-a5a365}}

## The boundary itself

**Nihil does not defend against code already running unconfined as you.** The
isolation boundary is the shared kernel, and Nihil ships no privileged component
to move it.

{{#quote O-424f8a}}

The mitigation is to have less running beside the session in the first place:

{{#quote Q-2b8c31}}
