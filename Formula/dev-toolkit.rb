class DevToolkit < Formula
  desc "Fast zero-bloat Rust Dev & CI CLI toolkit (loglens, envlint, doccheck, benchdiff, bountyfind, httpcheck)"
  homepage "https://github.com/VanoStrey/dev-toolkit"
  version "0.1.0"

  on_macos do
    on_arm do
      url "https://github.com/VanoStrey/dev-toolkit/releases/download/v0.1.0/dev-toolkit-v0.1.0-aarch64-apple-darwin.tar.gz"
      sha256 "4cb56ddba05a1bc2cfd2c307a63c207483ed7ec8715bc68375db08fe42a992a4"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/VanoStrey/dev-toolkit/releases/download/v0.1.0/dev-toolkit-v0.1.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "3ab859900357bb9691e7743ff38b59dbf86254b076737c450d83cb0fd535f35b"
    end
  end

  def install
    bin.install "loglens"
    bin.install "envlint"
    bin.install "doccheck"
    bin.install "benchdiff"
    bin.install "bountyfind"
    bin.install "httpcheck"
  end

  test do
    %w[loglens envlint doccheck benchdiff bountyfind httpcheck].each do |tool|
      assert_match tool, shell_output("#{bin}/#{tool} --help")
    end
  end
end
