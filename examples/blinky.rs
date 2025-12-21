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

    gpioa.crl().write(|w| w
        .cnf0()
        .push_pull()
        .mode0()
        .output()
        .cnf1()
        .push_pull()
        .mode1()
        .output()
    );
    // gpioa.bsrr().write(|w| w.bs0().set_bit());
    gpioa.odr().write(|w| w.odr0().set_bit());
    let mut is_high = true;

    loop {
        for _ in 0..50_000 {
            cortex_m::asm::nop();
        }

        if is_high {
            gpioa.odr().write(|w| w.odr1().set_bit());
            // gpioa.bsrr().write(|w| w.bs1().clear_bit());
        } else {
            gpioa.odr().write(|w| w.odr0().set_bit());
            // gpioa.bsrr().write(|w| w.bs0().clear_bit());
            // gpioa.bsrr().write(|w| w.bs0().clear_bit().bs1().set_bit());
        }

        is_high = !is_high;
    }

}






