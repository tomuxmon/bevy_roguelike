use crate::{components::*, resources::RogueMap};
use bevy::{platform::collections::HashSet, prelude::*};
use bevy_roguelike_combat::StatsComputed;
use line_drawing::{BresenhamCircle, Supercover};
use map_generator::*;

const EXPLORED_DIM_COLOR: Color = Color::srgb(0.65, 0.65, 0.65);

/// Updates visibility and explored-tile dimming for map tiles, ground items, and actors.
///
/// Only runs a full pass when the player's [`FieldOfView`] changes; on other frames,
/// only updates entities whose [`Vector2D`] was added or changed (e.g. moving monsters or dropped items).
#[allow(clippy::type_complexity)]
pub fn field_of_view_set_visibility(
    players: Query<Ref<FieldOfView>, With<MovingPlayer>>,
    mut visibles: Query<(
        Ref<Vector2D>,
        &mut Visibility,
        Option<&mut Sprite>,
        Option<&Children>,
        Has<Actor>,
    )>,
    mut child_sprites: Query<&mut Sprite, (Without<Vector2D>, Without<HealthBar>)>,
) {
    for fov in players.iter() {
        let fov_changed = fov.is_changed();
        for (pt, mut visibility, sprite, children, is_actor) in visibles.iter_mut() {
            if !fov_changed && !pt.is_changed() {
                continue;
            }
            let is_revealed = fov.tiles_revealed.contains(&**pt);
            let is_visible = fov.tiles_visible.contains(&**pt);
            let should_show = is_visible || (!is_actor && is_revealed);

            let target_vis = if should_show {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            if *visibility != target_vis {
                *visibility = target_vis;
            }

            let target_color = if is_visible && is_revealed {
                Color::WHITE
            } else {
                EXPLORED_DIM_COLOR
            };

            if let Some(mut sprite) = sprite {
                sprite.color = target_color;
            }
            if let Some(children) = children {
                for child in children.iter() {
                    if let Ok(mut child_sprite) = child_sprites.get_mut(child) {
                        child_sprite.color = target_color;
                    }
                }
            }
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn field_of_view_recompute(
    fov_settings: Res<FovSettings>,
    mut actors: Query<
        (
            &Vector2D,
            Option<&StatsComputed<RogueDamageKind, RogueAttributeType>>,
            &mut FieldOfView,
        ),
        Or<(
            Added<FieldOfView>,
            Changed<Vector2D>,
            Changed<StatsComputed<RogueDamageKind, RogueAttributeType>>,
        )>,
    >,
    map: Res<RogueMap>,
) {
    actors.par_iter_mut().for_each(|(pt, stats, mut fov)| {
        let fov = &mut *fov;
        if let Some(stats) = stats {
            fov.update(&fov_settings.radius_formula, &stats.attributes);
        }
        let visible_last = std::mem::take(&mut fov.tiles_visible);
        fov.tiles_visible = compute_fov(**pt, fov.radius, &map);
        fov.tiles_revealed.extend(visible_last);
        fov.tiles_revealed.extend(fov.tiles_visible.iter().copied());
    });
}

fn compute_fov(pt: IVec2, radius: i32, map: &Map) -> HashSet<IVec2> {
    let mut fov = HashSet::default();
    for (xo, yo) in BresenhamCircle::new(pt.x, pt.y, radius) {
        for vpt in Supercover::new((pt.x, pt.y), (xo, yo))
            .map(|(x, y)| IVec2::new(x, y))
            .filter(|p| map.is_in_bounds(*p))
        {
            if map[vpt] == Tile::Wall {
                fov.insert(vpt);
                break;
            }
            fov.insert(vpt);
        }
    }
    fov
}
