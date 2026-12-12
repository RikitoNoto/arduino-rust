#![no_std]
#![no_main]

mod pin;
mod serial;
mod timer;
mod dht11;

use crate::dht11::TemperatureAndHumiditySensor;
use crate::pin::DigitalIO;
use crate::pin::DigitalOutput;
use crate::serial::print;
use crate::timer::Timer;
use ruduino::cores::current::port;
use ufmt::uwrite;
use heapless::String;


#[no_mangle]
pub extern "C" fn main() {
    // let timer = Timer {};
    // timer.init();
    serial::init_serial();
    // serial::print("start");
    // let pin = DigitalIO::<port::B5>::output();

    // loop {
    //     timer.reset();
    //     pin.set_high();

    //     ruduino::delay::delay_ms(500);

    //     pin.set_low();

    //     ruduino::delay::delay_ms(500);

    //     let mut s: String<16> = String::new();
    //     match timer.read_ms() {
    //         Some(ms) => uwrite!(&mut s, "{}\n", ms).unwrap(),
    //         None => uwrite!(&mut s, "overflow\n").unwrap(),
    //     }
    //     print(s.as_str());
    // }
    // ruduino::delay::delay_ms(5000);

    // dht11::test();

    loop {
        let sensor = dht11::Dht11::<port::B0>::new();
        match sensor.read() {
            Ok(result) => {

                print("temp: ");
                print(result.temperature_str().as_str());
                print("C\n");
                print("hum: ");
                print(result.humidity_str().as_str());
                print("%\n");
            },
            Err(err) => {
                print("failed read sensor\n");
            }

        }
        ruduino::delay::delay_ms(5000);
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {
        print("!!panic!!\n");
        if let Some(msg) = _info.message().as_str(){
            print(msg);
        }
    }
}
