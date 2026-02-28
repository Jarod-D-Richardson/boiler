#![no_std]
#![no_main]
#![allow(unused, clippy::upper_case_acronyms)]

use core::{cmp, ops};

pub mod buffers;
pub mod gpio;
pub mod hal;
pub mod rcc;
pub mod timer;

pub type Hertz = fugit::HertzU32;

pub mod prelude {
    pub use super::hal::prelude::*;
    pub use super::rcc::Configure;
    pub use fugit::{ExtU32, RateExtU32};
}

pub trait RawReg:
    Copy
    + Default
    + From<bool>
    + ops::BitOr<Output = Self>
    + ops::BitAnd<Output = Self>
    + ops::BitOrAssign
    + ops::BitAndAssign
    + ops::Not<Output = Self>
    + ops::Shl<u8, Output = Self>
    + cmp::PartialEq
    + cmp::PartialOrd // + From<u32>
{
    fn from_u32(val: u32) -> Self;
    fn to_u32(self) -> u32;
}

impl RawReg for u8 {
    fn from_u32(val: u32) -> Self {
        val as u8
    }

    fn to_u32(self) -> u32 {
        self as u32
    }
}

impl RawReg for u16 {
    fn from_u32(val: u32) -> Self {
        val as u16
    }

    fn to_u32(self) -> u32 {
        self as u32
    }
}

impl RawReg for u32 {
    fn from_u32(val: u32) -> Self {
        val as u32
    }

    fn to_u32(self) -> u32 {
        self as u32
    }
}

// impl RawReg for i8 {}
// impl RawReg for i16 {}
// impl RawReg for i32 {}
