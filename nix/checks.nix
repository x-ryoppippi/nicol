{
  perSystem =
    { config, pkgs, ... }:
    let
      inherit (config.packages) linkmux;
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
        inherit (config.packages) app;
        lint-and-test = linkmux.lintAndTest;
        gitleaks = repoCheck "linkmux-gitleaks" [ pkgs.gitleaks ] ''
          ^gitleaks detect --source . --config .gitleaks.toml --no-git --redact
        '';
        nushell-ide-check = repoCheck "linkmux-nushell-ide-check" [ ] ''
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
