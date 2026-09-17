#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Jaxxen

# Quotes are corrected for mechanics and nothing else. Typography is voice: an
# author who writes tight em-dashes—like this—is quoted that way, and a quote is
# never reflowed to match the surrounding prose.
#
# The spaced em-dash is a reliable signature of AI-written prose and the tight
# em-dash is the author's, which makes a spaced one inside a Stated quote
# evidence of tampering rather than a stylistic slip. It has been introduced by
# accident more than once, so it is checked mechanically rather than left to
# care.
#
# Spacing is matched with \p{Zs} rather than an enumerated list: a thin space,
# hair space or narrow no-break space around an em dash is the same corruption
# as an ASCII one, and the typographic variants are the ones most likely to
# appear. An em dash at a line boundary is line wrapping, not spacing, and is
# not a violation.
#
# Only Stated quotes are checked. A Selected quote is the assistant's own option
# text, so its typography is authentic as written.

set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

# Any Unicode space separator, or a tab, immediately either side of U+2014.
SPACED_DASH='[\p{Zs}\t]\x{2014}|\x{2014}[\p{Zs}\t]'

failures=0

report() {
    printf 'spaced em-dash in a Stated quote: %s\n' "$1" >&2
    printf '  %s\n' "$2" >&2
    failures=$((failures + 1))
}

# --- the AI notice must quote the author exactly -------------------------------
#
# The notice is a direct quotation of the decision that created it. Typeset in
# the AI's own hand it would contradict the sentence it is making.
# Matched as a misquotation rather than as an absent canonical string: the
# notice is split across two literals in the theme source, so the whole sentence
# never appears on one line and cannot be matched whole.
while IFS= read -r file; do
    printf 'AI notice misquoted in %s\n' "${file#./}" >&2
    printf '  expected: Documentation assisted by AI—fact-check from the quotes and the code.\n' >&2
    failures=$((failures + 1))
done < <(grep -rlP 'Documentation assisted by AI[\p{Zs}\t]' \
    --include='*.md' --include='*.js' --include='*.css' --include='*.rs' \
    --exclude-dir=book --exclude-dir=target --exclude-dir=.git . 2>/dev/null || true)

# --- Stated quotes in the data layer -------------------------------------------
for file in docs/data/*.toml; do
    [ -f "$file" ] || continue
    while IFS= read -r line; do
        report "$file" "$line"
    done < <(
        awk '
            /^\[provenance\]/             { inprov = 1; stated = 0; next }
            inprov && /^class = "Stated"/ { stated = 1; next }
            inprov && /^quote = """/      { inquote = 1; next }
            inquote {
                line = $0
                if (line ~ /"""$/) { inquote = 0; inprov = 0; sub(/"""$/, "", line) }
                if (stated) print line
                next
            }
            /^\[\[entry\]\]/ { inprov = 0 }
        ' "$file" | grep -P "$SPACED_DASH" || true
    )
done

# --- Stated quotes in chapters -------------------------------------------------
#
# A provenance block is a run of blockquote lines whose last line is an
# attribution. The class is read from that line, and the attribution itself is
# excluded — its leading em dash is the book's own punctuation, not the
# author's.
while IFS= read -r file; do
    while IFS= read -r line; do
        report "$file" "$line"
    done < <(
        awk '
            function flush(   i) {
                if (n > 0 && buf[n] ~ /^> —.*Stated/)
                    for (i = 1; i < n; i++) print buf[i]
                n = 0
            }
            /^>/ { buf[++n] = $0; next }
            { flush() }
            END { flush() }
        ' "$file" | grep -P "$SPACED_DASH" || true
    )
done < <(find docs/src -name '*.md' -type f -not -path '*/book/*')

if [ "$failures" -gt 0 ]; then
    printf '\n%d quote problem(s). Typography is voice: correct mechanics, never style.\n' \
        "$failures" >&2
    exit 1
fi

echo "quotes: ok"
