<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Security

Nihil is a policy enforcement point. A flaw that lets a subject reach beyond what
it was declared to have — or lets anything weaken the model without writing the
line that weakens it — is exactly what this project exists to prevent, and
reports of one are wanted.

## Reporting a vulnerability

Please do not open a public issue. Encrypt your report to the key below and send
it to the address bound to that key.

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

The disclosure process itself is specified in the book, under
[Method → Security disclosure](docs/src/method/security.md).
