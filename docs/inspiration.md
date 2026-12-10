# Inspiration

## Why Nicol

Nicol grew out of years of using [Finicky](https://github.com/johnste/finicky) and then [Velja](https://sindresorhus.com/velja) by Sindre Sorhus.

- **Finicky** came first: keeping browser routing rules as code in dotfiles made it effortless to send specific domains (like Apple or Google Meet) to the right browser and version-control every change.
- **Velja** replaced it as a daily driver for years and showed how polished macOS browser routing can feel: matching by domain or source app, stripping tracking parameters automatically, and popping up a quick browser picker with a modifier key when needed.

Nicol brings those two ideas together as a minimal, open-source utility configured in [Pkl](https://pkl-lang.org/), built reproducibly with Nix, and tailored for a workflow where routing happens quietly in the background and the picker is only needed occasionally.

## The Name

Named after the [Nicol prism](https://en.wikipedia.org/wiki/Nicol_prism), invented by Scottish physicist William Nicol in 1828 — an optical calcite prism that splits a single incoming beam of light into separate paths. Nicol does the same for links on macOS.

## Performance and Footprint

A full-featured, always-resident macOS app with a rich SwiftUI settings window, browser profile discovery, large tracking-rule lists, and crash reporting naturally holds onto memory over multi-day uptimes (often ~80–90 MB of physical footprint from heap retention and SwiftUI's `AttributeGraph`). That trade-off makes complete sense for a polished general-purpose GUI app, though it is more than needed when you only use a few routing rules.

Nicol trades GUI breadth for minimal resource usage:

- **0 MB when idle**: macOS LaunchServices launches the default URL handler on demand when a link is clicked. Nicol routes the URL and exits after a short idle window (`idleExitSeconds = 3` by default), so it consumes zero memory while unused.
- **~8.5 MB active footprint**: Built directly on AppKit (`objc2-app-kit`) with no Electron, no SwiftUI, and no Metal/GPU renderer. Even the browser picker is a single native `NSMenu` opened at the cursor rather than a custom window.
- **~4.3 ms end-to-end routing with Pkl**: Configuration is evaluated in-process using [pklr](https://github.com/jdx/pklr) (`native-io` only), avoiding the subprocess startup and IPC overhead of invoking an external `pkl` CLI on every click.

## Projects it builds on

- [Finicky](https://github.com/johnste/finicky) was my first macOS URL router and proved how great it is to manage browser routing rules as code in dotfiles.
- [Velja](https://sindresorhus.com/velja) was my daily driver after Finicky and set the bar for macOS browser routing, modifier-key picking, and clean URLs. Nicol's UX and feature set are directly inspired by using it every day.
- [Pkl](https://pkl-lang.org/) and [pklr](https://github.com/jdx/pklr) make it possible to write composable, typed configuration with variables and imports while keeping evaluation purely in-process in Rust.
- [objc2](https://github.com/madsmtm/objc2) provides direct Rust bindings to macOS AppKit and Foundation without a runtime bridge.
