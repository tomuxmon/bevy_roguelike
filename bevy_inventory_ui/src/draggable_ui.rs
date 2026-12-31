use bevy::prelude::*;

const DRAG_CLICK_THRESHOLD_SQ: f32 = 9.0;

/// Marks an absolutely positioned UI panel as draggable with the primary pointer button.
///
/// Works for both `left`-anchored and `right`-anchored [`Node`]s and tracks whether the current
/// pointer interaction moved past the drag threshold so child click observers can ignore drag
/// releases. Attach [`on_ui_press`] and [`on_ui_drag`] via `.observe(...)` on the panel entity.
#[derive(Default, Debug, Clone, Copy, Component, Reflect)]
#[reflect(Component)]
pub struct DraggableUi {
    pub dragged: bool,
}

/// Resets [`DraggableUi::dragged`] at the start of each primary pointer press.
pub fn on_ui_press(press: On<PointerPress>, mut draggables: Query<&mut DraggableUi>) {
    if press.button != PointerButton::Primary {
        return;
    }
    if let Ok(mut draggable) = draggables.get_mut(press.entity) {
        draggable.dragged = false;
    }
}

/// Moves a [`DraggableUi`] panel by `drag.delta` along its active horizontal (`left` or `right`)
/// and vertical (`top`) pixel anchors.
pub fn on_ui_drag(
    drag: On<PointerDrag>,
    mut draggables: Query<(&mut Node, &mut DraggableUi)>,
) {
    if drag.button != PointerButton::Primary {
        return;
    }
    if let Ok((mut node, mut draggable)) = draggables.get_mut(drag.entity) {
        let top = match node.top {
            Val::Px(v) => v,
            _ => 0.0,
        };
        node.top = Val::Px(top + drag.delta.y);

        if let Val::Px(left) = node.left {
            node.left = Val::Px(left + drag.delta.x);
        } else if let Val::Px(right) = node.right {
            node.right = Val::Px(right - drag.delta.x);
        } else {
            node.left = Val::Px(drag.delta.x);
        }

        if drag.distance.length_squared() > DRAG_CLICK_THRESHOLD_SQ {
            draggable.dragged = true;
        }
    }
}
