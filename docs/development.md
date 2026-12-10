# Development

## Prerequisites

- Apple silicon Mac (macOS 13+)
- [Nix](https://nixos.org/) with flakes enabled

## Dev Shell and Hooks

```sh
nix develop
```

Entering the dev shell loads the pinned Rust toolchain (`rust-toolchain.toml`), `just`, `nushell`, formatters, and sets up the `hk` Git hooks (`pre-commit`, `commit-msg`, `pre-push`).

## Commands

- `just build` — build `Nicol.app` via Nix (`nix build .#app`)
- `just ci-check` — run all non-Rust flake checks (`treefmt-check`, `treefmt-typos-report-only`, `cargo-deny`, `gitleaks`, `nushell-ide-check`, `changelogithub`)
- `just ci-build` — run `clippy -D warnings`, `cargo test`, and build `Nicol.app` via Nix
- `just bundle` — build and ad-hoc sign `target/bundle/Nicol.app` with Cargo
- `just fmt` — run `nix fmt` (`rustfmt`, `nixfmt`, `deadnix`, `statix`, `oxfmt`, `actionlint`, `zizmor`, `nufmt`, `typos`, `comment-lint`)

## Local Testing

```sh
cargo test
./result/Contents/MacOS/nicol browsers
./result/Contents/MacOS/nicol test "https://www.figma.com/design/abc?utm_source=slack"
./result/Contents/MacOS/nicol open "https://example.com" --picker
```
