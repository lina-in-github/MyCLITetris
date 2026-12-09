use std::ops::{Add, Index, IndexMut, Sub};

pub const SIZE_X: usize = 10;
pub const SIZE_Y: usize = 20;
pub const BIAS_UI: usize = 2;
pub const ROW_RENDER: usize = 3;
//pub const FAIL_LINE:usize=9;
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Point<T>
where
    T: Copy + PartialEq + PartialOrd + Add<Output = T> + Sub<Output = T>,
{
    pub x: T,
    pub y: T,
}

pub type IntPoint = Point<i32>;
impl<T> Point<T>
where
    T: Copy + PartialEq + PartialOrd + Add<Output = T> + Sub<Output = T>,
{
    pub fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
}
impl<T> Index<IntPoint> for Vec<Vec<T>> {
    type Output = T;

    fn index(&self, index: IntPoint) -> &Self::Output {
        &(self[index.y as usize][index.x as usize])
    }
}
impl<T> IndexMut<IntPoint> for Vec<Vec<T>> {
    fn index_mut(&mut self, index: IntPoint) -> &mut T {
        &mut (self[index.y as usize][index.x as usize])
    }
}
pub type Grid<T> = Vec<Vec<T>>;
