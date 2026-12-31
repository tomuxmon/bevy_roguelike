use crate::resources::{KeyBindings, KeybindingsOverlayState};
use bevy::ecs::spawn::SpawnIter;
use bevy::prelude::*;
use bevy_inventory_ui::{InventoryUiAssets, UiPanelStyle, UiStyledPanel};

const OVERLAY_BG: Color = Color::srgba(0.015, 0.04, 0.025, 0.72);
const KEYCAP_BG: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);
const KEYCAP_BORDER: Color = Color::srgba(1.0, 1.0, 1.0, 0.25);
const KEYCAP_TEXT_COLOR: Color = Color::srgb(0.98, 0.99, 0.94);
const DESC_TEXT_COLOR: Color = Color::srgba(0.86, 0.92, 0.87, 0.92);
const DRAG_CLICK_THRESHOLD_SQ: f32 = 9.0;

/// Marker on the single draggable keybindings overlay panel.
#[derive(Debug, Default, Component, Reflect)]
#[reflect(Component)]
pub struct KeybindingsPanel;

/// Tracks whether the current pointer interaction dragged the panel so release clicks don't toggle it.
#[derive(Debug, Default, Component, Reflect)]
#[reflect(Component)]
pub struct KeybindingsDragState {
    pub dragged: bool,
}

/// Marker on the always-visible first row (panel toggle keybinding).
#[derive(Debug, Default, Component, Reflect)]
#[reflect(Component)]
pub struct KeybindingsToggleRow;

/// Marker on the keycap text inside the always-visible toggle row.
#[derive(Debug, Default, Component, Reflect)]
#[reflect(Component)]
pub struct KeybindingsToggleKeyText;

/// Marker on the collapsible container holding all other keybinding rows.
#[derive(Debug, Default, Component, Reflect)]
#[reflect(Component)]
pub struct KeybindingsRows;

fn keycap_bundle<M: Bundle>(font: Handle<Font>, key: String, extra: M) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(Val::Px(5.0), Val::Px(2.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(KEYCAP_BG),
        BorderColor::all(KEYCAP_BORDER),
        Pickable::IGNORE,
        children![(
            Text::new(key),
            TextFont {
                font: font.into(),
                font_size: FontSize::Px(6.5),
                ..default()
            },
            TextColor(KEYCAP_TEXT_COLOR),
            Pickable::IGNORE,
            extra,
        )],
    )
}

fn binding_row(font: Handle<Font>, key: String, description: &'static str) -> impl Bundle {
    (
        Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(14.0),
            width: Val::Percent(100.0),
            ..default()
        },
        Pickable::IGNORE,
        children![
            keycap_bundle(font.clone(), key, ()),
            (
                Text::new(description),
                TextFont {
                    font: font.into(),
                    font_size: FontSize::Px(6.5),
                    ..default()
                },
                TextColor(DESC_TEXT_COLOR),
                Pickable::IGNORE,
            ),
        ],
    )
}

fn on_panel_press(
    press: On<PointerPress>,
    mut panels: Query<&mut KeybindingsDragState, With<KeybindingsPanel>>,
) {
    if press.button != PointerButton::Primary {
        return;
    }
    if let Ok(mut drag_state) = panels.get_mut(press.entity) {
        drag_state.dragged = false;
    }
}

fn on_panel_drag(
    drag: On<PointerDrag>,
    mut panels: Query<(&mut Node, &mut KeybindingsDragState), With<KeybindingsPanel>>,
) {
    if drag.button != PointerButton::Primary {
        return;
    }
    if let Ok((mut node, mut drag_state)) = panels.get_mut(drag.entity) {
        let top = match node.top {
            Val::Px(v) => v,
            _ => 0.0,
        };
        let left = match node.left {
            Val::Px(v) => v,
            _ => 0.0,
        };
        node.top = Val::Px(top + drag.delta.y);
        node.left = Val::Px(left + drag.delta.x);
        if drag.distance.length_squared() > DRAG_CLICK_THRESHOLD_SQ {
            drag_state.dragged = true;
        }
    }
}

fn on_toggle_row_click(
    click: On<PointerClick>,
    parents: Query<&ChildOf, With<KeybindingsToggleRow>>,
    drag_states: Query<&KeybindingsDragState, With<KeybindingsPanel>>,
    mut overlay_state: ResMut<KeybindingsOverlayState>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Ok(parent) = parents.get(click.entity)
        && let Ok(drag_state) = drag_states.get(parent.parent())
        && drag_state.dragged
    {
        return;
    }
    overlay_state.expanded = !overlay_state.expanded;
}

/// Spawns the single transparent, draggable top-left keybindings panel when entering the running state.
/// Automatically despawned via [`DespawnOnExit`].
pub fn spawn_keybindings_ui<S: States>(
    mut cmd: Commands,
    state: Res<State<S>>,
    bindings: Res<KeyBindings>,
    overlay_state: Res<KeybindingsOverlayState>,
    ui_assets: Option<Res<InventoryUiAssets>>,
    ui_style: Option<Res<UiPanelStyle>>,
) {
    let font = ui_assets
        .map(|assets| assets.font.clone())
        .unwrap_or_default();
    let ui_style = ui_style.map(|s| s.clone()).unwrap_or_default();
    let (toggle_key, toggle_desc) = bindings.toggle_row();
    let detail_rows = bindings.detail_rows();
    let rows_display = if overlay_state.expanded {
        Display::Flex
    } else {
        Display::None
    };

    cmd.spawn((
        Name::new("KeybindingsPanel"),
        KeybindingsPanel,
        KeybindingsDragState::default(),
        UiStyledPanel,
        DespawnOnExit(state.get().clone()),
        GlobalZIndex(50),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(5.0),
            padding: UiRect::all(Val::Px(8.0)),
            border: ui_style.border_rect(),
            border_radius: ui_style.border_radius(),
            min_width: Val::Px(190.0),
            ..default()
        },
        BackgroundColor(OVERLAY_BG),
        ui_style.border_color(),
    ))
    .observe(on_panel_press)
    .observe(on_panel_drag)
    .with_children(|panel| {
        panel
            .spawn((
                Name::new("KeybindingsToggleRow"),
                KeybindingsToggleRow,
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(14.0),
                    width: Val::Percent(100.0),
                    ..default()
                },
                children![
                    keycap_bundle(font.clone(), toggle_key, KeybindingsToggleKeyText),
                    (
                        Text::new(toggle_desc),
                        TextFont {
                            font: font.clone().into(),
                            font_size: FontSize::Px(6.5),
                            ..default()
                        },
                        TextColor(DESC_TEXT_COLOR),
                        Pickable::IGNORE,
                    ),
                ],
            ))
            .observe(on_toggle_row_click);

        panel.spawn((
            Name::new("KeybindingsRows"),
            KeybindingsRows,
            Node {
                display: rows_display,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                width: Val::Percent(100.0),
                ..default()
            },
            Pickable::IGNORE,
            Children::spawn(SpawnIter(
                detail_rows
                    .into_iter()
                    .map(move |(key, desc)| binding_row(font.clone(), key, desc)),
            )),
        ));
    });
}

/// Toggles [`KeybindingsOverlayState::expanded`] when the configured help key (`H`) is pressed.
pub fn toggle_keybindings_ui(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    mut overlay_state: ResMut<KeybindingsOverlayState>,
) {
    if keys.just_pressed(bindings.toggle_help) {
        overlay_state.expanded = !overlay_state.expanded;
    }
}

/// Syncs collapsible rows `Display` when [`KeybindingsOverlayState`] changes.
pub fn sync_keybindings_visibility(
    overlay_state: Res<KeybindingsOverlayState>,
    mut rows: Query<&mut Node, With<KeybindingsRows>>,
) {
    let display = if overlay_state.expanded {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in rows.iter_mut() {
        node.display = display;
    }
}

/// Updates the toggle keycap label and rebuilds detail rows when [`KeyBindings`] changes at runtime.
pub fn sync_keybindings_rows(
    mut cmd: Commands,
    bindings: Res<KeyBindings>,
    ui_assets: Option<Res<InventoryUiAssets>>,
    mut toggle_keys: Query<&mut Text, With<KeybindingsToggleKeyText>>,
    rows_containers: Query<Entity, With<KeybindingsRows>>,
) {
    let (toggle_key, _) = bindings.toggle_row();
    for mut text in toggle_keys.iter_mut() {
        *text = Text::new(toggle_key.clone());
    }

    let font = ui_assets
        .map(|assets| assets.font.clone())
        .unwrap_or_default();
    let detail_rows = bindings.detail_rows();
    for rows_entity in rows_containers.iter() {
        let font = font.clone();
        cmd.entity(rows_entity)
            .despawn_related::<Children>()
            .insert(Children::spawn(SpawnIter(
                detail_rows
                    .clone()
                    .into_iter()
                    .map(move |(key, desc)| binding_row(font.clone(), key, desc)),
            )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::picking::backend::HitData;
    use bevy::picking::pointer::{Location, PointerId};
    use bevy::state::app::StatesPlugin;
    use std::time::Duration;

    #[derive(States, Default, Debug, Clone, Eq, PartialEq, Hash)]
    enum TestState {
        #[default]
        Loading,
        Running,
        Paused,
    }

    fn test_app(initial_state: KeybindingsOverlayState) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<TestState>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<KeyBindings>()
            .insert_resource(initial_state)
            .add_systems(
                OnEnter(TestState::Running),
                spawn_keybindings_ui::<TestState>,
            )
            .add_systems(
                Update,
                (
                    toggle_keybindings_ui,
                    sync_keybindings_visibility.run_if(resource_changed::<KeybindingsOverlayState>),
                    sync_keybindings_rows.run_if(resource_changed::<KeyBindings>),
                )
                    .chain()
                    .run_if(in_state(TestState::Running)),
            );
        // `PointerTraversal` queries `Option<&Window>`; register `Window` in headless tests so
        // entity pointer events propagate from child rows to the panel.
        app.world_mut().register_component::<Window>();
        app
    }

    fn test_pointer() -> Pointer {
        Pointer::new(
            PointerId::Mouse,
            Location {
                target: bevy::camera::NormalizedRenderTarget::None {
                    width: 1000,
                    height: 600,
                },
                position: Vec2::ZERO,
            },
        )
    }

    #[test]
    fn single_panel_spawns_top_left_expanded_with_toggle_row_first_and_despawns_on_exit() {
        let mut app = test_app(KeybindingsOverlayState::default());
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Running);
        app.update();

        let (panel_node, panel_children) = app
            .world_mut()
            .query_filtered::<(&Node, &Children), With<KeybindingsPanel>>()
            .single(app.world())
            .expect("single keybindings panel should spawn on enter Running");
        assert_eq!(panel_node.top, Val::Px(10.0));
        assert_eq!(panel_node.left, Val::Px(10.0));
        assert_eq!(panel_node.border_radius, BorderRadius::all(Val::Px(3.0)));
        // Two children: always-visible toggle row + collapsible detail rows container
        assert_eq!(panel_children.len(), 2);
        assert!(
            app.world()
                .get::<KeybindingsToggleRow>(panel_children[0])
                .is_some()
        );
        assert!(
            app.world()
                .get::<KeybindingsRows>(panel_children[1])
                .is_some()
        );

        let (rows_node, rows_children) = app
            .world_mut()
            .query_filtered::<(&Node, &Children), With<KeybindingsRows>>()
            .single(app.world())
            .expect("collapsible rows should exist");
        assert_eq!(rows_node.display, Display::Flex);
        assert_eq!(
            rows_children.len(),
            KeyBindings::default().detail_rows().len()
        );

        let toggle_key_text = app
            .world_mut()
            .query_filtered::<&Text, With<KeybindingsToggleKeyText>>()
            .single(app.world())
            .unwrap();
        assert_eq!(toggle_key_text.0, "H");

        // Exiting Running despawns the panel via DespawnOnExit
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Paused);
        app.update();

        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<KeybindingsPanel>>()
                .iter(app.world())
                .count(),
            0
        );
    }

    #[test]
    fn panel_respects_initial_collapsed_state_keeping_toggle_row_visible() {
        let mut app = test_app(KeybindingsOverlayState { expanded: false });
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Running);
        app.update();

        let toggle_row_node = app
            .world_mut()
            .query_filtered::<&Node, With<KeybindingsToggleRow>>()
            .single(app.world())
            .unwrap();
        assert_eq!(toggle_row_node.display, Display::Flex);

        let rows_node = app
            .world_mut()
            .query_filtered::<&Node, With<KeybindingsRows>>()
            .single(app.world())
            .unwrap();
        assert_eq!(rows_node.display, Display::None);
    }

    #[test]
    fn pressing_h_toggles_detail_rows_while_first_row_stays_visible() {
        let mut app = test_app(KeybindingsOverlayState::default());
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Running);
        app.update();

        // Press H -> collapses detail rows, first row stays visible
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyH);
        app.update();

        assert!(!app.world().resource::<KeybindingsOverlayState>().expanded);
        assert_eq!(
            app.world_mut()
                .query_filtered::<&Node, With<KeybindingsToggleRow>>()
                .single(app.world())
                .unwrap()
                .display,
            Display::Flex
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<&Node, With<KeybindingsRows>>()
                .single(app.world())
                .unwrap()
                .display,
            Display::None
        );

        // Release & press H again -> expands
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.clear_just_pressed(KeyCode::KeyH);
            keys.release(KeyCode::KeyH);
        }
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyH);
        app.update();

        assert!(app.world().resource::<KeybindingsOverlayState>().expanded);
        assert_eq!(
            app.world_mut()
                .query_filtered::<&Node, With<KeybindingsRows>>()
                .single(app.world())
                .unwrap()
                .display,
            Display::Flex
        );
    }

    #[test]
    fn dragging_panel_moves_position_and_suppresses_accidental_toggle_click() {
        let mut app = test_app(KeybindingsOverlayState::default());
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Running);
        app.update();

        let toggle_row = app
            .world_mut()
            .query_filtered::<Entity, With<KeybindingsToggleRow>>()
            .single(app.world())
            .unwrap();

        // Press + drag starting from toggle row (propagates to panel)
        app.world_mut().trigger(PointerPress {
            entity: toggle_row,
            pointer: test_pointer(),
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            count: 1,
        });
        app.world_mut().trigger(PointerDrag {
            entity: toggle_row,
            pointer: test_pointer(),
            button: PointerButton::Primary,
            distance: Vec2::new(40.0, 25.0),
            delta: Vec2::new(40.0, 25.0),
        });
        // Click fired on release after drag should NOT toggle expanded state
        app.world_mut().trigger(PointerClick {
            entity: toggle_row,
            pointer: test_pointer(),
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            duration: Duration::from_millis(120),
            count: 1,
        });
        app.update();

        let panel_node = app
            .world_mut()
            .query_filtered::<&Node, With<KeybindingsPanel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(panel_node.left, Val::Px(50.0));
        assert_eq!(panel_node.top, Val::Px(35.0));
        assert!(
            app.world().resource::<KeybindingsOverlayState>().expanded,
            "dragging should not toggle the panel"
        );

        // Subsequent clean click (press without drag + click) DOES toggle
        app.world_mut().trigger(PointerPress {
            entity: toggle_row,
            pointer: test_pointer(),
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            count: 1,
        });
        app.world_mut().trigger(PointerClick {
            entity: toggle_row,
            pointer: test_pointer(),
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            duration: Duration::from_millis(50),
            count: 1,
        });
        app.update();

        assert!(!app.world().resource::<KeybindingsOverlayState>().expanded);
        assert_eq!(
            app.world_mut()
                .query_filtered::<&Node, With<KeybindingsRows>>()
                .single(app.world())
                .unwrap()
                .display,
            Display::None
        );
    }

    #[test]
    fn mutating_keybindings_updates_toggle_key_text() {
        let mut app = test_app(KeybindingsOverlayState::default());
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Running);
        app.update();

        app.world_mut().resource_mut::<KeyBindings>().toggle_help = KeyCode::F1;
        app.update();

        let toggle_key_text = app
            .world_mut()
            .query_filtered::<&Text, With<KeybindingsToggleKeyText>>()
            .single(app.world())
            .unwrap();
        assert_eq!(toggle_key_text.0, "F1");
    }
}
