use core::marker::PhantomData;
use ruduino::Pin;
pub struct DigitalIO<P: Pin> {
    _pin: PhantomData<P>,
}

impl<P: Pin> DigitalIO<P> {
    pub fn output() -> Self {
        P::set_output();
        Self { _pin: PhantomData }
    }
    pub fn input() -> Self {
        P::set_input();
        Self { _pin: PhantomData }
    }
    pub fn set_high(&self) {
        P::set_high();
    }
    pub fn set_low(&self) {
        P::set_low();
    }
}
