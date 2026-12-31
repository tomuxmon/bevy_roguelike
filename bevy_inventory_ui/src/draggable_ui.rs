use bevy::prelude::*;

#[derive(Default, Debug, Clone, Component, Reflect)]
#[reflect(Component)]
pub struct DragableUI;

pub(crate) fn on_ui_drag(
    drag: On<PointerDrag>,
    mut dragables: Query<&mut Node, With<DragableUI>>,
) {
    if drag.button != PointerButton::Primary {
        return;
    }
    if let Ok(mut node) = dragables.get_mut(drag.entity) {
        let top = match node.top {
            Val::Px(i) => i,
            _ => 0.0,
        };
        let right = match node.right {
            Val::Px(i) => i,
            _ => 0.0,
        };
        node.top = Val::Px(top + drag.delta.y);
        node.right = Val::Px(right - drag.delta.x);
    }
}
