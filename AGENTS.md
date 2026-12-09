# Linkmux

Ultra-lightweight macOS URL router & browser picker built with Rust and pure AppKit (`objc2-app-kit`).

## Commands

- `just build` — build `Linkmux.app` via Nix (`nix build .#app`)
- `just ci-check` — run non-Rust flake checks (treefmt, gitleaks, nushell checks)
- `just ci-build` — run clippy, tests, and build the `.app` bundle via Nix
- `just fmt` — run `nix fmt` (treefmt: rustfmt, nixfmt, deadnix, statix, oxfmt, actionlint, zizmor, nufmt, typos)

## Architecture

- `src/config.rs` — Pkl configuration (`~/.config/linkmux/config.pkl`, evaluated via `pklr`)
- `src/router.rs` — pure routing and tracking-parameter stripping logic (unit tested)
- `src/macos.rs` — AppKit URL handler (`application:openURLs:`), `NSMenu` picker, idle auto-exit
- `src/main.rs` — CLI subcommands + GUI entry point
