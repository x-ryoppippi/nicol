# Using Nicol

Nicol handles links that macOS would normally send to your default browser. You can test a rule before changing your default browser.

## Install

Nicol runs on Apple silicon Macs with macOS 13 or later. Homebrew installs both the app and the `nicol` command.

```sh
brew install --cask x-ryoppippi/tap/nicol
```

For a manual install, download the [latest release](https://github.com/x-ryoppippi/nicol/releases/latest). Open the DMG and drag **Nicol** into **Applications**, or unzip the ZIP and move **Nicol.app** there. Both downloads contain the same signed and notarised app.

If you installed the app manually, use its bundled command in the examples below. This alias lasts for the current terminal session.

```sh
alias nicol='/Applications/Nicol.app/Contents/MacOS/nicol'
```

## Try your first rule

With no configuration file, Nicol opens links in Safari. To choose another browser, list the available bundle IDs and create a starter file.

```sh
nicol browsers
nicol init
```

`nicol init` prints the file path and leaves an existing file untouched. Check `defaultBrowser` in the generated file. Nicol picks the first browser in the list, which may be a previous link router.

To use Safari by default and ask which browser to use for Google Meet, set `defaultBrowser` and `rules` in `~/.config/nicol/config.pkl` as shown below. If you already have rules, add the new entry to your list.

```pkl
defaultBrowser = "com.apple.Safari"

rules = new Listing {
  new { host = "meet.google.com"; browser = "picker" }
}
```

Run a dry test. This prints the cleaned link and the matching rule without opening a browser.

```sh
nicol test 'https://meet.google.com/abc-defg-hij?utm_source=calendar'
```

```text
url:      https://meet.google.com/abc-defg-hij
decision: ShowPicker
rule:     #0
```

Rules start at `#0`. The first matching rule wins. See the [configuration reference](./configuration.md) for routing by app, path or URL pattern.

## Make Nicol your default browser

1. In **System Settings → Desktop & Dock → Default web browser**, choose **Nicol**.
2. Click a link in an app that uses the system browser, such as Notes. Hold **Option** while clicking to show the picker for any link.
3. In the picker, press **1** to **9** to choose a browser, or **c** to copy the cleaned URL.

Nicol has no menu bar icon. It reads your configuration on each link and quits after three idle seconds by default. If a link opens in an unexpected app, run `nicol test` with the same URL. For a rule that depends on the calling app, include its bundle ID with `--source`.

## Nightly builds

The [nightly prerelease](https://github.com/x-ryoppippi/nicol/releases/tag/nightly) tracks `main`. To install it on a Mac without Nicol, run the following command.

```sh
brew install --cask x-ryoppippi/tap/nicol@nightly
```

The two casks share the same app path and configuration file. To switch from stable to nightly, run `brew uninstall --cask nicol` first. To switch back, uninstall `nicol@nightly` and run the [stable install command](#install). Avoid `--zap` if you want to keep your configuration.

## More documentation

- [Configuration](./configuration.md) covers browser IDs, routing rules, tracking parameters and Home Manager.
- [Development](./development.md) explains how to build and test Nicol with Nix.
- [Releasing](./releasing.md) covers signing, notarisation, download verification and Homebrew updates.
- [Performance and architecture](./performance.md) explains how the app handles links and exits.
- [Inspiration](./inspiration.md) traces Nicol's origins and its name.
