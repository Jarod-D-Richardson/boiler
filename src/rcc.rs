


pub trait Configure {
    type Clocks;
    type Config: Default;

    fn configure<F>(&self, configure: F) -> Self::Clocks
    where
        F: FnOnce(Self::Config) -> Self::Clocks,
    {

        let config = Self::Config::default();
        todo!()
    }


}


pub trait Enable<RccRegisterBlock> {
    fn enable(rcc: &mut RccRegisterBlock);
}

pub trait Enable2 {
    type RccRegisterBlock;
    fn enable(rcc: &mut Self::RccRegisterBlock);
}

