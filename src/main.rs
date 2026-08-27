#![no_std]
#![no_main]

static MSG: &[u8] = b"hello, world";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut port = x86_64::instructions::port::Port::new(0x402u16);
    for _ in 0..5 {
        for &byte in MSG.iter() {
            unsafe {
                port.write(byte);
                //     asm!(
                //         "out dx, al",
                //         in("dx") 0xE9u16,
                //         in("al") byte,
                //         options(nomem, nostack, preserves_flags));
            }
        }
    }
    loop {}
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
