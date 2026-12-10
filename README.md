# `Nicol`

#### Named after the [_Nicol prism_](https://en.wikipedia.org/wiki/Nicol_prism) — an optical prism that splits one beam of light into separate paths.

Ultra-lightweight macOS URL router & browser picker written in Rust + pure AppKit (`objc2-app-kit`).
No Electron, no SwiftUI, no Metal/GPU.

- **0 MB when idle** by default (launches on link click, routes, exits after `idle_exit_seconds`; ~9 MB while active).
- Rule-based routing by host glob, path, regex, and source app (`~/.config/nicol/config.pkl`, evaluated in-process with `pklr` — no external `pkl` CLI required).
- Native `NSMenu` browser picker at cursor (`Option` + click or `browser = "picker"`), with `1`–`9` shortcuts and **Copy URL** (`c`).
- Optional lightweight tracking parameter stripping (`utm_*`, `fbclid`, `gclid`, etc.).

## Install

```sh
# Homebrew (macOS arm64)
brew install --cask x-ryoppippi/tap/nicol

# Build via Nix
nix build .#app
cp -R result /Applications/Nicol.app
codesign --force --deep --sign - /Applications/Nicol.app

# Or build via Cargo
just bundle
cp -R target/bundle/Nicol.app /Applications/
```

Then set **Nicol** as your default web browser in **System Settings → Desktop & Dock → Default web browser**.

## CLI Usage

```sh
# Generate ~/.config/nicol/config.pkl with your installed browsers
nicol init

# List detected browsers and bundle IDs
nicol browsers

# Dry-run routing rules
nicol test "https://www.figma.com/file/123?utm_source=slack"

# Open a URL (add --picker to force the menu)
nicol open "https://example.com" --picker
```

## Docs

- [Configuration](docs/configuration.md)
- [Inspiration & Performance](docs/inspiration.md)

## Development

```sh
nix develop
just ci-check
just ci-build
just fmt
```
