use std::ops::Range;

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use super::furnaces::Done;
use crate::energy::Buffer;

pub const CAPACITY: i32 = 631;
pub const MAX_INPUT: i32 = 32;

pub const TIER: i32 = 0;

pub const ENERGY_PER_TICK: i32 = 1;

pub const OPERATION_TICKS: i32 = 600;
pub const INPUT_SLOT: usize = 0;
pub const CHARGE_SLOT: usize = 1;
pub const OUTPUT_SLOT: usize = 2;
pub const MODE_SLOT: usize = 3;
pub const SLOT_COUNT: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {

    None,

    Food,

    Fuel,

    Pellets,
}

pub fn food_cans(hunger: i32) -> i32 {
    (hunger.max(0) + 1) / 2
}

pub fn can_kind(food: &str) -> i32 {
    match food {
        "minecraft:rotten_flesh" => 1,
        "minecraft:spider_eye" | "minecraft:poisonous_potato" => 2,
        "minecraft:chicken" => 3,
        "minecraft:golden_apple" => 4,
        "minecraft:enchanted_golden_apple" => 5,
        _ => 0,
    }
}

pub fn fuel_value(item: &str, quality: i32) -> i32 {
    match item {
        "inrustrialcraft_2:coalfuel_cell" => 2548,
        "inrustrialcraft_2:biofuel_cell" => 868,
        "minecraft:redstone" => quality * 2 / 10,
        "minecraft:glowstone_dust" => quality * 3 / 10,
        "minecraft:gunpowder" => quality * 4 / 10,
        _ => 0,
    }
}

pub fn left_side(facing: i32) -> Direction {
    match facing {
        2 => Direction::West,
        3 => Direction::East,
        4 => Direction::South,
        _ => Direction::North,
    }
}

pub fn canner_side_slots(side: Direction, left: Direction) -> Range<usize> {
    if side == left {
        CHARGE_SLOT..OUTPUT_SLOT
    } else {
        match side {
            Direction::Down => MODE_SLOT..SLOT_COUNT,
            Direction::Up => INPUT_SLOT..CHARGE_SLOT,
            _ => OUTPUT_SLOT..MODE_SLOT,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Canner {

    pub progress: i32,

    pub fuel_quality: i32,

    pub active: bool,
}

pub trait CannerWork {

    fn mode(&self) -> Mode;

    fn food(&self) -> i32;

    fn fuel(&self, quality: i32) -> i32;

    fn can_operate(&self, quality: i32) -> bool;

    fn operate(&mut self, mode: Mode, last: bool, quality: i32);

    fn refill(&mut self, room: i32, tier: i32) -> i32;
}

impl Canner {

    pub fn progress_length(mode: Mode, food: i32) -> i32 {
        match mode {
            Mode::Food => 50 * food,
            Mode::Pellets => 50,
            _ => OPERATION_TICKS,
        }
    }

    pub fn progress_scaled(&self, mode: Mode, food: i32, width: i32) -> i32 {
        let length = Self::progress_length(mode, food);
        if length <= 0 {
            0
        } else {
            self.progress * width / length
        }
    }

    pub fn tick(&mut self, buffer: &mut Buffer, work: &mut dyn CannerWork) -> Done {
        let mode = work.mode();
        let mut inventory_changed = false;
        let can = work.can_operate(self.fuel_quality);
        if buffer.energy <= ENERGY_PER_TICK * OPERATION_TICKS && can {
            let added = work.refill(buffer.demand(), TIER);
            buffer.energy += added;
            inventory_changed = added > 0;
        }
        let mut new_active = self.active;
        let triggered = can
            && match mode {
                Mode::Food => self.progress >= work.food() * 50,
                Mode::Fuel => self.progress > 0 && self.progress % 100 == 0,
                Mode::Pellets => self.progress >= 50,
                Mode::None => false,
            };
        if triggered {
            let last = mode != Mode::Fuel || self.progress >= OPERATION_TICKS;
            if mode == Mode::Fuel {
                self.fuel_quality += work.fuel(self.fuel_quality);
            }
            work.operate(mode, last, self.fuel_quality);
            if last {
                self.fuel_quality = 0;
                self.progress = 0;
                new_active = false;
            }
            inventory_changed = true;
        }
        if new_active && self.progress != 0 {
            if !can || buffer.energy < ENERGY_PER_TICK {
                if !can && mode != Mode::Fuel {
                    self.fuel_quality = 0;
                    self.progress = 0;
                }
                new_active = false;
            }
        } else if can {

            new_active = buffer.energy >= ENERGY_PER_TICK;
        } else if mode != Mode::Fuel {
            self.fuel_quality = 0;
            self.progress = 0;
        }
        if new_active {
            self.progress += 1;
            buffer.energy -= ENERGY_PER_TICK;
        }
        let active_changed = new_active != self.active;
        self.active = new_active;
        Done {
            active: new_active,
            active_changed,
            inventory_changed,
        }
    }

    pub fn energy_scaled(buffer: &Buffer) -> i32 {
        if buffer.energy <= 0 {
            0
        } else {
            (buffer.energy * 14 / (ENERGY_PER_TICK * OPERATION_TICKS)).min(14)
        }
    }
}
