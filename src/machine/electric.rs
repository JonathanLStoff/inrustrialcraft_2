use serde::{Deserialize, Serialize};

use super::upgrades::{rescale_progress, Rates};
use super::{Kind, Sound};
use crate::energy::Buffer;
use crate::Stack;

pub trait Work {

    fn can_operate(&mut self) -> bool;

    fn operate(&mut self);

    fn refill(&mut self, room: i32, tier: i32) -> i32;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {

    pub active_changed: bool,

    pub inventory_changed: bool,

    pub sound: Option<Sound>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Machine {

    pub progress: i32,

    pub active: bool,

    pub length: i32,
}

impl Machine {

    pub fn apply_rates(&mut self, kind: Kind, rates: &Rates) {
        let old = if self.length > 0 {
            self.length
        } else {
            kind.length()
        };
        self.progress = rescale_progress(self.progress, old, rates.length);
        self.length = rates.length;
    }

    pub fn tick(
        &mut self,
        kind: Kind,
        buffer: &mut Buffer,
        rates: &Rates,
        work: &mut dyn Work,
    ) -> Done {
        buffer.capacity = rates.capacity;
        buffer.max_in = rates.max_in;
        let mut done = Done::default();
        let eu = rates.eu_per_tick;

        let mut can = work.can_operate();
        if i64::from(buffer.energy) <= i64::from(eu) * i64::from(rates.length) && can {
            let given = work.refill(buffer.demand().max(0), rates.tier);
            buffer.energy = buffer.energy.saturating_add(given);
            done.inventory_changed = given > 0;
        }

        let mut active = self.active;
        if self.progress >= rates.length {
            if work.can_operate() {
                work.operate();
            }
            done.inventory_changed = true;
            self.progress = 0;
            active = false;
            done.sound = Some(Sound::Finish);
        }

        can = work.can_operate();
        if active && self.progress != 0 {
            if !can || buffer.energy < eu {
                if !can {
                    self.progress = 0;
                }
                active = false;
                done.sound = Some(if kind.interrupt_sound().is_some() {
                    Sound::Interrupt
                } else {
                    Sound::Finish
                });
            }
        } else if can && buffer.energy >= eu {
            active = true;
            done.sound = Some(Sound::Start);
        } else if !can {
            self.progress = 0;
        }

        if active {
            self.progress += 1;
            buffer.energy -= eu;
        }

        done.active_changed = active != self.active;
        self.active = active;
        done
    }
}

pub fn output_fits(slot: Option<&Stack>, result: &Stack) -> bool {
    match slot {
        None => true,
        Some(s) => {
            s.item_id == result.item_id
                && s.damage == result.damage
                && s.extra == result.extra
                && s.count.saturating_add(result.count) <= s.max_stack_size
        }
    }
}

pub fn add_output(slot: &mut Option<Stack>, result: &Stack) {
    match slot {
        Some(s) => s.count = s.count.saturating_add(result.count),
        None => *slot = Some(result.clone()),
    }
}

pub const RECYCLE_CHANCE: u32 = 8;

pub const fn recycler_yields_scrap(random: u32, blacklisted: bool) -> bool {
    !blacklisted && random.is_multiple_of(RECYCLE_CHANCE)
}

pub const SNOW_ID: &str = "minecraft:snowball";

pub fn pump_output_fits(slot: Option<&Stack>) -> bool {
    output_fits(slot, &Stack::new(SNOW_ID, 1))
}
