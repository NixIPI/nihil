#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Jaxxen

# Commit subjects take the form:
#
#     scope[(sub[, sub]...)][, scope...][!]: imperative lowercase summary
#
# Every scope must appear in the book's commit-scope table, read from the JSON
# copy in the pinned NixIPI spec ($NIXIPI_SPEC, set by the dev shell) — so the
# words used in history and the words used in the specification cannot drift
# apart.
#
# Usage: lint-commit-scopes.sh [<git-range>]   (default: HEAD~1..HEAD)

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

scopes_file="${NIXIPI_SPEC:?run this in the dev shell, which sets NIXIPI_SPEC}/books/nihil/data/scopes.json"
[ -f "$scopes_file" ] || { echo "commit-scopes: no $scopes_file" >&2; exit 1; }

valid="$(jq -r '.entry[].scope' "$scopes_file")"

known() {
    grep -qx -- "$1" <<< "$valid"
}

range="${1:-HEAD~1..HEAD}"
failures=0

check_subject() {
    local subject="$1"

    if [[ ! "$subject" =~ ^[a-z0-9,\ ()-]+!?:\  ]]; then
        printf 'malformed subject: %s\n' "$subject" >&2
        printf '  expected: scope[(sub[, sub]...)][, scope...][!]: summary\n' >&2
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

    # A scope may carry several sub-scopes — `docs(claude, contributing)` — so
    # the commas inside parentheses belong to the sub-scope list rather than
    # separating scopes. They are hidden before the head is split, and what is
    # checked is the scope itself: the sub-scope is convention while the parts
    # it would name are still being built.
    local flat
    flat="$(printf '%s' "$head" | awk '{
        depth = 0
        for (i = 1; i <= length($0); i++) {
            c = substr($0, i, 1)
            if (c == "(") depth++
            else if (c == ")") depth--
            else if (c == "," && depth > 0) c = "\037"
            printf "%s", c
        }
    }')"

    # A scope appears at most once in each form. `docs(x), docs(y)` is the same
    # scope twice and belongs in one pair of parentheses; `docs, docs` is noise.
    # Bare and parenthesised are different forms, so `docs, docs(claude)` — the
    # book's machinery and one of the root documents — is a real distinction and
    # stays legal.
    local bad=0
    local bare=" " subbed=" "
    local IFS=,
    for part in $flat; do
        part="${part# }"
        local name="${part%%(*}"
        if ! known "$name"; then
            printf 'unknown scope "%s" in: %s\n' "$name" "$subject" >&2
            bad=1
            continue
        fi
        if [ "$name" = "$part" ]; then
            if [[ "$bare" == *" $name "* ]]; then
                printf 'scope "%s" appears twice in: %s\n' "$name" "$subject" >&2
                bad=1
            fi
            bare+="$name "
        else
            if [[ "$subbed" == *" $name "* ]]; then
                printf 'scope "%s" carries sub-scopes twice in: %s\n' "$name" "$subject" >&2
                printf '  put them together: %s(one, another)\n' "$name" >&2
                bad=1
            fi
            subbed+="$name "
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
