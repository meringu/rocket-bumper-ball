use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

const HALF_HEIGHT: f32 = 720.0 / 2.0;
const HALF_WIDTH: f32 = 1280.0 / 2.0;
const WALL_HALF_THICKNESS: f32 = 10.0;

const RESTITUTION: f32 = 0.7;

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands) {
    let side = Vec2::new(WALL_HALF_THICKNESS, HALF_HEIGHT);
    let end = Vec2::new(HALF_WIDTH, WALL_HALF_THICKNESS);
    let x = Vec2::X * (HALF_WIDTH + WALL_HALF_THICKNESS);
    let y = Vec2::Y * (HALF_HEIGHT + WALL_HALF_THICKNESS);

    for (position, half) in [(x, side), (-x, side), (y, end), (-y, end)] {
        commands.spawn((
            Transform::from_translation(position.extend(0.0)),
            RigidBody::Fixed,
            Collider::cuboid(half.x, half.y),
            Restitution::coefficient(RESTITUTION),
        ));
    }
}
