#![allow(unused_imports, dead_code)]

mod geofence;
mod geofence_h;
use crate::geofence_h::Point;

extern "C" {
    fn __transpiler_isa(child: i32, ancestor: i32) -> bool;
    fn is_position_in_geofence(
        p_ptr: *mut Point,
        vertices: *const Point,
        number_of_vertices: u64,
    ) -> bool;
    fn tan(_: f64) -> f64;
    fn log(_: f64) -> f64;
}
