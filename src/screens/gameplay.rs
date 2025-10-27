//! The screen state for the main gameplay.

use bevy::{input::common_conditions::input_just_pressed, prelude::*};

use crate::{
    PausableSystems, Pause,
    gameworld::{level::spawn_level, player::Score},
    menus::Menu,
    screens::Screen,
    theme::{GameFont, widget},
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(Screen::Gameplay),
        (spawn_level, spawn_score_display),
    );
    app.add_systems(
        Update,
        update_score_display
            .in_set(PausableSystems)
            .run_if(in_state(Screen::Gameplay)),
    );

    // Toggle pause on key press.
    app.add_systems(
        Update,
        (
            (pause, spawn_pause_overlay, open_pause_menu).run_if(
                in_state(Screen::Gameplay)
                    .and(in_state(Menu::None))
                    .and(input_just_pressed(KeyCode::KeyP).or(input_just_pressed(KeyCode::Escape))),
            ),
            close_menu.run_if(
                in_state(Screen::Gameplay)
                    .and(not(in_state(Menu::None)))
                    .and(input_just_pressed(KeyCode::KeyP)),
            ),
        ),
    );
    app.add_systems(OnExit(Screen::Gameplay), (close_menu, unpause));
    app.add_systems(
        OnEnter(Menu::None),
        unpause.run_if(in_state(Screen::Gameplay)),
    );
}

fn unpause(mut next_pause: ResMut<NextState<Pause>>) {
    next_pause.set(Pause(false));
}

fn pause(mut next_pause: ResMut<NextState<Pause>>) {
    next_pause.set(Pause(true));
}

fn spawn_pause_overlay(mut commands: Commands) {
    commands.spawn((
        Name::new("Pause Overlay"),
        Node {
            width: percent(100),
            height: percent(100),
            ..default()
        },
        GlobalZIndex(1),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
        DespawnOnExit(Pause(true)),
    ));
}

fn open_pause_menu(mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Pause);
}

fn close_menu(mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::None);
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct ScoreDisplay;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct HighScoreDisplay;

fn spawn_score_display(mut commands: Commands, score: Res<Score>, font: Res<GameFont>) {
    commands.spawn((
        Name::new("Score Display"),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(20.0),
            left: Val::Px(50.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.0),
            ..default()
        },
        GlobalZIndex(2),
        DespawnOnExit(Screen::Gameplay),
        Pickable::IGNORE,
        children![
            (
                widget::label(
                    format!("Your Score : {}", score.current),
                    font.handle.clone()
                ),
                ScoreDisplay
            ),
            (
                widget::label(
                    format!("High Score : {}", score.high_score),
                    font.handle.clone()
                ),
                HighScoreDisplay
            )
        ],
    ));
}

fn update_score_display(
    score: Res<Score>,
    mut score_display: Query<&mut Text, With<ScoreDisplay>>,
    mut highscore_display: Query<&mut Text, (With<HighScoreDisplay>, Without<ScoreDisplay>)>,
) {
    let mut score_text = score_display.single_mut().unwrap();
    score_text.0 = format!("Your Score : {}", score.current);
    let mut highscore_text = highscore_display.single_mut().unwrap();
    highscore_text.0 = format!("High Score : {}", score.high_score);
}
