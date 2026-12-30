use crate::{
    components::*,
    resources::{MapOptions, RogueMap},
};
use bevy::{platform::collections::HashSet, prelude::*};
use bevy_roguelike_combat::HitPoints;
use bevy_roguelike_turns::ActionPoints;
use line_drawing::{BresenhamCircle, Supercover};
use map_generator::*;

#[allow(clippy::type_complexity)]
pub fn field_of_view_set_visibility(
    players: Query<&FieldOfView, With<MovingPlayer>>,
    visibles: Query<(
        &Vector2D,
        &Children,
        Option<&ActionPoints>,
        Option<&HitPoints<RogueAttributeType>>,
    )>,
    mut visible_children: Query<(
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
        Option<&HealthBar>,
    )>,
    map_options: Res<MapOptions>,
) {
    for fov in players.iter() {
        for (pt, children, cp, hp) in visibles.iter() {
            let is_revealed = fov.tiles_revealed.contains(&**pt);
            let is_visible = fov.tiles_visible.contains(&**pt);
            let is_ambient = cp.is_none();
            let hp_percent = hp.map(|h| h.percent()).unwrap_or(1.);
            for c in children.iter() {
                if let Ok((mut s, mut t, mut v, h)) = visible_children.get_mut(c) {
                    let is_hud_hp = h.is_some();
                    let should_show = (hp_percent != 1. || !is_hud_hp) && is_visible
                        || is_ambient && is_revealed;
                    *v = if should_show {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    };
                    if !is_hud_hp {
                        s.color = if is_visible && is_revealed {
                            Color::WHITE
                        } else {
                            Color::srgb(0.65, 0.65, 0.65)
                        };
                    } else {
                        s.color = Color::srgb(1. - hp_percent, hp_percent, 0.0);

                        if let Some(size) = s.custom_size {
                            let x = map_options.tile_size * hp_percent;
                            let slide = map_options.tile_size - x;
                            s.custom_size = Some(Vec2::new(x, size.y));
                            t.translation.x = -slide / 2.;
                        }
                    }
                }
            }
        }
    }
}

pub fn field_of_view_recompute(
    mut actors: Query<(&Vector2D, &mut FieldOfView)>,
    map: Res<RogueMap>,
) {
    actors.par_iter_mut().for_each(|(pt, mut fov)| {
        if !fov.is_dirty {
            return;
        }
        let visible_last = fov.tiles_visible.clone();
        fov.tiles_visible = compute_fov(**pt, fov.radius, &map);
        let visible_current = fov.tiles_visible.clone();
        fov.tiles_revealed.extend(visible_last);
        fov.tiles_revealed.extend(visible_current);
        fov.is_dirty = false;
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
