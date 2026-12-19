use core::marker::PhantomData;
use ruduino::Pin;
pub struct DigitalIO<P: Pin> {
    _pin: PhantomData<P>,
}

pub trait DigitalOutput {
    fn set_high(&self);
    fn set_low(&self);
}

pub trait DigitalInput {
    fn is_high(&self) -> bool;
    fn is_low(&self) -> bool;
}

impl<P: Pin> DigitalIO<P> {
    pub fn new() -> Self {
        Self { _pin: PhantomData }
    }

    pub fn output() -> Self {
        let instance = Self::new();
        instance.set_output();
        instance
    }

    pub fn input() -> Self {
        let instance = Self::new();
        instance.set_input();
        instance
    }

    pub fn set_input(&self) {
        P::set_input();
    }

    pub fn set_output(&self) {
        P::set_output();
    }
}

impl<P: Pin> DigitalOutput for DigitalIO<P> {
    fn set_high(&self) {
        P::set_high();
    }
    fn set_low(&self) {
        P::set_low();
    }
}

impl<P: Pin> DigitalInput for DigitalIO<P> {
    fn is_high(&self) -> bool {
        P::is_high()
    }
    fn is_low(&self) -> bool {
        P::is_low()
    }
}

