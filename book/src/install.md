# Installation and Verification

`badbatch` ships standalone binaries for Linux, macOS, and Windows alongside `cargo`, `cargo-binstall`, Homebrew, and GitHub Actions distribution paths.

## Prebuilt binaries with SHA-256 verification

On Linux and macOS, the shell installer downloads the release archive for `v0.2.0`, verifies its digest against `SHA256SUMS.txt`, and installs the binary.

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/badbatch/v0.2.0/install.sh | sh
```

On Windows PowerShell, use the native archive installer.

```powershell
irm https://raw.githubusercontent.com/david-engelmann/badbatch/v0.2.0/install.ps1 | iex
```

Check the installed binary version and confirm clean startup.

```sh
badbatch --version
```

The command prints `badbatch 0.2.0` and exits with status `0`.

## Cargo and Homebrew

Install with `cargo-binstall` to fetch the signed release archive directly, or compile from crates.io using Rust `1.91` or newer.

```sh
cargo binstall badbatch
cargo install badbatch --locked
```

Operators using Homebrew on macOS or Linux can install via the repository formula.

```sh
brew install david-engelmann/badbatch/badbatch
```

## GitHub Actions composite integration

Use the bundled composite action to run non-mutating recall checks or generate JSON triage artifacts inside CI workflows.

```yaml
- uses: david-engelmann/badbatch@v0.2.0
  with:
    stamp: artifacts/stamp.txt
    state: artifacts/current-state.txt
    starts: src/report.py
    format: plan
    json: "true"
```

## Shell completions

Generate native shell completions for `bash`, `zsh`, `fish`, or `powershell` directly from the binary with zero external runtime dependencies.

```sh
badbatch completions zsh > "${fpath[1]}/_badbatch"
```
