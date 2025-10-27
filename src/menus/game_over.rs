use bevy::prelude::*;

use crate::{
    Pause,
    gameworld::player::Score,
    menus::{Menu, pause::quit_to_title},
    screens::Screen,
    theme::{GameFont, widget},
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Menu::GameOver), (spawn_gameover_screen, end_game));
}

fn spawn_gameover_screen(mut commands: Commands, score: Res<Score>, font: Res<GameFont>) {
    commands.spawn((
        widget::ui_root("Game Over"),
        GlobalZIndex(2),
        DespawnOnExit(Menu::GameOver),
        children![
            widget::header("Game Over!", font.handle.clone()),
            widget::label(format!("Score: {}", score.current), font.handle.clone()),
            widget::button("Retry", restart_game, font.handle.clone()),
            widget::button("Quit to title", quit_to_title, font.handle.clone()),
        ],
    ));
}

fn end_game(mut pause: ResMut<NextState<Pause>>) {
    pause.set(Pause(true));
}

fn restart_game(_: On<Pointer<Click>>, mut next_screen: ResMut<NextState<Screen>>) {
    next_screen.set(Screen::Loading);
}
