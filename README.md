<div align="center">
    <img src="./packaging/icon.svg" alt="Nicol icon" width="112" height="112">
    <h1>Nicol</h1>
    <p><em>Named after the <a href="https://en.wikipedia.org/wiki/Nicol_prism">Nicol prism</a> — an optical prism that splits one beam of light into separate paths.</em></p>
    <p><strong>The right browser or app for every link you click.</strong></p>
    <p>
        <a href="https://github.com/x-ryoppippi/nicol/releases/latest">Download</a> ·
        <a href="https://github.com/x-ryoppippi/nicol/releases/tag/nightly">Nightly</a>
    </p>
    <p>
        <a href="./docs/README.md">Docs</a> ·
        <a href="./docs/configuration.md">Configuration</a> ·
        <a href="./docs/performance.md">Performance</a> ·
        <a href="./docs/development.md">Development</a> ·
        <a href="./docs/releasing.md">Releasing</a>
    </p>
</div>

## Why Nicol

- **Always the right browser or app.** Open links in Ardia, Safari, Chrome, Figma, Discord, Zoom, or any Mac app based on the domain, path, URL pattern, or the app you clicked from.
- **Rules as code.** Write your routing rules in [Pkl](./docs/configuration.md) — easy to version in dotfiles and compose with variables, helper functions, and imports.
- **A picker only when you want one.** Hold `Option` while clicking a link (or set a rule to ask) to pick a browser right at your cursor with `1`–`9`, or press `c` to copy the URL.
- **Cleaner links automatically.** Removes common tracking parameters before the page opens while keeping useful ones like YouTube timestamps.
- **Out of your way.** No menu bar icon and zero memory used while idle — Nicol only runs when you click a link.

## Install

```sh
brew install --cask x-ryoppippi/tap/nicol
```

Requires an Apple silicon Mac running macOS 13 or later. You can also install the signed and notarised [DMG or ZIP](https://github.com/x-ryoppippi/nicol/releases/latest), try the [nightly build](./docs/README.md#nightly-builds) or [build with Nix](./docs/development.md).

[Try your first rule](./docs/README.md#try-your-first-rule) without opening a browser. When you're ready, choose **Nicol** in **System Settings → Desktop & Dock → Default web browser**.

Inspired by [Finicky](https://github.com/johnste/finicky), [Velja](https://sindresorhus.com/velja), and [other projects](./docs/inspiration.md).

---

[MIT licence](./LICENSE) · [Contributing](./CONTRIBUTING.md)

## Sponsors

<p align="center">
    <a href="https://github.com/sponsors/ryoppippi">
        <picture>
            <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/x-ryoppippi/.github/main/sponsors/sponsors.dark.svg">
            <img src="https://raw.githubusercontent.com/x-ryoppippi/.github/main/sponsors/sponsors.svg" alt="Sponsors">
        </picture>
    </a>
</p>

<p align="center">
    <a href="https://coderabbit.link/ryoppippi">CodeRabbit</a> ·
    <a href="https://blacksmith.sh">Blacksmith</a> ·
    <a href="https://github.com/sponsors/ryoppippi">Sponsor ryoppippi</a>
</p>
