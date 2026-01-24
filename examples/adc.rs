#![no_std]
#![no_main]
#![allow(unused)]

use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;
use cortex_m_semihosting::hprintln;
use stm32f1::stm32f103;

#[entry]
fn main() -> ! {
    let pac = stm32f103::Peripherals::take().unwrap();

    //
    // let rcc = pac.RCC.configure(|config| {
    //     config
    //         .use_hse(8.Mhz())
    //         .sysclk_pll(24.Mhz())
    //         .ahb_div(AhbPrescale::None)
    //         .apb1_div(APBDiv::None)
    //         .apb2_div(APVDiv::None)
    //
    // });
    //

    let rcc = pac.RCC;
    // enable gpio and adc1
    rcc.apb2enr()
        .write(|w| w.adc1en().set_bit().iopaen().set_bit().afioen().set_bit());

    // configure gpio
    let gpioa = pac.GPIOA;
    gpioa.crl().write(|w| {
        w.mode0()
            .input()
            .cnf0()
            .variant(stm32f103::gpioa::crl::CONFIG::PushPull)
    });

    // configure ADC
    let adc1 = pac.ADC1;
    adc1.cr2().write(|w| w.adon().set_bit());
    // adc1.cr2().write(|w| w.adon().set_bit());

    for _ in 0..1000 {
        cortex_m::asm::nop();
    }

    adc1.cr2().modify(|_, w| w.cal().set_bit());
    while adc1.cr2().read().cal().bit_is_set() {}

    adc1.cr2().modify(|_, w| w.exttrig().set_bit().extsel().swstart());
    adc1.cr2().modify(|_, w| w.cont().set_bit());
    // adc1.cr2().write(|w| w.adon().set_bit());
    // adc1.cr2().write(|w| w.adon().set_bit());

    adc1.cr2().modify(|_r, w| w.swstart().set_bit());
    // for _ in 0..10_000 {
    //     cortex_m::asm::nop();
    // }

    loop {


        // hprintln!("Before");
        // while adc1.sr().read().eoc().is_not_complete() {
        //     cortex_m::asm::nop();
        // }
        // for _ in 0..1000 {
        //     cortex_m::asm::nop();
        // }
        // hprintln!("After");

        let data = adc1.dr().read().data().bits();
        hprintln!("{:?}", data);
        for _ in 0..1_000 {
            cortex_m::asm::nop();
        }
    }
}






