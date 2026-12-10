set lazy
set positional-arguments

rust_checks := "app lint-and-test hawk changelogithub"
system := `nix eval --impure --raw --expr builtins.currentSystem`

[private]
default:
    @just --list

build:
    nix build .#app

# Every flake check except the Rust builds, so a new quick check runs here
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

# Clippy, tests, Hawk, and the app bundle
ci-build:
    nix build --no-link {{ prepend('.#checks.' + system + '.', rust_checks) }}
    nix build .#app

# The release bundle as a tarball, which keeps the executable bits upload-artifact drops
bundle-archive out="target/Nicol.app.tar.gz": build
    ./scripts/bundle-archive.nu "$@"

size-measure *args:
    ./scripts/size.nu measure result "$@"

size-report *args:
    ./scripts/size.nu report "$@"

warm-tests:
    cargo test --workspace --no-run --locked

# Whether the nightly at `repo` was already built from `head` (scripts/nightly.nu)
nightly-check repo head:
    ./scripts/nightly.nu "$@"

# Write the `channel` cask for `ref`, its published build at `repo`, into the Homebrew tap (scripts/homebrew-tap.nu)
homebrew-tap channel repo ref:
    ./scripts/homebrew-tap.nu "$@"

# Sign and package the app for `channel` into dist (scripts/package-app.nu)
package channel="nightly" identity="-":
    ./scripts/package-app.nu --channel "$1" --identity "$2"

# Sign with the Developer ID identity, notarise and package the app for `channel` (scripts/package-app.nu)
package-release channel:
    ./scripts/package-app.nu --channel "$1" --notarize

# Hold a pull request title to Conventional Commits (scripts/commit-title.nu title)
pr-title-check title:
    ./scripts/commit-title.nu title -- "$1"

# Create or update the live rulesets and Actions policies to match .github (scripts/repo-rules.nu apply)
repo-rules-apply *args:
    ./scripts/repo-rules.nu apply "$@"

# Show how the live rulesets and Actions policies differ from .github (scripts/repo-rules.nu diff)
repo-rules-diff *args:
    ./scripts/repo-rules.nu diff "$@"

hawk:
    ./scripts/hawk.nu

formatter:
    nix build --no-link .#formatter.{{ system }}

fmt:
    nix fmt
