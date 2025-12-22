#![no_std]
#![no_main]
#![allow(unused)]

use panic_probe as _;
use defmt_rtt as _;

use cortex_m_rt::entry;
use stm32f1::stm32f103;
use cortex_m_semihosting::hprintln;



#[entry]
fn main() -> ! {

    let pac = stm32f103::Peripherals::take().unwrap();
    let rcc = pac.RCC;
    // enable gpio and adc1
    rcc.apb2enr().write(|w| {
        w.adc1en().set_bit()
        .iopaen().set_bit()
        .afioen().set_bit()
    });

    // configure gpio
    let gpioa = pac.GPIOA;
    gpioa.crl().write(|w| {
        w.mode0().input()
        .cnf0().variant(stm32f103::gpioa::crl::CONFIG::PushPull)
    });

    // configure ADC
    let adc1 = pac.ADC1;
    adc1.cr2().write(|w| {w
        .cont().set_bit()
        .adon().set_bit()
        .swstart().set_bit()
    });

    // for _ in 0..10_000 {
    //     cortex_m::asm::nop();
    // }

    loop {
        let data = adc1.dr().read().data().bits();
        hprintln!("{:?}", data);
        for _ in 0..20_000 {
            cortex_m::asm::nop();
        }
    }
}



