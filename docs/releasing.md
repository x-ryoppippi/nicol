# Releasing

Releases are automated through [tagpr](https://github.com/Songmu/tagpr), [changelogithub](https://github.com/antfu/changelogithub), and GitHub Actions.

## Release Flow

1. Pushes to `main` trigger [.github/workflows/tagpr.yml](../.github/workflows/tagpr.yml), which opens or updates a release pull request bumping `VERSION` (based on `.tagpr`).
2. Review the proposed version in `VERSION` (edit it on the release branch to override the version if needed) and merge the release PR.
3. Merging the release PR causes `tagpr` to create the `v<version>` tag and call [.github/workflows/release.yml](../.github/workflows/release.yml):
   - Builds `Nicol.app` via Nix on `blacksmith-12vcpu-macos-26`
   - Ad-hoc signs and archives `Nicol-macos-arm64.zip`
   - Generates release notes from Conventional Commits via `nix run .#changelogithub` and uploads the archive to the GitHub Release
   - Updates `Casks/nicol.rb` in [`x-ryoppippi/homebrew-tap`](https://github.com/x-ryoppippi/homebrew-tap) with the new version and SHA-256

## Required Secrets

Configure the `x-ryoppippi-release` GitHub App on the repository with:

- `RELEASE_APP_CLIENT_ID`
- `RELEASE_APP_PRIVATE_KEY`
