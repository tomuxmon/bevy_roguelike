use crate::components::*;
use crate::events::*;
use crate::systems::*;
use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum TurnsSet {
    Gather,
    Spend,
    Complete,
}

pub struct RoguelikeTurnsPlugin<S> {
    pub state_running: S,
}

impl<S> RoguelikeTurnsPlugin<S> {
    pub fn new(state_running: S) -> Self {
        Self { state_running }
    }
}

impl<S: States> Plugin for RoguelikeTurnsPlugin<S> {
    fn build(&self, app: &mut App) {
        let running = self.state_running.clone();
        app.configure_sets(
            Update,
            (TurnsSet::Gather, TurnsSet::Spend, TurnsSet::Complete)
                .chain()
                .run_if(in_state(running)),
        )
        .add_systems(
            Update,
            (turn_end_now_gather, gather_action_points)
                .chain()
                .in_set(TurnsSet::Gather),
        )
        .add_systems(
            Update,
            (idle_spend_ap, spend_ap).chain().in_set(TurnsSet::Spend),
        )
        .add_systems(Update, action_completed.in_set(TurnsSet::Complete))
        .register_type::<TurnState>()
        .register_type::<ActionPoints>()
        .add_message::<SpendAPEvent>()
        .add_message::<ActionCompletedEvent>()
        .add_message::<IdleEvent>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    #[derive(States, Default, Debug, Clone, Eq, PartialEq, Hash)]
    enum TestState {
        #[default]
        Running,
    }

    fn setup_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<TestState>()
            .add_plugins(RoguelikeTurnsPlugin::new(TestState::Running));
        app
    }

    #[test]
    fn turn_cycle_gathers_acts_spends_and_resets_to_collect() {
        let mut app = setup_app();
        // Fast actor (increment 150 > 128) is ready on first gather
        let actor = app
            .world_mut()
            .spawn((ActionPoints::new(150), TurnState::Collect))
            .id();

        app.update();
        assert_eq!(*app.world().get::<TurnState>(actor).unwrap(), TurnState::Act);
        assert_eq!(app.world().get::<ActionPoints>(actor).unwrap().current(), 150);

        // Spend 100 AP -> 50 < 128 -> ActionCompletedEvent -> TurnState::End
        app.world_mut().write_message(SpendAPEvent::new(actor, 100));
        app.update();
        assert_eq!(*app.world().get::<TurnState>(actor).unwrap(), TurnState::End);
        assert_eq!(app.world().get::<ActionPoints>(actor).unwrap().current(), 50);

        // Next frame: all actors are End -> reset to Collect -> gather adds 150 -> 200 > 128 -> Act
        app.update();
        assert_eq!(*app.world().get::<TurnState>(actor).unwrap(), TurnState::Act);
        assert_eq!(app.world().get::<ActionPoints>(actor).unwrap().current(), 200);
    }

    #[test]
    fn idle_spends_ap_and_completes_turn_in_same_frame() {
        let mut app = setup_app();
        let actor = app
            .world_mut()
            .spawn((ActionPoints::new(130), TurnState::Collect))
            .id();

        app.update();
        assert_eq!(*app.world().get::<TurnState>(actor).unwrap(), TurnState::Act);

        // Idle spends AP_IDLE_COST_DEFAULT (64): 130 - 64 = 66 < 128 -> TurnState::End in same frame
        app.world_mut().write_message(IdleEvent { id: actor });
        app.update();
        assert_eq!(
            app.world().get::<ActionPoints>(actor).unwrap().current(),
            130 - AP_IDLE_COST_DEFAULT
        );
        assert_eq!(*app.world().get::<TurnState>(actor).unwrap(), TurnState::End);
    }

    #[test]
    fn slow_actor_skips_until_ap_exceeds_threshold() {
        let mut app = setup_app();
        // Slow actor (increment 64): needs 3 gathers (64 -> 128 -> 192 > 128)
        let actor = app
            .world_mut()
            .spawn((ActionPoints::new(64), TurnState::Collect))
            .id();

        app.update();
        assert_eq!(*app.world().get::<TurnState>(actor).unwrap(), TurnState::End);
        assert_eq!(app.world().get::<ActionPoints>(actor).unwrap().current(), 64);

        app.update();
        assert_eq!(*app.world().get::<TurnState>(actor).unwrap(), TurnState::End);
        assert_eq!(app.world().get::<ActionPoints>(actor).unwrap().current(), 128);

        app.update();
        assert_eq!(*app.world().get::<TurnState>(actor).unwrap(), TurnState::Act);
        assert_eq!(app.world().get::<ActionPoints>(actor).unwrap().current(), 192);
    }
}
