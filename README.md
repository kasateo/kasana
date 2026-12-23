<div align="center">

<img src="./.github/readme-icon.svg" alt="" width="72" height="72">

<h1>Kasana</h1>

<p align="center">
  <a href="https://kasana.kasateo.lol">Website</a>
  ·
  <a href="https://github.com/kasateo/kasana/releases/latest">Download</a>
  ·
  <a href="./CHANGELOG.md">Changelog</a>
  ·
  <a href="https://discord.gg/vsRY7ABUDN">Discord</a>
  ·
  <a href="https://kasateo.lol">kasateo.lol</a>
  ·
  <a href="https://kasana.kasateo.lol/terms">Terms</a>
  ·
  <a href="https://kasana.kasateo.lol/privacy">Privacy</a>
</p>

[![Build](https://img.shields.io/github/actions/workflow/status/kasateo/kasana/ci.yml?style=flat-square&label=build)](https://github.com/kasateo/kasana/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/kasateo/kasana?style=flat-square&label=license&cacheSeconds=3600)](./COPYING)
[![Release](https://img.shields.io/github/v/release/kasateo/kasana?style=flat-square&label=release)](https://github.com/kasateo/kasana/releases/latest)
\
[![Discord](https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/vsRY7ABUDN)

### A fast native music player you can rearrange completely

Play your local library and stream from your favourite services,<br>
in one **native** app where every control sits exactly where you put it.

</div>

<div align="center">
    <table>
      <tr>
        <td colspan="2">
          <img width="1644" height="1022" alt="The now playing screen with synced lyrics" src="./.github/screenshots/now-playing.png" />
        </td>
      </tr>
      <tr>
        <td width="50%">
          <img width="1644" height="1022" alt="Home with quick picks and mixes" src="./.github/screenshots/home.png" />
        </td>
        <td width="50%">
          <img width="1644" height="1022" alt="Settings of the page for OBS" src="./.github/screenshots/stream.png" />
        </td>
      </tr>
      <tr>
        <td width="50%">
          <img width="1644" height="1022" alt="Your year in music" src="./.github/screenshots/year.png" />
        </td>
        <td width="50%">
          <img width="1644" height="1022" alt="Minutes of music by month" src="./.github/screenshots/year-minutes.png" />
        </td>
      </tr>
    </table>
</div>

<br>

<div align="center">

## Features

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <b>Edit mode</b><br><br>
      <code>Ctrl+Shift+E</code> and drag any part of the player anywhere, in the main window and in
      fullscreen. Hide it, add it back, snap it to guides, undo, save layouts by name.
    </td>
    <td width="33%" align="center" valign="top">
      <b>Lyrics</b><br><br>
      Twelve styles with letter motion that follows each word as it is sung, previewed live while
      you pick. Synced and romanized lyrics.
    </td>
    <td width="33%" align="center" valign="top">
      <b>Your look</b><br><br>
      Themes Midnight, Ember, Forest, Rose, Mono and Paper, an accent colour, density, exact corner
      radius and eight app icons that apply to the window, the taskbar pin and the tray.
    </td>
  </tr>
  <tr>
    <td align="center" valign="top">
      <b>Playback</b><br><br>
      Sleep timer that fades out, A-B loop, jump to a typed time (`Ctrl+J`), seek step, volume limit,
      mono downmix, left/right balance and start in the tray. Press `?` for every shortcut.
    </td>
    <td align="center" valign="top">
      <b>Queue and library</b><br><br>
      Save the queue as a playlist, shuffle what is up next, drop duplicates, keep one artist from
      playing twice in a row. Duplicate finder and listening stats.
    </td>
    <td align="center" valign="top">
      <b>Settings you own</b><br><br>
      Export, import and reset your settings file. Bars, Wave and Line visualizers with a live
      preview in settings.
    </td>
  </tr>
  <tr>
    <td align="center" valign="top">
      <b>Year in review</b><br><br>
      A full-screen story of your year or any month: top artists, songs and albums, your busiest
      day and new finds. Made on your computer from your own history, with a card to save.
    </td>
    <td align="center" valign="top">
      <b>On stream</b><br><br>
      A page for the OBS Browser source with the cover, the title and karaoke lyrics word by word.
      Five layouts with their own colours, fonts, corners and cover, opened only from your own
      computer, off until you turn it on.
    </td>
    <td align="center" valign="top">
      <b>Your mixes</b><br><br>
      On repeat, forgotten favourites, deep cuts, morning and night: mixes on Home made from what
      you play, ready to save as playlists.
    </td>
  </tr>
</table>

### Sources

Local files and folders<br>
YouTube Music · Spotify · Apple Music · Deezer · Tidal · SoundCloud<br>
Jellyfin · Plex · Subsonic-compatible servers such as Navidrome<br>
Lyrics from LRCLIB · NetEase · Kugou · lrc.red · Unison

<sub>Streaming services need their own accounts, and Kasana plays what your subscription allows.<br>
It is not a tool for ripping or downloading protected content.</sub>

<br>

## Install

Windows 10 and 11 (x64): download the installer or the portable `.zip` from
[Releases](https://github.com/kasateo/kasana/releases/latest).<br>
Android 8.0 and later (arm64) has an app of its own, in [`android/`](./android).<br>
Other platforms are built from source for now.

<br>

## Build from source

You need [Rust](https://rustup.rs) (the exact toolchain is pinned in `rust-toolchain.toml`,<br>
rustup installs it by itself) and the platform libraries GPUI needs.

</div>

```sh
git clone https://github.com/kasateo/kasana
cd kasana
cargo build --release -p kasana
```

<div align="center">

The binary lands in `target/release/`. On Windows you need the MSVC build tools. On Linux install<br>
`build-essential pkg-config cmake` and the development packages for ALSA, fontconfig, freetype,<br>
X11, xcb, xkbcommon, Wayland, Vulkan and D-Bus (the exact Ubuntu list is in `.github/workflows/ci.yml`).

<br>

## Languages

<!-- i18n:start -->

| Language | Translated | Coverage |
| --- | --- | --- |
| English (`en-US`) | 2058/2058 | 100% |
| Deutsch (`de`) | 2058/2058 | 100% |
| Español (`es`) | 2058/2058 | 100% |
| Català (`ca`) | 2058/2058 | 100% |
| Français (`fr`) | 2058/2058 | 100% |
| Italiano (`it`) | 2058/2058 | 100% |
| Bahasa Indonesia (`id`) | 2058/2058 | 100% |
| 日本語 (`ja`) | 2058/2058 | 100% |
| 한국어 (`ko`) | 2058/2058 | 100% |
| Русский (`ru`) | 2058/2058 | 100% |
| Українська (`uk`) | 2058/2058 | 100% |
| Polski (`pl`) | 2058/2058 | 100% |
| Čeština (`cs`) | 2058/2058 | 100% |
| Português (Brasil) (`pt-BR`) | 2058/2058 | 100% |
| Português (Portugal) (`pt-PT`) | 2058/2058 | 100% |
| 简体中文 (`zh-CN`) | 2058/2058 | 100% |
| 繁體中文 (`zh-TW`) | 2058/2058 | 100% |
| Türkçe (`tr`) | 2058/2058 | 100% |
| Shqip (`sq`) | 2058/2058 | 100% |
| Tiếng Việt (`vi`) | 2058/2058 | 100% |
| فارسی (`fa`) | 2058/2058 | 100% |

<!-- i18n:end -->

Translations live in `assets/i18n/<language>`.

<br>

## Keyboard

| Shortcut | Action |
| :---: | :---: |
| `Ctrl+Shift+E` | Edit layout |
| `Ctrl+K` | Search |
| `Ctrl+E` | Equalizer |

Every shortcut can be changed under Settings > Keybinds. On macOS `Cmd` replaces `Ctrl`.

<br>

## Community

Questions, ideas and layouts to share: [Discord](https://discord.gg/vsRY7ABUDN).<br>
Bugs and requests: [GitHub issues](https://github.com/kasateo/kasana/issues).

<br>

## Credits and licence

By [kasateo](https://kasateo.lol). Kasana is the same [Sonora](https://github.com/sonorahq/sonora), continued,<br>
and stays GPL-3.0-or-later, see [COPYING](./COPYING).<br>
Third-party licences are in [docs/THIRD-PARTY.md](./docs/THIRD-PARTY.md), and what the app sends over the<br>
network is in [docs/PRIVACY.md](./docs/PRIVACY.md).

<sub>Thanks to the Sonora contributors for the foundation and to
[Zed](https://github.com/zed-industries/zed) for `gpui`.</sub>

</div>
