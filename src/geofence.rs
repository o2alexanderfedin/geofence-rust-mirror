use super::*;
use crate::geofence_h::Point;

#[allow(unused_doc_comments)]
pub(crate) extern "C" fn is_point_in_polygon(p_ptr: &Point,
    vertices: *const Point, number_of_vertices: u64) -> bool {
    let mut number_of_intersections: i32 = 0;
    let inside: bool = 0;
    let x: f64 = (*p_ptr).x;
    let y: f64 = (*p_ptr).y;
    if number_of_vertices < 3 as u64 { return 0; }
    {
        let mut i: u64 = 0 as u64;
        '__b0: loop {
            if !(i < number_of_vertices) { break '__b0; }
            '__c0: loop {
                let x1: f64 = unsafe { (*vertices.add(i as usize)).x } as f64;
                let y1: f64 = unsafe { (*vertices.add(i as usize)).y } as f64;
                let x2: f64 =
                    unsafe {
                            (*vertices.add((i.wrapping_add(1 as u64) %
                                                number_of_vertices) as usize)).x
                        } as f64;
                let y2: f64 =
                    unsafe {
                            (*vertices.add((i.wrapping_add(1 as u64) %
                                                number_of_vertices) as usize)).y
                        } as f64;
                if y1 > y && y2 > y || y1 < y && y2 < y {

                    /// No intersection
                    break '__c0;
                } else {
                    /// intersection of line segment from vertices and line segment from given point
                    let s: f64 = x1 + (x2 - x1) * ((y - y1) / (y2 - y1));
                    if s <= x {
                        {
                            let __p = &mut number_of_intersections;
                            let __t = *__p;
                            *__p += 1;
                            __t
                        };
                        if x == x1 && y == y1 {

                            /// if the point is at the vertex, then we need to reduce one count
                            {
                                let __p = &mut number_of_intersections;
                                let __t = *__p;
                                *__p -= 1;
                                __t
                            };
                        } else if s == x1 && y == y1 {

                            /// if the intersection is at a vertex, then we need to reduce one count
                            {
                                let __p = &mut number_of_intersections;
                                let __t = *__p;
                                *__p -= 1;
                                __t
                            };
                        }
                    }
                }
                break '__c0;
            }
            {
                let __p = &mut i;
                let __t = *__p;
                *__p = (*__p).wrapping_add(1);
                __t
            };
        }
    }
    return number_of_intersections % 2 == 1;
}

pub(crate) extern "C" fn lon2x_m(lon: f64) -> f64 {
    return lon / (180 as f64 / 3.141592653589793) * 6378137 as f64;
}

pub(crate) extern "C" fn lat2y_m(lat: f64) -> f64 {
    return unsafe {
                log(unsafe {
                        tan(lat / (180 as f64 / 3.141592653589793) / 2 as f64 +
                                3.141592653589793 / 4 as f64)
                    })
            } * 6378137 as f64;
}
