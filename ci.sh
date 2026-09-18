#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Jaxxen

# Local CI — runs the SAME jobs as .gitlab-ci.yml by pulling each job's `script:`
# straight out of that file, so the command list lives in exactly one place. No
# check is defined here. Run before proposing a commit.
#
# Deploy jobs are skipped: they need Cloudflare credentials and they publish.
# So is any job carrying `rules:`, which exists for a pipeline this is not —
# lint:commit-scopes runs against a merge request's target branch.
#
# Safety: these `script:` lines execute as your user with NO sandbox. If the
# pipeline differs from the trusted remote, the commands are shown and
# confirmation is required first, so an unreviewed edit to .gitlab-ci.yml cannot
# run behind your back.
#
# `--inputs-from .` resolves nixpkgs#yq against this flake's locked nixpkgs, so
# the tool is hash-pinned to flake.lock rather than fetched from the registry.

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"

pipeline=.gitlab-ci.yml

jobs() {
    nix run --inputs-from . nixpkgs#yq -- -r "$1" "$pipeline"
}

# A job is anything that is not a template and carries a script or extends one.
# It runs here when its stage is lint or build and no `rules:` restrict it to a
# pipeline that does not exist locally. A deploy job takes its stage from the
# template it extends, which is why the two lists are complements rather than
# separate stage tests.
job='to_entries[]
  | select(.key | startswith(".") | not)
  | select(.value | type == "object")
  | select(.value.script or .value.extends)'
here='((.value.stage == "lint" or .value.stage == "build") and (.value.rules | not))'

steps=$(jobs "$job | select($here) | \"echo; echo \\\"» \\(.key)\\\"\n\" + (.value.script | join(\"\n\"))")
skipped=$(jobs "$job | select($here | not) | .key")

# Gate: if the pipeline deviates from the trusted remote, show what runs first.
ref=origin/main
if git rev-parse --verify --quiet "$ref" >/dev/null &&
    ! git diff --quiet "$ref" -- "$pipeline"; then
    echo "⚠  $pipeline differs from $ref — these commands will run as $(whoami):"
    printf '%s\n' "----------------------------------------" "$steps" "----------------------------------------"
    [ -t 0 ] || {
        echo "refusing to auto-run a modified pipeline non-interactively."
        exit 1
    }
    read -rp "Proceed? [y/N] " reply
    [ "$reply" = y ] || [ "$reply" = Y ] || {
        echo "aborted."
        exit 1
    }
fi

bash -euo pipefail <<<"$steps"

echo
if [ -n "$skipped" ]; then
    echo "skipped, needing a pipeline of their own: $(echo "$skipped" | tr '\n' ' ')"
fi
echo "✓ local CI passed"
