/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

{
  description = "Nihil — zero-trust tiling Wayland compositor";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    nixipi-spec = {
      url = "github:nixipi/nixipi-spec";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, nixipi-spec }:
    let
      lib = nixpkgs.lib;
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      bookFor = pkgs: nixipi-spec.packages.${pkgs.stdenv.hostPlatform.system}.nihil;
    in
    {
      packages = forAllSystems (pkgs: rec {
        book = bookFor pkgs;
        default = book;
      });

      apps = forAllSystems (pkgs:
        let
          serve = pkgs.writeShellScriptBin "nihil-book" ''
            exec ${pkgs.darkhttpd}/bin/darkhttpd ${bookFor pkgs} --addr 127.0.0.1 --port 3000 "$@"
          '';
        in
        {
          default = {
            type = "app";
            program = "${serve}/bin/nihil-book";
            meta.description = "Serve Nihil's book, at the pinned NixIPI spec, on 127.0.0.1:3000";
          };
        });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            jq
            nixpkgs-fmt
            reuse
            ripgrep
            shellcheck
          ];
          NIXIPI_SPEC = nixipi-spec;
          # Interactive only: `nix develop --command` is how CI invokes the
          # shell, and a banner on every job muddies the log.
          shellHook = ''
            if [ -t 1 ]; then
              echo "nihil — specification-first. The book is the source; the code implements it."
              echo "  nix run                 serve the book at the pinned NixIPI spec"
              echo "  ./ci.sh                 run every job the pipeline defines"
              echo "  ./scripts/lint-all.sh   run the lints on their own"
            fi
          '';
        };
      });

      checks = forAllSystems (pkgs: {
        book = bookFor pkgs;

        # The lint resolves the repository root from its own location, so it
        # runs from a writable copy of the tree rather than a bare store path.
        spdx = pkgs.runCommand "nihil-check-spdx" { nativeBuildInputs = [ pkgs.bash ]; } ''
          cp -r ${lib.cleanSource ./.} src
          chmod -R +w src
          cd src
          bash scripts/lint-spdx.sh
          touch "$out"
        '';

        shellcheck = pkgs.runCommand "nihil-check-shellcheck" { nativeBuildInputs = [ pkgs.shellcheck ]; } ''
          shellcheck ${./ci.sh} ${./scripts}/*.sh
          touch "$out"
        '';
      });

      formatter = forAllSystems (pkgs: pkgs.nixpkgs-fmt);
    };
}
