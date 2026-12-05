mod pin;
mod serial;

use crate::pin::DigitalIO;
use crate::pin::DigitalOutput;
use crate::pin::DigitalInput;
use ruduino::cores::current::port;

pub fn test(){
  let outputpin = DigitalIO::<port::B0>::output();

  outputpin.set_high();
  ruduino::delay::delay_ms(100);
  outputpin.set_low();
  ruduino::delay::delay_ms(20);
  outputpin.set_high();


  let inputpin = DigitalIO::<port::B0>::input();
  


}
