{
  perSystem =
    {
      config,
      pkgs,
      rustToolchain,
      ...
    }:
    let
      rustWithEditorSupport = rustToolchain.override (old: {
        extensions = old.extensions ++ [
          "rust-src"
          "rust-analyzer"
        ];
      });
      formatters = with pkgs; [
        nufmt
        config.treefmt.build.wrapper
        typos
        oxfmt
        actionlint
        zizmor
        gitleaks
      ];
    in
    {
      devShells.default = pkgs.mkShell {
        inputsFrom = [ config.packages.linkmux ];
        packages =
          with pkgs;
          [
            rustWithEditorSupport
            nushell
            just
          ]
          ++ formatters
          ++ [ config.repo-hooks.runner ];
        inherit (config.repo-hooks) shellHook;
      };
    };
}
