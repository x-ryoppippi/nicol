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
    in
    {
      _module.args = { inherit rustToolchain; };
      packages = {
        inherit app;
        default = app;
        linkmux = app.binary;
        rust-toolchain = rustToolchain;
      };
    };
}
