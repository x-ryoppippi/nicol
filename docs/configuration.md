# Configuration

New to Nicol? [Install the app and try a rule](./README.md#try-your-first-rule) before exploring all the options.

Nicol is configured in [Pkl](https://pkl-lang.org/) and evaluated in-process with [pklr](https://github.com/jdx/pklr) (no external `pkl` binary required). Changes take effect on the next clicked link without restarting anything.

## File Location

Nicol looks for its configuration file in the following order:

1. `$NICOL_CONFIG`
2. `$XDG_CONFIG_HOME/nicol/config.pkl`
3. `~/.config/nicol/config.pkl`

If no file exists, Nicol falls back to its built-in defaults. You can generate a starter file populated with your installed browsers using:

```sh
nicol init
```

Both `camelCase` (recommended, idiomatic Pkl) and `snake_case` property names are accepted.

## Top-Level Options

| Property              | Alias                   | Type               | Default              | Description                                                                                                                     |
| --------------------- | ----------------------- | ------------------ | -------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `defaultBrowser`      | `default_browser`       | `String`           | `"com.apple.Safari"` | Fallback target when no rule matches. Accepts a Bundle ID, an absolute `.app` path, or `"picker"`.                              |
| `pickerModifier`      | `picker_modifier`       | `String`           | `"option"`           | Modifier key held while clicking a link to force the picker menu: `"option"`, `"command"`, `"shift"`, `"control"`, or `"none"`. |
| `idleExitSeconds`     | `idle_exit_seconds`     | `Int`              | `3`                  | Seconds to stay alive after handling the last URL before exiting (`0` stays resident; `> 0` keeps idle memory at 0 MB).         |
| `stripTrackingParams` | `strip_tracking_params` | `Boolean`          | `true`               | Strip common tracking query parameters before routing and opening.                                                              |
| `browsers`            | —                       | `Listing<Browser>` | `[]`                 | Browsers shown in the picker menu. When empty, installed `https://` handlers are auto-discovered.                               |
| `rules`               | —                       | `Listing<Rule>`    | `[]`                 | Routing rules evaluated top-to-bottom; the first matching rule wins.                                                            |

### Tracking Parameter Stripping

When `stripTrackingParams = true`, Nicol removes:

- Any `utm_*` parameter
- `fbclid`, `gclid`, `dclid`, `gbraid`, `wbraid`, `mc_cid`, `mc_eid`, `igshid`, `ref_src`, `ref_url`
- `si` on YouTube and Spotify URLs
- `s` and `t` on X / Twitter URLs (preserving YouTube `?t=` timestamps and `?s=` search queries on other sites)

## Browsers

Each entry in `browsers` controls an item in the native `NSMenu` picker (`1`–`9` keyboard shortcuts are assigned automatically in order, plus `c` to copy the cleaned URL):

| Property   | Alias       | Type     | Description                                                                                               |
| ---------- | ----------- | -------- | --------------------------------------------------------------------------------------------------------- |
| `name`     | —           | `String` | Display label shown in the picker menu.                                                                   |
| `bundleId` | `bundle_id` | `String` | macOS Bundle ID (e.g. `"com.ardia.browser"`) or absolute `.app` path (e.g. `"/Applications/Safari.app"`). |

To list all installed browsers and their Bundle IDs:

```sh
nicol browsers
```

## Routing Rules

Each entry in `rules` must specify `browser` plus at least one match condition. When multiple conditions are set on the same rule, **all** of them must match (logical AND).

| Property    | Alias        | Type              | Description                                                                                                                      |
| ----------- | ------------ | ----------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `browser`   | —            | `String`          | Target Bundle ID, `.app` path, or `"picker"` to open the picker menu.                                                            |
| `host`      | —            | `String?`         | Single host glob pattern (case-insensitive). `*.example.com` also matches bare `example.com`.                                    |
| `hosts`     | —            | `Listing<String>` | List of host glob patterns (matches if **any** pattern matches).                                                                 |
| `path`      | —            | `String?`         | Path prefix (e.g. `"/org/"`) or glob pattern when `*` / `?` is present (e.g. `"/org/*/issues"`).                                 |
| `urlRegex`  | `url_regex`  | `String?`         | Regular expression matched against the full (cleaned) URL.                                                                       |
| `sourceApp` | `source_app` | `String?`         | Bundle ID (or glob pattern, case-insensitive) of the frontmost app that triggered the link (e.g. `"com.tinyspeck.slackmacgap"`). |

## Complete Example

```pkl
// ~/.config/nicol/config.pkl
local ardia = "com.ardia.browser"
local safari = "com.apple.Safari"
local arc = "company.thebrowser.Browser"
local chrome = "com.google.Chrome"

defaultBrowser = ardia
pickerModifier = "option"
idleExitSeconds = 3
stripTrackingParams = true

browsers = new Listing {
  new { name = "Ardia"; bundleId = ardia }
  new { name = "Safari"; bundleId = safari }
  new { name = "Arc"; bundleId = arc }
  new { name = "Google Chrome"; bundleId = chrome }
}

rules = new Listing {
  // Open native desktop apps for matching domains
  new {
    hosts = new Listing { "*.figma.com" }
    browser = "com.figma.Desktop"
  }
  new {
    hosts = new Listing { "discord.com"; "discord.gg"; "discordapp.com" }
    browser = "com.hnc.Discord"
  }
  new {
    hosts = new Listing { "*.zoom.us" }
    browser = "us.zoom.xos"
  }
  new {
    hosts = new Listing { "music.apple.com" }
    browser = "com.apple.Music"
  }
  new {
    hosts = new Listing { "apps.apple.com"; "itunes.apple.com" }
    browser = "com.apple.AppStore"
  }

  // Always ask which browser to use for meeting links
  new {
    hosts = new Listing { "meet.google.com" }
    browser = "picker"
  }

  // Route GitHub links clicked in Slack to Safari
  new {
    sourceApp = "com.tinyspeck.slackmacgap"
    host = "github.com"
    path = "/my-org/*"
    browser = safari
  }
}
```

## Pkl Composition Tips

Because `config.pkl` is full Pkl, you can keep rules DRY with local helper functions or split work/personal rules across files:

```pkl
// ~/.config/nicol/config.pkl
import "work.pkl"

local chrome = "com.google.Chrome"
local function openHost(pattern: String, target: String) = new {
  host = pattern
  browser = target
}

defaultBrowser = "com.ardia.browser"

rules = new Listing {
  openHost("*.figma.com", "com.figma.Desktop")
  openHost("*.google.com", chrome)
  ...work.rules
}
```

## Testing Your Rules

Dry-run routing without opening any browser:

```sh
nicol test "https://www.figma.com/design/abc?utm_source=slack"
nicol test "https://github.com/my-org/repo" --source com.tinyspeck.slackmacgap
```

Test the native picker UI directly:

```sh
nicol open "https://example.com" --picker
```

## Home Manager (Nix)

If you installed Nicol through [Homebrew](./README.md#install), Home Manager can manage the configuration independently. Put `config.pkl` next to this module.

```nix
{ ... }:
{
  xdg.configFile."nicol/config.pkl".source = ./config.pkl;
}
```

Edit the source file and apply your Home Manager configuration. Avoid `nicol init --force` on a managed file.
