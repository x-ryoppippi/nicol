{
  pkgs,
  rustToolchain,
  crane,
  commonArgs,
  vendored,
  cargo-hawk,
}:
let
  artifacts =
    version:
    import ../cargo-artifacts.nix {
      inherit
        pkgs
        rustToolchain
        crane
        vendored
        cargo-hawk
        ;
      commonArgs = commonArgs // {
        inherit version;
      };
    };
  dependencyOutputs = nicol: {
    release = nicol.releaseArtifacts.outPath;
    debug = nicol.debugArtifacts.outPath;
    hawk = nicol.hawkArtifacts.outPath;
  };
  current = dependencyOutputs (artifacts commonArgs.version);
  bumped = dependencyOutputs (artifacts "999.0.0");
in
assert current == bumped;
pkgs.runCommand "nicol-dependency-cache-keys" { } "touch $out"
