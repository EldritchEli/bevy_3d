use bevy::prelude::*;

use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseButtonInput, MouseMotion, MouseWheel};

#[derive(Resource, Default)]
pub struct Controls {
 pub forward: bool,
 pub backward: bool,
 pub up: bool,
 pub down: bool,
 pub left: bool,
 pub right: bool,
 pub mouse_delta: Vec2,
 pub mouse_wheel_delta: f32,
 pub mouse_right: bool,
 pub mouse_left: bool,
 pub mouse_middle: bool,
 pub keyboard_digits: [bool; 10],
 pub esc: bool,
 pub mod1: bool,
 pub mod2: bool,
}

pub fn mouse_input_system(
  mut controls: ResMut<Controls>,
  mut motion: EventReader<MouseMotion>,
  mut wheel: EventReader<MouseWheel>,
  mut button_input: EventReader<MouseButtonInput>,
) {
  controls.mouse_delta = Vec2::ZERO;
  controls.mouse_wheel_delta = 0.0;

  for e in motion.read() {
    controls.mouse_delta = e.delta;
  }
  for e in wheel.read() {
    controls.mouse_wheel_delta = e.y;
  }

  for e in button_input.read() {
    let mut button = match e.button {
      MouseButton::Left => &controls.mouse_right,
      MouseButton::Right => &controls.mouse_left,
      MouseButton::Middle => &controls.mouse_middle,
      _ => {
        unreachable!("unknown mouse button")
      }
    };
  }
}
pub fn keyboard_input_system(
  mut controls: ResMut<Controls>,
  mut event_reader: EventReader<KeyboardInput>,
) {
  for e in event_reader.read() {
    let mut key = match e.key_code {
      KeyCode::KeyW => &mut controls.forward,
      KeyCode::KeyS => &mut controls.backward,
      KeyCode::KeyA => &mut controls.left,
      KeyCode::KeyD => &mut controls.right,
      KeyCode::KeyE => &mut controls.up,
      KeyCode::KeyQ => &mut controls.down,
      KeyCode::Digit0 => &mut controls.keyboard_digits[0],
      KeyCode::Digit1 => &mut controls.keyboard_digits[1],
      KeyCode::Digit2 => &mut controls.keyboard_digits[2],
      KeyCode::Digit3 => &mut controls.keyboard_digits[3],
      KeyCode::Digit4 => &mut controls.keyboard_digits[4],
      KeyCode::Digit5 => &mut controls.keyboard_digits[5],
      KeyCode::Digit6 => &mut controls.keyboard_digits[6],
      KeyCode::Digit7 => &mut controls.keyboard_digits[7],
      KeyCode::Digit8 => &mut controls.keyboard_digits[8],
      KeyCode::Digit9 => &mut controls.keyboard_digits[9],
      _ => continue,
    };
    *key = e.state.is_pressed()
  }
}
