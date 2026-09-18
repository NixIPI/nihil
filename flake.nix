/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

{
  description = "Nihil — zero-trust tiling Wayland compositor";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = f:
        nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAllSystems (pkgs: rec {
        # The data-layer preprocessor. Renders docs/data/*.toml into the book so
        # no enumeration is ever hand-written into a chapter.
        nihil-mdbook = pkgs.rustPlatform.buildRustPackage {
          pname = "nihil-mdbook";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          buildAndTestSubdir = "docs/preprocessor";
          meta = {
            description = "mdBook preprocessor for Nihil's data layer";
            license = pkgs.lib.licenses.agpl3Plus;
          };
        };

        # Extracts the decisions the book quotes out of a conversation archive,
        # and checks every quote against them. The check needs no archive, which
        # is what lets CI run it.
        nihil-corpus = pkgs.rustPlatform.buildRustPackage {
          pname = "nihil-corpus";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          buildAndTestSubdir = "docs/corpus-tools";
          meta = {
            description = "Extracts and checks Nihil's decision corpus";
            license = pkgs.lib.licenses.agpl3Plus;
          };
        };

        book = pkgs.stdenv.mkDerivation {
          pname = "nihil-book";
          version = "0.1.0";
          # Wider than docs/ because it has to be: SECURITY.md is a chapter of
          # the book as well as the file GitLab and GitHub surface to reporters,
          # and the book includes the one copy rather than keeping a second.
          # Named explicitly so nothing else in the tree can reach a build that
          # renders the specification.
          src = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [ ./docs ./SECURITY.md ];
          };
          nativeBuildInputs = [ pkgs.mdbook nihil-mdbook ];
          buildPhase = ''
            runHook preBuild
            cd docs
            # A warning from mdBook means the specification renders wrong —
            # an unclosed tag swallowing a table cell, a broken link. Silent
            # corruption in a document the code is built from is not tolerable,
            # so warnings fail the build.
            mdbook build --dest-dir "$TMPDIR/book" 2>&1 | tee mdbook.log
            if grep -q ' WARN ' mdbook.log; then
              echo "" >&2
              echo "mdbook emitted warnings; the specification must render cleanly." >&2
              exit 1
            fi
            runHook postBuild
          '';
          installPhase = ''
            runHook preInstall
            cp -r "$TMPDIR/book" "$out"
            runHook postInstall
          '';
          meta.license = pkgs.lib.licenses.agpl3Plus;
        };

        default = book;
      });

      # `nix run .#docs` — serve the specification with live reload while
      # authoring. The preprocessor is on PATH, so {{#data}} directives render
      # exactly as they will in CI.
      apps = forAllSystems (pkgs:
        let
          serve = pkgs.writeShellScriptBin "nihil-docs" ''
            set -euo pipefail
            export PATH="${pkgs.lib.makeBinPath [
              pkgs.mdbook
              self.packages.${pkgs.stdenv.hostPlatform.system}.nihil-mdbook
            ]}:$PATH"
            if [ ! -f docs/book.toml ]; then
              echo "nihil: run this from the repository root" >&2
              exit 1
            fi
            exec mdbook serve docs "$@"
          '';
          app = { type = "app"; program = "${serve}/bin/nihil-docs"; };
        in
        {
          docs = app;
          default = app;
        });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [
            # The corpus check is a lint like any other, so it has to be on PATH
            # in the shell CI runs its lints in.
            self.packages.${pkgs.stdenv.hostPlatform.system}.nihil-corpus
          ] ++ (with pkgs; [
            mdbook
            cargo
            rustc
            rustfmt
            clippy
            taplo
            nixpkgs-fmt
            ripgrep
          ]);
          # Interactive only: `nix develop --command` is how CI invokes the
          # shell, and a banner on every job muddies the log.
          shellHook = ''
            if [ -t 1 ]; then
              echo "nihil — specification-first. The book is the source; the code implements it."
              echo "  mdbook serve docs       build and watch the specification"
              echo "  ./ci.sh                 run every job the pipeline defines"
              echo "  ./scripts/lint-all.sh   run the lints on their own"
            fi
          '';
        };
      });

      checks = forAllSystems (pkgs:
        let
          # The lint scripts resolve the repository root from their own location,
          # so they must run from a writable copy of the tree rather than from a
          # bare store path.
          lint = name: pkgs.runCommand "nihil-check-${name}"
            { nativeBuildInputs = [ pkgs.bash ]; } ''
            cp -r ${pkgs.lib.cleanSource ./.} src
            chmod -R +w src
            cd src
            bash "scripts/${name}.sh"
            touch "$out"
          '';
        in
        {
          book = self.packages.${pkgs.stdenv.hostPlatform.system}.book;

          # The corpus check reads the repository and nothing else, which is
          # what lets it run here at all: the conversation archives it was
          # extracted from are never committed.
          corpus = pkgs.runCommand "nihil-check-corpus"
            {
              nativeBuildInputs = [
                self.packages.${pkgs.stdenv.hostPlatform.system}.nihil-corpus
              ];
            } ''
            nihil-corpus check --root ${pkgs.lib.cleanSource ./.}
            touch "$out"
          '';

          spdx = lint "lint-spdx";
          requirement-ids = lint "lint-requirement-ids";
          quotes = lint "lint-quotes";
        });

      formatter = forAllSystems (pkgs: pkgs.nixpkgs-fmt);
    };
}
