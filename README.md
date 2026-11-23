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
