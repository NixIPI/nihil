<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Security

Nihil is a policy enforcement point. A flaw that lets a subject reach beyond what
it was declared to have — or lets anything weaken the model without writing the
line that weakens it — is exactly what this project exists to prevent, and
reports of one are wanted.

## Reporting a vulnerability

**Please do not open a public issue, and do not file anything on the GitHub
mirror.**

1. **Encrypt your report to the key below** and send it to the address bound to
   that key. This is the route.
2. **If you cannot use GPG**, send a plaintext message saying that you have a
   vulnerability to report, why GPG was not usable for you, and asking which
   channel to use instead — the GitHub mirror's private vulnerability reporting,
   a confidential GitLab issue, or whatever else works for you. **Put no details
   of the flaw in that message.** It exists to arrange a channel, not to carry
   the report.

A confidential GitLab issue is private to project members, which is a weaker
guarantee than a message only the key holder can decrypt. That is why it is a
channel to agree on rather than a channel to publish.

## The key

**Verify the fingerprint before encrypting.** The armored block is a
convenience; the fingerprint is what you check.

| | |
|---|---|
| Identity | `Jaxxen <gpg@jaxxen.dev>` |
| Primary key | `ed25519/D8710AD2EA39E1B3` — sign, certify |
| Fingerprint | `C399 8157 5038 63E7 D99C  5ECA D871 0AD2 EA39 E1B3` |
| Encryption subkey | `cv25519/3A21F40FF3B384B8` |
| Subkey fingerprint | `6D72 1973 A40B EE90 9521  9069 3A21 F40F F3B3 84B8` |

```
-----BEGIN PGP PUBLIC KEY BLOCK-----

mDMEaqsNkhYJKwYBBAHaRw8BAQdATTiO70n1VlE2bKtubeqDmVAifh2KI936cD6S
Bm5JWuC0F0pheHhlbiA8Z3BnQGpheHhlbi5kZXY+iI4EExYKADYWIQTDmYFXUDhj
59mcXsrYcQrS6jnhswUCaqsNkgIbAwQLCQgHBBUKCQgFFgIDAQACHgECF4AACgkQ
2HEK0uo54bPBEgD/UscnAqFr1KOo0amQnTSnkSKMhF0Gm/Xi8PXlR7gAqg4BAMV5
dGbKDYYL3h3r2gdXYrZVsg9lhCDag1yRUhw7g3sLuDgEaqsNkhIKKwYBBAGXVQEF
AQEHQIv3ChF/fz6zjwmB3B8UUBNOBK+pEIC0lxtAZM1WYjFdAwEIB4h4BBgWCgAg
FiEEw5mBV1A4Y+fZnF7K2HEK0uo54bMFAmqrDZICGwwACgkQ2HEK0uo54bNFkwEA
mYT2B0upMNVXIpK2c5QJ1poV44VZ71mElp78a9q+w84A+wVABZ8hgPItsR11Xw0+
QkKujL2XN8rqBSJBQpDD8jUB
=slx2
-----END PGP PUBLIC KEY BLOCK-----
```

**Take the current key from the live repository**, not from a copy you saved
earlier — <https://gitlab.com/nixipi/nihil>. Replacing this key is a
specification change, published in a commit signed by the key it replaces. If
the key here has changed and you cannot trace it to a signature from the old
one, treat that as a reason for suspicion: consider whether the account could
have been compromised, or whether an older key has been.

## What to expect

**There is no time-to-resolution commitment, and this section will not invent
one.** Nihil is unpaid work by one person and has no user base beyond its
author. Reports get a best effort. The reason to expect a fix anyway is that the
author uses Nihil every day, so a flaw here is a flaw in their own desktop. If
Nihil gains real adoption, a firmer commitment will be made rather than assumed.

**No version is supported, because none has been released.** Nihil is
pre-implementation. A supported-version policy arrives with the first release.

## Disclosure

A report stays private for **90 days from receipt, or until a fix ships,
whichever comes first**. After that you are free to publish, whatever state the
fix is in. The clock is there to bind the maintainer, not you: ninety days
without a fix on a project this size means it has been archived or handed on,
and you should not be the one kept quiet by that.

## Credit and the record

Every fixed flaw gets a published GitLab security advisory, a CVE requested from
MITRE, and an entry in the project's changelog. The advisory and the changelog
entry **name you**, unless you would rather they did not — say so and they will
not.

## What counts as a vulnerability

A subject obtaining something policy never declared into it, or anything that
weakens the model without the line that weakens it being written.

Out of scope: a flaw inside a subject explicitly declared `unconfined`, a kernel
bug beneath the shared-kernel boundary, and the costs the specification already
accepts. The threat model is the full boundary and it governs —
<https://nihil.nixipi.dev/foundations/threat-model.html>.

The disclosure process itself is specified in the book, under
[Method → Security disclosure](https://nihil.nixipi.dev/method/security.html).
