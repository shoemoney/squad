# Homebrew tap update verification — 2026-11-30

Tap branch: `chore/squad-v0.5.0` in `shoemoney/homebrew-tap`, commit `71addc6`.
Only `Formula/squad.rb` changed; installation, platform blocks, metadata and
formula tests retain their existing conventions. No default branch or tag was pushed.

## Formula diff

```diff
diff --git a/Formula/squad.rb b/Formula/squad.rb
index 7a48b97..6453e94 100644
--- a/Formula/squad.rb
+++ b/Formula/squad.rb
@@ -3,20 +3,20 @@
 class Squad < Formula
   desc "Terminal chat room for multiple language models through OpenRouter"
   homepage "https://github.com/shoemoney/squad"
-  version "0.2.1"
+  version "0.5.0"
   license "Apache-2.0"
 
   on_macos do
     on_arm do
-      url "https://github.com/shoemoney/squad/releases/download/v0.2.1/squad-cli-aarch64-apple-darwin.tar.xz"
-      sha256 "a2e99f9fa7814bc3326e7b0ba6d2a8e9f6276e04cd6ffc2655692484c2a73612"
+      url "https://github.com/shoemoney/squad/releases/download/v0.5.0/squad-cli-aarch64-apple-darwin.tar.xz"
+      sha256 "4d03797ccc4b3630e2a5932520771df14b89fb97206be1ae038439ae77f114bb"
     end
   end
 
   on_linux do
     on_intel do
-      url "https://github.com/shoemoney/squad/releases/download/v0.2.1/squad-cli-x86_64-unknown-linux-gnu.tar.xz"
-      sha256 "efca7a08574d2f456bf47430e13f0d12e880eff6e53570606da5fbb967136362"
+      url "https://github.com/shoemoney/squad/releases/download/v0.5.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz"
+      sha256 "0aed33f712fd100b774ee5d72df2ed4655ad82694de241b73c97d54d880d1694"
     end
   end
 
```

## Release asset validation

The latest stable GitHub release was still `v0.5.0` at verification. Both
per-archive checksum files were downloaded from that release. The following
archive requests returned HTTP 200; `sha256sum -c` passed for both downloads,
and their checksum values match the formula.

| Platform | Archive URL | Download size | Published SHA-256 |
| --- | --- | --- | --- |
| macOS arm64 | https://github.com/shoemoney/squad/releases/download/v0.5.0/squad-cli-aarch64-apple-darwin.tar.xz | 13,417,684 bytes | `4d03797ccc4b3630e2a5932520771df14b89fb97206be1ae038439ae77f114bb` |
| Linux x64 | https://github.com/shoemoney/squad/releases/download/v0.5.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz | 15,550,672 bytes | `0aed33f712fd100b774ee5d72df2ed4655ad82694de241b73c97d54d880d1694` |

`ruby -c` passed. Homebrew is absent on this Linux host, so `brew audit`,
`brew style`, installation and `brew test` were not run. Native macOS
installation remains unverified. No cargo builds were run.

## Dry-run output

`./scripts/update-homebrew-tap.sh v0.5.0 --dry-run` printed the following.
`cmp` confirmed it is byte-for-byte identical to the pushed tap formula.

```ruby
# Release template: dist/homebrew/render.py fills every @...@ placeholder.
# Rendered as an artifact only; publishing a tap requires the owner's decision.
class Squad < Formula
  desc "Terminal chat room for multiple language models through OpenRouter"
  homepage "https://github.com/shoemoney/squad"
  version "0.5.0"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "https://github.com/shoemoney/squad/releases/download/v0.5.0/squad-cli-aarch64-apple-darwin.tar.xz"
      sha256 "4d03797ccc4b3630e2a5932520771df14b89fb97206be1ae038439ae77f114bb"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/shoemoney/squad/releases/download/v0.5.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz"
      sha256 "0aed33f712fd100b774ee5d72df2ed4655ad82694de241b73c97d54d880d1694"
    end
  end

  def install
    bin.install "squad"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/squad --version")
    assert_match "doctor", shell_output("#{bin}/squad --help")
  end
end
```

## Automation verification

- Shellcheck passed for `setup.sh` and every `scripts/*.sh` file.
- Actionlint 1.7.12 passed for CI, Release and the reusable tap workflow.
- Offline fixture tests passed for dry-run isolation, tag and API prerelease
  handling, missing assets, malformed hashes, wrong checksum filenames, invalid
  arguments, missing token, stale releases, real local Git branch/commit/push,
  PR creation, retry reuse and an already-current tap. CI runs these on Linux
  and macOS alongside the existing installer checks.
- Cargo-dist 0.34.0 `plan` passed without building. Its `generate --check` passed
  with the documented CI exception for the invalid `$/` workflow path it emits.
- Cross-repository authenticated publishing was tested with local Git fixtures,
  not a live automation token. A future stable release run remains to verify
  GitHub secret configuration and live PR creation.

See [maintainer setup](../homebrew.md) for the publishing choice, exact token
permissions, prerelease policy, recovery and cargo-dist generator workaround.
