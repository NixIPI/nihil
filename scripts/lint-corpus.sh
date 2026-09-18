#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Jaxxen

# Every quote in the book is an excerpt of a decision recorded in docs/corpus,
# and this is where that claim is checked: the words, the provenance class, and
# the fact that the book and the corpus cover each other exactly.
#
# The conversation archives the corpus was extracted from are never committed,
# so this check reads nothing but the repository. `nihil-corpus verify` is the
# other half, for whoever holds an archive.
#
# Matching an excerpt through recorded fixes and marked cuts is more than shell
# should be asked to do, so the work is a small Rust tool and this script is the
# way CI calls it.

set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

if ! command -v nihil-corpus >/dev/null 2>&1; then
    echo "corpus: nihil-corpus is not on PATH; run this inside 'nix develop'" >&2
    exit 1
fi

exec nihil-corpus check --root .
