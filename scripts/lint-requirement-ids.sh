#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Jaxxen

# Requirement identifiers are `N-<area>-<6 hex>`. The hex is the identity: it is
# allocated randomly, must be unique across the whole book, and is never reused.
# The area label is mutable and decorative, so everything here matches on the hex
# alone — a definition reading `N-isolation-94fd30` and a reference elsewhere
# reading `N-provision-94fd30` are the same requirement, and the mismatched label
# is reported so it can be repaired rather than silently diverging.
#
# A definition is a bolded identifier at the head of a requirement block. Any
# other occurrence is a reference.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

src="docs/src"
[ -d "$src" ] || { echo "requirement-ids: no $src" >&2; exit 1; }

id_re='N-[a-z0-9]+-[0-9a-f]{6}'
failures=0

definitions="$(grep -rhoE "\*\*${id_re}\*\*" "$src" 2>/dev/null | tr -d '*' | sort || true)"
references="$(grep -rhoE "${id_re}" "$src" 2>/dev/null | sort -u || true)"

# --- the hex is the identity: no two definitions may share one -----------------
if [ -n "$definitions" ]; then
    dupes="$(printf '%s\n' "$definitions" | sed -E 's/^N-[a-z0-9]+-//' | sort | uniq -d)"
    if [ -n "$dupes" ]; then
        while IFS= read -r hex; do
            printf 'duplicate identity %s, defined by:\n' "$hex" >&2
            printf '%s\n' "$definitions" | grep -- "-${hex}\$" | sed 's/^/  /' >&2
            failures=$((failures + 1))
        done <<< "$dupes"
    fi
fi

# --- every reference must resolve to a definition ------------------------------
if [ -n "$references" ]; then
    while IFS= read -r ref; do
        [ -n "$ref" ] || continue
        hex="${ref##*-}"
        if ! printf '%s\n' "$definitions" | grep -q -- "-${hex}\$"; then
            printf 'reference to undefined requirement: %s\n' "$ref" >&2
            failures=$((failures + 1))
            continue
        fi
        # Labels drift when a requirement moves area. Report so it gets repaired.
        canonical="$(printf '%s\n' "$definitions" | grep -m1 -- "-${hex}\$")"
        if [ "$ref" != "$canonical" ]; then
            printf 'stale area label: %s should read %s\n' "$ref" "$canonical" >&2
            failures=$((failures + 1))
        fi
    done <<< "$references"
fi

# --- a quotation's key comes from the same pool --------------------------------
#
# A corpus key is `Q-<6 hex>`, drawn from the pool requirement identifiers use,
# so that matching on the hex alone stays unambiguous everywhere in the book.
# nihil-corpus checks the corpus against itself; what is checked here is that no
# requirement has taken a hex a quotation already holds.
corpus="$(grep -rhoE 'key = .Q-[0-9a-f]{6}.' docs/corpus 2>/dev/null \
    | grep -oE '[0-9a-f]{6}' | sort -u || true)"
if [ -n "$corpus" ] && [ -n "$definitions" ]; then
    while IFS= read -r hex; do
        [ -n "$hex" ] || continue
        if printf '%s\n' "$definitions" | grep -q -- "-${hex}\$"; then
            printf 'requirement reuses a corpus key hex: %s\n' "$hex" >&2
            failures=$((failures + 1))
        fi
    done <<< "$corpus"
fi

if [ "$failures" -gt 0 ]; then
    printf '\n%d requirement identifier problem(s).\n' "$failures" >&2
    exit 1
fi

count="$(printf '%s' "$definitions" | grep -c . || true)"
quotes="$(printf '%s' "$corpus" | grep -c . || true)"
echo "requirement-ids: ok (${count} defined, ${quotes} corpus key(s) reserved)"
