def main [
    binary: path
    notices: path
    plist: path
    app: path
    icon: path
    nightly_icon: path
] {
    let contents = $app | path join Contents
    let executable = $contents | path join MacOS nicol
    let resources = $contents | path join Resources

    mkdir ($executable | path dirname) $resources
    ^install -m 755 $binary $executable
    ^install -m 644 $notices ($resources | path join Third-Party-Notices.txt)
    ^install -m 644 $icon ($resources | path join nicol.icns)
    ^install -m 644 $nightly_icon ($resources | path join nicol-nightly.icns)
    ^install -m 644 $plist ($contents | path join Info.plist)

    let linkage = ^/usr/bin/otool -L $executable | complete
    let lines = $linkage.stdout | lines
    let header = $lines | get 0? | default ''
    if $linkage.exit_code != 0 or not ($header | str ends-with ':') {
        let diagnostic = [$linkage.stderr $linkage.stdout] | str join | str trim
        error make {msg: $'Could not inspect linkage for ($executable): ($diagnostic)'}
    }
    let libraries = $lines | where {|line| $line | str starts-with (char tab) }
    if ($libraries | any {|line| $line | str contains '/nix/store/' }) {
        error make {msg: $'($executable) links to the Nix store'}
    }
    ^/usr/bin/codesign --force --sign - $app
    ^/usr/bin/codesign --verify --deep --strict $app
}
