pub mod component;

use serde::{Deserialize, Serialize};

pub use component::{Kind, Slot};

pub const ROWS: usize = 6;

pub const MAX_COLUMNS: usize = 9;

pub const MAX_HEAT: i32 = 10000;

pub const EFFECT_HEAT: i32 = 4000;

pub const EXPLOSION_POWER_MAX: f32 = 45.0;

const ACTIVE_HEAT: i32 = 1000;

const DEFAULT_HEM: f32 = 1.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grid {
    pub columns: usize,
    pub cells: [[Option<Slot>; ROWS]; MAX_COLUMNS],
}

pub fn columns_for(chambers: usize) -> usize {
    (3 + chambers).min(MAX_COLUMNS)
}

pub fn neighbours(x: i32, y: i32) -> [(i32, i32); 4] {
    [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
}

fn index(x: i32, y: i32) -> Option<(usize, usize)> {
    if (0..MAX_COLUMNS as i32).contains(&x) && (0..ROWS as i32).contains(&y) {
        Some((x as usize, y as usize))
    } else {
        None
    }
}

impl Grid {

    pub fn new(columns: usize) -> Grid {
        Grid {
            columns,
            cells: [[None; ROWS]; MAX_COLUMNS],
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Slot> {
        let (x, y) = index(x, y)?;
        self.cells[x][y]
    }

    pub fn set(&mut self, x: i32, y: i32, slot: Option<Slot>) {
        if let Some((x, y)) = index(x, y) {
            self.cells[x][y] = slot;
        }
    }

    fn drop_unfitting(&mut self) -> Vec<Slot> {
        let columns = self.columns;
        let mut ejected = Vec::new();
        for (x, column) in self.cells.iter_mut().enumerate() {
            for cell in column.iter_mut() {
                if let Some(slot) = *cell {
                    if slot.count <= 0 {
                        *cell = None;
                    } else if x >= columns {
                        ejected.push(slot);
                        *cell = None;
                    }
                }
            }
        }
        ejected
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reactor {
    pub heat: i32,
    #[serde(default = "max_heat_default")]
    pub max_heat: i32,
    #[serde(default = "hem_default")]
    pub heat_effect_modifier: f32,

    pub output: i32,
}

fn max_heat_default() -> i32 {
    MAX_HEAT
}

fn hem_default() -> f32 {
    DEFAULT_HEM
}

impl Reactor {

    pub fn new() -> Reactor {
        Reactor {
            heat: 0,
            max_heat: MAX_HEAT,
            heat_effect_modifier: DEFAULT_HEM,
            output: 0,
        }
    }

    pub fn active(&self) -> bool {
        self.heat >= ACTIVE_HEAT || self.output > 0
    }

    pub fn cycle(
        &mut self,
        grid: &mut Grid,
        running: bool,
        rng: &mut dyn FnMut(u32) -> u32,
    ) -> Vec<Slot> {
        let ejected = grid.drop_unfitting();
        self.output = 0;
        self.max_heat = MAX_HEAT;
        self.heat_effect_modifier = DEFAULT_HEM;
        for y in 0..ROWS as i32 {
            for x in 0..grid.columns as i32 {
                component::process_chamber(grid, self, x, y, running, rng);
            }
        }
        ejected
    }

    pub fn hull_effects(&self) -> Vec<HullEffect> {
        let mut out = Vec::new();
        if self.heat < EFFECT_HEAT {
            return out;
        }
        let power = self.heat as f32 / self.max_heat as f32;
        if power >= 1.0 {
            out.push(HullEffect::Explode);
            return out;
        }
        let hem = self.heat_effect_modifier;
        if power >= 0.85 {
            out.push(HullEffect::Melt {
                chance: 0.2 * hem,
                radius: 2,
            });
        }
        if power >= 0.7 {
            out.push(HullEffect::Radiate { hem, radius: 3 });
        }
        if power >= 0.5 {
            out.push(HullEffect::ClearAir {
                chance: hem,
                radius: 2,
            });
        }
        if power >= 0.4 {
            out.push(HullEffect::ClearBlocks {
                chance: hem,
                radius: 2,
            });
        }
        out
    }

    pub fn explosion_power(&self, grid: &Grid) -> f32 {
        let mut boom = 10.0_f32;
        let mut boom_mod = 1.0_f32;
        for slot in grid.cells.iter().flatten().flatten() {
            let f = component::influence(slot);
            if f > 0.0 && f < 1.0 {
                boom_mod *= f;
            } else {
                boom += f;
            }
        }
        boom *= self.heat_effect_modifier * boom_mod;
        boom.min(EXPLOSION_POWER_MAX)
    }
}

impl Default for Reactor {
    fn default() -> Self {
        Reactor::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HullEffect {

    Explode,

    Melt { chance: f32, radius: i32 },

    Radiate { hem: f32, radius: i32 },

    ClearAir { chance: f32, radius: i32 },

    ClearBlocks { chance: f32, radius: i32 },
}
