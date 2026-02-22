#![no_std]
#![no_main]
#![allow(unused, static_mut_refs)]

use defmt_rtt as _;
use panic_semihosting as _;

use cortex_m_rt::entry;
use cortex_m_semihosting::{hprint, hprintln};
use stm32f1::stm32f103::{self as pac, interrupt};

use boiler::{hal::hal, prelude::*};

// HELPFUL CONSTANTS
const ARR: u8 = 199;
const HIGH: u8 = ARR + 1;
const LOW: u8 = 0;

// make static memory buffer for bit switching
static mut MESSAGE_OUT_BUFFER: [u8; 1024] = [0; 1024];
// static mut MESSAGE_IN_BUFFER: [u8; 256] = [0; 256];
static mut MESSAGE_IN_BUFFER: [u16; 256] = [0; 256];
static mut TIMES_BUFFER: [u16; 1024] = [0; 1024];

const BUFFER_SIZE: usize = 256;
static mut RISING_IN_BUFFER: [u16; BUFFER_SIZE] = [0; BUFFER_SIZE];
static mut FALLING_IN_BUFFER: [u16; BUFFER_SIZE] = [0; BUFFER_SIZE];


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HalfBit {
    High,
    Low,
}
use HalfBit::*;

const PACKET_START_BYTE: [HalfBit; 16] = [
    // 0xB
    Low, High, // 1
    High, Low, // 0
    Low, High, // 1
    Low, High, // 1
    // 0xE
    Low, High, // 1
    Low, High, // 1
    Low, High, // 1
    High, Low, // 0
];


static mut HALF_BIT_STATES: [HalfBit; 16] = [HalfBit::Low; 16];
static mut HALF_BIT_INDEX: usize = 0;


#[interrupt]
fn DMA1_CHANNEL2() {
    let dma1 = unsafe { pac::DMA1::steal() };
    dma1.ifcr().write(|w| w.cgif2().clear());

    let tim2 = unsafe { pac::TIM2::steal() };
    tim2.cr1().modify(|_, w| w.cen().clear_bit());

    // panic!("TRANSFER DUN :^)")
}

#[derive(Debug, Clone, Copy)]
enum PacketState {
    Waiting(u8),
    Syncing,
    Decoding,
    Dun,
}

const LONG: u16 = 1000;
const SHORT: u16 = 500;
const RANGE: u16 = 100;

fn is_valid_long(val: u16) -> bool {
    val > LONG - RANGE && val < LONG + RANGE
}

fn is_valid_short(val: u16) -> bool {
    val > SHORT - RANGE && val < SHORT + RANGE
}

static mut STATE: PacketState = PacketState::Waiting(0);
static mut PREV_R: u16 = 0;
static mut PREV_F: u16 = 0;





#[interrupt]
fn DMA1_CHANNEL1() {
    let dma1 = unsafe { pac::DMA1::steal() };

    static mut INDEX: usize = 0;
    let mut index = unsafe { &mut INDEX };

    let mut state = unsafe { &mut STATE };

    let mut times_buf = unsafe { &mut TIMES_BUFFER };
    let mut falling_times = unsafe { FALLING_IN_BUFFER.as_mut_slice() };
    let mut rising_times = unsafe { RISING_IN_BUFFER.as_mut_slice() };
    let mut message_buf = unsafe { MESSAGE_IN_BUFFER.as_mut_slice() };
    let mut half_bits_buf = unsafe { HALF_BIT_STATES.as_mut_slice() };
    let mut index_hb = unsafe { &mut HALF_BIT_INDEX };

    let (tr_buf, tf_buf) = if dma1.isr().read().htif1().bit_is_set() {
        // clear flag
        dma1.ifcr().write(|w| w.chtif1().clear());
        (&rising_times[0..BUFFER_SIZE/2], &falling_times[0..BUFFER_SIZE/2])
    } else if dma1.isr().read().tcif1().bit_is_set() {
        dma1.ifcr().write(|w| w.ctcif1().clear());
        (&rising_times[BUFFER_SIZE/2..], &falling_times[BUFFER_SIZE/2..])
    } else {
        panic!("OOF");
    };

    let mut prev_r = unsafe { PREV_R };
    let mut prev_f = unsafe { PREV_F };

    for (i, (r, f)) in tr_buf.iter().zip(tf_buf.iter()).enumerate() {
        *index += 1;
        match &mut state {
            PacketState::Waiting(long_cnt) => {
                if i == 0 {
                    continue;
                }
                let r_second = r > f;
                let (t0, t1) = if r_second {
                    let t0 = f.wrapping_sub(tr_buf[i - 1]);
                    let t1 = r.wrapping_sub(*f);
                    (t0, t1)
                } else {
                    let t0 = r.wrapping_sub(tf_buf[i - 1]);
                    let t1 = f.wrapping_sub(*r);
                    (t0, t1)
                };

                if is_valid_long(t0) && is_valid_long(t1) {
                    *long_cnt += 2;
                    if *long_cnt >= 64 {
                        if r_second {
                            half_bits_buf[0] = High;
                            half_bits_buf[1] = Low;
                            half_bits_buf[2] = Low;
                            half_bits_buf[3] = High;
                        } else {
                            half_bits_buf[0] = Low;
                            half_bits_buf[1] = High;
                            half_bits_buf[2] = High;
                            half_bits_buf[3] = Low;
                        }
                        prev_r = *r;
                        prev_f = *f;
                        *index_hb = 4;
                        *state = PacketState::Syncing;
                    }
                } else {
                    *long_cnt = 0;
                }
            }
            PacketState::Syncing => {
                let r_second = r > f;
                let (t0, t1, l0, l1) = if r_second {
                    let t0 = f.wrapping_sub(prev_r);
                    let t1 = r.wrapping_sub(*f);
                    prev_r = *r;
                    (t0, t1, Low, High)
                } else {
                    let t0 = r.wrapping_sub(prev_f);
                    let t1 = f.wrapping_sub(*r);
                    prev_f = *f;
                    (t0, t1, High, Low)
                };

                if is_valid_short(t0) {
                    half_bits_buf[*index_hb] = l0;
                    *index_hb = (*index_hb + 1) % 16;
                } else if is_valid_long(t0) {
                    half_bits_buf[*index_hb] = l1;
                    half_bits_buf[*index_hb + 1] = l0;
                    *index_hb = (*index_hb + 2) % 16;
                } else {
                    hprintln!("INDEX: {}", *index);
                    panic!("INVALID WHILE SYNCING: {}", t0);
                }

                if is_valid_short(t1) {
                    half_bits_buf[*index_hb] = l1;
                    *index_hb = (*index_hb + 1) % 16;
                } else if is_valid_long(t1) {
                    half_bits_buf[*index_hb] = l1;
                    half_bits_buf[*index_hb + 1] = l0;
                    *index_hb = (*index_hb + 2) % 16;
                } else {
                    hprintln!("INDEX: {}", *index);
                    panic!("INVALID WHILE SYNCING: {}", t1);
                }

                let mut temp = [Low; 16];
                for j in 0..16 {
                    let temp_i = (*index_hb + i) % 16;
                    temp[j] = half_bits_buf[temp_i];
                }

                if temp == PACKET_START_BYTE {
                    panic!("FOUND THE BEEF");

                }
            }
            PacketState::Decoding => {}
            PacketState::Dun => {}
        }
        if i == 31 {
            unsafe {
                PREV_R = *r;
                PREV_F = *f;
            }
        }
        // if *index > 256 {
        //     hprintln!("SDFSDFSDFSD");
        // }
    }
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

    // enable gpio, afio, tim2 and dma1
    rcc.apb2enr()
        .write(|w| w.iopaen().set_bit().iopben().set_bit().afioen().set_bit());

    rcc.apb1enr()
        .write(|w| w.tim2en().set_bit().tim4en().set_bit());

    rcc.ahbenr().modify(|_, w| w.dma1en().set_bit());

    // configure gpioa and gpiob
    let afio = p.AFIO;
    let gpioa = p.GPIOA;
    let gpiob = p.GPIOB;

    // pa3 alt input
    gpioa
        .crl()
        .write(|w| w.mode3().output().cnf3().alt_push_pull());

    gpiob.crl().write(|w| {
        w.mode6()
            .input() // input
            .cnf6()
            .open_drain() // floating input
    });

    // configure timer 2
    let tim2 = p.TIM2;
    tim2.cr1().modify(|_, w| w.arpe().set_bit());

    // 8 MHz -> 2kHz (1kHz bit rate)
    tim2.psc().write(|w| w.psc().set(19));
    tim2.arr().write(|w| w.arr().set(ARR as u16));

    // enable CH4
    tim2.ccer().write(|w| w.cc4e().set_bit());
    tim2.dier().write(|w| w.ude().set_bit());

    // CH4 to PWM1 Output, preload enabled
    tim2.ccmr2_output()
        .write(|w| w.cc4s().output().oc4pe().set_bit().oc4m().pwm_mode1());

    // set up DMA channel to move buffer data to ccr
    let dma1 = p.DMA1;

    dma1.ch2().cr().write(|w| {
        w.msize()
            .bits8()
            .psize()
            .bits16()
            .minc()
            .set_bit()
            .pinc()
            .clear_bit()
            .dir()
            .from_memory()
            .tcie()
            .set_bit()
    });

    // TODO: SAFETY for all this
    let periph_ptr = tim2.ccr4().as_ptr() as u32;

    let mem_ptr = unsafe { MESSAGE_OUT_BUFFER.as_ptr() as u32 };

    dma1.ch2()
        .par()
        .write(|w| unsafe { w.pa().bits(periph_ptr) });
    dma1.ch2().mar().write(|w| unsafe { w.ma().bits(mem_ptr) });

    let mut buffer = unsafe { MESSAGE_OUT_BUFFER.as_mut_slice() };

    let message = [
        0xAA, // start of sync
        0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA,
        0xAA, 0xAA, 0xAA, 0xAA, // end of sync
        0xBE, 0xEF, // 0xBEEF -> start of data
        0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF, // message bytes
        0xFE, 0xEB, // 0xFEEB -> end of data
        // more bits so we dont have to timeout yet
        0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA,
    ];

    // let message = [0xAA; 63];
    // let message = [0x99; 63];
    // let message = [0x55; 63];
    // let message = [0x66; 63];
    // let message = [0xFF; 63];
    // let message = [0xFF; 63];

    let n_transfers = load_buffer(&message, buffer);

    hprintln!("\nSENDING: {}\n\n\n", n_transfers);

    dma1.ch2().ndtr().write(|w| w.ndt().set(n_transfers));

    unsafe {
        hal::pac::NVIC::unmask(interrupt::DMA1_CHANNEL2);
        hal::pac::NVIC::unmask(interrupt::DMA1_CHANNEL1);
    }
    // hal::pac::NVIC::pend(interrupt::DMA1_CHANNEL2);

    tim2.egr().write(|w| w.ug().set_bit());

    ///////////////////////////////////////////////////
    /////////////    Receiver Setup    ////////////////
    ///////////////////////////////////////////////////

    let tim4 = p.TIM4;

    // get transition resolution of 1us
    // 8MHz -> 1 MHz
    tim4.psc().write(|w| w.psc().set(7)); // 8MHz / (7 + 1) = 1MHz
    tim4.arr().write(|w| w.arr().set(u16::MAX));

    // set channels 1 and 2 to input capture
    tim4.ccmr1_input().modify(|_, w| {
        w.cc1s()
            .ti1() // both channels to ti1
            .cc2s()
            .ti1()
            .ic1f()
            .fdts_div16_n8() // div clock by 16, 8 sample filter
            .ic2f()
            .fdts_div16_n8()
    });

    // enable dma transfers for ch1 and 2
    tim4.dier().write(|w| w.cc1de().set_bit().cc2de().set_bit());

    // ch1 dma to rising buffer
    dma1.ch1().cr().write(|w| {
        w.msize()
            .bits16()
            .psize()
            .bits16()
            .minc()
            .set_bit()
            .circ()
            .set_bit()
            .dir()
            .from_peripheral()
            .htie()
            .set_bit()
            .tcie()
            .set_bit()
    });

    let periph_ptr = tim4.ccr1().as_ptr() as u32;
    let mem_ptr = unsafe { RISING_IN_BUFFER.as_ptr() as u32 };

    dma1.ch1()
        .par()
        .write(|w| unsafe { w.pa().bits(periph_ptr) });
    dma1.ch1().mar().write(|w| unsafe { w.ma().bits(mem_ptr) });
    dma1.ch1().ndtr().write(|w| w.ndt().set(BUFFER_SIZE as u16));

    // ch4 dma to falling buffer
    dma1.ch4().cr().write(|w| {
        w.msize()
            .bits16()
            .psize()
            .bits16()
            .minc()
            .set_bit()
            .circ()
            .set_bit()
            .dir()
            .from_peripheral()
    });

    let periph_ptr = tim4.ccr2().as_ptr() as u32;
    let mem_ptr = unsafe { FALLING_IN_BUFFER.as_ptr() as u32 };

    dma1.ch4()
        .par()
        .write(|w| unsafe { w.pa().bits(periph_ptr) });
    dma1.ch4().mar().write(|w| unsafe { w.ma().bits(mem_ptr) });
    dma1.ch4().ndtr().write(|w| w.ndt().set(BUFFER_SIZE as u16));

    // enable channels and set polarity
    tim4.ccer()
        .write(|w| w.cc1e().set_bit().cc2e().set_bit().cc2p().set_bit());

    ///////////////////////////////////////////////////
    /////////////     Opertation      /////////////////
    ///////////////////////////////////////////////////

    // start dma channels and timers
    dma1.ch1().cr().modify(|_, w| w.en().set_bit());
    dma1.ch2().cr().modify(|_, w| w.en().set_bit());
    dma1.ch4().cr().modify(|_, w| w.en().set_bit());

    tim4.cr1().modify(|_, w| w.cen().set_bit());


    for _ in 0..1_000 {
        cortex_m::asm::nop();
    }
    // hprintln!("SENDIN");

    tim2.cr1().modify(|_, w| w.cen().set_bit());
    loop {
        cortex_m::asm::wfi();
    }
}

fn load_buffer(message: &[u8], buffer: &mut [u8]) -> u16 {
    // need a transition for every bit
    // each bit will have a before and after transition value
    // 2 buffer spots per bit
    // 8 bits per byte
    // 1 u8 to set pin low
    let needed_buffer_size = message.len() * 8 * 2 + 1;

    // for b in message {
    //     hprint!("{}", *b as char);
    // }

    if needed_buffer_size > buffer.len() {
        // TODO: dont panic
        panic!(
            "Buffer too small :'(, need: {}, have: {}",
            needed_buffer_size,
            buffer.len()
        );
    }

    let mut index = 0;
    // each byte
    for byte in message {
        // each bit
        for i in (0..8).rev() {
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
    buffer[index] = LOW;
    index += 1;

    // TODO: dont panic
    u16::try_from(index).expect("Too many data for DMA :'(")
}
