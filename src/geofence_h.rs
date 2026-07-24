use super::*;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Point {
    pub(crate) x: f64,
    pub(crate) y: f64,
}
