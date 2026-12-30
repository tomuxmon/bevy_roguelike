use crate::components::*;
use crate::events::CameraFocusEvent;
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

pub fn camera_set_focus_player(
    players: Query<&Vector2D, With<MovingPlayer>>,
    mut map_info: ResMut<MapInfo>,
    mut cmr_wrt: MessageWriter<CameraFocusEvent>,
) {
    for pt in players.iter() {
        if map_info.camera_focus != **pt {
            map_info.camera_focus = **pt;
            cmr_wrt.write(CameraFocusEvent::new(**pt));
        }
    }
}

pub fn camera_focus_smooth(
    mut cmd: Commands,
    mut cmr_rdr: MessageReader<CameraFocusEvent>,
    cameras: Query<(Entity, &Transform), With<Camera2d>>,
    map_options: Res<MapOptions>,
) {
    for cfe in cmr_rdr.read() {
        for (camera_entity, camera_transform) in cameras.iter() {
            cmd.entity(camera_entity).insert(CameraMoveTween {
                start: camera_transform.translation,
                end: map_options
                    .to_world_position(cfe.position)
                    .extend(camera_transform.translation.z),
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
