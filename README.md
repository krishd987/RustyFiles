<p align="center"><img src="crates/app/assets/brand/rustyfiles.svg" width="96" alt="RustyFiles logo"></p>

<h1 align="center">RustyFiles</h1>

<p align="center"><b>A fast file explorer for Windows and Linux that you can make your own.</b><br>
GPU-rendered and written in Rust. It never freezes.</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0e7c74" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Linux-Ubuntu%20%7C%20Arch-0e7c74" alt="Ubuntu and Arch Linux">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-0e7c74" alt="AGPL-3.0"></a>
</p>

RustyFiles is a fork of [Arke](https://github.com/Koimsurai/Arke) by Koimsurai. It keeps all of
Arke's speed and features, and adds more ways to change how it looks and feels. It is a separate
app with its own name, settings folder and single-instance identity, so it can be installed next
to Arke without either one affecting the other.

## What RustyFiles adds

Everything is in **Settings › Appearance** and changes the moment you pick it.

| | |
| --- | --- |
| **Color schemes** | Seven built-in schemes (Ocean, Forest, Sepia, Rose, Midnight, Slate, High contrast) with light and dark versions, each at least as readable as the built-in themes. |
| **Theme editor** | Pick **Custom** to set your own color for the frame and sidebar, the file list, menus and dialogs, and the text. Light and dark are separate, and everything else (lines, hover, muted text) is derived from those colors. |
| **Theme files** | **Export theme** saves the colors in use, accent included, as a small JSON file. **Import theme…** loads one, so you can share themes. |
| **Corners** | Square, Subtle, Standard or Round, for every button, row, card, menu and dialog. |
| **Animations** | Off, Snappy, Standard or Relaxed. Off turns every animation off, whatever the system setting is. |

The options below come from Arke, and RustyFiles keeps all of them: light, dark and dark gray
themes; accent colors (any color); a background tint or picture; Mica and Acrylic; any installed UI
font; interface scale from 80% to 150%; compact, standard or comfortable density; a drag-and-drop
layout editor for the toolbar and sidebar; and **custom keyboard shortcuts** (Settings ›
Shortcuts).

### Theme file format

```json
{
  "rustyfiles_theme": 1,
  "name": "My theme",
  "accent": "#C2410C",
  "light": { "frame": "#F3F3F3", "paper": "#FBFBFB", "menus": "#FFFFFF", "text": "#1B1B1B" },
  "dark":  { "frame": "#101012", "paper": "#18191B", "menus": "#222326", "text": "#CDD0D5" }
}
```

Every key is optional. A color you leave out keeps the built-in one. Exported themes go to the
`themes` folder next to `settings.json` (`%APPDATA%\RustyFiles` on Windows,
`~/.config/rustyfiles` on Linux).

## Features from Arke

- **Stays responsive.** Listing, sorting, thumbnails, search and file operations all run off the UI
  thread.
- **Finds anything instantly** with a file-name index of your local drives.
- **Many folders at once**: vertical tabs, workspaces, and split panes that browse in sync or
  compare.
- **Details, List, Icons, Columns and Photos views**, Quick Look and a preview pane.
- **Remote places**: SFTP, WebDAV and phones.

[docs/features.md](docs/features.md) has the full list.

## Building from source

You need [rustup](https://rustup.rs). The toolchain version is pinned in `rust-toolchain.toml`,
and rustup installs it the first time you build.

### Windows 10 / 11

Install the Visual Studio Build Tools with the **Desktop development with C++** workload. Then:

```powershell
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
cargo run --release --bin rustyfiles
```

The exe is `target\release\rustyfiles.exe`, a single file you can copy anywhere.

### Ubuntu (22.04 and newer)

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config curl \
  libasound2-dev libfontconfig-dev libwayland-dev libxkbcommon-x11-dev libx11-xcb-dev \
  libxcb1-dev libvulkan-dev libssl-dev libzstd-dev \
  libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo run --release --bin rustyfiles
```

### Arch Linux

```bash
sudo pacman -S --needed base-devel pkgconf rustup alsa-lib fontconfig wayland libxkbcommon-x11 \
  libxcb vulkan-icd-loader vulkan-headers openssl zstd gstreamer gst-plugins-base
rustup default stable
cargo run --release --bin rustyfiles
```

RustyFiles runs on X11 and Wayland. A GPU driver with Vulkan support is needed on Linux.

### Tests

```bash
cargo test -p arke-app customize    # RustyFiles' own options
cargo nextest run --workspace       # everything
```

The workspace's internal crates keep their `arke-*` names. Only the app, its files and its
identity on your system are renamed.

## Credits and license

RustyFiles is based on [Arke](https://github.com/Koimsurai/Arke), copyright Koimsurai and its
contributors. RustyFiles is not affiliated with or endorsed by the Arke project. Like Arke, it is
licensed under the [GNU AGPL-3.0](LICENSE): you may use, change and share it, and if you
distribute it or run a changed version for others, you must offer its source code under the same
license. [NOTICE](NOTICE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) list the work it
builds on.
