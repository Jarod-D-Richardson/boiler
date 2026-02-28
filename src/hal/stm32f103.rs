pub use stm32f1::stm32f103 as pac;

pub mod prelude {
    pub use super::rcc::prelude::*;
}

pub mod rcc {
    pub use super::*;
    use crate::Hertz;
    use crate::rcc::{Configure, PeriphFreq};
    use core::ops::Deref;

    use pac::{FLASH, RCC};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(u8)]
    pub enum AhbPre {
        Div1 = 0b0000,
        Div2 = 0b1000,
        Div4 = 0b1001,
        Div8 = 0b1010,
        Div16 = 0b1011,
        Div64 = 0b1100,
        Div128 = 0b1101,
        Div256 = 0b1110,
        Div512 = 0b1111,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(u8)]
    pub enum ApbPre {
        Div1 = 0b000,
        Div2 = 0b100,
        Div4 = 0b101,
        Div8 = 0b110,
        Div16 = 0b111,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum PllSource {
        Hsi,
        Hse {
            freq: u32,      // HSE Frequency
            prescale: bool, // pllxtpre bits to divide hse by 2
        },
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PllMul {
        Two = 0b0000,
        Three = 0b0001,
        Four = 0b0010,
        Five = 0b0011,
        Six = 0b0100,
        Seven = 0b0101,
        Eight = 0b0110,
        Nine = 0b0111,
        Ten = 0b1000,
        Eleven = 0b1001,
        Twelve = 0b1010,
        Thriteen = 0b1011,
        Fourteen = 0b1100,
        Fifteen = 0b1101,
        Sixteen = 0b1110,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct PllConfig {
        source: PllSource,
        mul: PllMul,
    }

    impl PllConfig {
        pub fn src_hse(mut self, freq: impl Into<Hertz>, prescale_hse: bool) -> Self {
            let hertz = freq.into();
            let raw_freq = hertz.raw();
            self.source = PllSource::Hse {
                freq: raw_freq,
                prescale: prescale_hse,
            };
            self
        }

        pub fn pll_mul(mut self, mul: PllMul) -> Self {
            self.mul = mul;
            self
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum SysClkSwitch {
        Hsi,
        Hse(u32), // holds freq of HSE
        Pll(PllConfig),
    }

    pub struct Config {
        // sys_clk_freq: u32,
        sw: SysClkSwitch,
        hpre: AhbPre,
        ppre1: ApbPre,
        ppre2: ApbPre,
    }

    impl Config {
        pub fn sysclk_pll<F>(mut self, f: F) -> Self
        where
            F: FnOnce(PllConfig) -> PllConfig,
        {
            let pll_config = PllConfig {
                source: PllSource::Hsi,
                mul: PllMul::Two,
            };

            let pll_config = f(pll_config);

            self.sw = SysClkSwitch::Pll(pll_config);
            self
        }

        pub fn ahb_pre(mut self, ahb_pre: AhbPre) -> Self {
            self.hpre = ahb_pre;
            self
        }

        pub fn apb1_pre(mut self, apb_pre: ApbPre) -> Self {
            self.ppre1 = apb_pre;
            self
        }

        pub fn apb2_pre(mut self, apb_pre: ApbPre) -> Self {
            self.ppre2 = apb_pre;
            self
        }
    }

    impl Default for Config {
        fn default() -> Self {
            Self {
                // sys_clk_freq: 8_000_000,
                sw: SysClkSwitch::Hsi,
                hpre: AhbPre::Div1,
                ppre1: ApbPre::Div1,
                ppre2: ApbPre::Div1,
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Clocks {
        sysclk: Hertz,
        ahb: Hertz,
        apb1: Hertz,
        apb2: Hertz,
        apb1_tims: Hertz,
        apb2_tims: Hertz,
        // TODO: ADC, USB
    }

    impl Clocks {
        pub fn sysclk(&self) -> Hertz {
            self.sysclk
        }

        pub fn ahb(&self) -> Hertz {
            self.ahb
        }

        pub fn apb1(&self) -> Hertz {
            self.apb1
        }

        pub fn apb2(&self) -> Hertz {
            self.apb2
        }

        pub fn apb1_tims(&self) -> Hertz {
            self.apb1_tims
        }

        pub fn apb2_tims(&self) -> Hertz {
            self.apb2_tims
        }
    }

    pub struct Rcc {
        pub clocks: Clocks,
        rcc: RCC,
        flash: FLASH,
    }

    impl Configure for RCC {
        type Rcc = Rcc;
        type Flash = FLASH;
        type Config = Config;

        fn configure<F>(self, flash: FLASH, f: F) -> Rcc
        where
            F: FnOnce(Config) -> Config,
        {
            let config = Config::default();
            let config = f(config);

            // configure prescalers
            self.cfgr().write(|w| {
                w.hpre()
                    .set(config.hpre as u8)
                    .ppre1()
                    .set(config.ppre1 as u8)
                    .ppre2()
                    .set(config.ppre2 as u8)
            });

            let sysclk_freq = match config.sw {
                SysClkSwitch::Hsi => 8_000_000,
                SysClkSwitch::Hse(freq) => {
                    self.cr().modify(|_r, w| w.hseon().set_bit());

                    // wait for hse to be ready
                    while self.cr().read().hserdy().is_not_ready() {}

                    self.cfgr().modify(|_, w| w.sw().hse());
                    while !self.cfgr().read().sws().is_hse() {}

                    freq
                }
                SysClkSwitch::Pll(config) => {
                    let input_freq = match config.source {
                        PllSource::Hsi => 8_000_000,
                        PllSource::Hse { mut freq, prescale } => {
                            // enable HSE
                            self.cr().modify(|_r, w| w.hseon().set_bit());

                            // wait for hse to be ready
                            while self.cr().read().hserdy().is_not_ready() {}

                            self.cfgr().modify(|_, w| {
                                w.pllsrc().set_bit();
                                if prescale {
                                    w.pllxtpre().set_bit();
                                    freq /= 2;
                                }
                                w
                            });

                            freq
                        }
                    };

                    let freq = match config.mul {
                        PllMul::Two => input_freq * 2,
                        PllMul::Three => input_freq * 3,
                        PllMul::Four => input_freq * 4,
                        PllMul::Five => input_freq * 5,
                        PllMul::Six => input_freq * 6,
                        PllMul::Seven => input_freq * 7,
                        PllMul::Eight => input_freq * 8,
                        PllMul::Nine => input_freq * 9,
                        PllMul::Ten => input_freq * 10,
                        PllMul::Eleven => input_freq * 11,
                        PllMul::Twelve => input_freq * 12,
                        PllMul::Thriteen => input_freq * 13,
                        PllMul::Fourteen => input_freq * 14,
                        PllMul::Fifteen => input_freq * 15,
                        PllMul::Sixteen => input_freq * 16,
                    };

                    flash.acr().write(|w| {
                        w.prftbe().set_bit();
                        if freq > 24_000_000 && freq <= 48_000_000 {
                            w.latency().ws1();
                        } else if freq > 48_000_000 {
                            w.latency().ws2();
                        }
                        w
                    });

                    self.cfgr().modify(|_, w| w.pllmul().set(config.mul as u8));

                    self.cr().modify(|_, w| w.pllon().set_bit());
                    while self.cr().read().pllrdy().is_not_ready() {}

                    self.cfgr().modify(|_, w| w.sw().pll());
                    while !self.cfgr().read().sws().is_pll() {}

                    freq
                }
            };

            assert!(sysclk_freq <= 72_000_000, "SYSCLK must not be above 72MHz");

            let ahb_freq = match config.hpre {
                AhbPre::Div1 => sysclk_freq,
                AhbPre::Div2 => sysclk_freq / 2,
                AhbPre::Div4 => sysclk_freq / 4,
                AhbPre::Div8 => sysclk_freq / 8,
                AhbPre::Div16 => sysclk_freq / 16,
                AhbPre::Div64 => sysclk_freq / 64,
                AhbPre::Div128 => sysclk_freq / 128,
                AhbPre::Div256 => sysclk_freq / 256,
                AhbPre::Div512 => sysclk_freq / 512,
            };

            let apb1_freq = match config.ppre1 {
                ApbPre::Div1 => ahb_freq,
                ApbPre::Div2 => ahb_freq / 2,
                ApbPre::Div4 => ahb_freq / 4,
                ApbPre::Div8 => ahb_freq / 8,
                ApbPre::Div16 => ahb_freq / 16,
            };

            assert!(apb1_freq <= 36_000_000, "APB1 must not be above 36MHz");

            let apb2_freq = match config.ppre2 {
                ApbPre::Div1 => ahb_freq,
                ApbPre::Div2 => ahb_freq / 2,
                ApbPre::Div4 => ahb_freq / 4,
                ApbPre::Div8 => ahb_freq / 8,
                ApbPre::Div16 => ahb_freq / 16,
            };

            assert!(apb2_freq <= 72_000_000, "APB2 must not be above 72MHz");

            let apb1_tims_freq = if let ApbPre::Div1 = config.ppre1 {
                apb1_freq
            } else {
                apb1_freq * 2
            };

            let apb2_tims_freq = if let ApbPre::Div1 = config.ppre2 {
                apb2_freq
            } else {
                apb2_freq * 2
            };

            let clocks = Clocks {
                sysclk: Hertz::from_raw(sysclk_freq),
                ahb: Hertz::from_raw(ahb_freq),
                apb1: Hertz::from_raw(apb1_freq),
                apb2: Hertz::from_raw(apb2_freq),
                apb1_tims: Hertz::from_raw(apb1_tims_freq),
                apb2_tims: Hertz::from_raw(apb2_tims_freq),
            };

            Rcc {
                clocks,
                rcc: self,
                flash,
            }
        }
    }

    impl Deref for Rcc {
        type Target = RCC;
        fn deref(&self) -> &Self::Target {
            &self.rcc
        }
    }

    mod rcc_impls {
        use super::*;

        use pac::{TIM2, TIM4};

        // TODO: Macro for this for all other timers
        impl PeriphFreq<TIM2> for Rcc {
            fn freq(&self) -> Hertz {
                self.clocks.apb1_tims()
            }
        }

        impl PeriphFreq<TIM4> for Rcc {
            fn freq(&self) -> Hertz {
                self.clocks.apb1_tims()
            }
        }


    }




    pub mod prelude {
        pub use super::{AhbPre, ApbPre, PllMul, Rcc};
    }
}

pub mod gpio {
    use super::*;
    use crate::rcc::Enable;
    use core::marker::PhantomData;

    /// Trait to split a GPIO Block into individual pins
    pub trait Split<Rcc>: Enable<Rcc = Rcc> {
        type Pins;

        fn split(self, rcc: &mut Self::Rcc) -> Self::Pins;
    }

    // Marker triat for modes where the output speed can change
    pub trait OutputSpeed {}

    // marker trait to represent the output speed a pin can be set to
    pub trait PinSpeed {
        const BITS: u8;
    }

    pub struct MHz10;

    impl PinSpeed for MHz10 {
        const BITS: u8 = 0b01;
    }

    pub struct MHz2;

    impl PinSpeed for MHz2 {
        const BITS: u8 = 0b10;
    }

    pub struct MHz50;

    impl PinSpeed for MHz50 {
        const BITS: u8 = 0b11;
    }


    #[derive(Default)]
    pub struct Analog;

    #[derive(Default)]
    pub struct FloatingInput;

    #[derive(Default)]
    pub struct Input<Itype>(PhantomData<Itype>);

    #[derive(Default)]
    pub struct PushPull;

    #[derive(Default)]
    pub struct OpenDrain;

    #[derive(Default)]
    pub struct Output<Otype>(PhantomData<Otype>);

    impl<Otype> OutputSpeed for Output<Otype> {}

    #[derive(Default)]
    pub struct Alternate<Atype>(PhantomData<Atype>);

    impl<Atype> OutputSpeed for Alternate<Atype> {}

    pub struct Pin<const P: char, const N: u8, MODE = Input<FloatingInput>> {
        mode: MODE,
    }

    impl<const P: char, const N: u8, MODE> Pin<P, N, MODE> {
        fn new() -> Self
        where
            MODE: Default,
        {
            Self {
                mode: MODE::default(),
            }
        }

        pub fn into_alternate_push_pull(self) -> Pin<P, N, Alternate<PushPull>> {
            match P {
                'A' => {
                    let gpioa = unsafe { pac::GPIOA::steal() };
                    match N {
                        0..=7 => {
                            gpioa.crl().modify(|r, w| {
                                if r.mode(N).is_input() {
                                    w.mode(N).output2();
                                }
                                w.cnf(N).alt_push_pull()
                            });
                        }
                        8..=15 => {
                            gpioa.crh().modify(|r, w| {
                                if r.mode(N).is_input() {
                                    w.mode(N).output2();
                                }
                                w.cnf(N).alt_push_pull()
                            });
                        }
                        _ => unreachable!(),
                    }
                }
                'B' => unsafe {
                    pac::GPIOB::steal();
                },
                _ => unreachable!(),
            }

            Pin::new()
        }

        pub fn set_speed<Speed: PinSpeed>(&mut self, speed: Speed)
        where
            MODE: OutputSpeed,
        {
            match P {
                'A' => {
                    let gpioa = unsafe { pac::GPIOA::steal() };
                    match N {
                        0..=7 => {
                            gpioa.crl().modify(|_, w| {
                                unsafe { w.mode(N).set(Speed::BITS) }
                            });
                        }
                        8..=15 => {
                            gpioa.crh().modify(|_, w| {
                                unsafe { w.mode(N).set(Speed::BITS) }
                            });
                        }
                        _ => unreachable!(),
                    }
                }
                'B' => unsafe {
                    pac::GPIOB::steal();
                },
                _ => unreachable!(),
            }

            // Pin::new()

        }
    }

    pub mod gpioa {
        use super::*;

        use pac::GPIOA;

        pub struct Pins {
            pub pa0: PA0,
            pub pa1: PA1,
            pub pa2: PA2,
            pub pa3: PA3,
            pub pa4: PA4,
            pub pa5: PA5,
            pub pa6: PA6,
            pub pa7: PA7,
            pub pa8: PA8,
            pub pa9: PA9,
            pub pa10: PA10,
            pub pa11: PA11,
            pub pa12: PA12,
            pub pa13: PA13,
            pub pa14: PA14,
            pub pa15: PA15,
        }

        impl Enable for GPIOA {
            type Rcc = rcc::Rcc;

            fn enable(rcc: &mut Self::Rcc) {
                rcc.apb2enr().modify(|_, w| w.iopaen().set_bit());
            }
        }

        impl Split<rcc::Rcc> for GPIOA {
            type Pins = Pins;

            fn split(self, rcc: &mut rcc::Rcc) -> Pins {
                // enable GPIOA clock
                Self::enable(rcc);

                Pins {
                    pa0: PA0::new(),
                    pa1: PA1::new(),
                    pa2: PA2::new(),
                    pa3: PA3::new(),
                    pa4: PA4::new(),
                    pa5: PA5::new(),
                    pa6: PA6::new(),
                    pa7: PA7::new(),
                    pa8: PA8::new(),
                    pa9: PA9::new(),
                    pa10: PA10::new(),
                    pa11: PA11::new(),
                    pa12: PA12::new(),
                    pa13: PA13::new(),
                    pa14: PA14::new(),
                    pa15: PA15::new(),
                }
            }
        }

        type DefaultMode = Input<FloatingInput>;

        pub type PA0<MODE = DefaultMode> = Pin<'A', 0, MODE>;
        pub type PA1<MODE = DefaultMode> = Pin<'A', 1, MODE>;
        pub type PA2<MODE = DefaultMode> = Pin<'A', 2, MODE>;
        pub type PA3<MODE = DefaultMode> = Pin<'A', 3, MODE>;
        pub type PA4<MODE = DefaultMode> = Pin<'A', 4, MODE>;
        pub type PA5<MODE = DefaultMode> = Pin<'A', 5, MODE>;
        pub type PA6<MODE = DefaultMode> = Pin<'A', 6, MODE>;
        pub type PA7<MODE = DefaultMode> = Pin<'A', 7, MODE>;
        pub type PA8<MODE = DefaultMode> = Pin<'A', 8, MODE>;
        pub type PA9<MODE = DefaultMode> = Pin<'A', 9, MODE>;
        pub type PA10<MODE = DefaultMode> = Pin<'A', 10, MODE>;
        pub type PA11<MODE = DefaultMode> = Pin<'A', 11, MODE>;
        pub type PA12<MODE = DefaultMode> = Pin<'A', 12, MODE>;
        pub type PA13<MODE = DefaultMode> = Pin<'A', 13, MODE>;
        pub type PA14<MODE = DefaultMode> = Pin<'A', 14, MODE>;
        pub type PA15<MODE = DefaultMode> = Pin<'A', 15, MODE>;
    }
}

pub mod adc {
    use crate::rcc::Enable;

    pub struct Adc {}

    impl Adc {
        pub fn new<A>(adc: A) -> Self
        where
            A:,
        {
            todo!()
        }
    }
}

mod tims {
    use super::*;

    #[repr(u8)]
    enum Mode {
        Frozen,
        ActiveMatch,
        InactiveMatch,
        Toggle,
        ForceInactive,
        ForceActive,
        Pwm1,
        Pwm2,
    }

    struct Output {
        mode: Mode,
        fast_enable: bool,
        preload_enable: bool,
        clear_enable: bool,
    }

    #[repr(u8)]
    pub enum InputPrescaler {
        None,
        TwoEvents,
        FourEvents,
        EightEvents,
    }

    #[repr(u8)]
    pub enum InputFilter {
        NoFilter = 0,
        FckIntN2 = 1,
        FckIntN4 = 2,
        FckIntN8 = 3,
        FdtsDiv2N6 = 4,
        FdtsDiv2N8 = 5,
        FdtsDiv4N6 = 6,
        FdtsDiv4N8 = 7,
        FdtsDiv8N6 = 8,
        FdtsDiv8N8 = 9,
        FdtsDiv16N5 = 10,
        FdtsDiv16N6 = 11,
        FdtsDiv16N8 = 12,
        FdtsDiv32N5 = 13,
        FdtsDiv32N6 = 14,
        FdtsDiv32N8 = 15,
    }


    struct Input {
        prescaler: InputPrescaler,
        filter: InputFilter,
    }

    enum InputPin {
        TI1,
        TI2,
        TRC,
    }

    enum Selection {
        Output(Output),
        Input(Input, InputPin),
    }

    struct Config {
        selection: Selection,
        polarity: bool,
    }


    mod tim2 {
        use crate::{hal::pac::TIM2, prelude::*, rcc::Enable, timer};
        use super::*;

        impl Enable for TIM2 {
            type Rcc = Rcc;

            fn enable(rcc: &mut Self::Rcc) {
                rcc.apb1enr().modify(|_, w| w.tim2en().set_bit());
            }
        }

        impl timer::Instance for TIM2 {
            type ARR = u16;
            type PSC = u16;

            fn set_arr(&self, arr: Self::ARR) {
                self.arr().write(|w| w.arr().set(arr));
            }

            fn set_psc(&self, psc: Self::PSC) {
                self.psc().write(|w| w.psc().set(psc));
            }
        }


        impl timer::ChannelConfig for TIM2 {
            const CHANNELS: u8 = 4;
            type Config = Config;

            fn apply_config(&self, channel: u8, config: Self::Config) {
                todo!()
            }
        }


    }


}
