use std::f32::consts::PI;
use bevy::asset::AssetContainer;
use bevy::prelude::*;
use crate::character::Character;
use crate::controls::Controls;
use crate::transform_addon::RotationalVelocity;

const SPEED_MULTIPLIER: f32 = 0.1;
#[derive(States, Debug, Default, Clone, Eq, PartialEq, Hash)]
pub enum CameraState {
  #[default]
  Free,
  Orbital,
}

pub fn modify_camera_startup(mut commands: Commands, query: Query<Entity,With<Camera3d>>) {
    println!("modify camera startup");
    for entity in query.iter() {
      println!("entity");
      dbg!(entity);
     commands.entity(entity).insert(RotationalVelocity::new(1.0, 0.1, 0.1));
    }
}

pub fn toggle_control_state(controls: Res<Controls>, mut next_state: ResMut<NextState<CameraState>>) {
  if controls.keyboard_digits[1] {
    next_state.set(CameraState::Free)
  } else if controls.keyboard_digits[2] {
    next_state.set(CameraState::Orbital)
  }
}

pub fn camera_movement_orbital(
  time: Res<Time>,
  controls: Res<Controls>,
  chars: Query<&Transform, With<Character>>,
  mut cameras: Query<&mut Transform, (With<Camera>, Without<Character>)>,
) {
  const MAX_DISTANCE: f32 = 15.0;
  const MIN_DISTANCE: f32 = 12.0;
  const ANGLE: f32 = 0.07;
  for mut camera in cameras.iter_mut() {
    for char in chars {
      let mut target = char.translation;
      target.y = camera.translation.y;
      let mut translation_target = char.translation;
      // translation_target.y += 2.0;
      let distance = camera.translation.distance(translation_target);

      if distance > MAX_DISTANCE || distance < MIN_DISTANCE {
        let lerp_mod = if distance < MIN_DISTANCE {
          (distance - MIN_DISTANCE) * 0.005
        } else {
          (distance - MAX_DISTANCE) * 0.0007
        };

        dbg!(lerp_mod);
        camera.translation = camera.translation.lerp(target, lerp_mod);
      }

      let char_vec = (char.translation - camera.translation).normalize();
      let rotation_factor = 1.0 - camera.forward().as_vec3().dot(char_vec);

      let target_rotation = camera.looking_at(char.translation, Vec3::Y);
      let angle = camera.rotation.angle_between(char.rotation) / PI;
      camera.rotation = camera
        .rotation
        .rotate_towards(target_rotation.rotation, rotation_factor * ANGLE);

      let camerax = camera.local_x().as_vec3();

      camera.rotate_around(
        char.translation,
        Quat::from_axis_angle(
          camerax,
          0.3 * controls.mouse_delta.y * time.delta_secs() * PI,
        ),
      );
      camera.rotate_around(
        char.translation,
        Quat::from_rotation_y(0.3 * controls.mouse_delta.x * time.delta_secs() * PI),
      );
    }
  }
}


pub fn camera_movement_free(
  time: Res<Time>,
  mut query: Query<(&mut Transform, &mut RotationalVelocity), With<Camera>>,
  controls: Res<Controls>,
) {
  for  (mut transform,mut rotation_velocity) in query.iter_mut() {
    let quat = transform.rotation.clone();
  //  transform.rotation = Quat::from_rotation_y(-controls.mouse_delta.x * time.delta_secs())
  //    * quat
  //    * Quat::from_rotation_x(-controls.mouse_delta.y * time.delta_secs());
    rotation_velocity.increase_velocity(controls.mouse_delta);
    let rotation = transform.rotation.clone();
    if controls.up {
      transform.translation += rotation * Vec3::Y * 0.1;
    }
    if controls.down {
      transform.translation -= rotation * Vec3::Y * 0.1;
    }
    if controls.forward {
      transform.translation -= rotation * Vec3::Z * 0.1;
    }
    if controls.backward {
      transform.translation += rotation * Vec3::Z * 0.1;
    }
    if controls.right {
      transform.translation += rotation * Vec3::X * 0.1;
    }
    if controls.left {
      transform.translation -= rotation * Vec3::X * 0.1;
    }
  }
}
