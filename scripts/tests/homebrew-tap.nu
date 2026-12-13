#!/usr/bin/env nix
#! nix shell --inputs-from ../.. nixpkgs#nushell --command nu --no-config-file

use std/assert
use ../homebrew-tap.nu [cask cask-change stable-cask]

const NIGHTLY = path self ../../packaging/homebrew/Casks/nicol@nightly.rb
const SHA = "5f327d066a481807aa537871dec4a401e834281d88ee585dcca4cc4040264826"

def feed [version, sha256]: nothing -> record {
    {
        version: $version
        build: 203
        url: $"https://github.com/x-ryoppippi/nicol/releases/download/v($version)/Nicol-macos-arm64.zip"
        sha256: $sha256
    }
}

def main [] {
    let template = "cask \"nicol\" do\n  url \"https://example.invalid\"\nend\n"
    assert equal (stable-cask $template (feed "1.0.0" $SHA) "v1.0.0") ([
        'cask "nicol" do'
        '  version "1.0.0"'
        $'  sha256 "($SHA)"'
        ""
        '  url "https://example.invalid"'
        "end"
        ""
    ] | str join "\n")

    assert error { stable-cask $template (feed "1.0.0" $SHA) "v1.0.1" }
    assert error { stable-cask $template (feed "1.0.0" null) "v1.0.0" }
    assert error { stable-cask $template (feed "1.0.0" "00") "v1.0.0" }
    assert error { stable-cask $template ({sha256: $SHA}) "v1.0.0" }
    assert error { stable-cask "cask \"nicol\" do\n  version \"1.0.0\"\nend\n" (feed "1.0.0" $SHA) "v1.0.0" }
    assert error { stable-cask "cask \"nicol\" do\n  sha256 :no_check\nend\n" (feed "1.0.0" $SHA) "v1.0.0" }
    assert error { stable-cask "cask \"other\" do\nend\n" (feed "1.0.0" $SHA) "v1.0.0" }

    let stable = cask stable "v1.0.0" (feed "1.0.0" $SHA)
    assert equal $stable.path "Casks/nicol.rb"
    assert (
        $stable.content
        | str contains $'  version "1.0.0"(char newline)  sha256 "($SHA)"'
    )
    assert ($stable.content | str contains 'app "Nicol.app"')
    assert equal $stable.message "feat(nicol): update to 1.0.0"

    let nightly = cask nightly "912be04539fb0590f9feaa7fa2a4ee0af5ebfafd"
    assert equal $nightly.path "Casks/nicol@nightly.rb"
    assert equal $nightly.content (open --raw $NIGHTLY)
    assert equal $nightly.message "chore(nicol@nightly): sync with Nicol 912be04"

    let previous = {path: $stable.path, sha: "previous"}
    let create = cask-change $nightly [$previous]
    assert equal $create {message: $nightly.message, content: ($nightly.content | encode base64)}
    assert equal (cask-change $nightly []) $create

    let change = cask-change $stable [$previous]
    assert equal $change.sha $previous.sha
    assert equal ($change.content | decode base64 | decode) $stable.content
    let current = {
        path: $nightly.path
        sha: ($nightly.content | ^git hash-object --stdin | str trim)
    }
    assert equal (cask-change $nightly [$previous $current]) {}
    assert error { cask-change $nightly [{path: $nightly.path}] }

    assert error { cask beta "v1.0.0" (feed "1.0.0" $SHA) }
}
