use std::f32::consts::PI;
use bevy::app::{App, Plugin, Startup};
use bevy::asset::Assets;
use bevy::color::Color;
use bevy::color::palettes::basic::RED;
use bevy::math::{Quat, Vec2, Vec3};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::{Camera, Capsule3d, Commands, Component, Cuboid, Mesh, Mesh3d, Query, Res, ResMut, Transform, With, Without};
use bevy_rapier3d::dynamics::LockedAxes;
use bevy_rapier3d::geometry::{Collider, Restitution};
use crate::controls::Controls;
use crate::transform_addon::*;
#[derive(Component)]
pub struct Character {
 pub  acceleration: f32,
 pub  deceleration: f32,
 pub  max_speed: f32,
 pub  jumping: bool,
}


pub struct CharacterManager;
impl Character {
  fn default() -> Self {
    Self {
      acceleration: 0.001,
      deceleration: 0.001,
      max_speed: 0.1,
      jumping: false,
    }
  }
}


impl Plugin for CharacterManager {
  fn build(&self, app: &mut App) {
    app.add_systems(Startup, add_character);
  }
}
pub fn add_character(
  mut commands: Commands,
  mut meshes: ResMut<Assets<Mesh>>,
  mut materials: ResMut<Assets<StandardMaterial>>,
) {
  let shape = Capsule3d::new(0.5, 1.0);
  let collider = Collider::capsule(Vec3::new(0.0, -0.5, 0.0), Vec3::new(0.0, 0.5, 0.0), 0.5);

  let head_shape = Cuboid::new(1.8, 1.2, 1.4);
  let mesh = Mesh3d(meshes.add(shape));
  let mesh_head = Mesh3d(meshes.add(head_shape));
  let material_handle = materials.add(StandardMaterial {
    base_color: Color::from(RED),
    ..Default::default()
  });
  let mesh_material = MeshMaterial3d::from(material_handle);
  let body = commands
    .spawn((
      mesh,
      mesh_material.clone(),
      Transform::from_xyz(0.0, 5.0, 0.0),
      Character::default(),
      bevy_rapier3d::dynamics::RigidBody::Dynamic,
      collider,
      LockedAxes::ROTATION_LOCKED,
      Restitution::coefficient(0.7),
      Velocity(Vec3::new(0.0, 0.0, 0.0)),
    ))
    .with_children(|parent| {
      parent.spawn((
        mesh_head,
        mesh_material,
        Transform::from_xyz(0.0, 1.6, 0.2),
        Velocity(Vec3::new(0.0, 0.0, 0.0)),
      ));
    });
}


pub fn character_movement(
  mut character_query: Query<(&mut Character, &mut Velocity, &mut Transform)>,
  camera_transform: Query<&Transform, (With<Camera>, Without<Character>)>,
  controls: Res<Controls>,
) {
  for camera in camera_transform.iter() {
    for (character, mut velocity, mut transform) in character_query.iter_mut() {
      let mut should_decelerate = true;
      let mut camera_forward = camera.rotation * Vec3::Z;
      camera_forward.y = 0.0;
      camera_forward = camera_forward.normalize();

      let camera_angle = camera_forward.x.atan2(camera_forward.z);

      let mut dir = Quat::from_rotation_y(PI);

      let mut v = Vec2::new(0.0, 0.0);

      if controls.forward {
        v.y -= 1.0;
        should_decelerate = false
      }
      if controls.backward {
        v.y += 1.0;
        should_decelerate = false
      }
      if controls.right {
        v.x += 1.0;
        should_decelerate = false
      }
      if controls.left {
        v.x -= 1.0;
        should_decelerate = false
      }
      if v.x.abs() <= 0.1 && v.y.abs() <= 0.1 {
        should_decelerate = true
      }

      if !should_decelerate {
        v = v.normalize();

        let angle = v.x.atan2(v.y);
        dir = Quat::from_rotation_y(camera_angle + angle);
        transform.rotation = transform.rotation.rotate_towards(dir, 0.05);
      }

      //  if should_decelerate {
      //  let old = velocity.0.normalize();
      //  if old.dot(old) <= 0.001 {
      //    velocity.0 = Vec3::ZERO;
      //    return;
      //  }
      //  velocity.0 -= character.deceleration * old;
      //  return;
      //}
      let velmag = velocity.0.dot(velocity.0).sqrt();
      let mut scalar = velmag + character.acceleration;
      if should_decelerate {
        scalar = 0.0;
      }
      if scalar > character.max_speed {
        scalar = character.max_speed;
      }
      velocity.0 = scalar * (transform.rotation * Vec3::Z);
    }
  }
}

pub fn jumping(
  mut character_query: Query<(&mut Character, &mut Velocity, &mut Transform)>,
  camera_transform: Query<&Transform, (With<Camera>, Without<Character>)>,
  controls: Res<Controls>,
) {
  for (mut character, mut velocity, mut transform) in character_query.iter_mut() {
    if character.jumping {}
  }
}
