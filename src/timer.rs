use core::ptr::{read_volatile, write_volatile};
use ruduino::Register;
use ruduino::cores::current::{Timer16, TIFR1};
use ruduino::modules::{Timer16 as _, ClockSource16, WaveformGenerationMode16};

// TCNT1 は 16bit の読み書きで上位・下位バイトの順序が決まっている
// （読む: 下位→上位、書く: 上位→下位）。ruduino には u16 版しかないため、
// 順序を確実にするためバイト単位でアクセスする
const TCNT1L: *mut u8 = 0x84 as *mut u8;
const TCNT1H: *mut u8 = 0x85 as *mut u8;


pub struct Timer;

impl Timer {
  pub fn init(&self){
    Timer16::setup()
        .waveform_generation_mode(WaveformGenerationMode16::Normal)
        .clock_source(ClockSource16::Prescale8)
        .configure();
  }

  pub fn reset(&self) {
      unsafe {
          write_volatile(TCNT1H, 0);
          write_volatile(TCNT1L, 0);
      }
      TIFR1::write(TIFR1::TOV1);
  }

  pub fn read(&self) -> Option<u32>{
      let count = unsafe {
          let lo = read_volatile(TCNT1L);
          let hi = read_volatile(TCNT1H);
          (u16::from(hi) << 8) | u16::from(lo)
      } as u32;
      if TIFR1::is_set(TIFR1::TOV1) { None } else { Some(count) }
  }

  pub fn count_to_ns(&self, count: u32) -> u32 {
    count * 8 * (1_000 / 16) // (1_000_000_000 / 16_000_000)をオーバーフローしないように約分
  }

  pub fn count_to_us(&self, count: u32) -> u32 {
    self.count_to_ns(count) / 1000
  }

  pub fn count_to_ms(&self, count: u32) -> u32 {
    self.count_to_us(count) / 1000
  }

  pub fn read_ns(&self) -> Option<u32> {
    match self.read(){
      Some(count) => Some(self.count_to_ns(count)),
      None => None,
    }
  }

  pub fn read_us(&self) -> Option<u32> {
    match self.read(){
      Some(count) => Some(self.count_to_us(count)),
      None => None,
    }
  }

  pub fn read_ms(&self) -> Option<u32> {
    match self.read(){
      Some(count) => Some(self.count_to_ms(count)),
      None => None,
    }
  }
}
