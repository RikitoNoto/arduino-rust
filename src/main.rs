#![no_std]
#![no_main]

mod pin;
mod serial;
mod timer;

use crate::pin::DigitalIO;
use crate::pin::DigitalOutput;
use crate::serial::print;
use crate::timer::Timer;
use ruduino::cores::current::port;
use ufmt::uwrite;
use heapless::String;


#[no_mangle]
pub extern "C" fn main() {
    let timer = Timer {};
    timer.init();
    serial::init_serial();
    serial::print("start");
    let pin = DigitalIO::<port::B5>::output();

    loop {
        timer.reset();
        pin.set_high();

        ruduino::delay::delay_ms(500);

        pin.set_low();

        ruduino::delay::delay_ms(500);

        let mut s: String<16> = String::new();
        match timer.read_ms() {
            Some(ms) => uwrite!(&mut s, "{}\n", ms).unwrap(),
            None => uwrite!(&mut s, "overflow\n").unwrap(),
        }
        print(s.as_str());
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
