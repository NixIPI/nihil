#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Jaxxen

# Every source file must carry an SPDX identifier. README.md, LICENSE and
# Cargo manifests are exempt by rule; everything else is checked.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

exempt() {
    case "$1" in
        ./LICENSE | ./README.md | ./Cargo.toml | ./Cargo.lock) return 0 ;;
        */Cargo.toml | */Cargo.lock) return 0 ;;
        *) return 1 ;;
    esac
}

missing=0

while IFS= read -r file; do
    exempt "$file" && continue
    if ! grep -q 'SPDX-License-Identifier: AGPL-3.0-or-later' "$file"; then
        printf 'missing SPDX identifier: %s\n' "${file#./}" >&2
        missing=$((missing + 1))
    fi
done < <(
    find . \
        -type d \( \
            -name .git -o -name target -o -name book -o -name result -o -name public \
        \) -prune -o \
        -type f \( \
            -name '*.md' -o -name '*.nix' -o -name '*.rs' -o -name '*.sh' -o \
            -name '*.toml' -o -name '*.css' -o -name '*.js' -o -name '*.yml' -o \
            -name '.gitignore' \
        \) -print
)

if [ "$missing" -gt 0 ]; then
    printf '\n%d file(s) missing an SPDX identifier.\n' "$missing" >&2
    exit 1
fi

echo "spdx: ok"
