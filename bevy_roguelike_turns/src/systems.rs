use crate::components::*;
use crate::events::*;
use bevy::prelude::*;

pub fn turn_end_now_gather(mut actors: Query<&mut TurnState>) {
    if actors.iter().all(|ts| *ts == TurnState::End) {
        actors.par_iter_mut().for_each(|mut ts| {
            *ts = TurnState::Collect;
        });
    }
}

pub fn gather_action_points(mut actors: Query<(&mut ActionPoints, &mut TurnState)>) {
    actors.par_iter_mut().for_each(|(mut ap, mut ts)| {
        if *ts == TurnState::Collect {
            *ts = if ap.current_add() > ap.turn_ready_to_act() {
                TurnState::Act
            } else {
                // NOTE: not yet ready to perform turn.
                // skip this turn.
                TurnState::End
            };
        }
    });
}

pub fn idle_spend_ap(
    mut idle_reader: MessageReader<IdleEvent>,
    mut ap_spend_writer: MessageWriter<SpendAPEvent>,
) {
    for e in idle_reader.read() {
        ap_spend_writer.write(SpendAPEvent::new(e.id, AP_IDLE_COST_DEFAULT));
    }
}

pub fn spend_ap(
    mut actors: Query<&mut ActionPoints>,
    mut ap_reader: MessageReader<SpendAPEvent>,
    mut action_completed_writer: MessageWriter<ActionCompletedEvent>,
) {
    for e in ap_reader.read() {
        if let Ok(mut ap) = actors.get_mut(e.id)
            && ap.current_minus(e.amount) < ap.turn_ready_to_act()
        {
            action_completed_writer.write(ActionCompletedEvent { id: e.id });
        }
    }
}

pub fn action_completed(
    mut actors: Query<&mut TurnState>,
    mut action_completed_reader: MessageReader<ActionCompletedEvent>,
) {
    for e in action_completed_reader.read() {
        if let Ok(mut ts) = actors.get_mut(e.id) {
            *ts = TurnState::End;
        }
    }
}
