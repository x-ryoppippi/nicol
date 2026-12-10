{ inputs, ... }:
{
  flake.packages.x86_64-linux.rust-toolchain = import ./rust-toolchain.nix {
    rust-bin = inputs.rust-overlay.lib.mkRustBin { } inputs.nixpkgs.legacyPackages.x86_64-linux;
  };

  perSystem =
    { pkgs, ... }:
    let
      rustToolchain = import ./rust-toolchain.nix {
        rust-bin = inputs.rust-overlay.lib.mkRustBin { } pkgs;
      };
      app = pkgs.callPackage ../package.nix {
        inherit rustToolchain;
        inherit (inputs) crane;
      };
      default = pkgs.runCommand "linkmux-${app.version}" { } ''
        mkdir -p "$out/Applications" "$out/bin"
        cp -R "${app}" "$out/Applications/Linkmux.app"
        ln -s "../Applications/Linkmux.app/Contents/MacOS/linkmux" "$out/bin/linkmux"
      '';
    in
    {
      _module.args = { inherit rustToolchain; };
      packages = {
        inherit app default;
        linkmux = app.binary;
        rust-toolchain = rustToolchain;
      };
    };
}
