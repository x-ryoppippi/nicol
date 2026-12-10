{
  pkgs,
  crane,
  cargo-about,
  cargo-hawk,
  cargo-deny,
  inter,
  lib,
  linkFarm,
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
  commonArgs = {
    pname = "nicol";
    inherit src version;
  };
  vendored = import ./nix/cargo-vendor.nix {
    craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;
  };
  noticeTexts = linkFarm "nicol-notice-texts" { };
  artifacts = import ./nix/cargo-artifacts.nix {
    inherit
      pkgs
      rustToolchain
      crane
      commonArgs
      vendored
      cargo-hawk
      ;
  };
  metadata = {
    description = "Nicol ultra-lightweight macOS URL router and browser picker";
    license = lib.licenses.mit;
    maintainers = [ lib.maintainers.ryoppippi ];
    platforms = [ "aarch64-darwin" ];
  };
  binary = artifacts.cargoBinary.overrideAttrs {
    passthru = artifacts // {
      inherit commonArgs licences;
      inherit vendored;
    };
    meta = metadata // {
      mainProgram = "nicol";
    };
  };
  licences =
    runCommand "nicol-licences"
      {
        nativeBuildInputs = [
          rustToolchain
          cargo-about
          cargo-deny
          nushell
        ];
      }
      ''
        nu --no-config-file ${./packaging/notices.nu} "$out" ${src} \
          ${vendored}/config.toml ${./deny.toml} ${./packaging/third-party.toml} ${noticeTexts}
      '';
  plist = runCommand "nicol-Info.plist" { } ''
    substitute ${./packaging/Info.plist} "$out" --subst-var-by version ${version}
  '';
  icns =
    name: svg:
    runCommand name
      {
        nativeBuildInputs = [
          nushell
          oxipng
          python3Packages.icnsutil
          resvg
        ];
      }
      ''
        nu --no-config-file ${./scripts/render-icon.nu} ${svg} ${inter}/share/fonts "$out"
      '';
  appIcon = icns "nicol.icns" ./packaging/icon.svg;
  nightlyIcon = icns "nicol-nightly.icns" ./packaging/nightly-icon.svg;
in
stdenvNoCC.mkDerivation {
  pname = "nicol-app";
  name = "Nicol.app";
  inherit version;
  dontUnpack = true;
  dontFixup = true;

  installPhase = ''
    runHook preInstall
    ${lib.getExe nushell} --no-config-file ${./scripts/install-app.nu} \
      ${binary}/bin/nicol ${licences} ${plist} "$out" ${appIcon} ${nightlyIcon}
    runHook postInstall
  '';

  passthru = { inherit binary; };
  meta = metadata;
}
