#![no_std]
#![no_main]
#![allow(unused, clippy::upper_case_acronyms)]

pub mod gpio;
pub mod rcc;
pub mod hal;
pub mod timer;


pub type Hertz = fugit::HertzU32;


pub mod prelude {
    pub use super::hal::prelude::*;
    pub use super::rcc::{
        Configure,
    };
    pub use fugit::{ExtU32, RateExtU32};


}








