# Contributing to Kasana

Bug reports, ideas and pull requests are welcome. For anything big, open an issue first so we
can agree on the direction before you spend time on it.

## Building

```sh
cargo build --release -p kasana
cargo test --workspace
```

The toolchain is pinned in `rust-toolchain.toml`; rustup installs it automatically. Linux needs the
development packages listed in `.github/workflows/ci.yml`.

## Pull requests

- Keep a change focused and describe what it does and why.
- Run `cargo fmt --all` and `cargo check --workspace` before pushing.
- Add a line to the `Unreleased` section of `CHANGELOG.md` for anything users will notice.
- Kasana is GPL-3.0-or-later. By contributing you agree your work is released under the same licence.

Questions and ideas are welcome on [Discord](https://discord.gg/vsRY7ABUDN).
