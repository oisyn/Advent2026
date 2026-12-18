mod parser;
use std::fmt::Display;

pub use parser::*;

mod input;
pub use input::*;

mod primitives;
pub use primitives::*;

mod field;
pub use field::*;

mod coord;
pub use coord::*;

pub use util_macros::aoc_day;

#[macro_export]
macro_rules! current_day {
    () => {
        env!("CARGO_CRATE_NAME")
    };
}

pub trait Exchange: Sized {
    fn exchange(&mut self, value: Self) -> Self {
        std::mem::replace(self, value)
    }
}

impl<T> Exchange for T {}

pub trait AocResult {
    type Part1: std::fmt::Display;
    type Part2: std::fmt::Display;
    type Error: std::error::Error + Send + Sync;

    fn result(self) -> Result<(Self::Part1, Self::Part2), Self::Error>;
}

impl<T, U> AocResult for (T, U)
where
    T: std::fmt::Display,
    U: std::fmt::Display,
{
    type Part1 = T;
    type Part2 = U;
    type Error = std::convert::Infallible;

    fn result(self) -> Result<(Self::Part1, Self::Part2), Self::Error> {
        Ok(self)
    }
}

#[derive(Debug)]
pub struct OptionNoneError;

impl Display for OptionNoneError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Option was None")
    }
}

impl std::error::Error for OptionNoneError {}

impl<T, U> AocResult for Option<(T, U)>
where
    T: std::fmt::Display,
    U: std::fmt::Display,
{
    type Part1 = T;
    type Part2 = U;
    type Error = OptionNoneError;

    fn result(self) -> Result<(Self::Part1, Self::Part2), Self::Error> {
        self.ok_or(OptionNoneError)
    }
}

impl<T, U, E> AocResult for Result<(T, U), E>
where
    T: std::fmt::Display,
    U: std::fmt::Display,
    E: std::error::Error + Send + Sync,
{
    type Part1 = T;
    type Part2 = U;
    type Error = E;

    fn result(self) -> Result<(Self::Part1, Self::Part2), Self::Error> {
        self
    }
}

pub fn to_str(b: &[u8]) -> &str {
    unsafe { std::str::from_utf8_unchecked(b) }
}

pub fn is_nl(c: u8) -> bool {
    c == b'\r' || c == b'\n'
}

pub fn gcd<T>(mut a: T, mut b: T) -> T
where
    T: Copy + Default + Eq + std::ops::Rem<T, Output = T>,
{
    let zero = Default::default();
    while b != zero {
        (a, b) = (b, a % b);
    }
    a
}

mod helper {
    pub trait DivEuclid {
        fn div_euclid(self, other: Self) -> Self;
    }

    macro_rules! impl_div_euclid {
        ($($t:ty),+) => {
            $(
                impl DivEuclid for $t {
                    fn div_euclid(self, other: Self) -> Self {
                        self.div_euclid(other)
                    }
                }
            )+
        };
    }

    impl_div_euclid!(
        u8, i8, u16, i16, u32, i32, u64, i64, u128, i128, usize, isize, f32, f64
    );
}

pub fn extended_euclidian<T>(mut a: T, mut b: T) -> (T, T, T)
where
    T: Copy
        + Default
        + Eq
        + std::ops::Sub<T, Output = T>
        + std::ops::Mul<T, Output = T>
        + Increment
        + helper::DivEuclid,
{
    let zero = <T as Default>::default();
    let one = zero.get_inc();
    let (mut os, mut s) = (one, zero);
    let (mut ot, mut t) = (zero, one);

    while b != zero {
        let q = a.div_euclid(b);
        (a, b) = (b, a - q * b);
        (os, s) = (s, os - q * s);
        (ot, t) = (t, ot - q * t);
    }

    (a, os, ot)
}

#[cfg(test)]
mod tests {
    use super::AocResult;

    #[test]
    fn option_result_preserves_values() {
        assert_eq!(Some((1, "two")).result().unwrap(), (1, "two"));
    }

    #[test]
    fn option_result_none_is_an_error() {
        fn require_error<E: std::error::Error + Send + Sync>(error: E) -> E {
            error
        }

        let error = require_error(None::<(i32, i32)>.result().unwrap_err());
        assert_eq!(error.to_string(), "Option was None");
    }
}
