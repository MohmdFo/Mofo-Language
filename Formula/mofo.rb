# Rendered from packaging/homebrew/render_formula.sh.
# On each tagged release (`v*`), GitHub Actions attaches an updated `mofo.rb`
# with exact release SHA256 checksums; copy it here or into your `homebrew-mofo` tap.
class Mofo < Formula
  desc "Static-typed, interpreted programming language inspired by Python"
  homepage "https://github.com/MohmdFo/Mofo-Language"
  version "0.1.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/MohmdFo/Mofo-Language/releases/download/v#{version}/mofo-#{version}-aarch64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_AARCH64_APPLE_DARWIN_SHA256"
    end

    on_intel do
      url "https://github.com/MohmdFo/Mofo-Language/releases/download/v#{version}/mofo-#{version}-x86_64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_X86_64_APPLE_DARWIN_SHA256"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/MohmdFo/Mofo-Language/releases/download/v#{version}/mofo-#{version}-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "REPLACE_WITH_X86_64_UNKNOWN_LINUX_GNU_SHA256"
    end
  end

  def install
    bin.install "mofo"
    pkgshare.install "examples" if Dir.exist?("examples")
  end

  test do
    assert_match "Mofo Language #{version}", shell_output("#{bin}/mofo --version")
    (testpath/"hello.mofo").write("name: str = \"Homebrew\"\nprintf(name)\n")
    output = shell_output("#{bin}/mofo #{testpath}/hello.mofo")
    assert_match "Homebrew", output
  end
end
