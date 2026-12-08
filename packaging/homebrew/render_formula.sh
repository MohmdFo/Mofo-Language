#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 4 ]; then
  echo "Usage: $0 <version> <sha_mac_arm64> <sha_mac_x86_64> <sha_linux_x86_64>" >&2
  exit 1
fi

VERSION="$1"
SHA_MAC_ARM64="$2"
SHA_MAC_X86_64="$3"
SHA_LINUX_X86_64="$4"

cat <<EOF
class Mofo < Formula
  desc "Static-typed, interpreted programming language inspired by Python"
  homepage "https://github.com/MohmdFo/Mofo-Language"
  version "${VERSION}"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/MohmdFo/Mofo-Language/releases/download/v#{version}/mofo-#{version}-aarch64-apple-darwin.tar.gz"
      sha256 "${SHA_MAC_ARM64}"
    end

    on_intel do
      url "https://github.com/MohmdFo/Mofo-Language/releases/download/v#{version}/mofo-#{version}-x86_64-apple-darwin.tar.gz"
      sha256 "${SHA_MAC_X86_64}"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/MohmdFo/Mofo-Language/releases/download/v#{version}/mofo-#{version}-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "${SHA_LINUX_X86_64}"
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
EOF
