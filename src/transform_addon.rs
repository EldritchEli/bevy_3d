use bevy::prelude::*;
use crate::controls::Controls;

#[derive(Component, Clone, Debug)]
pub struct Velocity(pub Vec3);

#[derive(Component, Clone, Debug)]
pub struct RotationalVelocity{
  velocity: Vec2,
  pub max: f32,
  pub acceleration: f32,
  pub deceleration: f32,
}



impl RotationalVelocity {
  pub fn new(max: f32, acceleration: f32, deceleration: f32) -> Self {
    Self {velocity : Vec2::ZERO, max, acceleration, deceleration}
  }
  /// input.x is local pitch, input.y is global yaw
  pub fn increase_velocity(&mut self, input: Vec2) {
    self.velocity = self.velocity + input;
    if self.velocity.length() > self.max {
      self.velocity = self.velocity.normalize() *self.max;
    }
  }
}
pub fn update_positions(mut query: Query<(&mut Transform, &mut Velocity)>) {
  for (mut transform, mut velocity) in query.iter_mut() {
    transform.translation += velocity.0;
  }
}

pub fn update_rotations(time: Res<Time>, mut query: Query<(&mut Transform, &mut RotationalVelocity)>) {

  for (mut transform, mut velocity) in query.iter_mut() {
    dbg!(&velocity);
    let quat = transform.rotation;
    transform.rotation = Quat::from_rotation_y(velocity.velocity.x * time.delta_secs())
      * quat
      * Quat::from_rotation_x(velocity.velocity.y * time.delta_secs());
  }
}
