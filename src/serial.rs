use ruduino::legacy::serial;
use core::sync::atomic::{AtomicBool, Ordering};

static READY: AtomicBool = AtomicBool::new(false);


pub fn init_serial() {
    const CPU_FREQUENCY_HZ: u64 = 16_000_000;
    const BAUD: u64 = 9600;
    const UBRR: u16 = (CPU_FREQUENCY_HZ / 16 / BAUD - 1) as u16;

    serial::Serial::new(UBRR)
        .character_size(serial::CharacterSize::EightBits)
        .mode(serial::Mode::Asynchronous)
        .parity(serial::Parity::Disabled)
        .stop_bits(serial::StopBits::OneBit)
        .configure();
    READY.store(true, Ordering::Release);
}

pub fn print(string: &str) {
    if !READY.load(Ordering::Relaxed) {
        init_serial();
    }
    for b in string.bytes() {
        serial::transmit(b);
    }
}
