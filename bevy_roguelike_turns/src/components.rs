use bevy::prelude::*;

pub const AP_MOVE_COST_DEFAULT: i16 = 100;
pub const AP_IDLE_COST_DEFAULT: i16 = 64;
pub const AP_TURN_READY_DEFAULT: i16 = 128;
pub const AP_INCREMENT_MIN: i16 = 64;

#[derive(Debug, Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Component, Reflect)]
#[reflect(Component)]
pub enum TurnState {
    #[default]
    Collect,
    Act,
    End,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Component, Reflect)]
#[reflect(Component)]
pub struct ActionPoints {
    turn_ready: i16,
    current: i16,
    increment: i16,
}

impl Default for ActionPoints {
    fn default() -> Self {
        Self::new(AP_INCREMENT_MIN)
    }
}

impl ActionPoints {
    pub fn new(increment: i16) -> Self {
        Self {
            turn_ready: AP_TURN_READY_DEFAULT,
            current: 0,
            increment,
        }
    }

    pub fn turn_ready_to_act(&self) -> i16 {
        self.turn_ready
    }

    pub fn current(&self) -> i16 {
        self.current
    }

    pub fn current_add(&mut self) -> i16 {
        self.current += self.increment;
        self.current
    }

    pub fn current_minus(&mut self, cost: i16) -> i16 {
        self.current -= cost;
        self.current
    }

    pub fn increment(&self) -> i16 {
        self.increment
    }

    pub fn set_increment(&mut self, increment: i16) {
        self.turn_ready = AP_TURN_READY_DEFAULT;
        self.increment = increment;
    }
}
