use crate::components::*;
use crate::resources::*;
use bevy::curve::{Curve, EaseFunction, EasingCurve};
use bevy::prelude::*;

const CAMERA_TWEEN_DURATION_SECS: f32 = 0.35;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct CameraMoveTween {
    pub start: Vec3,
    pub end: Vec3,
    pub elapsed: f32,
    pub duration: f32,
}

/// Starts a smooth camera tween whenever the player's tile position (`Vector2D`) changes.
pub fn camera_focus_player(
    mut cmd: Commands,
    players: Query<&Vector2D, (With<MovingPlayer>, Changed<Vector2D>)>,
    cameras: Query<(Entity, &Transform), With<Camera2d>>,
    map_options: Res<MapOptions>,
) {
    let Some(pt) = players.iter().next() else {
        return;
    };
    let target = map_options.to_world_position(**pt);
    for (camera_entity, camera_transform) in cameras.iter() {
        let end = target.extend(camera_transform.translation.z);
        if camera_transform.translation != end {
            cmd.entity(camera_entity).insert(CameraMoveTween {
                start: camera_transform.translation,
                end,
                elapsed: 0.0,
                duration: CAMERA_TWEEN_DURATION_SECS,
            });
        }
    }
}

pub fn camera_tween_step(
    mut cmd: Commands,
    time: Res<Time>,
    mut cameras: Query<(Entity, &mut Transform, &mut CameraMoveTween)>,
) {
    for (entity, mut transform, mut tween) in cameras.iter_mut() {
        tween.elapsed += time.delta_secs();
        let t = (tween.elapsed / tween.duration).clamp(0.0, 1.0);
        let curve = EasingCurve::new(tween.start, tween.end, EaseFunction::QuinticOut);
        transform.translation = curve.sample_clamped(t);
        if t >= 1.0 {
            cmd.entity(entity).remove::<CameraMoveTween>();
        }
    }
}
