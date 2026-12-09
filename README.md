# Linkmux

Ultra-lightweight macOS URL router & browser picker written in Rust + pure AppKit (`objc2-app-kit`).
No Electron, no SwiftUI, no Metal/GPU.

- **0 MB when idle** by default (launches on link click, routes, exits after `idle_exit_seconds`; ~9 MB while active).
- Rule-based routing by host glob, path, regex, and source app (`~/.config/linkmux/config.pkl`, evaluated in-process with `pklr` — no external `pkl` CLI required).
- Native `NSMenu` browser picker at cursor (`Option` + click or `browser = "picker"`), with `1`–`9` shortcuts and **Copy URL** (`c`).
- Optional lightweight tracking parameter stripping (`utm_*`, `fbclid`, `gclid`, etc.).

## Build & Install

```sh
# Build via Nix
nix build .#app
cp -R result /Applications/Linkmux.app
codesign --force --deep --sign - /Applications/Linkmux.app

# Or build via Cargo
just bundle
cp -R target/bundle/Linkmux.app /Applications/
```

Then set **Linkmux** as your default web browser in **System Settings → Desktop & Dock → Default web browser**.

## CLI Usage

```sh
# Generate ~/.config/linkmux/config.pkl with your installed browsers
linkmux init

# List detected browsers and bundle IDs
linkmux browsers

# Dry-run routing rules
linkmux test "https://www.figma.com/file/123?utm_source=slack"

# Open a URL (add --picker to force the menu)
linkmux open "https://example.com" --picker
```

## Docs

- [Inspiration & Performance](docs/inspiration.md)

## Development

```sh
nix develop
just ci-check
just ci-build
just fmt
```
