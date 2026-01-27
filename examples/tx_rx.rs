#![no_std]
#![no_main]
#![allow(unused, static_mut_refs)]

use defmt_rtt as _;
use panic_semihosting as _;

use cortex_m_rt::{entry};
use cortex_m_semihosting::{hprintln, hprint};
use stm32f1::stm32f103::{self as pac, interrupt};

use boiler::{hal::hal, prelude::*};

// HELPFUL CONSTANTS
const ARR: u8 = 199;
const HIGH: u8 = ARR + 1;
const LOW: u8 = 0;


// make static memory buffer for bit switching
static mut MESSAGE_BUFFER: [u8; 512] = [0; 512];

#[interrupt]
fn DMA1_CHANNEL2() {
    panic!("TRANSFER DUN :^)")
}


#[entry]
fn main() -> ! {

    ///////////////////////////////////////////////////
    /////////////     Setup           /////////////////
    ///////////////////////////////////////////////////

    let p = pac::Peripherals::take().unwrap();

    let rcc = p.RCC;

    // turn on HSE
    rcc.cr().write(|w| w.hseon().set_bit());

    // wait for it
    while rcc.cr().read().hserdy().is_not_ready() {}

    // switch to it
    rcc.cfgr().modify(|_, w| w.sw().hse());

    // make sure it is being used
    while !rcc.cfgr().read().sws().is_hse() {}


    hprintln!("HI");

    // enable gpio, afio, tim2 and dma1
    rcc.apb2enr().write(|w| {w
        .iopaen().set_bit()
        .afioen().set_bit()
    });

    rcc.apb1enr().write(|w| w.tim2en().set_bit());

    rcc.ahbenr().modify(|_, w| w.dma1en().set_bit());

    // configure gpioa
    let afio = p.AFIO;
    let gpioa = p.GPIOA;

    // pa3 alt input
    gpioa.crl().write(|w| {w
        .mode3().output()
        .cnf3().alt_push_pull()
    });


    // configure timer 2
    let tim2 = p.TIM2;
    tim2.cr1().modify(|_, w| w.arpe().set_bit());


    // 8 MHz -> 2kHz (1kHz bit rate)
    tim2.psc().write(|w| w.psc().set(19));
    tim2.arr().write(|w| w.arr().set(199));

    // enable CH4
    tim2.ccer().write(|w| w.cc4e().set_bit());
    tim2.dier().write(|w| w.ude().set_bit());

    // CH4 to PWM1 Output, preload enabled
    tim2.ccmr2_output().write(|w| {w
        .cc4s().output()
        .oc4pe().set_bit()
        .oc4m().pwm_mode1()
    });

    // set up DMA channel to move buffer data to ccr
    let dma1 = p.DMA1;

    dma1.ch2().cr().write(|w| {w
        .msize().bits8()
        .psize().bits16()
        .minc().set_bit()
        .pinc().clear_bit()
        .dir().from_memory()
        .tcie().set_bit()
    });

    // TODO: SAFETY for all this
    let periph_ptr = tim2.ccr4().as_ptr() as u32;

    let mem_ptr = unsafe { MESSAGE_BUFFER.as_ptr() as u32 };

    dma1.ch2().par().write(|w| unsafe {w.pa().bits(periph_ptr)});
    dma1.ch2().mar().write(|w| unsafe {w.ma().bits(mem_ptr)});

    let mut buffer = unsafe { MESSAGE_BUFFER.as_mut_slice() };
    let message = const {
        let mut message = [0xA; 16];

        let mut i = 0;
        let text = "hello world!".as_bytes();

        while i < text.len() {
            message[i + 4] = text[i];
            i += 1;
        }

        message
    };

    let n_transfers = load_buffer(&message, buffer);
    hprintln!("T: {}", n_transfers);

    dma1.ch2().ndtr().write(|w| w.ndt().set(n_transfers));

    unsafe { hal::pac::NVIC::unmask(interrupt::DMA1_CHANNEL2); }
    // hal::pac::NVIC::pend(interrupt::DMA1_CHANNEL2);


    tim2.egr().write(|w| w.ug().set_bit());


    dma1.ch2().cr().modify(|_, w| w.en().set_bit());
    tim2.cr1().modify(|_, w| w.cen().set_bit());

    ///////////////////////////////////////////////////
    /////////////     Opertation      /////////////////
    ///////////////////////////////////////////////////



    loop {
        cortex_m::asm::wfi();
    }
}


fn load_buffer(message: &[u8], buffer: &mut [u8]) -> u16 {
    // need a transition for every bit
    // each bit will have a before and after transition value
    // 2 buffer spots per bit
    // 8 bits per byte
    let needed_buffer_size = message.len() * 8 * 2;

    // for b in message {
    //     hprint!("{}", *b as char);
    // }

    if needed_buffer_size > buffer.len() {
        // TODO: dont panic
        panic!("Buffer too small :'(")
    }

    let mut index = 0;
    // each byte
    for byte in message {
        // each bit
        for i in 0..8 {
            let bit = (byte >> i) & 0x01;
            if bit == 0 {
                // high to low => 0
                buffer[index] = HIGH;
                buffer[index + 1] = LOW;
            } else {
                // low to high => 1
                buffer[index] = LOW;
                buffer[index + 1] = HIGH;
            }
            index += 2;
        }
    }

    // TODO: dont panic
    u16::try_from(index).expect("Too many data for DMA :'(")
}


