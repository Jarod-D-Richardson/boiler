#![no_std]
#![no_main]

#![allow(unused)]

use panic_probe as _;
use defmt_rtt as _;

use cortex_m_rt::entry;
use stm32f1::stm32f103;


#[entry]
fn main() -> ! {

    let p = stm32f103::Peripherals::take().unwrap();

    let rcc = p.RCC;

    rcc.apb2enr().write(|w| w.iopaen().enabled());

    let gpioa = p.GPIOA;

    gpioa.crl().write(|w| w.cnf0().push_pull().mode0().output());
    // gpioa.odr().write(|w| w.odr0().set_bit());
    gpioa.bsrr().write(|w| w.bs0().set_bit());

    loop {}

}






