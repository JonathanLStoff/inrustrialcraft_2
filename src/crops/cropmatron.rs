use super::plant::{Plant, Rng};
use serde::{Deserialize, Serialize};

pub const MAX_ENERGY: i32 = 1000;

pub const MAX_INPUT: i32 = 32;

const SCAN_COST: i32 = 1;
const ACTION_COST: i32 = 10;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Feed {

    pub fertilizer: bool,

    pub cell_water: i32,

    pub weed_ex: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Step {
    pub fertilized: bool,
    pub hydrated: i32,
    pub weed_ex: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inject {

    Explode,

    Accepted { returned: i32 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Matron {
    pub energy: i32,
    pub scan_x: i32,
    pub scan_y: i32,
    pub scan_z: i32,
}

impl Default for Matron {
    fn default() -> Self {
        Self {
            energy: 0,
            scan_x: -4,
            scan_y: -1,
            scan_z: -4,
        }
    }
}

impl Matron {

    pub fn inject(&mut self, offered: i32) -> Inject {
        if offered > MAX_INPUT {
            return Inject::Explode;
        }
        let taken = offered.min(MAX_ENERGY - self.energy).max(0);
        self.energy += taken;
        Inject::Accepted {
            returned: offered - taken,
        }
    }

    pub fn gauge(&self, width: i32) -> i32 {
        if self.energy <= 0 {
            0
        } else {
            (self.energy * width / MAX_ENERGY).min(width)
        }
    }

    pub fn advance(&mut self) -> Option<(i32, i32, i32)> {
        if self.energy < SCAN_COST {
            return None;
        }
        self.energy -= SCAN_COST;
        self.scan_x += 1;
        if self.scan_x > 4 {
            self.scan_x = -4;
            self.scan_z += 1;
            if self.scan_z > 4 {
                self.scan_z = -4;
                self.scan_y += 1;
                if self.scan_y > 1 {
                    self.scan_y = -1;
                }
            }
        }
        Some((self.scan_x, self.scan_y, self.scan_z))
    }

    pub fn feed(&mut self, plant: &mut Plant, feed: Feed, rng: Rng<'_>) -> Step {
        let mut step = Step::default();
        if feed.fertilizer && self.energy >= ACTION_COST && plant.apply_fertilizer(false) {
            self.energy -= ACTION_COST;
            step.fertilized = true;
        }
        if feed.cell_water > 0 && self.energy >= ACTION_COST {
            let water = plant.apply_hydration(false, feed.cell_water);
            if water > 0 {
                self.energy -= ACTION_COST;
                step.hydrated = water;
            }
        }
        if feed.weed_ex && self.energy >= ACTION_COST && plant.apply_weed_ex(false, rng) {
            self.energy -= ACTION_COST;
            step.weed_ex = true;
        }
        step
    }
}
