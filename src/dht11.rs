use core::marker::PhantomData;
use crate::pin::DigitalIO;
use crate::pin::DigitalOutput;
use crate::pin::DigitalInput;
use crate::timer::Timer;
use crate::serial;
use crate::serial::print;
use ruduino::Pin;
use ruduino::cores::current::port;
use ufmt::uDisplay;
use ufmt::uwrite;
use heapless::String;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemperatureAndHumiditySensorError {
    InvalidResponse,
}
pub struct TemperatureAndHumidity {
  pub temperature_int: i8,
  pub temperature_dec: i8,
  pub humidity_int: u8,
  pub humidity_dec: u8,
}

impl TemperatureAndHumidity{
  fn convert_string<T>(&self, int_value: T, dec_value: T)-> String<8>
  where T: uDisplay
  {
    let mut s: String<8> = String::new();
    uwrite!(&mut s, "{}.{}", int_value, dec_value).unwrap();
    s
  }

  pub fn temperature_str(&self) -> String<8>{
    self.convert_string(self.temperature_int, self.temperature_dec)
  }
  pub fn humidity_str(&self) -> String<8>{
    self.convert_string(self.humidity_int, self.humidity_dec)
  }

}


pub trait TemperatureAndHumiditySensor {
  fn read(&self) -> Result<TemperatureAndHumidity, TemperatureAndHumiditySensorError>;
}

pub struct Dht11<P: Pin> {
  _pin: PhantomData<P>,
}

impl<P: Pin> Dht11<P> {

  pub fn new() -> Self {
      Self { _pin: PhantomData }
  }

  fn send_request_signal(&self, pin: &DigitalIO<P>) {
    pin.set_output();
    let outputpin = pin;

    outputpin.set_high();
    ruduino::delay::delay_ms(100); // 開始時に100millsHIGHにする

    outputpin.set_low();
    ruduino::delay::delay_ms(20); // データ要求の20ms Low
    outputpin.set_high();
  }

  #[inline(always)]
  fn read_a_signal(&self, input_pin: &DigitalIO<P>, timer: &Timer, timeout_us: u32) -> (u32, u32){
      timer.reset();
      while input_pin.is_low() {
      }
      let low_count = timer.read().unwrap_or(0);
      timer.reset();

      while input_pin.is_high() {
      }
      let high_count = timer.read().unwrap_or(0);
      (low_count, high_count)
  }

  fn convert_bytes(&self, raw_response: [(u32, u32);40]) -> [u8;5]{
    let mut result = [0u8; 5];
    for i in 0..5 {
      let mut byte = 0u8;
      for j in 0..8 {

        let (low_count, high_count) = raw_response[(i*8)+ j];
        
        let signal = if high_count > low_count { 1 } else { 0 };
        byte <<=1;
        byte |= signal;
      }
      result[i] = byte;
    }

    result
  }

  fn validate_response(&self, response_byte: &[u8; 5])-> Result<(), TemperatureAndHumiditySensorError> {
    if response_byte[0..4].iter().fold(0, |sum, a| sum + a) != response_byte[4] {
      return Err(TemperatureAndHumiditySensorError::InvalidResponse)
    }
    Ok(())
  }

  fn read_response(&self, pin: &DigitalIO<P>, response: &mut [(u32,u32); 40]) -> [u8; 5] {
    pin.set_input();
    let input_pin = pin;
    let timer = Timer {};
    timer.init();

    while input_pin.is_high() {} // センサーがlowにするのを待つ
    // Response Signalの読み捨て
    self.read_a_signal(&input_pin, &timer, 500);
    for i in 0..(response.len()) {
      response[i] = self.read_a_signal(&input_pin, &timer, 500);
    }
    
    self.convert_bytes(*response)

  }

}


impl<P: Pin> TemperatureAndHumiditySensor for Dht11<P> {
  fn read(&self) -> Result<TemperatureAndHumidity, TemperatureAndHumiditySensorError> {
    let pin = DigitalIO::new();
    let mut response  = [(0u32,0u32); 40]; // 配列の初期化は時間がかかるので、センサーが返答開始する前に実施

    self.send_request_signal(&pin);
    let response_bytes = self.read_response(&pin, &mut response);

    if let  Err(err) = self.validate_response(&response_bytes) {
      return Err(err)
    }

    let temperature_sign =  if (response_bytes[3] & 0x80) == 0x80 {-1} else {1};

    Ok(TemperatureAndHumidity {
      temperature_int: response_bytes[2] as i8 * temperature_sign,
      temperature_dec: (response_bytes[3] & 0x7f) as i8 * temperature_sign,
      humidity_int: response_bytes[0],
      humidity_dec: response_bytes[1]
    })
  }
}
