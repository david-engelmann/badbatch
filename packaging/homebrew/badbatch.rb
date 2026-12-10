class Badbatch < Formula
  desc "Walks stamped artifacts downstream of a bad run to plan recalls"
  homepage "https://david-engelmann.github.io/badbatch/"
  version "0.2.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/badbatch/releases/download/v0.2.0/badbatch-v0.2.0-aarch64-apple-darwin.tar.gz"
      sha256 "31814de1643faf49ededa8b0cccffebbeff5101575bb5b85a09799695e5dd0bf"
    else
      url "https://github.com/david-engelmann/badbatch/releases/download/v0.2.0/badbatch-v0.2.0-x86_64-apple-darwin.tar.gz"
      sha256 "12e549ac1f7749fad246b3c8108dde8188f9404ab44ffc60a495582f2ebc1f03"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/badbatch/releases/download/v0.2.0/badbatch-v0.2.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "695c19e37c4d8fc2a2e8a98dfcbff83d166fb05dc8e38efbf9a61803c8ff3906"
    else
      url "https://github.com/david-engelmann/badbatch/releases/download/v0.2.0/badbatch-v0.2.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "f77eb0ea1a203d9c14f5d386a8a27657841a7208835ea20b65b3e5d909481401"
    end
  end

  def install
    bin.install "badbatch"
  end

  test do
    assert_match "badbatch #{version}", shell_output("#{bin}/badbatch --version")
  end
end
