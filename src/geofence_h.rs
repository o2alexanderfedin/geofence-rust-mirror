use super::*;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Point {
    pub(crate) x: f64,
    pub(crate) y: f64,
}
