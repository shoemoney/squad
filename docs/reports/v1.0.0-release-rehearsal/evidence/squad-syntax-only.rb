# SYNTAX ONLY: synthetic release metadata; macOS SHA-256 is zero. DO NOT INSTALL OR PUBLISH.
# Release template: dist/homebrew/render.py fills every @...@ placeholder.
# Rendered as an artifact only; publishing a tap requires the owner's decision.
class Squad < Formula
  desc "Terminal chat room for multiple language models through OpenRouter"
  homepage "https://github.com/shoemoney/squad"
  version "1.0.0"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "https://github.com/shoemoney/squad/releases/download/v1.0.0/squad-cli-aarch64-apple-darwin.tar.xz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/shoemoney/squad/releases/download/v1.0.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz"
      sha256 "17d9d2a59f71a22752817006426e8d8272ef793f7e14a8a9d9c8d3b336328884"
    end
  end

  def install
    bin.install "squad"
    bash_completion.install "squad.bash" => "squad"
    zsh_completion.install "_squad"
    fish_completion.install "squad.fish"
    man1.install "squad.1"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/squad --version")
    assert_match "doctor", shell_output("#{bin}/squad --help")
  end
end
