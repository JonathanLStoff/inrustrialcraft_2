use std::ops::Range;

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::energy::Buffer;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {

    pub active: bool,

    pub active_changed: bool,

    pub inventory_changed: bool,
}

pub const IRON_OPERATION_TICKS: i32 = 160;
pub const IRON_INPUT: usize = 0;
pub const IRON_FUEL: usize = 1;
pub const IRON_OUTPUT: usize = 2;
pub const IRON_SLOTS: usize = 3;

pub fn iron_side_slots(side: Direction) -> Range<usize> {
    match side {
        Direction::Up => IRON_INPUT..IRON_FUEL,
        Direction::Down => IRON_FUEL..IRON_OUTPUT,
        _ => IRON_OUTPUT..IRON_SLOTS,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct IronFurnace {

    pub fuel: i32,

    pub max_fuel: i32,

    pub progress: i32,

    pub active: bool,
}

pub trait IronFurnaceWork {

    fn fuel_ticks(&self) -> i32;

    fn take_fuel(&mut self);

    fn can_operate(&self) -> bool;

    fn operate(&mut self);
}

impl IronFurnace {

    pub fn is_burning(&self) -> bool {
        self.fuel > 0
    }

    pub fn tick(&mut self, work: &mut dyn IronFurnaceWork) -> Done {
        let was_burning = self.is_burning();
        let mut inventory_changed = false;
        if self.fuel <= 0 && work.can_operate() {
            self.fuel = work.fuel_ticks();
            self.max_fuel = self.fuel;
            if self.fuel > 0 {
                work.take_fuel();
                inventory_changed = true;
            }
        }
        if self.is_burning() && work.can_operate() {
            self.progress += 1;
            if self.progress >= IRON_OPERATION_TICKS {
                self.progress = 0;
                work.operate();
                inventory_changed = true;
            }
        } else {
            self.progress = 0;
        }
        if self.fuel > 0 {
            self.fuel -= 1;
        }
        let active_changed = was_burning != self.is_burning();
        if active_changed {
            self.active = self.is_burning();
            inventory_changed = true;
        }
        Done {
            active: self.active,
            active_changed,
            inventory_changed,
        }
    }

    pub fn progress_scaled(&self, width: i32) -> i32 {
        self.progress * width / IRON_OPERATION_TICKS
    }

    pub fn fuel_scaled(&mut self, width: i32) -> i32 {
        if self.max_fuel == 0 {
            self.max_fuel = self.fuel;
        }
        if self.max_fuel == 0 {
            self.max_fuel = IRON_OPERATION_TICKS;
        }
        self.fuel * width / self.max_fuel
    }
}

pub const INDUCTION_CAPACITY: i32 = 10_000;
pub const INDUCTION_MAX_INPUT: i32 = 128;
pub const INDUCTION_TIER: i32 = 2;

pub const MAX_HEAT: i32 = 10_000;

pub const INDUCTION_PROGRESS_DONE: i32 = 4_000;

pub const INDUCTION_PROGRESS_ENERGY: i32 = 15;
pub const INDUCTION_INPUT_A: usize = 0;
pub const INDUCTION_INPUT_B: usize = 1;
pub const INDUCTION_FUEL: usize = 2;
pub const INDUCTION_OUTPUT_A: usize = 3;
pub const INDUCTION_OUTPUT_B: usize = 4;
pub const INDUCTION_SLOTS: usize = 5;

pub fn induction_side_slots(side: Direction) -> Range<usize> {
    match side {
        Direction::Down => INDUCTION_FUEL..INDUCTION_OUTPUT_A,
        Direction::Up => INDUCTION_INPUT_A..INDUCTION_FUEL,
        _ => INDUCTION_OUTPUT_A..INDUCTION_SLOTS,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InductionFurnace {

    pub heat: i32,

    pub progress: i32,

    pub active: bool,
}

pub trait InductionWork {

    fn refill(&mut self, room: i32, tier: i32) -> i32;

    fn can_operate(&self) -> bool;

    fn operate(&mut self);
}

impl InductionFurnace {

    pub fn tick(
        &mut self,
        buffer: &mut Buffer,
        powered: bool,
        work: &mut dyn InductionWork,
    ) -> Done {
        let mut inventory_changed = false;
        if buffer.energy <= buffer.capacity {
            let added = work.refill(buffer.demand(), INDUCTION_TIER);
            buffer.energy += added;
            inventory_changed = added > 0;
        }
        let mut new_active = self.active;
        if self.heat == 0 {
            new_active = false;
        }
        if self.progress >= INDUCTION_PROGRESS_DONE {
            work.operate();
            inventory_changed = true;
            self.progress = 0;
            new_active = false;
        }
        let can = work.can_operate();
        if buffer.energy > 0 && (can || powered) {
            buffer.energy -= 1;
            self.heat = (self.heat + 1).min(MAX_HEAT);
            new_active = true;
        } else {
            self.heat -= self.heat.min(4);
        }
        if new_active && self.progress != 0 {
            if !can || buffer.energy < INDUCTION_PROGRESS_ENERGY {
                if !can {
                    self.progress = 0;
                }
                new_active = false;
            }
        } else if can {

            new_active = buffer.energy >= INDUCTION_PROGRESS_ENERGY;
        } else {
            self.progress = 0;
        }
        if new_active && can {
            self.progress += self.heat / 30;
            buffer.energy -= INDUCTION_PROGRESS_ENERGY;
        }
        let active_changed = new_active != self.active;
        self.active = new_active;
        Done {
            active: new_active,
            active_changed,
            inventory_changed,
        }
    }

    pub fn heat_percent(&self) -> i32 {
        self.heat * 100 / MAX_HEAT
    }

    pub fn progress_scaled(&self, width: i32) -> i32 {
        self.progress * width / INDUCTION_PROGRESS_DONE
    }
}
