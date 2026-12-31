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
      devShells = each (pkgs: {
        # `nix develop`: build, test and run playtests, which also need the `claude` command, installed
        # and logged in. SQLite is compiled in, and the Python scripts here use only the standard library.
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            clippy
            pre-commit
            python3
            rustc
            rustfmt
          ];
        };

        # `nix develop .#import`: only for tools/import_srd.py, which turns the SRD's PDF into pages.
        import = pkgs.mkShell {
          packages = [
            (pkgs.python3.withPackages (p: [
              # Its tests need pandas-stubs, and with it PySpark, Geos and hundreds of other packages.
              (p.pdfplumber.overridePythonAttrs { doCheck = false; })
              p.pyyaml
            ]))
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
