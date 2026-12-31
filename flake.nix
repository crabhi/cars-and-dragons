{
  description = "Dungeon master MCP server";

  # The channel server rather than GitHub, because some networks only allow the former.
  inputs.nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      each = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      # `nix develop` gives everything needed to build, test and import the SRD.
      # Playtests also need the `claude` command, installed and logged in.
      devShells = each (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            clippy
            lld
            pre-commit
            rust-analyzer
            rustc
            rustfmt
            sqlite
            (python3.withPackages (p: [ p.pdfplumber p.pyyaml ]))
          ];
        };
      });

      packages = each (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "dm-server";
          version = "0.1.0";
          src = self;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "dm-server" ];
        };
      });
    };
}
