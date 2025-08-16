use bevy::prelude::ops::{powf, sin};
use std::f32::consts::PI;

//function easeOutElastic(x: number): number {
//const c4 = (2 * Math.PI) / 3;
//
//return x === 0
//? 0
//: x === 1
//? 1
//: Math.pow(2, -10 * x) * Math.sin((x * 10 - 0.75) * c4) + 1;
//
//}
pub fn ease_out_elastic(x: f32) -> f32 {
    const C4: f32 = 2.0 * PI / 3.0;
    if x <= 0.0 {
        0.0
    } else if x >= 1.0 {
        1.0
    } else {
        powf(2.0, -10.0 * x) * sin((x * 10.0 - 0.75) * C4) + 1.0
    }
}


//function easeInOutElastic(x: number): number {
//const c5 = (2 * Math.PI) / 4.5;
//
//return x === 0
//? 0
//: x === 1
//? 1
//: x < 0.5
//? -(Math.pow(2, 20 * x - 10) * Math.sin((20 * x - 11.125) * c5)) / 2
//: (Math.pow(2, -20 * x + 10) * Math.sin((20 * x - 11.125) * c5)) / 2 + 1;
pub fn ease_in_out_elastic(x: f32) -> f32 {
    const C5: f32 = 2.0 * PI / 4.5;
    if x <= 0.0 {
        0.0
    } else if x >= 1.0 {
        1.0
    } else if x < 0.5 {
        -(powf(2.0, 20.0 * x-10.0) * sin((20.0*x - 11.125) * C5))/2.0
    }
    else {
        -(powf(2.0, -20.0 * x+10.0) * sin((20.0*x - 11.125) * C5))/2.0+1.0
    }
}
