use bevy::prelude::*;

use crate::{PausableSystems, screens::Screen};

#[derive(Component, Clone)]
pub struct SpriteAnimState {
    pub start_index: usize,
    pub end_index: usize,
    pub timer: Timer,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        animate_sprites
            .run_if(in_state(Screen::Gameplay))
            .in_set(PausableSystems),
    );
}

fn animate_sprites(time: Res<Time>, mut query: Query<(&mut Sprite, &mut SpriteAnimState)>) {
    for (mut sprite, mut anim_state) in query.iter_mut() {
        anim_state.timer.tick(time.delta());
        if anim_state.timer.is_finished() {
            if let Some(texture_atlas) = &mut sprite.texture_atlas {
                texture_atlas.index += 1;
                if texture_atlas.index > anim_state.end_index {
                    texture_atlas.index = anim_state.start_index;
                }
            }
        }
    }
}
