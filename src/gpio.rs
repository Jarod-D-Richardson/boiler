


mod sealed {
    pub trait Sealed {}
}


pub struct Pin<const P: char, const N: u8>;


mod gpioa {
    use super::*;

    pub struct GPIOA;

    pub struct Pins {
        pa0: Pin<'A', 0>
    }



    impl GPIOA {

    }

}


struct Foo<A, B, C> {
    a: A,
    b: B,
    c: C,
}

impl<A, B, C> Foo<A, B, C> {
}


impl<A, B, C> Foo<A, B, C> {}









