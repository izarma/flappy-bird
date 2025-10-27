//! The main menu (seen on the title screen).

use bevy::prelude::*;

use crate::{
    asset_tracking::ResourceHandles,
    menus::Menu,
    screens::Screen,
    theme::{GameFont, widget},
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Menu::Main), spawn_main_menu);
}

fn spawn_main_menu(mut commands: Commands, font: Res<GameFont>) {
    commands.spawn((
        widget::ui_root("Main Menu"),
        GlobalZIndex(2),
        DespawnOnExit(Menu::Main),
        #[cfg(not(target_family = "wasm"))]
        children![
            widget::header("Flappy Bird", font.handle.clone()),
            widget::button(
                "Play",
                enter_loading_or_gameplay_screen,
                font.handle.clone()
            ),
            widget::button("Settings", open_settings_menu, font.handle.clone()),
            widget::button("Credits", open_credits_menu, font.handle.clone()),
            widget::button("Exit", exit_app, font.handle.clone()),
        ],
        #[cfg(target_family = "wasm")]
        children![
            widget::header("Flappy Bird", font.handle.clone()),
            widget::button(
                "Play",
                enter_loading_or_gameplay_screen,
                font.handle.clone()
            ),
            widget::button("Settings", open_settings_menu, font.handle.clone()),
            widget::button("Credits", open_credits_menu, font.handle.clone()),
        ],
    ));
}

fn enter_loading_or_gameplay_screen(
    _: On<Pointer<Click>>,
    resource_handles: Res<ResourceHandles>,
    mut next_screen: ResMut<NextState<Screen>>,
) {
    if resource_handles.is_all_done() {
        next_screen.set(Screen::Gameplay);
    } else {
        next_screen.set(Screen::Loading);
    }
}

fn open_settings_menu(_: On<Pointer<Click>>, mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Settings);
}

fn open_credits_menu(_: On<Pointer<Click>>, mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Credits);
}

#[cfg(not(target_family = "wasm"))]
fn exit_app(_: On<Pointer<Click>>, mut app_exit: MessageWriter<AppExit>) {
    app_exit.write(AppExit::Success);
}
