//! The title screen that appears after the splash screen.

use bevy::prelude::*;

use crate::{menus::Menu, screens::Screen};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Title), (open_main_menu, change_bg));
    app.add_systems(OnExit(Screen::Title), close_menu);
}

fn change_bg(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.remove_resource::<ClearColor>();
    commands.spawn((
        Sprite::from_image(asset_server.load("images/game/background.png")),
        Transform::from_translation(Vec3::new(0.0, 0.0, -10.0)),
    ));
}

fn open_main_menu(mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Main);
}

fn close_menu(mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::None);
}
