use crate::{Decrement, Increment, One, Primitive, ToPrimitive, Zero};
use std::ops::*;

#[derive(Default, Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Debug, Hash)]
pub struct Coord<T> {
    pub x: T,
    pub y: T,
}

#[derive(Clone, Copy)]
pub struct Transform<T> {
    pub x: Coord<T>,
    pub y: Coord<T>,
    pub t: Coord<T>,
}

pub const fn coord<T>(x: T, y: T) -> Coord<T> {
    Coord { x, y }
}

pub trait ToCoord<T> {
    fn to(self) -> Coord<T>;
}

impl<T> Coord<T> {
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    pub fn to<U: Primitive>(self) -> Coord<U>
    where
        T: ToPrimitive<U> + Copy,
    {
        coord(self.x.to(), self.y.to())
    }

    pub fn dot(self, rhs: Self) -> T
    where
        T: Add<Output = T> + Mul<Output = T> + Copy,
    {
        self.x * rhs.x + self.y * rhs.y
    }

    pub fn wedge(self, rhs: Self) -> T
    where
        T: Sub<Output = T> + Mul<Output = T> + Copy,
    {
        self.x * rhs.y - self.y * rhs.x
    }

    pub fn comp_mul(self, rhs: Self) -> Self
    where
        T: Mul<Output = T> + Copy,
    {
        coord(self.x * rhs.x, self.y * rhs.y)
    }

    pub fn len_sq(self) -> T
    where
        T: Add<Output = T> + Mul<Output = T> + Copy,
    {
        self.x * self.x + self.y * self.y
    }

    pub fn tuple(self) -> (T, T) {
        (self.x, self.y)
    }
}

impl<T: Increment + Decrement> Coord<T> {
    pub fn left(&self) -> Self {
        coord(self.x.get_dec(), self.y)
    }

    pub fn right(&self) -> Self {
        coord(self.x.get_inc(), self.y)
    }

    pub fn up(&self) -> Self {
        coord(self.x, self.y.get_dec())
    }

    pub fn down(&self) -> Self {
        coord(self.x, self.y.get_inc())
    }

    pub fn left_up(&self) -> Self {
        coord(self.x.get_dec(), self.y.get_dec())
    }

    pub fn right_up(&self) -> Self {
        coord(self.x.get_inc(), self.y.get_dec())
    }

    pub fn left_down(&self) -> Self {
        coord(self.x.get_dec(), self.y.get_inc())
    }

    pub fn right_down(&self) -> Self {
        coord(self.x.get_inc(), self.y.get_inc())
    }

    pub fn neighbors4(&self) -> [Self; 4] {
        [self.left(), self.right(), self.up(), self.down()]
    }

    pub fn neighbors8(&self) -> [Self; 8] {
        [
            self.left_up(),
            self.up(),
            self.right_up(),
            self.left(),
            self.right(),
            self.left_down(),
            self.down(),
            self.right_down(),
        ]
    }
}

impl<T> Transform<T> {
    pub fn new(x: Coord<T>, y: Coord<T>, t: Coord<T>) -> Self {
        Self { x, y, t }
    }

    fn identity() -> Self
    where
        T: Zero + One + Copy,
    {
        let zero = T::zero();
        let one = T::one();
        Self {
            x: coord(one, zero),
            y: coord(zero, one),
            t: coord(zero, zero),
        }
    }
}

impl<T> Transform<T>
where
    T: Add<Output = T> + Mul<Output = T> + Copy,
{
    pub fn transform(&self, coord: Coord<T>) -> Coord<T> {
        self.x * coord.x + self.y * coord.y + self.t
    }

    pub fn translate(&self, coord: Coord<T>) -> Self {
        Self {
            x: self.x,
            y: self.y,
            t: self.t + coord,
        }
    }

    pub fn rotate_90_ccw(&self) -> Self
    where
        T: Zero + One + Neg<Output = T> + Copy,
    {
        Self::rotation_90_ccw() * *self
    }

    pub fn rotate_90_cw(&self) -> Self
    where
        T: Zero + One + Neg<Output = T> + Copy,
    {
        Self::rotation_90_cw() * *self
    }

    pub fn translation(coord: Coord<T>) -> Self
    where
        T: Zero + One,
    {
        Self {
            x: Self::identity().x,
            y: Self::identity().y,
            t: coord,
        }
    }

    pub fn rotation_90_ccw() -> Self
    where
        T: Zero + One + Neg<Output = T> + Copy,
    {
        let zero = T::zero();
        let one = T::one();

        Self {
            x: coord(zero, -one),
            y: coord(one, zero),
            t: coord(zero, zero),
        }
    }

    pub fn rotation_90_cw() -> Self
    where
        T: Zero + One + Neg<Output = T> + Copy,
    {
        let zero = T::zero();
        let one = T::one();

        Self {
            x: coord(zero, one),
            y: coord(-one, zero),
            t: coord(zero, zero),
        }
    }
}

impl<T> Default for Transform<T>
where
    T: Zero + One + Copy,
{
    fn default() -> Self {
        Self::identity()
    }
}

impl<T: Neg<Output = T>> Coord<T> {
    pub fn turn_left(self) -> Self {
        Self {
            x: self.y,
            y: -self.x,
        }
    }

    pub fn turn_right(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }
}

impl<T: Neg<Output = T>> Neg for Coord<T> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            x: self.x.neg(),
            y: self.y.neg(),
        }
    }
}

impl<T: Add<Output = T>> Add for Coord<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        coord(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<T: AddAssign> AddAssign for Coord<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl<T: Sub<Output = T>> Sub for Coord<T> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        coord(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<T: SubAssign> SubAssign for Coord<T> {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl<T: Mul<Output = T> + Copy> Mul<T> for Coord<T> {
    type Output = Self;
    fn mul(self, rhs: T) -> Self::Output {
        coord(self.x * rhs, self.y * rhs)
    }
}

impl<T: MulAssign + Copy> MulAssign<T> for Coord<T> {
    fn mul_assign(&mut self, rhs: T) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl<T: Div<Output = T> + Copy> Div<T> for Coord<T> {
    type Output = Self;
    fn div(self, rhs: T) -> Self::Output {
        coord(self.x / rhs, self.y / rhs)
    }
}

impl<T: DivAssign + Copy> DivAssign<T> for Coord<T> {
    fn div_assign(&mut self, rhs: T) {
        self.x /= rhs;
        self.y /= rhs;
    }
}
impl<T: Rem<Output = T> + Copy> Rem<T> for Coord<T> {
    type Output = Self;
    fn rem(self, rhs: T) -> Self::Output {
        coord(self.x % rhs, self.y % rhs)
    }
}

impl<T: RemAssign + Copy> RemAssign<T> for Coord<T> {
    fn rem_assign(&mut self, rhs: T) {
        self.x %= rhs;
        self.y %= rhs;
    }
}

impl<T> From<(T, T)> for Coord<T> {
    fn from(value: (T, T)) -> Self {
        coord(value.0, value.1)
    }
}

impl<T> From<Coord<T>> for (T, T) {
    fn from(value: Coord<T>) -> Self {
        (value.x, value.y)
    }
}

impl<T: std::fmt::Display> std::fmt::Display for Coord<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

macro_rules! impl_rhs_mul {
    ($($t:ty),+) => {
        $(
            impl Mul<Coord<$t>> for $t {
                type Output = Coord<$t>;
                fn mul(self, rhs: Coord<$t>) -> Self::Output {
                    rhs * self
                }
            }
        )+
    };
}

impl_rhs_mul!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
);

impl<T> Mul for Transform<T>
where
    T: Add<Output = T> + Mul<Output = T> + Copy,
{
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x * rhs.x.x + self.y * rhs.x.y,
            y: self.x * rhs.y.x + self.y * rhs.y.y,
            t: self.x * rhs.t.x + self.y * rhs.t.y + self.t,
        }
    }
}

impl<T> MulAssign<Transform<T>> for Transform<T>
where
    T: Add<Output = T> + Mul<Output = T> + Copy,
{
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl<T> Mul<Coord<T>> for Transform<T>
where
    T: Add<Output = T> + Mul<Output = T> + Copy,
{
    type Output = Coord<T>;
    fn mul(self, rhs: Coord<T>) -> Self::Output {
        self.transform(rhs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbors_follow_screen_coordinates_in_order() {
        let point = coord(-2, 3);
        assert_eq!(
            point.neighbors4(),
            [coord(-3, 3), coord(-1, 3), coord(-2, 2), coord(-2, 4)]
        );
        assert_eq!(
            point.neighbors8(),
            [
                coord(-3, 2),
                coord(-2, 2),
                coord(-1, 2),
                coord(-3, 3),
                coord(-1, 3),
                coord(-3, 4),
                coord(-2, 4),
                coord(-1, 4),
            ]
        );
    }

    #[test]
    fn dot_and_component_product_handle_mixed_signs() {
        let a = coord(2, -3);
        let b = coord(-4, 5);
        assert_eq!(a.dot(b), -23);
        assert_eq!(a.comp_mul(b), coord(-8, -15));
        assert_eq!(a.dot(coord(3, 2)), 0);
    }

    #[test]
    fn quarter_turns_follow_screen_coordinates_and_are_inverses() {
        let point = coord(2, -3);
        assert_eq!(point.turn_left(), coord(-3, -2));
        assert_eq!(point.turn_right(), coord(3, 2));
        assert_eq!(point.turn_left().turn_right(), point);
        assert_eq!(point.turn_left().turn_left().turn_left().turn_left(), point);
    }

    #[test]
    fn transform_applies_basis_vectors_and_translation() {
        let transform = Transform::new(coord(2, 1), coord(-3, 4), coord(5, -6));
        assert_eq!(transform.transform(coord(7, -2)), coord(25, -7));
        assert_eq!(transform * coord(7, -2), coord(25, -7));
        assert_eq!(transform * coord(0, 0), coord(5, -6));
    }

    #[test]
    fn identity_and_translation_preserve_displacements() {
        let point = coord(-2, 3);
        assert_eq!(Transform::default() * point, point);
        let translation = Transform::translation(coord(5, -7));
        assert_eq!(translation * point, coord(3, -4));
        assert_eq!(
            translation * (point + coord(4, -1)) - translation * point,
            coord(4, -1)
        );
    }

    #[test]
    fn rotation_transforms_match_coordinate_turns() {
        let point = coord(2, -3);
        let ccw = Transform::rotation_90_ccw();
        let cw = Transform::rotation_90_cw();
        assert_eq!(ccw * point, coord(-3, -2));
        assert_eq!(cw * point, coord(3, 2));
        assert_eq!((ccw * cw) * point, point);
        assert_eq!((cw * cw * cw * cw) * point, point);
    }

    #[test]
    fn translating_and_rotating_a_transform_act_in_world_space() {
        let transform = Transform::new(coord(2, 1), coord(-3, 4), coord(5, -6));
        let point = coord(7, -2);
        assert_eq!(transform.translate(coord(3, -2)) * point, coord(28, -9));
        assert_eq!(transform.rotate_90_ccw() * point, coord(-7, -25));
        assert_eq!(transform.rotate_90_cw() * point, coord(7, 25));
        assert_eq!(
            transform.rotate_90_ccw().rotate_90_cw() * point,
            transform * point
        );
        assert_eq!(transform * point, coord(25, -7));
    }

    #[test]
    fn composition_applies_the_right_transform_first() {
        let left = Transform::new(coord(2, 1), coord(-1, 3), coord(4, -2));
        let right = Transform::new(coord(1, -2), coord(3, 1), coord(-5, 6));
        let composed = left * right;
        let mut assigned = left;
        assigned *= right;

        for point in [coord(0, 0), coord(1, 0), coord(0, 1), coord(2, -3)] {
            assert_eq!(composed * point, left * (right * point));
            assert_eq!(assigned * point, composed * point);
        }
        assert_eq!(composed * coord(2, -3), coord(-19, -17));
        assert_eq!((right * left) * coord(2, -3), coord(-21, -25));
    }

    #[test]
    fn transforms_support_fractional_coordinates() {
        let transform = Transform::new(coord(1.5_f64, 0.5), coord(-0.5, 2.0), coord(0.25, -0.75));
        assert_eq!(transform * coord(2.0, -1.0), coord(3.75, -1.75));
        assert_eq!(
            transform.rotate_90_ccw() * coord(2.0, -1.0),
            coord(-1.75, -3.75)
        );
    }
}
