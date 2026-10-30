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
# A commitment is `C-<6 hex>`: a promise the project makes to somebody outside it
# rather than something an implementer builds, so it carries no area label — the
# prefix already says what kind of statement it is. A derived statement is
# `D-<6 hex>` and is cited rather than defined, since what it records lives in
# the corpus.
#
# All five prefixes — N-, C- and the corpus's Q-, O- and D- — draw from one
# pool, so that matching on the six digits alone stays unambiguous anywhere in
# the book. Q- is the author's own words and O- is the text of an option they
# chose, which the assistant wrote.
#
# A definition is a bolded identifier at the head of a requirement block. Any
# other occurrence is a reference.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

src="docs/src"
[ -d "$src" ] || { echo "requirement-ids: no $src" >&2; exit 1; }

id_re='N-[a-z0-9]+-[0-9a-f]{6}'
commitment_re='C-[0-9a-f]{6}'
derived_re='D-[0-9a-f]{6}'
failures=0

definitions="$(grep -rhoE "\*\*${id_re}\*\*" "$src" 2>/dev/null | tr -d '*' | sort || true)"
references="$(grep -rhoE "${id_re}" "$src" 2>/dev/null | sort -u || true)"
commitments="$(grep -rhoE "\*\*${commitment_re}\*\*" "$src" 2>/dev/null | tr -d '*' | sort || true)"
commitment_refs="$(grep -rhoE "${commitment_re}" "$src" 2>/dev/null | sort -u || true)"
derived_refs="$(grep -rhoE "${derived_re}" "$src" 2>/dev/null | sort -u || true)"

# --- the hex is the identity: no two definitions may share one -----------------
#
# Requirements and commitments are both definitions, so the pool they share is
# checked as one list rather than twice over.
all_definitions="$(printf '%s\n%s\n' "$definitions" "$commitments" | grep -v '^$' | sort || true)"
if [ -n "$all_definitions" ]; then
    dupes="$(printf '%s\n' "$all_definitions" | sed -E 's/^[NC]-([a-z0-9]+-)?//' | sort | uniq -d)"
    if [ -n "$dupes" ]; then
        while IFS= read -r hex; do
            printf 'duplicate identity %s, defined by:\n' "$hex" >&2
            printf '%s\n' "$all_definitions" | grep -- "-${hex}\$" | sed 's/^/  /' >&2
            failures=$((failures + 1))
        done <<< "$dupes"
    fi
fi

# --- every reference must resolve to a definition ------------------------------
if [ -n "$references" ]; then
    while IFS= read -r ref; do
        [ -n "$ref" ] || continue
        hex="${ref##*-}"
        if ! grep -q -- "-${hex}\$" <<< "$definitions"; then
            printf 'reference to undefined requirement: %s\n' "$ref" >&2
            failures=$((failures + 1))
            continue
        fi
        # Labels drift when a requirement moves area. Report so it gets repaired.
        canonical="$(grep -m1 -- "-${hex}\$" <<< "$definitions")"
        if [ "$ref" != "$canonical" ]; then
            printf 'stale area label: %s should read %s\n' "$ref" "$canonical" >&2
            failures=$((failures + 1))
        fi
    done <<< "$references"
fi

# --- every commitment reference must resolve to a definition -------------------
if [ -n "$commitment_refs" ]; then
    while IFS= read -r ref; do
        [ -n "$ref" ] || continue
        if ! grep -qx -- "$ref" <<< "$commitments"; then
            printf 'reference to undefined commitment: %s\n' "$ref" >&2
            failures=$((failures + 1))
        fi
    done <<< "$commitment_refs"
fi

# --- a derived statement is cited here and recorded in the corpus --------------
#
# nihil-corpus proves the two cover each other exactly. What is checked here is
# only that the key is shaped like one, so a typo is caught by the cheap check
# as well as the thorough one.
corpus_derived="$(grep -rhoE "key = .D-[0-9a-f]{6}." docs/corpus 2>/dev/null \
    | grep -oE 'D-[0-9a-f]{6}' | sort -u || true)"
if [ -n "$derived_refs" ]; then
    while IFS= read -r ref; do
        [ -n "$ref" ] || continue
        if ! grep -qx -- "$ref" <<< "$corpus_derived"; then
            printf 'derived statement cited but not recorded in docs/corpus: %s\n' "$ref" >&2
            failures=$((failures + 1))
        fi
    done <<< "$derived_refs"
fi

# --- a quotation's key comes from the same pool --------------------------------
#
# A corpus key is `Q-<6 hex>`, drawn from the pool requirement identifiers use,
# so that matching on the hex alone stays unambiguous everywhere in the book.
# nihil-corpus checks the corpus against itself; what is checked here is that no
# requirement has taken a hex a quotation already holds.
corpus="$(grep -rhoE 'key = .[QOD]-[0-9a-f]{6}.' docs/corpus 2>/dev/null \
    | grep -oE '[0-9a-f]{6}' | sort -u || true)"
if [ -n "$corpus" ] && [ -n "$all_definitions" ]; then
    while IFS= read -r hex; do
        [ -n "$hex" ] || continue
        if grep -q -- "-${hex}\$" <<< "$all_definitions"; then
            printf 'identifier reuses a corpus key hex: %s\n' "$hex" >&2
            failures=$((failures + 1))
        fi
    done <<< "$corpus"
fi

# --- a retired hex stays spent --------------------------------------------------
#
# Until Nihil first runs, a replaced requirement is removed rather than
# superseded, and docs/data/retired.toml is the only thing left carrying its
# hex. Anything wearing that hex again — a requirement, a commitment or a corpus
# key, since the pool is shared — would make a search for the retired
# identifier land on something new.
retired="$(grep -E '^identifier = ' docs/data/retired.toml 2>/dev/null \
    | grep -oE '[NCQOD]-([a-z0-9]+-)?[0-9a-f]{6}' | grep -oE '[0-9a-f]{6}$' | sort -u || true)"
if [ -n "$retired" ]; then
    spent="$(printf '%s\n%s\n' \
        "$(printf '%s\n' "$all_definitions" | grep -oE '[0-9a-f]{6}$' || true)" \
        "$corpus" | grep -v '^$' | sort -u || true)"
    while IFS= read -r hex; do
        [ -n "$hex" ] || continue
        if grep -qx -- "$hex" <<< "$spent"; then
            printf 'identifier wears a retired hex: %s (docs/data/retired.toml)\n' "$hex" >&2
            failures=$((failures + 1))
        fi
    done <<< "$retired"
fi

if [ "$failures" -gt 0 ]; then
    printf '\n%d requirement identifier problem(s).\n' "$failures" >&2
    exit 1
fi

count="$(printf '%s' "$definitions" | grep -c . || true)"
promises="$(printf '%s' "$commitments" | grep -c . || true)"
quotes="$(printf '%s' "$corpus" | grep -c . || true)"
echo "requirement-ids: ok (${count} requirement(s), ${promises} commitment(s), ${quotes} corpus key(s) reserved)"
