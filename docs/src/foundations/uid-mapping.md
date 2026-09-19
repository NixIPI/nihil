<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# User namespace mapping

Every subject has its own user namespace, and what that namespace maps decides
how file ownership reads inside it, what the synthesized `passwd` can say, and
which container tooling works.

## The identity map

{{#quote O-6e3b84}}

**N-isolation-61175c** — A subject's user namespace maps the session user's UID
to itself and maps nothing else.

**N-isolation-a2c64c** — A delegated range is available where a subject declares
`subuidRange`, asserted at build time against `/etc/subuid` and the presence of
`newuidmap`.

Mapping the UID to itself is what keeps everything else honest. File ownership
reads the same inside the subject as outside it, the synthesized `passwd`
matches what `stat()` reports, and a granted path needs no translation between
the two views — which matters because a granted directory is bind-mounted at its
true location and an application will write paths from inside that somebody
reads from outside.

The delegated range is the exception rather than the default because it puts
`newuidmap` in the trust chain, and `newuidmap` is setuid. A project whose
design removes setuid binaries does not add one to every subject to serve the
subjects that need containers; it adds one where a subject asked for it, and the
[accepted cost](../roadmap/accepted-costs.md) of the default is that rootless
Podman and sandboxed `nix build` do not work inside a subject that did not.

## What the mapping changes

{{#derived D-667aab}}

**N-isolation-37621d** — Access control uses kernel UIDs, so group-based access
is unaffected by the mapping. What the mapping changes is what `stat()` reports
and what `setuid`, `setgid` and `chown` may target.

This is the part that surprises people, so it is worth being exact. A render
node owned `root:video` with mode `0660` stays readable inside a subject through
the session user's membership of `video`, even though `video` is not mapped: the
kernel checks the real GID, and the mapping does not change it. What does change
is presentation and authority. Anything not owned by the user reads as
`nobody:nogroup` inside the subject — including the whole of `/nix/store` — and
`chown` can target only the one mapped UID.

Applications that display ownership therefore display something different inside
a subject than outside one. Applications that *act* on ownership behave
identically, because the kernel is using the same numbers it always was.
