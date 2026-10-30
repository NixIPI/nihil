<!-- SPDX-License-Identifier: AGPL-3.0-or-later
  -- Copyright (C) 2026 Jaxxen
  -->

# Commitment index

Every commitment the project makes to somebody outside it — what a vulnerability
reporter is promised, and what they are owed in return for reporting privately.
A commitment is `C-<6 hex>` and carries no area label: unlike a requirement, it
is not something an implementer builds, so there is no part of the system to
name.

A commitment that changes is handled exactly as a requirement is: removed and
[retired](../method/identifiers.md#retirement) until Nihil first runs, and
amended through the [Changelog](../changelog/index.md) from then on. That is
most of why they carry identifiers at all — a promise that changes should be
visible as a promise that changed.

This page is generated from the chapters themselves.

{{#index commitments}}
