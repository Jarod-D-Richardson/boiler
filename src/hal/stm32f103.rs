

pub use stm32f1::stm32f103 as pac;

pub mod rcc {
    use core::ops::Deref;
    use crate::rcc::{Configure};

    pub use super::*;

    use pac::RCC;

    pub struct Config {
    }

    impl Default for Config {
        fn default() -> Self {
            Self {
            }
        }
    }


    pub struct Rcc {
        rcc: RCC,
    }

    impl Configure for RCC {
        type Clocks = Rcc;
        type Config = Config;

    }



    impl Deref for Rcc {
        type Target = RCC;
        fn deref(&self) -> &Self::Target {
            &self.rcc
        }
    }


    // pub trait Enable {
    //     fn enable(rcc: &mut RCC);
    // }
}

pub mod adc {
    use crate::rcc::{Enable};


    pub struct Adc {}

    impl Adc {
        pub fn new<A>(adc: A) -> Self
        where
            A: 
        {
            todo!()
        }



    }



}










