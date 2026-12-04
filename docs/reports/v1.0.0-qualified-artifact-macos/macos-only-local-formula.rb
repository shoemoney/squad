# LOCAL REHEARSAL ONLY: one platform; do not publish.
# Release template: dist/homebrew/render.py fills every @...@ placeholder.
# Rendered as an artifact only; publishing a tap requires the owner's decision.
class Squad < Formula
  desc "Terminal chat room for multiple language models through OpenRouter"
  homepage "https://github.com/shoemoney/squad"
  version "0.9.0-beta.1"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "http://127.0.0.1:49195/squad-cli-aarch64-apple-darwin.tar.xz"
      sha256 "682e00e14efb842be96ba5952a9c6f406b5e8967573cee9295758cee936f6ee9"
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
