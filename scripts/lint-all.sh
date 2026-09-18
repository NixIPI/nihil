#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Jaxxen

# Every lint, in one command. The rest of CI — formatting, the flake checks
# and the book build — is driven from .gitlab-ci.yml by ./ci.sh.

set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

failures=0

run() {
    printf '\n== %s ==\n' "$1"
    if ! bash "scripts/$1"; then
        failures=$((failures + 1))
    fi
}

run lint-spdx.sh
run lint-requirement-ids.sh
run lint-quotes.sh
run lint-corpus.sh
run lint-commit-scopes.sh

printf '\n'
if [ "$failures" -gt 0 ]; then
    printf '%d check(s) failed.\n' "$failures" >&2
    exit 1
fi
printf 'all checks passed.\n'
