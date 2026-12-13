# Releasing

Both channels use the [Package workflow](../.github/workflows/package.yml). It builds Nicol with Nix, signs the app with Developer ID and the hardened runtime, submits it to Apple for notarisation and staples the ticket before creating the final ZIP. It then signs, notarises and staples the DMG separately.

## Nightly

[Nightly](../.github/workflows/nightly.yml) checks `main` every six hours and skips a scheduled build when the published feed already identifies the current commit. To build immediately, run **Actions → Nightly → Run workflow** on `main`. A manual run publishes a [nightly prerelease](https://github.com/x-ryoppippi/nicol/releases/tag/nightly) even if the commit has already been built.

The [Nightly on merge workflow](../.github/workflows/nightly-on-merge.yml) also runs Nightly when a pull request labelled `nightly` is merged into the default branch, or when that label is added after the merge.

## Stable

1. A push to `main` lets [tagpr](../.github/workflows/tagpr.yml) open or update the release pull request. Review its changes and the proposed [version](../VERSION).
2. Merge the release pull request to create the version tag and start packaging. The workflow generates release notes with changelogithub and publishes the [stable release](https://github.com/x-ryoppippi/nicol/releases/latest).
3. Check both the packaging and Homebrew jobs. Publication happens first, so a failed tap update can leave a valid release available for download.

Each release contains `Nicol-macos-arm64.zip`, `Nicol-macos-arm64.dmg` and `update.json`. The feed contains the ZIP's SHA-256. The [tap update script](../scripts/homebrew-tap.nu) writes the stable version and checksum to [the stable cask](https://github.com/x-ryoppippi/homebrew-tap/blob/main/Casks/nicol.rb). The [nightly cask](https://github.com/x-ryoppippi/homebrew-tap/blob/main/Casks/nicol@nightly.rb) checks the signing team before installation.

## Verify a download

In a fresh directory containing the three downloaded files, use macOS with the Xcode command line tools and `jq`.

```sh
jq -r '.sha256 + "  Nicol-macos-arm64.zip"' update.json | shasum -a 256 -c -
ditto -x -k Nicol-macos-arm64.zip .
codesign --verify --deep --strict --verbose=2 Nicol.app
xcrun stapler validate Nicol.app
spctl --assess --type execute --verbose=2 Nicol.app
codesign --verify --strict --verbose=2 Nicol-macos-arm64.dmg
xcrun stapler validate Nicol-macos-arm64.dmg
spctl --assess --type open --context context:primary-signature --verbose=2 Nicol-macos-arm64.dmg
```

Gatekeeper should report `accepted` and `source=Notarized Developer ID` for both. Open the DMG and repeat the app checks on the copy inside the mounted image. Packaging can change Finder metadata even when the executable is identical.

## Release app

The release GitHub App needs access to Nicol and [the Homebrew tap](https://github.com/x-ryoppippi/homebrew-tap). The workflows read these GitHub Actions secrets.

| Purpose                          | Secret names                                       | Expected input                                                                           |
| -------------------------------- | -------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Release PR, tags and tap updates | `RELEASE_APP_CLIENT_ID`, `RELEASE_APP_PRIVATE_KEY` | GitHub App client ID and private key                                                     |
| Developer ID signing             | `DEVELOPER_ID_P12`, `DEVELOPER_ID_P12_PASSWORD`    | Base64-encoded PKCS#12 file containing the certificate and private key, and its password |
| Apple notarisation               | `NOTARY_KEY`, `NOTARY_KEY_ID`, `NOTARY_ISSUER`     | Original contents of the App Store Connect team key file (`.p8`), key ID and issuer ID   |
