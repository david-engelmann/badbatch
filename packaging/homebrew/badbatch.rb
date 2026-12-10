class Badbatch < Formula
  desc "Walks stamped artifacts downstream of a bad run to plan recalls"
  homepage "https://david-engelmann.github.io/badbatch/"
  version "0.2.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/badbatch/releases/download/v0.2.0/badbatch-v0.2.0-aarch64-apple-darwin.tar.gz"
      sha256 "PENDING_RELEASE_SHA256"
    else
      url "https://github.com/david-engelmann/badbatch/releases/download/v0.2.0/badbatch-v0.2.0-x86_64-apple-darwin.tar.gz"
      sha256 "PENDING_RELEASE_SHA256"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/badbatch/releases/download/v0.2.0/badbatch-v0.2.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "PENDING_RELEASE_SHA256"
    else
      url "https://github.com/david-engelmann/badbatch/releases/download/v0.2.0/badbatch-v0.2.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "PENDING_RELEASE_SHA256"
    end
  end

  def install
    bin.install "badbatch"
  end

  test do
    assert_match "badbatch #{version}", shell_output("#{bin}/badbatch --version")
  end
end
