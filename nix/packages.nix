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
      default = pkgs.runCommand "nicol-${app.version}" { } ''
        mkdir -p "$out/Applications" "$out/bin"
        cp -R "${app}" "$out/Applications/Nicol.app"
        ln -s "../Applications/Nicol.app/Contents/MacOS/nicol" "$out/bin/nicol"
      '';
    in
    {
      _module.args = { inherit rustToolchain; };
      packages = {
        inherit app default;
        nicol = app.binary;
        changelogithub = pkgs.callPackage ./changelogithub { };
        rust-toolchain = rustToolchain;
      };
    };
}
