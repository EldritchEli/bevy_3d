use bevy::prelude::*;
use crate::controls::Controls;

#[derive(Component, Clone, Debug)]
pub struct Velocity(pub Vec3);


pub fn update_positions(mut query: Query<(&mut Transform, &mut Velocity)>) {
  for (mut transform, mut velocity) in query.iter_mut() {
    transform.translation += velocity.0;
  }
}
