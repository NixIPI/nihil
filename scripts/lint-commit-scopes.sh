#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Jaxxen

# Commit subjects take the form:
#
#     scope[, scope(sub)]...[!]: imperative lowercase summary
#
# Every scope must appear in docs/data/scopes.toml, which is also what the book
# renders — so the words used in history and the words used in the specification
# cannot drift apart.
#
# Usage: lint-commit-scopes.sh [<git-range>]   (default: HEAD~1..HEAD)

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

scopes_file="docs/data/scopes.toml"
[ -f "$scopes_file" ] || { echo "commit-scopes: no $scopes_file" >&2; exit 1; }

valid="$(grep -E '^scope = ' "$scopes_file" | sed -E 's/^scope = "(.*)"$/\1/')"

known() {
    printf '%s\n' "$valid" | grep -qx -- "$1"
}

range="${1:-HEAD~1..HEAD}"
failures=0

check_subject() {
    local subject="$1"

    if [[ ! "$subject" =~ ^[a-z0-9,\ ()-]+!?:\  ]]; then
        printf 'malformed subject: %s\n' "$subject" >&2
        printf '  expected: scope[, scope(sub)]...[!]: summary\n' >&2
        return 1
    fi

    local head="${subject%%:*}"
    head="${head%!}"
    local summary="${subject#*: }"

    if [[ ! "$summary" =~ ^[a-z] ]]; then
        printf 'summary must start lowercase: %s\n' "$subject" >&2
        return 1
    fi
    if [[ "$summary" =~ \.$ ]]; then
        printf 'summary must not end with a period: %s\n' "$subject" >&2
        return 1
    fi

    local bad=0
    local IFS=,
    for part in $head; do
        part="${part# }"
        part="${part%%(*}"
        if ! known "$part"; then
            printf 'unknown scope "%s" in: %s\n' "$part" "$subject" >&2
            bad=1
        fi
    done
    return "$bad"
}

if git rev-parse --git-dir >/dev/null 2>&1; then
    while IFS= read -r subject; do
        [ -n "$subject" ] || continue
        check_subject "$subject" || failures=$((failures + 1))
    done < <(git log --format='%s' "$range" 2>/dev/null || true)
else
    echo "commit-scopes: not a git repository, nothing to check"
    exit 0
fi

if [ "$failures" -gt 0 ]; then
    printf '\n%d commit subject(s) rejected.\n' "$failures" >&2
    exit 1
fi

echo "commit-scopes: ok"
