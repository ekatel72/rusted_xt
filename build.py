#!/usr/bin/env python3

import sys
from subprocess import check_output, call
from pathlib import Path

CC='clang'
SRCDIR='XTulator'
BINDIR='bin'
TARGET='xtulator'

C_PATH_PTNS = [f'{SRCDIR}/*.c', f'{SRCDIR}/chipset/*.c',
    f'{SRCDIR}/cpu/*.c', f'{SRCDIR}/modules/audio/*.c',
    f'{SRCDIR}/modules/disk/*.c', f'{SRCDIR}/modules/input/*.c',
    f'{SRCDIR}/modules/io/*.c', f'{SRCDIR}/modules/video/*.c'
]
C_SOURCES = [p for ptn in C_PATH_PTNS for p in Path('.').glob(ptn)]
C_OBJECTS = [p.with_suffix('.o') for p in C_SOURCES]

cflags = ['-g', '-O0']
res = check_output(["sdl2-config", "--cflags"], encoding='UTF-8')
cflags.extend(res.split())

libs = ['-lm', '-lpthread']
res = check_output(["sdl2-config", "--libs"], encoding='UTF-8')
libs.extend(res.split())

RUSTC='cargo'
RUST_LIB_NAME='rusted_xt'
RUST_FLAGS=['rustc', '--release']
# RUST_FLAGS=['rustc', '--release', '-Z', 'build-std=core,alloc', '--target',
# 'aarch64-unknown-linux-gnu', '--', '-C', 'panic=abort',
# '--emit=obj', '--crate-type', 'staticlib',
# ]
RUST_OBJS_PTN='target/aarch64-unknown-linux-gnu/release/deps/*.o'
# RUST_OBJS_PTN='target/aarch64-unknown-linux-gnu/debug/deps/*.o'
rust_objects=[]

def build():
    for cpath, opath in zip(C_SOURCES, C_OBJECTS):
        call([CC, *cflags, '-c', cpath, '-o', opath])
    call([RUSTC, *RUST_FLAGS])
    rust_objects = list(Path('.').glob(RUST_OBJS_PTN))
    rust_obj=[p for p in rust_objects if RUST_LIB_NAME in p.name][0]
    objects = C_OBJECTS + [rust_obj]

    call([CC, *cflags, '-o', f'{BINDIR}/{TARGET}', *objects, *libs])

def clean():
    Path(f'{BINDIR}/{TARGET}').unlink(missing_ok=True)
    for p in C_OBJECTS:
        if p.exists():
            p.unlink()
            print(f'{str(p)} deleted')
    call(['cargo', 'clean'])

if __name__ == '__main__':
    if len(sys.argv) >= 2:
        if sys.argv[1] == 'clean':
            clean()
        else:
            print('unknown command')
    else:
        build()