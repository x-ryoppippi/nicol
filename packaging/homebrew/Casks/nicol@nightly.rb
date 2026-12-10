cask "nicol@nightly" do
  version :latest
  sha256 :no_check

  url "https://github.com/x-ryoppippi/nicol/releases/download/nightly/Nicol-macos-arm64.zip"
  name "Nicol Nightly"
  desc "Ultra-lightweight macOS URL router and browser picker"
  homepage "https://github.com/x-ryoppippi/nicol"

  conflicts_with cask: "nicol"
  depends_on arch: :arm64
  depends_on macos: ">= :ventura"

  app "Nicol.app"
  binary "#{appdir}/Nicol.app/Contents/MacOS/nicol"

  preflight do
    system_command "/usr/bin/codesign",
                   args: [
                     "--verify",
                     "--deep",
                     "--strict",
                     "-R=anchor apple generic and certificate leaf[subject.OU] = \"M86FM2T8EX\"",
                     "#{staged_path}/Nicol.app",
                   ]
  end

  zap trash: [
    "~/.config/nicol",
  ]
end
