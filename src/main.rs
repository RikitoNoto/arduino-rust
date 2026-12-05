#![no_std]
#![no_main]

mod pin;
mod serial;

use crate::pin::DigitalIO;
use crate::pin::DigitalOutput;
use ruduino::cores::current::port;

#[no_mangle]
pub extern "C" fn main() {
    serial::init_serial();
    serial::print("hello");
    let pin = DigitalIO::<port::B0>::output();

    loop {
        pin.set_high();

        ruduino::delay::delay_ms(500);

        pin.set_low();

        ruduino::delay::delay_ms(500);
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
