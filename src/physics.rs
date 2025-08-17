use bevy::prelude::*;
use bevy_rapier3d::prelude::*;


pub struct PhysicsPlugin;
impl Plugin for PhysicsPlugin {
  fn build(&self, app: &mut App) {
    app
      .add_plugins(RapierPhysicsPlugin::<NoUserData>::default())
      .add_plugins(RapierDebugRenderPlugin::default())
     
      .add_systems(Startup, setup_physics);
     // .add_systems(Update, print_ball_altitude);
   
  }
}




fn setup_physics(mut commands: Commands) {
  /* Create the ground. */
  commands
    .spawn(Collider::cuboid(25.0, 0.1, 25.0))
    .insert(Transform::from_xyz(0.0, -0.0, 0.0));

  /* Create the bouncing ball. */
  commands
    .spawn(RigidBody::Dynamic)
    .insert(Collider::ball(0.5))
    .insert(Restitution::coefficient(0.7))
    .insert(Transform::from_xyz(0.0, 4.0, 0.0));
}

fn print_ball_altitude(positions: Query<&Transform, With<RigidBody>>) {
  for transform in positions.iter() {
    println!("Ball altitude: {}", transform.translation.y);
  }
}