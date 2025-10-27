//! Player-specific behavior.

use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

use crate::{
    AppSystems, PausableSystems,
    asset_tracking::LoadResource,
    audio::sound_effect,
    gameworld::{
        animation::SpriteAnimState,
        level::{OBSTACLE_HEIGHT, OBSTACLE_WIDTH, Obstacle, WindowManager},
    },
    menus::Menu,
    screens::Screen,
};

pub(super) fn plugin(app: &mut App) {
    app.load_resource::<PlayerAssets>();
    app.init_resource::<Score>();
    // Record player input.
    app.add_systems(
        Update,
        record_player_input
            .in_set(AppSystems::RecordInput)
            .in_set(PausableSystems)
            .run_if(in_state(Screen::Gameplay)),
    );
}

// Player
const FLAP_FORCE: f32 = 600.;
const GRAVITY: f32 = 1800.;
const VELOCITY_TO_ROTATION_RATIO: f32 = 7.5;

/// The player character.
pub fn player(
    player_assets: &PlayerAssets,
    texture_atlas_layouts: &mut Assets<TextureAtlasLayout>,
) -> impl Bundle {
    let layout = TextureAtlasLayout::from_grid(UVec2::new(34, 24), 4, 1, None, None);
    let layout = texture_atlas_layouts.add(layout);
    (
        Name::new("Player"),
        Player { velocity: 0.0 },
        Sprite::from_atlas_image(
            player_assets.ducky.clone(),
            TextureAtlas { layout, index: 0 },
        ),
        SpriteAnimState {
            start_index: 0,
            end_index: 3,
            timer: Timer::from_seconds(1.0 / 12.0, TimerMode::Repeating),
        },
    )
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Default, Reflect)]
#[reflect(Component)]
struct Player {
    velocity: f32,
}

#[derive(Resource, Default, Debug, Reflect)]
#[reflect(Resource)]
pub struct Score {
    pub current: u32,
    pub high_score: u32,
}

fn record_player_input(
    mut commands: Commands,
    input: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<(&mut Player, &mut Transform)>,
    mut obstacle_query: Query<(&Transform, &mut Obstacle), Without<Player>>,
    time: Res<Time>,
    window: Res<WindowManager>,
    mut next_menu: ResMut<NextState<Menu>>,
    mut score: ResMut<Score>,
    player_assets: Res<PlayerAssets>,
) {
    if let Ok((mut player, mut transform)) = player_query.single_mut() {
        if input.just_pressed(KeyCode::Space) {
            player.velocity = FLAP_FORCE;
            commands.spawn(sound_effect(player_assets.sfx.flap.clone()));
        }
        player.velocity -= time.delta_secs() * GRAVITY;
        transform.translation.y += player.velocity * time.delta_secs();
        transform.rotation = Quat::from_axis_angle(
            Vec3::Z,
            f32::clamp(player.velocity / VELOCITY_TO_ROTATION_RATIO, -90., 90.).to_radians(),
        );

        let mut dead = false;
        if transform.translation.y <= -window.dimensions.y / 2. {
            dead = true;
            commands.spawn(sound_effect(player_assets.sfx.die.clone()));
            info!("Fell");
        } else if transform.translation.y > window.dimensions.y / 2. {
            dead = true;
            commands.spawn(sound_effect(player_assets.sfx.hit.clone()));
            info!("Icarused");
        } else {
            for (pipe_transform, mut obstacle) in obstacle_query.iter_mut() {
                if (pipe_transform.translation.y - transform.translation.y).abs()
                    < OBSTACLE_HEIGHT / 2.
                    && (pipe_transform.translation.x - transform.translation.x).abs()
                        < OBSTACLE_WIDTH / 2.0
                {
                    dead = true;
                    info!("Hit obstacle");
                    commands.spawn(sound_effect(player_assets.sfx.hit.clone()));
                    break;
                }
                if !obstacle.passed
                    && obstacle.pipe_direction == 1.0
                    && transform.translation.x > pipe_transform.translation.x
                {
                    obstacle.passed = true;
                    score.current += 1;
                    commands.spawn(sound_effect(player_assets.sfx.point.clone()));
                    info!("Score: {}", score.current);
                }
            }
        }
        if dead {
            if score.current > score.high_score {
                score.high_score = score.current;
            }
            next_menu.set(Menu::GameOver);
        }
    }
}

#[derive(Reflect, Clone, Asset)]
pub struct PlayerSfx {
    flap: Handle<AudioSource>,
    point: Handle<AudioSource>,
    hit: Handle<AudioSource>,
    die: Handle<AudioSource>,
}

#[derive(Resource, Asset, Clone, Reflect)]
#[reflect(Resource)]
pub struct PlayerAssets {
    #[dependency]
    ducky: Handle<Image>,
    #[dependency]
    pub sfx: PlayerSfx,
}

impl FromWorld for PlayerAssets {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            ducky: assets.load_with_settings(
                "images/game/bird.png",
                |settings: &mut ImageLoaderSettings| {
                    // Use `nearest` image sampling to preserve pixel art style.
                    settings.sampler = ImageSampler::nearest();
                },
            ),
            sfx: PlayerSfx {
                flap: assets.load("audio/sound_effects/wing.ogg"),
                hit: assets.load("audio/sound_effects/hit.ogg"),
                point: assets.load("audio/sound_effects/point.ogg"),
                die: assets.load("audio/sound_effects/die.ogg"),
            },
        }
    }
}
