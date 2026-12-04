# LOCAL REHEARSAL ONLY: one platform; do not publish.
# Release template: dist/homebrew/render.py fills every @...@ placeholder.
# Rendered as an artifact only; publishing a tap requires the owner's decision.
class Squad < Formula
  desc "Terminal chat room for multiple language models through OpenRouter"
  homepage "https://github.com/shoemoney/squad"
  version "1.0.0"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "http://127.0.0.1:49337/squad-cli-aarch64-apple-darwin.tar.xz"
      sha256 "de3859c0d8ece86c6c03993badd4bdfcff81b7819ee5af98eb905846ee86cf18"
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
