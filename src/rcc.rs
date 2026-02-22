use core::ops::Deref;
use crate::Hertz;

pub trait Configure {
    type Config: Default;
    type Rcc: Deref<Target = Self>;
    type Flash;


    fn configure<F>(self, flash: Self::Flash, f: F) -> Self::Rcc
    where
        F: FnOnce(Self::Config) -> Self::Config;

}

pub trait PeriphFreq<P> {
    fn freq(&self) -> Hertz;
}


pub trait Enable {
    type Rcc;

    fn enable(rcc: &mut Self::Rcc);
}

// pub trait Enable<RccRegisterBlock> {
//     fn enable(rcc: &mut RccRegisterBlock);
// }

pub trait Enable2 {
    type RccRegisterBlock;
    fn enable(rcc: &mut Self::RccRegisterBlock);
}
