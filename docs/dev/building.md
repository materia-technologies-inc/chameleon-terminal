# Building ChamTerm

## 1. The toolchain

ChamTerm builds with the Materia standard: Rust `1.100.1`, Node `26.13.1`, pnpm `12.24.0`. They are named in
`rust-toolchain.toml`, `.node-version` and `package.json`'s `packageManager`.

- **On a Materia machine,** chameleon's startup script has installed them already.
- **Elsewhere,** install rustup (it reads `rust-toolchain.toml` and fetches the pinned Rust on the first build), Node
  `26.13.1`, and pnpm through Corepack: `corepack enable`.

## 2. Operating system packages

| Operating system | Needs |
| :--------------- | :---- |
| Windows | Visual Studio Build Tools with "Desktop development with C++", and WebView2 (part of Windows 11) |
| macOS | Xcode command line tools: `xcode-select --install` |
| Linux (Debian, Ubuntu) | `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev` |
| Linux (Fedora) | `sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel libxdo-devel` and the "C Development Tools and Libraries" group |

## 3. The Chameleon license token

The frontend build fetches a Chameleon license grant, so it needs your own build token in `CHAMELEON_LICENSE_TOKEN`
(see `CONTRIBUTING.md`). Without it the build stops with `CHAMELEON0001`. How to create a token and set the variable
on each operating system: <https://chameleonui.io/get-started/installation#license-your-build>.

## 4. Build and run

```sh
pnpm install
pnpm tauri dev      # a development window, reloading as the frontend changes
pnpm tauri build    # installers under target/release/bundle/
```

On Windows, run these in PowerShell, not Git Bash.

## 5. Checks

The same checks CI runs:

```sh
pnpm check                                          # TypeScript
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
