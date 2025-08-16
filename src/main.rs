mod easing_functions;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use std::fmt::Display;
use std::ops::Deref;
use bevy::ecs::event::EventIterator;
use bevy::input::ButtonState;
use bevy::picking::input::touch_pick_events;

#[derive(Component)]
struct Position {
    x: f32,
    y: f32,
}

#[derive(Component)]
struct Velocity {
    x: f32,
    y: f32,
}
fn hello() {
    println!("Hello, world!");
}
fn print_positions(query: Query<&Position>) {
    for pos in query.iter() {
        println!("position x: {}, position y: {}", pos.x, pos.y);
    }
}
#[derive(Component)]
struct Person;
#[derive(Component)]
struct Name(String);
impl Display for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
pub fn add_people(mut commands: Commands) {
    commands.spawn((Person, Name("Bobby".to_string())));
    commands.spawn((Person, Name("Sobby".to_string())));
    commands.spawn((Person, Name("Tom".to_string())));
}

pub fn greet(time: Res<Time>, mut timer: ResMut<GreetTimer>, query: Query<&Name, With<Person>>) {
    println!("elapsed: {}", time.delta_secs());
    if timer.0.tick(time.delta()).just_finished() {
        timer.1 = (timer.1 + 1) % query.iter().len();
        for name in query.iter() {
            println!("Hello number {} {}!", timer.1, name);
        }
    }
}

pub struct GreetPlugin;
impl Plugin for GreetPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GreetTimer(
            Timer::from_seconds(2.0, TimerMode::Repeating),
            0,
        ));
        app.add_systems(Startup, add_people);
        app.add_systems(Update, greet);
    }
}

#[derive(Resource)]
pub struct GreetTimer(Timer, usize);

fn main() {
    let mut app = App::new()
        .add_plugins(DefaultPlugins)
        //.add_plugins(GreetPlugin)
        .add_systems(Update, keyboard_input_system)
        
        .run();

    //caprintln!("Hello, world!");
}

/// This system responds to certain key presses
fn keyboard_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut event_reader: EventReader<KeyboardInput>,
    //key_input: Res<ButtonInput<KeyCode>>,
) {
   
    // KeyCode is used when you want the key location across different keyboard layouts
    // See https://w3c.github.io/uievents-code/#code-value-tables for the locations
    if keyboard_input.pressed(KeyCode::KeyA) {
        info!("'A' currently pressed");
    }

    if keyboard_input.just_pressed(KeyCode::KeyA) {
        info!("'A' just pressed");
    }
    if keyboard_input.just_released(KeyCode::KeyA) {
        info!("'A' just released");
    }
    
    for e in event_reader.read() {
        info!("{:?}", e);
        }
        
    } 




    
    // Key is used when you want a specific key, no matter where it is located.
    // This is useful for symbols that have a specific connotation, e.g. '?' for
    // a help menu or '+'/'-' for zoom
    // let key = Key::Character("?".into());
    // if key_input.pressed(key.clone()) {
    //     info!("'?' currently pressed");
    // }
    // if key_input.just_pressed(key.clone()) {
    //     info!("'?' just pressed");
    // }
    // if key_input.just_released(key) {
    //     info!("'?' just released");
    // }

