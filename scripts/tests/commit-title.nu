#!/usr/bin/env nix
#! nix shell --inputs-from ../.. nixpkgs#nushell --command nu --no-config-file

use std/assert
use ../commit-title.nu [subject problem]

def main [] {
    assert equal (problem 'feat(router): strip tracking query parameters') null
    assert equal (problem 'docs: explain Pkl configuration helpers') null
    assert equal (problem 'fix(macos)!: close idle picker automatically') null
    assert equal (problem 'build(deps): bump pklr to 6.1.0') null

    assert ((problem 'Add `pullfrog.yml` workflow') != null)
    assert ((problem 'feat:missing space') != null)
    assert ((problem 'feat: ') != null)
    assert ((problem 'feat:  double space') != null)
    assert ((problem 'feature(router): unknown type') != null)
    assert ((problem 'Feat(router): uppercase type') != null)
    assert ((problem 'feat(): empty scope') != null)
    assert ((problem 'feat(Router): uppercase scope') != null)
    assert ((problem 'feat(router, macos): two scopes') != null)

    assert equal (
        "\n# Please enter the commit message\nfix: keep the first line\n\nbody"
        | subject
    ) 'fix: keep the first line'
    assert equal ("# only comments\n" | subject) ''
    assert ((problem ("# only comments\n" | subject)) != null)
}
