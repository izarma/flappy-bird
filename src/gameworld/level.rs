//! Spawn the main level.

use bevy::{prelude::*, window::PrimaryWindow};
use rand::{Rng, rng, rngs::ThreadRng};

use crate::{
    PausableSystems,
    asset_tracking::LoadResource,
    audio::music,
    gameworld::player::{PlayerAssets, Score, player},
    screens::Screen,
};

pub(super) fn plugin(app: &mut App) {
    app.load_resource::<LevelAssets>();
    app.add_systems(
        Update,
        update_obstacles
            .in_set(PausableSystems)
            .run_if(in_state(Screen::Gameplay)),
    );
}

#[derive(Resource, Asset, Clone, Reflect)]
#[reflect(Resource)]
pub struct LevelAssets {
    #[dependency]
    music: Handle<AudioSource>,
    pipe_image: Handle<Image>,
}

impl FromWorld for LevelAssets {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            music: assets.load("audio/music/Fluffing A Duck.ogg"),
            pipe_image: assets.load("images/game/pipe.png"),
        }
    }
}

//OBSTACLE
const OBSTACLE_AMOUNT: i32 = 5;
pub const OBSTACLE_WIDTH: f32 = 52.;
pub const OBSTACLE_HEIGHT: f32 = 320.;
const OBSTACLE_VERTICAL_OFFSET: f32 = 120.;
const OBSTACLE_GAP_SIZE: f32 = 60.;
const OBSTACLE_SPACING: f32 = 240.;
const OBSTACLE_SCROLL_SPEED: f32 = 150.;

#[derive(Component)]
pub(crate) struct Obstacle {
    pub(crate) pipe_direction: f32,
    pub(crate) passed: bool,
}

#[derive(Resource, Debug, Default, Clone, Copy, Reflect)]
#[reflect(Resource, Debug, Default, Clone)]
pub(crate) struct WindowManager {
    pub(crate) dimensions: Vec2,
}

/// A system that spawns the main level.
pub fn spawn_level(
    mut commands: Commands,
    level_assets: Res<LevelAssets>,
    player_assets: Res<PlayerAssets>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    window_query: Query<&mut Window, With<PrimaryWindow>>,
    mut score: ResMut<Score>,
) {
    score.current = 0;
    let window = window_query.single().unwrap();
    commands.insert_resource(WindowManager {
        dimensions: Vec2::new(window.width(), window.height()),
    });
    commands.spawn((
        Name::new("Level"),
        Transform::default(),
        Visibility::default(),
        DespawnOnExit(Screen::Gameplay),
        children![
            player(&player_assets, &mut texture_atlas_layouts),
            (
                Name::new("Gameplay Music"),
                music(level_assets.music.clone())
            )
        ],
    ));
    spawn_obstacles(&mut commands, window.width(), &level_assets.pipe_image);
}

fn generate_offset(rand: &mut ThreadRng) -> f32 {
    rand.random_range(-OBSTACLE_VERTICAL_OFFSET..OBSTACLE_VERTICAL_OFFSET)
}

fn get_centered_pipe_position() -> f32 {
    OBSTACLE_HEIGHT / 2. + OBSTACLE_GAP_SIZE
}

fn spawn_obstacles(commands: &mut Commands, window_width: f32, pipe_image: &Handle<Image>) {
    let mut rand = rng();
    for i in 0..OBSTACLE_AMOUNT {
        let y_offset = generate_offset(&mut rand);
        let x_pos = window_width / 2. + (OBSTACLE_SPACING * i as f32);
        spawn_obstacle(
            Vec3::X * x_pos + Vec3::Y * (get_centered_pipe_position() + y_offset),
            1.,
            commands,
            pipe_image,
        );
        spawn_obstacle(
            Vec3::X * x_pos + Vec3::Y * (-get_centered_pipe_position() + y_offset),
            -1.,
            commands,
            pipe_image,
        );
    }
}

fn spawn_obstacle(
    translation: Vec3,
    // top or bot
    pipe_direction: f32,
    commands: &mut Commands,
    pipe_image: &Handle<Image>,
) {
    commands.spawn((
        Sprite {
            image: pipe_image.clone(),
            ..default()
        },
        Transform::from_translation(translation).with_scale(Vec3::new(
            1.,
            1. * -pipe_direction,
            1.,
        )),
        Obstacle {
            pipe_direction,
            passed: false,
        },
        DespawnOnExit(Screen::Gameplay),
    ));
}

fn update_obstacles(
    time: Res<Time>,
    window: Res<WindowManager>,
    mut obstacle_query: Query<(&mut Obstacle, &mut Transform)>,
) {
    let mut rand = rng();
    let y_offset = generate_offset(&mut rand);
    for (mut obstacle, mut transform) in obstacle_query.iter_mut() {
        transform.translation.x -= time.delta_secs() * OBSTACLE_SCROLL_SPEED;
        if transform.translation.x + OBSTACLE_WIDTH / 2. < -window.dimensions.x / 2. {
            transform.translation.x += OBSTACLE_AMOUNT as f32 * OBSTACLE_SPACING;
            transform.translation.y =
                get_centered_pipe_position() * obstacle.pipe_direction + y_offset;
            obstacle.passed = false;
        }
    }
}
