# Performance and Architecture

Nicol is designed to stay invisible in both latency and memory footprint.

## Zero Memory at Rest

macOS LaunchServices launches the registered default URL handler on demand whenever a link is clicked. Instead of staying resident in the background all day, Nicol routes the URL and exits cleanly after a short idle window (`idleExitSeconds = 3` by default).

- **Idle footprint**: `0 MB` (process is not running)
- **Active footprint**: `~8.5 MB` physical footprint (measured via `vmmap --summary` on Apple silicon)

## Pure AppKit

Nicol is written in Rust directly against macOS AppKit and Foundation via [`objc2`](https://github.com/madsmtm/objc2), with no Electron, no SwiftUI `AttributeGraph`, and no Metal/GPU renderer. Even the on-demand browser picker is a single native `NSMenu` opened at the cursor rather than a custom window.

## In-Process Pkl Evaluation

Configuration (`~/.config/nicol/config.pkl`) is evaluated in-process using [`pklr`](https://github.com/jdx/pklr) (`native-io` feature only, without HTTP or async runtimes). Because no external `pkl` CLI subprocess or IPC bridge is spawned, cold-start evaluation and routing completes in **~4.3 ms** (median, measured end-to-end with `nicol test` on Apple silicon).
