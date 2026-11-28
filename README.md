# Rusted XT

## Overview

Rusted XT is a reimplementation of XTulator in Rust with additional modifications.

## Changes from XTulator

- EGA graphics have been removed; only VGA is implemented.
- OPL2 audio support has been removed; only OPL3 is implemented.
- Sound Blaster 2.0 support has been changed to Sound Blaster 16.
- NE2000 Ethernet support has been removed.
- The i80186 CPU now reflects actual instruction cycle counts.
- Updated from SDL2 dependency to SDL3.

## Notes

- Sound Blaster 16 does not implement recording or MIDI input/output functionality.
- You need to provide your own BIOS ROMs, VGA ROM, etc.
- Accuracy is lower than 86Box, DOSBox, or Bochs. Some bugs remain.

## Installing SDL3

### macOS (Homebrew)

```
brew install sdl3
```

### Linux (Debian)

```
sudo apt install libsdl3-dev
```

### Windows (x86-64)

1. Download `SDL3-devel-*-VC.zip` from the [SDL releases page](https://github.com/libsdl-org/SDL/releases).
2. Copy `x64/SDL3.lib` from the archive to `[Project Folder]/lib/SDL3.lib`.
3. Copy `x64/SDL3.dll` from the archive to the folder containing `rusted_xt.exe` (for a debug build: `[Project Folder]/target/debug/SDL3.dll`).
4. Edit `[Project Folder]/.cargo/config.toml` as follows:

```toml
[target.x86_64-pc-windows-msvc]
rustflags = ["-L", "native=lib"]
```

## Obtaining ROMs

You must provide your own ROM images (system BIOS, VGA BIOS, IDE/XT disk BIOS). They are often found in the `bin` and `data` folders of fake86-family Git repositories (Faux86 also includes disk images). You may also find them by looking at other emulators such as PCem or Bochs.

## Disk Images

You need a disk image that is already DOS-formatted and DOS-bootable (or create one using another emulator). Because this emulator cannot swap floppy disks while it is running, you effectively cannot create a boot disk from scratch inside the emulator.

## Mouse Grabbing

- Left-click inside the window to grab (capture) the mouse for the guest.
- To release the mouse back to the host, press `Ctrl + Alt` and left-click, or middle-click.
- Debug builds draw a software cursor overlay while grabbed; release builds rely on the cursor rendered by the guest OS/application.

## Config File Location and Command-Line Option

`config.toml` is looked up in the following order:

1. The current working directory
2. The directory containing the executable
3. The OS standard config directory (`~/.config/rusted_xt/` on Linux, `~/Library/Application Support/rusted_xt/` on macOS, `%APPDATA%\rusted_xt\` on Windows)

You can also specify the path explicitly with `-c` / `--config <PATH>`. In that case no fallback search is performed, and the emulator exits with an error if the file does not exist. ROM and disk image paths written in `config.toml` are resolved relative to the directory that contains the config file.

## SVGA Not Supported

Only standard VGA is implemented (256 KB VRAM, no SVGA bank switching). The default `config.toml` references an ET4000 SVGA ROM (`et4000.bin`) as the video BIOS, but only the standard VGA compatibility range works; SVGA modes are not available.

## Motivation

This project was created to learn Rust, AI development, and to understand the structure of PC emulators.
The goal has been achieved, and **there will be no further updates to this project**.

## License

This project is licensed under the **GNU General Public License v2.0 or later** (`GPL-2.0-or-later`).
See [LICENSE](LICENSE) for the full license text and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for upstream attributions and license notices.

### Upstream Credits

- [XTulator](https://github.com/mikechambers84/XTulator) — CPU, chipset, machine core, and historical C sources (`GPL-2.0-or-later`)
- [Bochs](https://bochs.sourceforge.io/) — VGA core (`LGPL-2.0-or-later`, integrated under `GPL-2.0-or-later`)
- [MAME](https://github.com/mamedev/mame) — Sound Blaster 16 DSP (`BSD-3-Clause`, integrated under `GPL-2.0-or-later`)
- [Nuked-OPL3](https://github.com/nukeykt/Nuked-OPL3) — OPL3 FM synthesis (`LGPL-2.1-or-later`, integrated under `GPL-2.0-or-later`)
