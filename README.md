<div align="center">
    <img src="./packaging/icon.svg" alt="Nicol icon" width="112" height="112">
    <h1>Nicol</h1>
    <p><em>Named after the <a href="https://en.wikipedia.org/wiki/Nicol_prism">Nicol prism</a> — an optical prism that splits one beam of light into separate paths.</em></p>
    <p><strong>Ultra-lightweight macOS URL router and browser picker, written in Rust + pure AppKit.</strong></p>
    <p>
        <a href="./docs/configuration.md">Configuration</a> ·
        <a href="https://github.com/x-ryoppippi/nicol/releases/latest">Download</a> ·
        <a href="./docs/inspiration.md">Inspiration</a> ·
        <a href="./docs/development.md">Development</a>
    </p>
</div>

## Why Nicol

- **0 MB when idle.** macOS launches Nicol on demand when you click a link; it routes the URL and exits after a short idle window (`~8.5 MB` active, `0 MB` at rest).
- **Configured in Pkl, evaluated in-process.** Write composable rules with variables, functions, and imports in `~/.config/nicol/config.pkl` — evaluated in ~4.3 ms via [pklr](https://github.com/jdx/pklr) with no external `pkl` CLI.
- **Native picker on demand.** Hold `Option` while clicking a link (or set `browser = "picker"`) to open a native `NSMenu` at the cursor with `1`–`9` shortcuts and `c` to copy the URL.
- **Clean URLs by default.** Strips common tracking query parameters (`utm_*`, `fbclid`, `gclid`, etc.) while keeping useful params like YouTube timestamps.
- **Pure AppKit.** No Electron, no SwiftUI, no Metal/GPU.

## Install

```sh
brew install --cask x-ryoppippi/tap/nicol
```

Or with Nix:

```sh
nix profile install github:x-ryoppippi/nicol
```

Requires an Apple silicon Mac running macOS 13 or later. You can also download `Nicol-macos-arm64.zip` from the [latest release](https://github.com/x-ryoppippi/nicol/releases/latest), or [build from source](./docs/development.md).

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

- [Configuration](./docs/configuration.md)
- [Inspiration & Performance](./docs/inspiration.md)
- [Development](./docs/development.md)
- [Releasing](./docs/releasing.md)

Inspired by [Finicky](https://github.com/johnste/finicky), [Velja](https://sindresorhus.com/velja), and [other projects](./docs/inspiration.md).

---

[MIT licence](./LICENSE) · [Contributing](./CONTRIBUTING.md) · [Sponsor](https://github.com/sponsors/ryoppippi)

## Sponsors

<p align="center">
    <a href="https://github.com/sponsors/ryoppippi">
        <img src="https://sponsors.ryoppippi.com/sponsors.png" alt="Sponsors">
    </a>
</p>
