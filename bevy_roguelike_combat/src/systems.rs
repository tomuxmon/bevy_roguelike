use crate::components::*;
use crate::events::*;
use crate::rng::RogueRng;
use bevy::log;
use bevy::prelude::*;
use rand::prelude::*;

#[allow(clippy::type_complexity)]
pub fn attributes_update_action_points<K: DamageKind, A: AttributeType>(
    mut cmd: Commands,
    mut actors: Query<
        (Entity, &StatsComputed<K, A>, &mut ActionPoints<A>),
        With<ActionPointsDirty>,
    >,
) {
    for (id, stats, mut ap) in actors.iter_mut() {
        ap.update(&stats.attributes);
        cmd.entity(id).remove::<ActionPointsDirty>();
    }
}
#[allow(clippy::type_complexity)]
pub fn attributes_update_hit_points<K: DamageKind, A: AttributeType>(
    mut cmd: Commands,
    mut actors: Query<(Entity, &StatsComputed<K, A>, &mut HitPoints<A>), With<HitPointsDirty>>,
) {
    for (id, stats, mut hp) in actors.iter_mut() {
        hp.update(&stats.attributes);
        cmd.entity(id).remove::<HitPointsDirty>();
    }
}

pub fn spend_ap<A: AttributeType>(
    mut actors: Query<&mut ActionPoints<A>>,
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

pub fn idle_rest<A: AttributeType>(
    mut actors: Query<(&mut HitPoints<A>, &ActionPoints<A>)>,
    mut idle_reader: MessageReader<IdleEvent>,
    mut ap_spend_writer: MessageWriter<SpendAPEvent>,
) {
    for e in idle_reader.read() {
        ap_spend_writer.write(SpendAPEvent::new(e.id, AP_IDLE_COST_DEFAULT));
        if let Ok((mut hp, ap)) = actors.get_mut(e.id) {
            let ratio = AP_IDLE_COST_DEFAULT as f32 / ap.turn_ready_to_act() as f32;
            hp.regen_ratio(ratio);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn attack<K: DamageKind, A: AttributeType>(
    attackers: Query<&StatsComputed<K, A>>,
    defenders: Query<(&StatsComputed<K, A>, &ActionPoints<A>)>,
    mut attack_reader: MessageReader<AttackEvent>,
    mut ap_spend_writer: MessageWriter<SpendAPEvent>,
    mut damage_writer: MessageWriter<DamageHitPointsEvent>,
    mut outcome_writer: MessageWriter<AttackOutcomeEvent<K>>,
    mut rng: ResMut<RogueRng>,
) {
    for e in attack_reader.read() {
        let Ok(attacker_stats) = attackers.get(e.attacker) else {
            log::info!(
                "Attacker Not Found (id: {:?}). Probably died recently.",
                e.attacker
            );
            continue;
        };
        let Ok((defender_stats, defender_ap)) = defenders.get(e.defender) else {
            log::info!(
                "Defender Not Found (id: {:?}). Probably died recently.",
                e.defender
            );
            continue;
        };

        if attacker_stats.damage.is_empty() {
            log::error!("attacker has no damage.");
            continue;
        }

        let rng = &mut *rng;

        let damage = &attacker_stats.damage[rng.random_range(0..attacker_stats.damage.len())];

        // NOTE: attacker should spend AP regardless of outcome
        let attack_cost = damage.hit_cost.compute(&attacker_stats.attributes);
        ap_spend_writer.write(SpendAPEvent::new(e.attacker, attack_cost));
        log::trace!("attacking with cost {}", attack_cost);

        // NOTE: negative AP is ok as long as we are close to zero (not reaching i16::MIN).
        if defender_ap.current() > 0 {
            let (evaded, evade_cost) = defender_stats.evasion.try_evade(
                damage,
                &defender_stats.attributes,
                &attacker_stats.attributes,
                rng,
            );

            if evaded {
                ap_spend_writer.write(SpendAPEvent::new(e.defender, evade_cost));
                outcome_writer.write(AttackOutcomeEvent {
                    attacker: e.attacker,
                    defender: e.defender,
                    damage_kind: damage.kind.clone(),
                    outcome: AttackOutcome::Evaded,
                });
                log::trace!("attack evaded with cost {}", evade_cost);
                continue;
            } else {
                // TODO: roll crit hit (hit rate vs evade rate)
            }

            let mut was_blocked = false;
            for block in defender_stats.block.iter() {
                let (blocked, block_cost) = block.try_block(
                    damage,
                    &defender_stats.attributes,
                    &attacker_stats.attributes,
                    rng,
                );
                if blocked {
                    ap_spend_writer.write(SpendAPEvent::new(e.defender, block_cost));
                    outcome_writer.write(AttackOutcomeEvent {
                        attacker: e.attacker,
                        defender: e.defender,
                        damage_kind: damage.kind.clone(),
                        outcome: AttackOutcome::Blocked,
                    });
                    log::trace!("attack blocked with cost {}", block_cost);
                    was_blocked = true;
                    break;
                }
            }
            if was_blocked {
                continue;
            }
        }

        let mut true_damage = damage.compute(&attacker_stats.attributes, rng);
        log::trace!(
            "attack damage raw {} (roll from {:?})",
            true_damage,
            damage.amount
        );

        // NOTE: apply protection and only then resistance
        for protect in defender_stats
            .protection
            .amounts
            .iter()
            .filter(|p| p.kind == damage.kind)
        {
            true_damage -= protect.compute(&defender_stats.attributes);
        }
        if true_damage < 1 {
            log::trace!(
                "damage negated with protection. damage after protection {}",
                true_damage
            );
            outcome_writer.write(AttackOutcomeEvent {
                attacker: e.attacker,
                defender: e.defender,
                damage_kind: damage.kind.clone(),
                outcome: AttackOutcome::Negated,
            });
            continue;
        }

        let resist = defender_stats
            .resistance
            .amounts
            .iter()
            .filter(|r| r.kind == damage.kind)
            .map(|r| r.percent)
            .sum::<u8>()
            .min(100) as f32
            / 100.;

        true_damage = (true_damage as f32 * (1. - resist)) as i32;
        if true_damage < 1 {
            log::trace!(
                "damage negated with resistance. damage after resistance {}",
                true_damage
            );
            outcome_writer.write(AttackOutcomeEvent {
                attacker: e.attacker,
                defender: e.defender,
                damage_kind: damage.kind.clone(),
                outcome: AttackOutcome::Negated,
            });
            continue;
        }

        let amount = u16::try_from(true_damage).unwrap_or(u16::MAX);
        damage_writer.write(DamageHitPointsEvent {
            defender: e.defender,
            amount,
        });
        outcome_writer.write(AttackOutcomeEvent {
            attacker: e.attacker,
            defender: e.defender,
            damage_kind: damage.kind.clone(),
            outcome: AttackOutcome::Hit { damage: amount },
        });

        log::trace!("attack damage {}", amount);
    }
}

pub fn damage_hit_points<A: AttributeType>(
    mut actors: Query<&mut HitPoints<A>>,
    mut damage_reader: MessageReader<DamageHitPointsEvent>,
    mut death_writer: MessageWriter<DeathEvent>,
    mut overkill_writer: MessageWriter<OverkillEvent>,
) {
    for e in damage_reader.read() {
        if let Ok(mut hp) = actors.get_mut(e.defender) {
            if hp.is_alive() {
                let amount = i16::try_from(e.amount).unwrap_or(i16::MAX);
                hp.apply(-amount);
                if !hp.is_alive() {
                    death_writer.write(DeathEvent { actor: e.defender });
                }
            } else {
                overkill_writer.write(OverkillEvent {
                    defender: e.defender,
                    amount: e.amount,
                });
            }
        }
    }
}
