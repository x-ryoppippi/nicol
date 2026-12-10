{
  perSystem =
    {
      config,
      pkgs,
      rustToolchain,
      ...
    }:
    let
      inherit (config.packages) nicol;
      repoCheck =
        name: inputs: script:
        pkgs.runCommand name { nativeBuildInputs = [ pkgs.nushell ] ++ inputs; } ''
          cd ${./..}
          nu --no-config-file --commands ${pkgs.lib.escapeShellArg script}
          touch $out
        '';
    in
    {
      checks = {
        inherit (config.packages) app changelogithub;
        lint-and-test = nicol.lintAndTest;
        cargo-deny =
          pkgs.runCommand "nicol-cargo-deny"
            {
              nativeBuildInputs = [
                rustToolchain
                pkgs.cargo-deny
              ];
            }
            ''
              export HOME=$TMPDIR CARGO_HOME=$TMPDIR/cargo
              mkdir -p "$CARGO_HOME"
              cp ${nicol.cargoVendorDir}/config.toml "$CARGO_HOME/config.toml"
              cd ${nicol.commonArgs.src}
              cargo deny --offline --locked --config ${../deny.toml} check licenses
              touch "$out"
            '';
        treefmt-typos-report-only =
          pkgs.runCommand "nicol-treefmt-typos-report-only"
            { nativeBuildInputs = [ config.treefmt.build.wrapper ]; }
            ''
              export HOME=$TMPDIR
              mkdir repo
              cd repo
              touch flake.nix
              cp ${../typos.toml} typos.toml
              text='teh behaviour' # spellchecker:disable-line
              printf '%s\n' "$text" > notes.txt
              if treefmt --no-cache notes.txt; then
                echo "treefmt accepted a typo instead of reporting it" >&2
                exit 1
              fi
              if [ "$(cat notes.txt)" != "$text" ]; then
                echo "typos rewrote notes.txt: $(cat notes.txt)" >&2
                exit 1
              fi
              touch $out
            '';
        gitleaks = repoCheck "nicol-gitleaks" [ pkgs.gitleaks ] ''
          ^gitleaks detect --source . --config .gitleaks.toml --no-git --redact
        '';
        nushell-ide-check = repoCheck "nicol-nushell-ide-check" [ ] ''
          let errors = glob scripts/**/*.nu | each {|script|
            nu --no-config-file --ide-check 10 $script | complete | get stdout | lines | each { from json }
            | where severity? == "Error" | insert file $script
          } | flatten
          if ($errors | is-not-empty) {
            error make {msg: ($errors | select file message | to text)}
          }
        '';
      };
    };
}
