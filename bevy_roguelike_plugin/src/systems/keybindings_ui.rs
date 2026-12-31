use crate::resources::{KeyBindings, KeybindingsOverlayState, key_label};
use bevy::ecs::spawn::SpawnIter;
use bevy::prelude::*;
use bevy_inventory_ui::InventoryUiAssets;

const OVERLAY_BG: Color = Color::srgba(0.015, 0.04, 0.025, 0.72);
const OVERLAY_BORDER: Color = Color::srgba(0.55, 0.75, 0.6, 0.32);
const KEYCAP_BG: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);
const KEYCAP_BORDER: Color = Color::srgba(1.0, 1.0, 1.0, 0.25);
const HEADER_TEXT_COLOR: Color = Color::srgba(0.92, 0.98, 0.93, 0.95);
const KEYCAP_TEXT_COLOR: Color = Color::srgb(0.98, 0.99, 0.94);
const DESC_TEXT_COLOR: Color = Color::srgba(0.86, 0.92, 0.87, 0.92);

/// Marker on the top-left keybindings HUD root container.
#[derive(Debug, Default, Component, Reflect)]
#[reflect(Component)]
pub struct KeybindingsOverlayRoot;

/// Marker on the expandable keybindings list panel.
#[derive(Debug, Default, Component, Reflect)]
#[reflect(Component)]
pub struct KeybindingsPanel;

/// Marker on the toggle pill text (`[H] Controls [-]` / `[H] Controls [+]`).
#[derive(Debug, Default, Component, Reflect)]
#[reflect(Component)]
pub struct KeybindingsToggleLabel;

fn toggle_label_text(bindings: &KeyBindings, expanded: bool) -> String {
    let key = key_label(bindings.toggle_help);
    let indicator = if expanded { "-" } else { "+" };
    format!("[{key}] Controls [{indicator}]")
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
                        font: font.clone().into(),
                        font_size: FontSize::Px(6.5),
                        ..default()
                    },
                    TextColor(KEYCAP_TEXT_COLOR),
                    Pickable::IGNORE,
                )],
            ),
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

fn on_toggle_pill_click(
    click: On<PointerClick>,
    mut overlay_state: ResMut<KeybindingsOverlayState>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    overlay_state.expanded = !overlay_state.expanded;
}

/// Spawns the transparent top-left keybindings HUD when entering the running state.
/// Automatically despawned via [`DespawnOnExit`].
pub fn spawn_keybindings_ui<S: States>(
    mut cmd: Commands,
    state: Res<State<S>>,
    bindings: Res<KeyBindings>,
    overlay_state: Res<KeybindingsOverlayState>,
    ui_assets: Option<Res<InventoryUiAssets>>,
) {
    let font = ui_assets
        .map(|assets| assets.font.clone())
        .unwrap_or_default();
    let header_text = toggle_label_text(&bindings, overlay_state.expanded);
    let panel_display = if overlay_state.expanded {
        Display::Flex
    } else {
        Display::None
    };
    let rows = bindings.display_rows();

    cmd.spawn((
        Name::new("KeybindingsOverlay"),
        KeybindingsOverlayRoot,
        DespawnOnExit(state.get().clone()),
        GlobalZIndex(50),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            row_gap: Val::Px(4.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|root| {
        root.spawn((
            Name::new("KeybindingsTogglePill"),
            Node {
                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(OVERLAY_BG),
            BorderColor::all(OVERLAY_BORDER),
            children![(
                KeybindingsToggleLabel,
                Text::new(header_text),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(7.5),
                    ..default()
                },
                TextColor(HEADER_TEXT_COLOR),
                Pickable::IGNORE,
            )],
        ))
        .observe(on_toggle_pill_click);

        root.spawn((
            Name::new("KeybindingsPanel"),
            KeybindingsPanel,
            Node {
                display: panel_display,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                padding: UiRect::all(Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                min_width: Val::Px(190.0),
                ..default()
            },
            BackgroundColor(OVERLAY_BG),
            BorderColor::all(OVERLAY_BORDER),
            Pickable::IGNORE,
            Children::spawn(SpawnIter(
                rows.into_iter()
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

/// Syncs panel `Display` and toggle pill label when [`KeybindingsOverlayState`] or [`KeyBindings`] changes.
pub fn sync_keybindings_visibility(
    bindings: Res<KeyBindings>,
    overlay_state: Res<KeybindingsOverlayState>,
    mut panels: Query<&mut Node, With<KeybindingsPanel>>,
    mut labels: Query<&mut Text, With<KeybindingsToggleLabel>>,
) {
    let display = if overlay_state.expanded {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in panels.iter_mut() {
        node.display = display;
    }
    let label_text = toggle_label_text(&bindings, overlay_state.expanded);
    for mut text in labels.iter_mut() {
        *text = Text::new(label_text.clone());
    }
}

/// Rebuilds keybinding rows only when [`KeyBindings`] is mutated at runtime.
pub fn sync_keybindings_rows(
    mut cmd: Commands,
    bindings: Res<KeyBindings>,
    ui_assets: Option<Res<InventoryUiAssets>>,
    panels: Query<Entity, With<KeybindingsPanel>>,
) {
    let font = ui_assets
        .map(|assets| assets.font.clone())
        .unwrap_or_default();
    let rows = bindings.display_rows();
    for panel_entity in panels.iter() {
        let font = font.clone();
        cmd.entity(panel_entity)
            .despawn_related::<Children>()
            .insert(Children::spawn(SpawnIter(
                rows.clone()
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
            .add_systems(OnEnter(TestState::Running), spawn_keybindings_ui::<TestState>)
            .add_systems(
                Update,
                (
                    toggle_keybindings_ui,
                    sync_keybindings_visibility.run_if(
                        resource_changed::<KeybindingsOverlayState>
                            .or_eager(resource_changed::<KeyBindings>),
                    ),
                    sync_keybindings_rows.run_if(resource_changed::<KeyBindings>),
                )
                    .chain()
                    .run_if(in_state(TestState::Running)),
            );
        app
    }

    #[test]
    fn overlay_spawns_top_left_expanded_by_default_and_despawns_on_exit() {
        let mut app = test_app(KeybindingsOverlayState::default());
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Running);
        app.update();

        let root_node = app
            .world_mut()
            .query_filtered::<&Node, With<KeybindingsOverlayRoot>>()
            .single(app.world())
            .expect("overlay root should spawn on enter Running");
        assert_eq!(root_node.top, Val::Px(10.0));
        assert_eq!(root_node.left, Val::Px(10.0));

        let (panel_node, panel_children) = app
            .world_mut()
            .query_filtered::<(&Node, &Children), With<KeybindingsPanel>>()
            .single(app.world())
            .expect("panel should exist with rows");
        assert_eq!(panel_node.display, Display::Flex);
        assert_eq!(panel_children.len(), KeyBindings::default().display_rows().len());

        let label = app
            .world_mut()
            .query_filtered::<&Text, With<KeybindingsToggleLabel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(label.0, "[H] Controls [-]");

        // Exiting Running despawns the overlay via DespawnOnExit
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Paused);
        app.update();

        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<KeybindingsOverlayRoot>>()
                .iter(app.world())
                .count(),
            0
        );
    }

    #[test]
    fn overlay_respects_initial_collapsed_resource_state() {
        let mut app = test_app(KeybindingsOverlayState { expanded: false });
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Running);
        app.update();

        let panel_node = app
            .world_mut()
            .query_filtered::<&Node, With<KeybindingsPanel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(panel_node.display, Display::None);

        let label = app
            .world_mut()
            .query_filtered::<&Text, With<KeybindingsToggleLabel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(label.0, "[H] Controls [+]");
    }

    #[test]
    fn pressing_h_toggles_visibility_and_label() {
        let mut app = test_app(KeybindingsOverlayState::default());
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Running);
        app.update();

        // Press H -> collapses
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyH);
        app.update();

        assert!(!app.world().resource::<KeybindingsOverlayState>().expanded);
        let panel_node = app
            .world_mut()
            .query_filtered::<&Node, With<KeybindingsPanel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(panel_node.display, Display::None);
        let label = app
            .world_mut()
            .query_filtered::<&Text, With<KeybindingsToggleLabel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(label.0, "[H] Controls [+]");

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
        let panel_node = app
            .world_mut()
            .query_filtered::<&Node, With<KeybindingsPanel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(panel_node.display, Display::Flex);
        let label = app
            .world_mut()
            .query_filtered::<&Text, With<KeybindingsToggleLabel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(label.0, "[H] Controls [-]");
    }

    #[test]
    fn clicking_toggle_pill_toggles_overlay_state() {
        let mut app = test_app(KeybindingsOverlayState::default());
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Running);
        app.update();

        let pill_entity = app
            .world_mut()
            .query::<(Entity, &Name)>()
            .iter(app.world())
            .find_map(|(e, name)| (name.as_str() == "KeybindingsTogglePill").then_some(e))
            .expect("toggle pill should exist");

        let click = PointerClick {
            entity: pill_entity,
            pointer: Pointer::new(
                PointerId::Mouse,
                Location {
                    target: bevy::camera::NormalizedRenderTarget::None {
                        width: 1000,
                        height: 600,
                    },
                    position: Vec2::ZERO,
                },
            ),
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
            duration: Duration::from_millis(50),
            count: 1,
        };
        app.world_mut().trigger(click);
        app.update();

        assert!(!app.world().resource::<KeybindingsOverlayState>().expanded);
        let panel_node = app
            .world_mut()
            .query_filtered::<&Node, With<KeybindingsPanel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(panel_node.display, Display::None);
    }

    #[test]
    fn mutating_keybindings_updates_label_and_rows() {
        let mut app = test_app(KeybindingsOverlayState::default());
        app.world_mut()
            .resource_mut::<NextState<TestState>>()
            .set(TestState::Running);
        app.update();

        app.world_mut()
            .resource_mut::<KeyBindings>()
            .toggle_help = KeyCode::F1;
        app.update();

        let label = app
            .world_mut()
            .query_filtered::<&Text, With<KeybindingsToggleLabel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(label.0, "[F1] Controls [-]");
    }
}
