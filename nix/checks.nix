{ inputs, ... }:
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
        inherit (nicol) licences hawk;
        lint-and-test = nicol.lintAndTest;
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
        dependency-cache-keys = import ./tests/dependency-cache-keys.nix {
          inherit pkgs rustToolchain;
          inherit (inputs) crane;
          inherit (nicol) commonArgs vendored;
          inherit (config.packages) cargo-hawk;
        };
        homebrew-tap = repoCheck "nicol-homebrew-tap" [
          pkgs.gitMinimal
        ] "nu scripts/tests/homebrew-tap.nu";
        nightly = repoCheck "nicol-nightly" [ ] "nu scripts/tests/nightly.nu";
        size = repoCheck "nicol-size" [ ] "nu scripts/tests/size.nu";
        renovate = repoCheck "nicol-renovate" [ ] "nu scripts/tests/renovate.nu";
        commit-title = repoCheck "nicol-commit-title" [ ] "nu scripts/tests/commit-title.nu";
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
