use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

const SPRITE: &str = "ball.png";
const RADIUS: f32 = 32.0;

const RESTITUTION: f32 = 0.7;

pub struct BallPlugin;

impl Plugin for BallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Sprite::from_image(asset_server.load(SPRITE)),
        RigidBody::Dynamic,
        GravityScale(0.0),
        Collider::ball(RADIUS / 2.0),
        Restitution::coefficient(RESTITUTION),
    ));
}
