use bevy::prelude::*;
use bevy_rapier2d::prelude::*;
use std::f32::consts::FRAC_PI_2;

const BLUE_SPRITE: &str = "blue-rocket.png";
const RED_SPRITE: &str = "red-rocket.png";
const BOOSTER_SPRITE: &str = "booster.png";

const SPRITE_WIDTH: f32 = 32.0;

const ROTATION_FULCRUM: f32 = SPRITE_WIDTH * 10.0;
const ROTATION_POWER: f32 = 35.0;
const ROTATION_DAMPING: f32 = 5.0;

const BOOSTER_POWER: f32 = 500_000.0;
const DRAG: f32 = -1000.0;

const START_DISTANCE: f32 = 400.0;

const RESTITUTION: f32 = 0.7;

#[derive(Component, Debug)]
enum Rocket {
    Blue,
    Red,
}

impl Rocket {
    fn up_key(&self) -> KeyCode {
        match self {
            Rocket::Blue => KeyCode::ArrowUp,
            Rocket::Red => KeyCode::KeyW,
        }
    }

    fn left_key(&self) -> KeyCode {
        match self {
            Rocket::Blue => KeyCode::ArrowLeft,
            Rocket::Red => KeyCode::KeyA,
        }
    }

    fn right_key(&self) -> KeyCode {
        match self {
            Rocket::Blue => KeyCode::ArrowRight,
            Rocket::Red => KeyCode::KeyD,
        }
    }
}

#[derive(Component)]
struct Booster;

pub struct RocketPlugin;

impl Plugin for RocketPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(FixedUpdate, input.before(PhysicsSet::SyncBackend));
    }
}

fn input(
    input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&Rocket, &Transform, &Velocity, &mut ExternalForce, &Children)>,
    mut booster_query: Query<&mut Visibility, With<Booster>>,
) {
    for (rocket, transform, velocity, mut external, children) in &mut query {
        let rotate = |v: Vec2| (transform.rotation * v.extend(0.0)).truncate();
        let thrusting = input.pressed(rocket.up_key());

        // magnitude of force to apply at fulcrum
        let mut rot_force_mag = velocity.angular * ROTATION_DAMPING;
        if input.pressed(rocket.right_key()) {
            rot_force_mag += ROTATION_POWER;
        }
        if input.pressed(rocket.left_key()) {
            rot_force_mag -= ROTATION_POWER;
        }

        // drag, plus the sideways force applied at a fulcrum ahead of the rocket
        let mut force = velocity.linear * DRAG + rotate(Vec2::X * rot_force_mag * ROTATION_FULCRUM);
        if thrusting {
            force += rotate(Vec2::Y * BOOSTER_POWER);
        }

        external.force = force;
        external.torque = -rot_force_mag * ROTATION_FULCRUM * ROTATION_FULCRUM;

        for &child in children {
            if let Ok(mut booster) = booster_query.get_mut(child) {
                booster.set_if_neq(if thrusting {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let booster_sprite = asset_server.load(BOOSTER_SPRITE);

    for (rocket, sprite, x, angle) in [
        (Rocket::Red, RED_SPRITE, -START_DISTANCE, -FRAC_PI_2),
        (Rocket::Blue, BLUE_SPRITE, START_DISTANCE, FRAC_PI_2),
    ] {
        commands
            .spawn((
                rocket,
                Sprite::from_image(asset_server.load(sprite)),
                Transform::from_xyz(x, 0.0, 0.0).with_rotation(Quat::from_rotation_z(angle)),
                RigidBody::Dynamic,
                GravityScale(0.0),
                Collider::ball(SPRITE_WIDTH / 2.0),
                Restitution::coefficient(RESTITUTION),
                Velocity::default(),
                ExternalForce::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Booster,
                    Sprite::from_image(booster_sprite.clone()),
                    Transform::from_translation(-Vec3::Y * SPRITE_WIDTH),
                    Visibility::Hidden,
                ));
            });
    }
}
