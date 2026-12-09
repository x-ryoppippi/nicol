set lazy
set positional-arguments

rust_checks := "app lint-and-test"
system := `nix eval --impure --raw --expr builtins.currentSystem`

[private]
default:
    @just --list

build:
    nix build .#app

# Every flake check except the Rust builds
ci-check:
    #!/usr/bin/env bash
    set -euo pipefail
    checks=()
    for name in $(nix eval --raw .#checks.{{ system }} --apply 'checks: toString (builtins.attrNames checks)'); do
      case " {{ rust_checks }} " in
        *" $name "*) ;;
        *) checks+=(".#checks.{{ system }}.$name") ;;
      esac
    done
    nix build --no-link "${checks[@]}"

# Clippy, tests, and the app bundle
ci-build:
    nix build --no-link {{ prepend('.#checks.' + system + '.', rust_checks) }}
    nix build .#app

# Build and ad-hoc sign Linkmux.app into target/bundle/Linkmux.app
bundle:
    ./scripts/bundle.sh

# Hold a pull request title to Conventional Commits
pr-title-check title:
    ./scripts/commit-title.nu title -- "$1"

formatter:
    nix build --no-link .#formatter.{{ system }}

fmt:
    nix fmt
