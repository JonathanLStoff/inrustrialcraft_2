use std::ops::Range;

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::energy::{Buffer, Injected};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {

    pub active: bool,

    pub active_changed: bool,

    pub inventory_changed: bool,

    pub sound: Option<Sound>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    #[default]
    Idle,
    Running,
    RunningScrap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    Stop,
    Loop,
    LoopWithScrap,
}

impl State {

    pub fn sound(self) -> Sound {
        match self {
            Self::Idle => Sound::Stop,
            Self::Running => Sound::Loop,
            Self::RunningScrap => Sound::LoopWithScrap,
        }
    }
}

pub const FABRICATOR_CAPACITY: i32 = 1_100_000;
pub const FABRICATOR_MAX_INPUT: i32 = 512;

pub const FABRICATOR_TIER: i32 = 0;

pub const UU_COST: i32 = 1_000_000;

pub const SCRAP_LIMIT: i32 = 1_000;

pub const SCRAP_EU_BONUS: i32 = 5;
pub const AMPLIFIER_SLOT: usize = 0;
pub const OUTPUT_SLOT: usize = 1;
pub const FABRICATOR_SLOTS: usize = 2;

pub fn fabricator_side_slots(side: Direction) -> Range<usize> {
    match side {
        Direction::Down => AMPLIFIER_SLOT..OUTPUT_SLOT,
        _ => OUTPUT_SLOT..FABRICATOR_SLOTS,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fabricator {

    pub scrap: i32,

    pub state: State,

    pub active: bool,
}

pub trait FabricatorWork {

    fn amplify(&mut self) -> Option<i32>;

    fn output_room(&self) -> bool;

    fn make_matter(&mut self);
}

impl Fabricator {

    pub fn tick(
        &mut self,
        buffer: &mut Buffer,
        powered: bool,
        work: &mut dyn FabricatorWork,
    ) -> Done {
        let was_state = self.state;
        let was_active = self.active;
        let mut inventory_changed = false;
        if !powered && buffer.energy > 0 {
            self.state = if self.scrap > 0 {
                State::RunningScrap
            } else {
                State::Running
            };
            self.active = true;
            if self.scrap < SCRAP_LIMIT {
                if let Some(value) = work.amplify() {
                    self.scrap += value;
                    inventory_changed = true;
                }
            }
            if buffer.energy >= UU_COST && work.output_room() {
                work.make_matter();
                buffer.energy -= UU_COST;
                inventory_changed = true;
            }
        } else {
            self.state = State::Idle;
            self.active = false;
        }
        let sound = (self.state != was_state).then(|| self.state.sound());
        Done {
            active: self.active,
            active_changed: self.active != was_active,
            inventory_changed,
            sound,
        }
    }

    pub fn inject(&mut self, buffer: &mut Buffer, amount: i32) -> Injected {
        if amount > FABRICATOR_MAX_INPUT {
            return Injected::Explodes;
        }
        let bonus = amount.min(self.scrap);
        self.scrap -= bonus;
        buffer.energy += amount + SCRAP_EU_BONUS * bonus;
        let left = (buffer.energy - FABRICATOR_CAPACITY).max(0);
        buffer.energy = buffer.energy.min(FABRICATOR_CAPACITY);
        Injected::Took { left }
    }

    pub fn demand(buffer: &Buffer, powered: bool) -> i32 {
        if powered {
            0
        } else {
            buffer.demand()
        }
    }

    pub fn percent(buffer: &Buffer) -> i32 {
        (buffer.energy / 10_000).min(100)
    }
}

pub const WATER_SLOT: usize = 0;
pub const ELECTROLYZED_SLOT: usize = 1;
pub const ELECTROLYZER_SLOTS: usize = 2;

pub const ELECTROLYZE_COST: i32 = 20_000;

pub fn electrolyzer_side_slots(side: Direction) -> Range<usize> {
    match side {
        Direction::Down => ELECTROLYZED_SLOT..ELECTROLYZER_SLOTS,
        _ => WATER_SLOT..ELECTROLYZED_SLOT,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Neighbour {
    pub energy: i32,
    pub max_storage: i32,
    pub tier: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Electrolyzer {

    pub active: bool,
}

pub trait ElectrolyzerWork {

    fn neighbour(&mut self) -> Option<Neighbour>;

    fn set_neighbour_energy(&mut self, energy: i32);

    fn can_drain(&self) -> bool;

    fn can_power(&self) -> bool;

    fn drained(&mut self);

    fn powered(&mut self);
}

pub fn process_rate(tier: i32) -> i32 {
    match tier {
        2 => 8,
        3 => 32,
        _ => 2,
    }
}

impl Electrolyzer {

    pub fn tick(&mut self, buffer: &mut Buffer, work: &mut dyn ElectrolyzerWork) -> Done {
        let Some(mut mfe) = work.neighbour() else {
            return Done {
                active: self.active,
                ..Done::default()
            };
        };
        let rate = process_rate(mfe.tier);
        let mut turn_active = false;
        let mut inventory_changed = false;
        if should_drain(mfe) && work.can_drain() {
            mfe.energy -= rate;
            buffer.energy += rate;
            if buffer.energy >= ELECTROLYZE_COST {
                buffer.energy -= ELECTROLYZE_COST;
                work.drained();
                inventory_changed = true;
            }
            turn_active = true;
        }
        if should_power(mfe) && (work.can_power() || buffer.energy > 0) {
            if buffer.energy > 0 {
                let out = rate.min(buffer.energy);
                buffer.energy -= out;
                mfe.energy += out;
            } else {
                buffer.energy += 12_000 + 2_000 * mfe.tier;
                work.powered();
                inventory_changed = true;
            }
            turn_active = true;
        }
        work.set_neighbour_energy(mfe.energy);
        let active_changed = turn_active != self.active;
        if active_changed {
            self.active = turn_active;
            inventory_changed = true;
        }
        Done {
            active: self.active,
            active_changed,
            inventory_changed,
            sound: None,
        }
    }

    pub fn progress_scaled(buffer: &Buffer) -> i32 {
        if buffer.energy > 0 {
            (buffer.energy * 24 / ELECTROLYZE_COST).min(24)
        } else {
            0
        }
    }
}

fn should_drain(mfe: Neighbour) -> bool {
    i64::from(mfe.energy) * 10 >= i64::from(mfe.max_storage) * 7
}

fn should_power(mfe: Neighbour) -> bool {
    i64::from(mfe.energy) * 10 <= i64::from(mfe.max_storage) * 3
}
