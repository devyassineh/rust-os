# Writing an OS in Rust

## Hosted vs Freestanding vs Bare-Metal
-   hosted:         uses OS runtime and starts at **main**
-   freestanding:   uses just crt0 minimal runtime and starts at **_start**
-   baremetal:      runs directly on hardware without any runtime 
TODO: which role plays the crt0 runtime ?

## Bare-Metal Rust 
-   rust provides default bare-metal targets like **x86_64-unknown-none**
    -   rustup target add x86_64-unknown-none
        -   no need to add rust-src and compile it for custom target
    -   cargo build --target x86_64-unknown-none or 
        [build]
        channel = "nightly"
        target = "x86_64-unknown-none"
-   #![no_std]
    -   uses core crate instead of std
    -   **core crate still depends on libc** e.g. builtin memory function like memcpy, memset, ..
        -   enable compiler_builtins crate memory functions (default libc) in .cargo/config.toml
                build-std = ["core" "compiler_builtins"]
                build-std-features = ["compiler-builtins-mem"]
        -   in default bare metal target already enabled !
-   #![no_main]
    -   overwriting rusts entry point 
    -   #[unsafe(no_mange)] pub extern "C" fn _start() -> ! {} instead of fn main() {}
        -   linker looks for _start by default

-   #[panic_handler]
    -   fn panic(info: &core::panic::PanicInfo) -> ! {}
    -   **disable stack unwinding** in Cargo.toml using 
        [profile. either dev or release] 
        panic = "abort"

## Booting
-   using bootloader@0.9 crate as build-dependencies 
    -   cargo add --build bootloader@0.9
-   cargo tool bootimage to create bios bootimage and run it in qemu
    -   cargo install bootimage
        [target.'cfg(target_os = "x86_64-unknown-none")']
        runner = "bootimage runner"
-   cargo run -- <qemu flags>

## Debugging
-   using via Port IO qemus debugcon (flag: -debugcon) at 0xE9


## x86: VGA Text Mode
-   using VGA Framebuffer via MMIO on x86 architecture
-   vga text buffer is a two-dimensional array with 25 rows and 80 columns
-   accessible via memory-mapped i/o at 0xb8000 
-   one character is describe with two bytes:
    -   first byte for the ascii character
    -   second byte contains:
        -   3 bits for the foreground color
        -   3 bits background color
        -   1 bit blink flag
