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

pub fn test(){
  // serial::print("start\n");
  let outputpin = DigitalIO::<port::B0>::output();

  outputpin.set_high();
  ruduino::delay::delay_ms(100); // 開始時に100millsHIGHにする


  outputpin.set_low();
  ruduino::delay::delay_ms(20); // データ要求の20ms Low
  outputpin.set_high();



  let inputpin = DigitalIO::<port::B0>::input();
  let timer = Timer {};
  timer.init();

  let mut response  = [0u32; 82];

  for i in 0..(response.len()/2) {
    timer.reset();
    while inputpin.is_low() {
    }
    response[i*2] = timer.read().unwrap_or(0);
    timer.reset();

    while inputpin.is_high() {
    }
    response[i*2+1] = timer.read().unwrap_or(0);
  }

  // for value in response.iter() {
  //     let mut s: String<16> = String::new();
  //     uwrite!(&mut s, "{},", timer.count_to_us(*value)).unwrap();
  //     serial::print(s.as_str());
  // }
  for i in 1..(response.len()/2) {
    let low_time = response[i*2];
    let high_time = response[i*2+1];

    let signal = if high_time > low_time { 1 } else { 0 };

    let mut s: String<16> = String::new();
    uwrite!(&mut s, "{}", &signal).unwrap();
    serial::print(s.as_str());
    if i%4 == 0 {
      serial::print(" ");
    }
  }

  serial::print("\n");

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
  fn read(&self) -> TemperatureAndHumidity;
}

pub struct Dht11<P: Pin> {
  _pin: PhantomData<P>,
}

impl<P: Pin> Dht11<P> {

  pub fn new() -> Self {
      Self { _pin: PhantomData }
  }

  fn send_request_signal(&self) {
    
    let outputpin = DigitalIO::<P>::output();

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
    
    for i in 0..raw_response.len() {
      let (low_count, high_count) = raw_response[i];
      let signal = if high_count > low_count { 1 } else { 0 };
      let mut s: String<16> = String::new();
      uwrite!(&mut s, "{}", &signal).unwrap();
      serial::print(s.as_str());
      if i != 0 && (i+1) % 8 == 0 {
        serial::print(" ");
      }
    }
    serial::print("\n");

    let mut s: String<32> = String::new();
    uwrite!(&mut s, "{:?}\n", result).unwrap();
    serial::print(s.as_str());
    result
  }

  fn read_response(&self) -> [u8; 5] {
    let input_pin = DigitalIO::<P>::input();
    let timer = Timer {};
    timer.init();
    let mut response  = [(0u32,0u32); 40]; // 配列の初期化は時間がかかるので、センサーが返答開始する前に実施

    while input_pin.is_high() {} // センサーがlowにするのを待つ
    // Response Signalの読み捨て
    self.read_a_signal(&input_pin, &timer, 500);


    for i in 0..(response.len()) {
      response[i] = self.read_a_signal(&input_pin, &timer, 500);
    }
    
    self.convert_bytes(response)
  }

}


impl<P: Pin> TemperatureAndHumiditySensor for Dht11<P> {
  fn read(&self) -> TemperatureAndHumidity {
    self.send_request_signal();
    let response_bytes = self.read_response();

    let temperature_sign =  if (response_bytes[3] & 0x80) == 0x80 {-1} else {1};

    TemperatureAndHumidity {
      temperature_int: response_bytes[2] as i8 * temperature_sign,
      temperature_dec: (response_bytes[3] & 0x7f) as i8 * temperature_sign,
      humidity_int: response_bytes[0],
      humidity_dec: response_bytes[1]
    }
  }
}
