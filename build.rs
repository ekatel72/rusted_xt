fn main() {
    println!("cargo:rustc-link-arg=-lSDL2");
    println!("cargo:rustc-link-arg=-lpthread");

    cc::Build::new()
        .file("./XTulator/cpu/cpu.c")
        .include("XTulator")
        .include("/usr/include")
        .include("/usr/include/SDL2")
        .flag("-D_REENTRANT")
        .compile("cpu");
}