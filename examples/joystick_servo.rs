#![no_std]
#![no_main]
#![allow(unused)]

use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::{entry};
use cortex_m_semihosting::hprintln;
use stm32f1::stm32f103::{self as pac, interrupt};

use boiler::prelude::*;

#[interrupt]
fn ADC1_2() {
    let adc = unsafe { pac::ADC1::steal() };
    if adc.sr().read().jeoc().is_complete() {
        adc.sr().modify(|_, w| w.jeoc().clear());
    }

    let x_pos = adc.jdr1().read().jdata().bits().clamp(1000, 4000);
    let y_pos = adc.jdr2().read().jdata().bits().clamp(1000, 4000);

    let x_ccr_val = ((x_pos as u32 * 2) / 3) + 1333;
    let y_ccr_val = ((y_pos as u32 * 2) / 3) + 1333;
    let tim2 = unsafe { pac::TIM2::steal() };

    tim2.ccr4().write(|w| w.ccr().set(x_ccr_val as u16));
    tim2.ccr3().write(|w| w.ccr().set(y_ccr_val as u16));
}

#[entry]
fn main() -> ! {

    let p = pac::Peripherals::take().unwrap();

    // MAPPINGS
    // EXTI0 => pa0 joystick button
    // ADC1 => pa1 joystick x
    // ADC2 => pa2 joystick y
    // TIM2 CH4 => pa3 servo
    // TIM2 CH3 => pa2 servo

    let rcc = p.RCC;

    // use external 8MHz clock
    rcc.cr().write(|w| w.hseon().set_bit());

    // wait for it
    while rcc.cr().read().hserdy().is_not_ready() {}

    // switch to it
    rcc.cfgr().modify(|_, w| w.sw().hse());

    // make sure it is being used
    while !rcc.cfgr().read().sws().is_hse() {}


    // cortex_m_semihosting::hprintln!("Hi");

    // enable adc and timer and gpio
    rcc.apb2enr().write(|w| {w
        .adc1en().set_bit()
        .iopaen().set_bit()
        .afioen().set_bit()
    });

    rcc.apb1enr().write(|w| w.tim2en().set_bit());

    // configure gpioa
    let afio = p.AFIO;
    let gpioa = p.GPIOA;

    // pa1 analog input
    // pa3 alternate function output
    gpioa.crl().write(|w| {w
        .mode0().input()
        .cnf0().push_pull()
        .mode1().input()
        .cnf1().push_pull()
        .mode2().output()
        .cnf2().alt_push_pull()
        .mode3().output()
        .cnf3().alt_push_pull()
    });

    // set up TIM2
    let tim2 = p.TIM2;
    // enable preload
    tim2.cr1().modify(|_, w| w.arpe().set_bit());
    // set external trigger to ch4
    tim2.cr2().modify(|_, w| w.mms().compare_oc4());
    tim2.psc().write(|w| w.psc().set(4));
    tim2.arr().write(|w| w.arr().set(40_000));

    // configure CH4
    tim2.ccer().write(|w| w.cc3e().set_bit().cc4e().set_bit());
    tim2.ccmr2_output().write(|w| {w
        .cc3s().output()
        .oc3pe().set_bit()
        .oc3m().pwm_mode1()
        .cc4s().output()
        .oc4pe().set_bit()
        .oc4m().pwm_mode1()
    });

    tim2.ccr4().write(|w| w.ccr().set(3000));
    tim2.ccr3().write(|w| w.ccr().set(3000));

    tim2.cr1().modify(|_, w| w.cen().set_bit());

    // set up ADC
    let adc = p.ADC1;
    // enable scan
    adc.cr1().write(|w| w.scan().set_bit().jeocie().set_bit());
    adc.cr2().write(|w| {w
        .jexttrig().enabled()
        .jextsel().tim2trgo()
    });

    adc.jsqr().write(|w| unsafe {w
        .jl().set(1)
        .jsq3().bits(1)
        .jsq4().bits(0)
    });

    adc.cr2().modify(|_, w| w.adon().set_bit());

    unsafe {pac::NVIC::unmask(interrupt::ADC1_2)}


    loop {
        cortex_m::asm::wfi();
    }


    // let rcc = ...;
    //
    // let mut gpioa = pac.GPIOA.split(&mut rcc);
    //
    // let mut pa9 = gpioa.pa9;
    //
    //
    // let timer = Timer::pwm(pac.TIM2, &mut rcc, move |config| {
    //     config
    //         .period(Duration::from_millis(20))
    //         // maybe ch2 can be motor control
    //         .channel<1>(|ch1| {
    //             ch1
    //                 .output_pin(pa9)
    //                 .duty_from_millis(1..=2)
    //                 .default_duty_mid()
    //                 // .max_duty_from_dur(Duration::from_millis(2))
    //                 // .min_duty_from_dur(Duration::from_millis(1))
    //         })
    //         // range is for adc joystick range im using. This allows us to dma straight from the
    //         // joystick adc register to the timer pwm channels 
    //         .with_rule(Rule::Ch1DutyReg(0..=5000))
    // });
    //
    // let mut pa1 = gpioa.pa1;
    // let mut pa2 = gpioa.pa2;
    //
    // let adc = Adc::new(pac.ADC1, &mut rcc)
    //     .injected_channels(|c| {c
    //         .triggered_by(timer.ch1())
    //         .first(pa0, Sample::96) // joystick x
    //         .second(pa2, Sample::96) // joystick y
    //     });
    //
    //
    // let channels = pac.DMA1.split(&mut rcc);
    // let ch1 = channels.1
    //     .periph_to_periph(adc.jdr<1>(), timer.ch1())
    //     .triggered_by(adc.dma_triggers().ijeoc())
    //
    // loop {
    // }
}

