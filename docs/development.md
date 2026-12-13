# Development

## Prerequisites

- Apple silicon Mac (macOS 13+)
- [Nix](https://nixos.org/) with flakes enabled

## Build the app

From a checkout of Nicol, enter the development shell and build the app.

```sh
nix develop
just build
./result/Contents/MacOS/nicol --help
```

The shell provides the pinned Rust toolchain, `just`, Nushell and the formatters. It also sets up the `hk` Git hooks. The `result` symlink points to the app bundle.

For the command line alone, use `nix profile add github:x-ryoppippi/nicol#nicol`. To register Nicol as the default browser, [install the app](./README.md#install).

## Checks and packaging

- `just fmt` formats the repository with treefmt.
- `just ci-check` runs the Nix, formatting, licence and script checks.
- `just ci-build` runs Clippy, the Rust tests and Hawk, and builds the app and changelog tool.
- `just package` recreates `dist/` with a nightly app, ZIP, DMG and update feed. It uses an ad hoc signature and does not submit anything to Apple or publish a release.

See the [release workflow](./releasing.md) for Developer ID signing and notarisation.

## Local Testing

```sh
cargo test
./result/Contents/MacOS/nicol browsers
./result/Contents/MacOS/nicol test "https://www.figma.com/design/abc?utm_source=slack"
./result/Contents/MacOS/nicol open "https://example.com" --picker
```
