use crate::{components::*, events::*, systems::*};
use bevy::prelude::*;
use std::marker::PhantomData;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum CombatSet {
    Prep,
    Action,
    PostAction,
}

pub struct RoguelikeCombatPlugin<S, K: DamageKind, A: AttributeType> {
    pub state_running: S,
    pub phantom_1: PhantomData<K>,
    pub phantom_2: PhantomData<A>,
}

impl<S, K: DamageKind, A: AttributeType> RoguelikeCombatPlugin<S, K, A> {
    pub fn new(state_running: S) -> Self {
        Self {
            state_running,
            phantom_1: PhantomData,
            phantom_2: PhantomData,
        }
    }
}

impl<S: States, K: DamageKind, A: AttributeType> Plugin for RoguelikeCombatPlugin<S, K, A> {
    fn build(&self, app: &mut App) {
        let running = self.state_running.clone();
        app.configure_sets(
            Update,
            (CombatSet::Prep, CombatSet::Action, CombatSet::PostAction)
                .chain()
                .run_if(in_state(running)),
        )
        .add_systems(
            Update,
            (
                attributes_update_action_points::<K, A>,
                attributes_update_hit_points::<K, A>,
            )
                .in_set(CombatSet::Prep),
        )
        .add_systems(Update, attack::<K, A>.in_set(CombatSet::Action))
        .add_systems(
            Update,
            (
                damage_hit_points::<A>,
                idle_rest::<A>,
                regen_on_action_completed::<A>,
            )
                .chain()
                .in_set(CombatSet::PostAction),
        )
        .register_type::<Attributes<A>>()
        .register_type::<A>()
        .register_type::<ActionPointsFormula<A>>()
        .register_type::<HitPoints<A>>()
        .register_type::<Multiplier<A>>()
        .register_type::<LinearFormula<A>>()
        .register_type::<Rate<A>>()
        .register_type::<ActionCost<A>>()
        .register_type::<Damage<K, A>>()
        .register_type::<DamageList<K, A>>()
        .register_type::<Protect<K, A>>()
        .register_type::<Resist<K>>()
        .register_type::<Protection<K, A>>()
        .register_type::<Resistance<K>>()
        .register_type::<Evasion<A>>()
        .register_type::<Block<K, A>>()
        .register_type::<StatsComputed<K, A>>()
        .register_type::<K>()
        .add_message::<AttackEvent>()
        .add_message::<AttackOutcomeEvent<K>>()
        .add_message::<DeathEvent>()
        .add_message::<OverkillEvent>()
        .add_message::<DamageHitPointsEvent>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::RogueRng;
    use bevy::platform::collections::HashMap;
    use bevy::state::app::StatesPlugin;
    use bevy_roguelike_turns::{ActionPoints, RoguelikeTurnsPlugin, TurnsSet};
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use serde::{Deserialize, Serialize};
    use std::fmt::Display;
    use strum_macros::EnumIter;

    #[derive(States, Default, Debug, Clone, Eq, PartialEq, Hash)]
    enum TestState {
        #[default]
        Running,
    }

    #[derive(
        Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Component, Reflect, Serialize,
        Deserialize, EnumIter,
    )]
    #[reflect(Component)]
    enum TestAttr {
        #[default]
        Str,
        Dex,
    }
    impl Display for TestAttr {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                TestAttr::Str => f.write_str("str"),
                TestAttr::Dex => f.write_str("dex"),
            }
        }
    }
    impl AttributeType for TestAttr {}

    #[derive(
        Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Component, Reflect, Serialize, Deserialize,
    )]
    #[reflect(Component)]
    enum TestDamage {
        #[default]
        Slash,
        Fire,
    }
    impl Display for TestDamage {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{:?}", self)
        }
    }
    impl DamageKind for TestDamage {}

    fn setup_combat_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<TestState>()
            .insert_resource(RogueRng(StdRng::seed_from_u64(12345)))
            .add_plugins((
                RoguelikeTurnsPlugin::new(TestState::Running),
                RoguelikeCombatPlugin::<TestState, TestDamage, TestAttr>::new(TestState::Running),
            ))
            .configure_sets(
                Update,
                (
                    TurnsSet::Gather,
                    CombatSet::Prep,
                    CombatSet::Action,
                    TurnsSet::Spend,
                    TurnsSet::Complete,
                    CombatSet::PostAction,
                )
                    .chain(),
            );
        app
    }

    #[test]
    fn action_cost_handles_zero_multiplier_without_panic() {
        let cost = ActionCost::<TestAttr> {
            cost: 120,
            multiplier_inverted: LinearFormula {
                scale: 100,
                multipliers: vec![Multiplier {
                    multiplier: 100,
                    attribute: TestAttr::Dex,
                }],
            },
        };
        let zero_attrs = Attributes::<TestAttr>::with_all(0);
        assert_eq!(cost.compute(&zero_attrs), 120);
    }

    #[test]
    fn evade_and_block_handle_zero_rates_without_panic() {
        let mut rng = StdRng::seed_from_u64(1);
        let zero_attrs = Attributes::<TestAttr>::with_all(0);
        let dmg = Damage::<TestDamage, TestAttr> {
            kind: TestDamage::Slash,
            amount: 5..10,
            amount_multiplier: LinearFormula::one(),
            hit_cost: ActionCost {
                cost: 100,
                multiplier_inverted: LinearFormula::one(),
            },
            hit_chance: Rate {
                amount: 0,
                multiplier: LinearFormula::one(),
            },
        };

        let zero_evasion = Evasion::<TestAttr> {
            cost: ActionCost {
                cost: 32,
                multiplier_inverted: LinearFormula::one(),
            },
            chance: Rate {
                amount: 0,
                multiplier: LinearFormula::one(),
            },
        };
        assert_eq!(
            zero_evasion.try_evade(&dmg, &zero_attrs, &zero_attrs, &mut rng),
            (false, 0)
        );

        let positive_evasion = Evasion::<TestAttr> {
            cost: ActionCost {
                cost: 32,
                multiplier_inverted: LinearFormula::one(),
            },
            chance: Rate {
                amount: 50,
                multiplier: LinearFormula::one(),
            },
        };
        assert_eq!(
            positive_evasion.try_evade(&dmg, &zero_attrs, &zero_attrs, &mut rng),
            (true, 32)
        );

        let positive_block = Block::<TestDamage, TestAttr> {
            block_type: vec![TestDamage::Slash],
            cost: ActionCost {
                cost: 40,
                multiplier_inverted: LinearFormula::one(),
            },
            chance: Rate {
                amount: 50,
                multiplier: LinearFormula::one(),
            },
        };
        assert_eq!(
            positive_block.try_block(&dmg, &zero_attrs, &zero_attrs, &mut rng),
            (true, 40)
        );
    }

    #[test]
    fn attributes_add_preserves_rhs_keys_and_saturates() {
        let a = Attributes {
            list: HashMap::from([(TestAttr::Str, 250)]),
        };
        let b = Attributes {
            list: HashMap::from([(TestAttr::Str, 20), (TestAttr::Dex, 7)]),
        };
        let sum = a + b;
        assert_eq!(sum.get(&TestAttr::Str), 255);
        assert_eq!(sum.get(&TestAttr::Dex), 7);
        assert_eq!(format!("{}", sum), "str +255, dex +7");
    }

    #[test]
    fn resistance_ingest_merges_by_damage_kind_and_caps_at_100() {
        let mut res = Resistance::new([
            Resist {
                kind: TestDamage::Slash,
                percent: 40,
            },
            Resist {
                kind: TestDamage::Fire,
                percent: 80,
            },
        ]);
        res.ingest(&Resistance::new([
            Resist {
                kind: TestDamage::Slash,
                percent: 30,
            },
            Resist {
                kind: TestDamage::Fire,
                percent: 50,
            },
        ]));
        assert_eq!(res.amounts.len(), 2);
        assert_eq!(
            res.amounts
                .iter()
                .find(|r| r.kind == TestDamage::Slash)
                .unwrap()
                .percent,
            70
        );
        assert_eq!(
            res.amounts
                .iter()
                .find(|r| r.kind == TestDamage::Fire)
                .unwrap()
                .percent,
            100
        );
        assert_eq!(format!("{}", res), "Slash +70, Fire +100");
    }

    #[test]
    fn protection_display_formats_cleanly_with_and_without_formula() {
        let prot = Protection::new([
            Protect {
                kind: TestDamage::Slash,
                amount: 5,
                amount_multiplier: LinearFormula::one(),
            },
            Protect {
                kind: TestDamage::Fire,
                amount: 2,
                amount_multiplier: LinearFormula::new(
                    100,
                    [Multiplier {
                        multiplier: 80,
                        attribute: TestAttr::Str,
                    }],
                ),
            },
        ]);
        assert_eq!(format!("{}", prot), "Slash +5, Fire +2 (80% str)");
    }

    #[test]
    fn multiple_attacks_in_same_frame_all_process_after_early_miss() {
        let mut app = setup_combat_app();
        let attrs = Attributes::<TestAttr>::with_all(10);

        let make_stats = |damage_amount: i32| StatsComputed::<TestDamage, TestAttr> {
            attributes: attrs.clone(),
            protection: Protection::default(),
            resistance: Resistance::default(),
            evasion: Evasion {
                cost: ActionCost {
                    cost: 10,
                    multiplier_inverted: LinearFormula::one(),
                },
                chance: Rate {
                    amount: 0,
                    multiplier: LinearFormula::one(),
                },
            },
            block: vec![],
            damage: vec![Damage {
                kind: TestDamage::Slash,
                amount: damage_amount..damage_amount + 1,
                amount_multiplier: LinearFormula::one(),
                hit_cost: ActionCost {
                    cost: 100,
                    multiplier_inverted: LinearFormula::one(),
                },
                hit_chance: Rate {
                    amount: 100,
                    multiplier: LinearFormula::one(),
                },
            }],
        };

        // Attacker with no damage (would previously `return` and drop the second attack)
        let unarmed_attacker = app
            .world_mut()
            .spawn(StatsComputed::<TestDamage, TestAttr>::default())
            .id();
        let real_attacker = app.world_mut().spawn(make_stats(10)).id();
        let defender = app
            .world_mut()
            .spawn((
                make_stats(0),
                ActionPoints::default(),
                HitPoints::new(LinearFormula::one(), LinearFormula::one(), &attrs),
            ))
            .id();

        let initial_hp = app
            .world()
            .get::<HitPoints<TestAttr>>(defender)
            .unwrap()
            .current();

        app.world_mut().write_message(AttackEvent {
            attacker: unarmed_attacker,
            defender,
        });
        app.world_mut().write_message(AttackEvent {
            attacker: real_attacker,
            defender,
        });
        app.update();

        let after_hp = app
            .world()
            .get::<HitPoints<TestAttr>>(defender)
            .unwrap()
            .current();
        assert_eq!(after_hp, initial_hp - 10);
    }

    #[test]
    fn huge_damage_does_not_wrap_to_healing() {
        let mut app = setup_combat_app();
        let attrs = Attributes::<TestAttr>::with_all(10);
        let defender = app
            .world_mut()
            .spawn(HitPoints::new(
                LinearFormula::one(),
                LinearFormula::one(),
                &attrs,
            ))
            .id();

        app.world_mut().write_message(DamageHitPointsEvent {
            defender,
            amount: u16::MAX,
        });
        app.update();

        let hp = app.world().get::<HitPoints<TestAttr>>(defender).unwrap();
        assert!(!hp.is_alive());
        assert!(hp.current() <= 0);
    }

    #[test]
    fn attack_emits_outcome_events_for_evade_block_negated_and_hit() {
        let mut app = setup_combat_app();
        let attrs = Attributes::<TestAttr>::with_all(10);

        let slash_damage = |amount: i32| Damage::<TestDamage, TestAttr> {
            kind: TestDamage::Slash,
            amount: amount..amount + 1,
            amount_multiplier: LinearFormula::one(),
            hit_cost: ActionCost {
                cost: 100,
                multiplier_inverted: LinearFormula::one(),
            },
            hit_chance: Rate {
                amount: 100,
                multiplier: LinearFormula::one(),
            },
        };

        let attacker = app
            .world_mut()
            .spawn(StatsComputed::<TestDamage, TestAttr> {
                attributes: attrs.clone(),
                damage: vec![slash_damage(10)],
                ..default()
            })
            .id();

        let make_ready_ap = || {
            let mut ap = ActionPoints::default();
            ap.current_add();
            ap
        };

        // 1. Evaded defender (evasion chance >= hit chance)
        let evader = app
            .world_mut()
            .spawn((
                StatsComputed::<TestDamage, TestAttr> {
                    attributes: attrs.clone(),
                    evasion: Evasion {
                        cost: ActionCost {
                            cost: 10,
                            multiplier_inverted: LinearFormula::one(),
                        },
                        chance: Rate {
                            amount: 100,
                            multiplier: LinearFormula::one(),
                        },
                    },
                    ..default()
                },
                make_ready_ap(),
                HitPoints::new(LinearFormula::one(), LinearFormula::one(), &attrs),
            ))
            .id();

        // 2. Blocker defender (0 evasion, 100% block)
        let blocker = app
            .world_mut()
            .spawn((
                StatsComputed::<TestDamage, TestAttr> {
                    attributes: attrs.clone(),
                    block: vec![Block {
                        block_type: vec![TestDamage::Slash],
                        cost: ActionCost {
                            cost: 10,
                            multiplier_inverted: LinearFormula::one(),
                        },
                        chance: Rate {
                            amount: 100,
                            multiplier: LinearFormula::one(),
                        },
                    }],
                    ..default()
                },
                make_ready_ap(),
                HitPoints::new(LinearFormula::one(), LinearFormula::one(), &attrs),
            ))
            .id();

        // 3. Armored defender (protection negates all 10 damage)
        let armored = app
            .world_mut()
            .spawn((
                StatsComputed::<TestDamage, TestAttr> {
                    attributes: attrs.clone(),
                    protection: Protection::new([Protect {
                        kind: TestDamage::Slash,
                        amount: 15,
                        amount_multiplier: LinearFormula::one(),
                    }]),
                    ..default()
                },
                make_ready_ap(),
                HitPoints::new(LinearFormula::one(), LinearFormula::one(), &attrs),
            ))
            .id();

        // 4. Immune defender (100% resistance negates all damage)
        let immune = app
            .world_mut()
            .spawn((
                StatsComputed::<TestDamage, TestAttr> {
                    attributes: attrs.clone(),
                    resistance: Resistance::new([Resist {
                        kind: TestDamage::Slash,
                        percent: 100,
                    }]),
                    ..default()
                },
                make_ready_ap(),
                HitPoints::new(LinearFormula::one(), LinearFormula::one(), &attrs),
            ))
            .id();

        // 5. Unprotected defender (takes full 10 damage)
        let target = app
            .world_mut()
            .spawn((
                StatsComputed::<TestDamage, TestAttr> {
                    attributes: attrs.clone(),
                    ..default()
                },
                make_ready_ap(),
                HitPoints::new(LinearFormula::one(), LinearFormula::one(), &attrs),
            ))
            .id();

        for defender in [evader, blocker, armored, immune, target] {
            app.world_mut().write_message(AttackEvent {
                attacker,
                defender,
            });
        }
        app.update();

        let outcomes: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<AttackOutcomeEvent<TestDamage>>>()
            .drain()
            .collect();

        assert_eq!(
            outcomes,
            vec![
                AttackOutcomeEvent {
                    attacker,
                    defender: evader,
                    damage_kind: TestDamage::Slash,
                    outcome: AttackOutcome::Evaded,
                },
                AttackOutcomeEvent {
                    attacker,
                    defender: blocker,
                    damage_kind: TestDamage::Slash,
                    outcome: AttackOutcome::Blocked,
                },
                AttackOutcomeEvent {
                    attacker,
                    defender: armored,
                    damage_kind: TestDamage::Slash,
                    outcome: AttackOutcome::Negated,
                },
                AttackOutcomeEvent {
                    attacker,
                    defender: immune,
                    damage_kind: TestDamage::Slash,
                    outcome: AttackOutcome::Negated,
                },
                AttackOutcomeEvent {
                    attacker,
                    defender: target,
                    damage_kind: TestDamage::Slash,
                    outcome: AttackOutcome::Hit { damage: 10 },
                },
            ]
        );
    }

    #[test]
    fn damage_to_dead_actor_emits_overkill_event() {
        let mut app = setup_combat_app();
        let attrs = Attributes::<TestAttr>::with_all(10);
        let defender = app
            .world_mut()
            .spawn(HitPoints::new(
                LinearFormula::one(),
                LinearFormula::one(),
                &attrs,
            ))
            .id();

        app.world_mut().write_message(DamageHitPointsEvent {
            defender,
            amount: 1000,
        });
        app.world_mut().write_message(DamageHitPointsEvent {
            defender,
            amount: 25,
        });
        app.update();

        let deaths: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<DeathEvent>>()
            .drain()
            .collect();
        assert_eq!(deaths.len(), 1);
        assert_eq!(deaths[0].actor, defender);

        let overkills: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<OverkillEvent>>()
            .drain()
            .collect();
        assert_eq!(
            overkills,
            vec![OverkillEvent {
                defender,
                amount: 25
            }]
        );
    }

    #[test]
    fn stats_computed_change_updates_hp_and_ap_without_dirty_markers() {
        let mut app = setup_combat_app();
        let ap_formula = LinearFormula::new(
            1000,
            [Multiplier {
                multiplier: 100,
                attribute: TestAttr::Dex,
            }],
        );
        let hp_formula = LinearFormula::new(
            1000,
            [Multiplier {
                multiplier: 100,
                attribute: TestAttr::Str,
            }],
        );
        let attrs = Attributes::<TestAttr>::with_all(10);

        let ap_formula = ActionPointsFormula::new(ap_formula);
        let ap = ActionPoints::new(ap_formula.compute_increment(&attrs));

        let actor = app
            .world_mut()
            .spawn((
                StatsComputed::<TestDamage, TestAttr> {
                    attributes: attrs.clone(),
                    ..default()
                },
                ap,
                ap_formula,
                HitPoints::new(hp_formula, LinearFormula::one(), &attrs),
            ))
            .id();
        app.update();

        // HP_FULL_MIN (20) + 10 * (10*100/1000) = 30
        assert_eq!(app.world().get::<HitPoints<TestAttr>>(actor).unwrap().full(), 30);
        // AP_INCREMENT_MIN (64) + 10 * (10*100/1000) = 74
        assert_eq!(
            app.world().get::<ActionPoints>(actor).unwrap().increment(),
            74
        );

        // Mutating StatsComputed triggers Changed<StatsComputed> with no dirty marker needed
        app.world_mut()
            .get_mut::<StatsComputed<TestDamage, TestAttr>>(actor)
            .unwrap()
            .attributes = Attributes::with_all(20);
        app.update();

        assert_eq!(app.world().get::<HitPoints<TestAttr>>(actor).unwrap().full(), 40);
        assert_eq!(
            app.world().get::<ActionPoints>(actor).unwrap().increment(),
            84
        );
    }

    #[test]
    fn combat_and_turns_update_schedule_has_no_ambiguities() {
        use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

        let mut app = setup_combat_app();
        app.edit_schedule(Update, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        });
        // Panics if any Update schedule ambiguity exists in CombatSet or TurnsSet.
        app.update();
    }
}
