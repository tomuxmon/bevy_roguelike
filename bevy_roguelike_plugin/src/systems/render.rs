use crate::{components::*, resources::MapOptions};
use bevy::prelude::*;
use bevy_roguelike_combat::HitPoints;

/// Spawns world transform and child sprites whenever a renderable entity (actor or ground item)
/// has both [`Vector2D`] and [`RenderInfo`] on the map (triggered on `Add<Vector2D>` and `Add<RenderInfo>`).
#[allow(clippy::type_complexity)]
pub fn on_renderable_ready<C: Component>(
    add: On<Add<C>>,
    mut cmd: Commands,
    renderables: Query<(&Vector2D, &RenderInfo), (Without<Visibility>, Without<MapTile>)>,
    map_options: Option<Res<MapOptions>>,
) {
    let Some(map_options) = map_options else {
        return;
    };
    let Ok((pt, info)) = renderables.get(add.entity) else {
        return;
    };
    cmd.entity(add.entity)
        .insert((
            Visibility::Hidden,
            Transform::from_translation(map_options.to_world_position(**pt).extend(info.z)),
        ))
        .with_children(|renderable| {
            renderable.spawn((
                Name::new("render"),
                Sprite {
                    color: Color::WHITE,
                    custom_size: Some(Vec2::splat(map_options.tile_size)),
                    image: info.texture.clone(),
                    ..default()
                },
                Transform::from_xyz(0., 0., info.z + 0.1),
                Pickable::default(),
            ));

            for cosmetic_texture in info.cosmetic_textures.iter() {
                renderable.spawn((
                    Name::new("render cosmetic"),
                    Sprite {
                        color: Color::WHITE,
                        custom_size: Some(Vec2::splat(map_options.tile_size)),
                        image: cosmetic_texture.clone(),
                        ..default()
                    },
                    Transform::from_xyz(0., 0., info.z + 0.2),
                ));
            }
        });
}

/// Spawns the equipped-item visual sprite as a child of the equipping actor when [`EquippedBy`]
/// is added to an item with [`RenderInfoEquiped`].
pub fn on_equipped_by_add(
    add: On<Add<EquippedBy>>,
    mut cmd: Commands,
    items: Query<(&RenderInfoEquiped, &EquippedBy), Without<EquippedVisual>>,
    actors: Query<(), With<Vector2D>>,
    map_options: Option<Res<MapOptions>>,
) {
    let Some(map_options) = map_options else {
        return;
    };
    let Ok((info, equipped_by)) = items.get(add.entity) else {
        return;
    };
    if !actors.contains(equipped_by.0) {
        return;
    }
    cmd.entity(equipped_by.0).with_children(|renderable| {
        renderable.spawn((
            Name::new("item render"),
            EquippedVisualOf(add.entity),
            Sprite {
                color: Color::WHITE,
                custom_size: Some(Vec2::splat(map_options.tile_size)),
                image: info.texture.clone(),
                ..default()
            },
            Transform::from_xyz(0., 0., info.z + 0.1),
        ));
    });
}

/// Despawns an item's equipped visual sprite when [`EquippedBy`] is removed.
pub fn on_equipped_by_remove(
    remove: On<Remove<EquippedBy>>,
    mut cmd: Commands,
    items: Query<&EquippedVisual>,
) {
    if let Ok(visual) = items.get(remove.entity) {
        cmd.entity(visual.entity()).try_despawn();
    }
}

/// Spawns the overhead health bar sprite child when [`HitPoints`] is added to an entity.
pub fn on_hit_points_add(
    add: On<Add<HitPoints<RogueAttributeType>>>,
    mut cmd: Commands,
    renderables: Query<(), Without<HasHealthBar>>,
    map_options: Option<Res<MapOptions>>,
) {
    let Some(map_options) = map_options else {
        return;
    };
    if !renderables.contains(add.entity) {
        return;
    }
    let height = map_options.tile_size / 16.;
    cmd.entity(add.entity)
        .insert(HasHealthBar)
        .with_children(|renderable| {
            renderable.spawn((
                Name::new("health bar"),
                HealthBar,
                Sprite {
                    color: Color::srgb(0.0, 1.0, 0.0),
                    custom_size: Some(Vec2::new(map_options.tile_size, height)),
                    ..default()
                },
                Transform::from_xyz(0., -map_options.tile_size / 2. + height / 2., 100.),
                Visibility::Hidden,
            ));
        });
}

/// Updates overhead [`HealthBar`] sprites only when an actor's [`HitPoints`] changes.
pub fn update_health_bars(
    actors: Query<(&HitPoints<RogueAttributeType>, &Children), Changed<HitPoints<RogueAttributeType>>>,
    mut health_bars: Query<(&mut Sprite, &mut Transform, &mut Visibility), With<HealthBar>>,
    map_options: Res<MapOptions>,
) {
    for (hp, children) in actors.iter() {
        let hp_percent = hp.percent().clamp(0.0, 1.0);
        for child in children.iter() {
            if let Ok((mut sprite, mut transform, mut visibility)) = health_bars.get_mut(child) {
                *visibility = if hp_percent < 1.0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                sprite.color = Color::srgb(1.0 - hp_percent, hp_percent, 0.0);
                if let Some(size) = sprite.custom_size {
                    let width = map_options.tile_size * hp_percent;
                    let slide = map_options.tile_size - width;
                    sprite.custom_size = Some(Vec2::new(width, size.y));
                    transform.translation.x = -slide / 2.0;
                }
            }
        }
    }
}
