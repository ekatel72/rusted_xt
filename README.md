Rusted XT

Overview

Rusted XT is a reimplementation of XTulator in Rust with additional modifications.

Changes from XTulator

- EGA graphics have been removed; only VGA is implemented.
- OPL2 audio support has been removed; only OPL3 is implemented.
- Sound Blaster 2.0 support has been changed to Sound Blaster 16.
- NE2000 Ethernet support has been removed.
- The i80186 CPU now reflects actual instruction cycle counts.
- Updated from SDL2 dependency to SDL3. 
* 
Notes

- Sound Blaster 16 does not implement recording or MIDI input/output functionality.
- You need to provide your own BIOS ROMs, VGA ROM, etc.
- Accuracy is lower than 86Box, DOSBox, or Bochs. Some bugs remain.
* 
Motivation

This project was created to learn Rust, AI development, and to understand the structure of PC emulators.
The goal has been achieved, and **there will be no further updates to this project**.

The Rust code is under the MIT License, and the C source code derived from XTulator is under the GPL v2 License.

[XTulator (GitHub)](https://github.com/mikechambers84/XTulator)