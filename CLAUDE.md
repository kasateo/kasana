# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Crate layout, dependency direction, code rules and commit style live in AGENTS.md:

@AGENTS.md

## Commands

AGENTS.md lists the cargo commands. On this machine (Windows, PowerShell):

```sh
cargo test -p <crate> <test_name>                  # one test
cargo run --locked -p kasana                       # run the app
cargo build --release --locked -p kasana -p kasana-setup
scripts/package-windows.sh target/release dist     # installer, zip, SHA256SUMS (Git Bash)
```

- A pipe hides cargo's exit code. In Git Bash use `set -o pipefail` before `cargo ... | tail`.
- After the checkout is moved or renamed, build scripts keep the old absolute path
  (`cannot embed the windows icon`): `cargo clean -p kasana -p kasana-setup`.

## Shipping

- **Windows release:** `.\scripts\release.ps1 0.2.3 -Notes "What changed"`. It bumps the version,
  writes the changelog section, checks, commits and pushes `main`. `release.yml` then publishes
  `Kasana-Setup.exe` and installed copies update themselves. Releases are Windows only.
- **Linux and macOS:** on demand, `git push -f origin HEAD:desktop-build` (`desktop.yml`).
- **Android:** on demand, `git push -f origin HEAD:android-build` (`android.yml`).
- The asset names `Kasana-Setup.exe` and `SHA256SUMS` are what the updater reads. Never publish a
  separate release for another platform: the updaters follow the repository's latest release.

## Android

`android/` is a Jetpack Compose app over `crates/kasana-ffi` (UniFFI). It does not use gpui or the
desktop providers except Spotify: the FFI crate has its own provider code.
YouTube Music, TIDAL, SoundCloud, Subsonic, Jellyfin, Plex and local files are there, and Spotify
goes through the desktop `spotify` crate (`spotify_bridge.rs`). Apple Music and Deezer are only on
the desktop or partial on the phone, check before claiming otherwise.
