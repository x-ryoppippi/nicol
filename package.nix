{
  pkgs,
  crane,
  lib,
  nushell,
  oxipng,
  python3Packages,
  resvg,
  runCommand,
  rustToolchain,
  stdenvNoCC,
}:
let
  version = lib.strings.trim (lib.fileContents ./VERSION);
  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./rustfmt.toml
      ./VERSION
      ./src
    ];
  };
  craneLib = (crane.mkLib pkgs).overrideScope (
    _: prev: {
      buildDepsOnly = args: prev.buildDepsOnly (args // { version = "0.0.0"; });
      cargo = rustToolchain;
      rustc = rustToolchain;
      clippy = rustToolchain;
      rustfmt = rustToolchain;
    }
  );
  cargoVendorDir = craneLib.vendorCargoDeps { inherit src; };
  commonArgs = {
    pname = "nicol";
    inherit src version cargoVendorDir;
    strictDeps = true;
  };
  releaseArgs = commonArgs // {
    CARGO_PROFILE = "release";
    cargoExtraArgs = "--locked";
    doCheck = false;
  };
  debugArgs = commonArgs // {
    CARGO_PROFILE = "dev";
    cargoExtraArgs = "--locked";
  };
  releaseArtifacts = craneLib.buildDepsOnly releaseArgs;
  debugArtifacts = craneLib.buildDepsOnly debugArgs;
  lintAndTest = craneLib.mkCargoDerivation (
    debugArgs
    // {
      pname = "nicol-lint-and-test";
      cargoArtifacts = debugArtifacts;
      buildPhaseCargoCommand = ''
        cargo clippy --all-targets --locked -- -D warnings
      '';
      checkPhaseCargoCommand = "cargo test --locked";
      doCheck = true;
      doInstallCargoArtifacts = false;
      installPhaseCommand = "touch $out";
    }
  );
  metadata = {
    description = "Nicol ultra-lightweight macOS URL router and browser picker";
    license = lib.licenses.mit;
    maintainers = [ lib.maintainers.ryoppippi ];
    platforms = [ "aarch64-darwin" ];
  };
  binary = craneLib.buildPackage (
    releaseArgs
    // {
      cargoArtifacts = releaseArtifacts;
      passthru = {
        inherit commonArgs lintAndTest cargoVendorDir;
      };
      meta = metadata // {
        mainProgram = "nicol";
      };
    }
  );
  plist = runCommand "nicol-Info.plist" { } ''
    substitute ${./packaging/Info.plist} "$out" --subst-var-by version ${version}
  '';
  appIcon =
    runCommand "nicol.icns"
      {
        nativeBuildInputs = [
          nushell
          oxipng
          python3Packages.icnsutil
          resvg
        ];
      }
      ''
        nu --no-config-file ${./scripts/render-icon.nu} ${./packaging/icon.svg} "$out"
      '';
in
stdenvNoCC.mkDerivation {
  pname = "nicol-app";
  name = "Nicol.app";
  inherit version;
  dontUnpack = true;
  installPhase = ''
    mkdir -p "$out/Contents/MacOS" "$out/Contents/Resources"
    cp ${lib.getExe binary} "$out/Contents/MacOS/nicol"
    cp ${plist} "$out/Contents/Info.plist"
    cp ${appIcon} "$out/Contents/Resources/AppIcon.icns"
  '';
  passthru = {
    inherit binary plist appIcon;
  };
  meta = metadata;
}
