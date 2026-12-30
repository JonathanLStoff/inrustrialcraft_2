use serde::{Deserialize, Serialize};

use super::{Around, Done, Generator, Kind, Work};

const WATER_PERCENT: i32 = 100;

const WIND_PERCENT: i32 = 100;

pub fn sun_visible(
    sky: bool,
    no_sky: bool,
    sees_sky: bool,
    sky_biome: bool,
    raining: bool,
    thundering: bool,
) -> bool {
    sky && !no_sky && sees_sky && (sky_biome || (!raining && !thundering))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wind {
    pub strength: i32,
}

impl Default for Wind {
    fn default() -> Self {
        Self { strength: 10 }
    }
}

impl Wind {

    pub fn new(roll: u32) -> Self {
        Self {
            strength: 10 + roll as i32,
        }
    }

    pub fn update(&mut self, overworld: bool, below: &mut dyn FnMut(u32) -> u32) {
        if !overworld {
            return;
        }
        let mut up = 10;
        let mut down = 10;
        if self.strength > 20 {
            up -= self.strength - 20;
        }
        if self.strength < 10 {
            down -= 10 - self.strength;
        }
        if below(100) as i32 <= up {
            self.strength += 1;
        } else if below(100) as i32 <= down {
            self.strength -= 1;
        }
    }
}

impl Generator {

    pub(super) fn solar_gain(&mut self, now: i32, around: &Around) -> bool {
        if now % 128 == 0 {
            self.sun = around.sun_visible;
        }
        if !self.sun {
            return false;
        }
        self.energy += 1;
        true
    }

    pub(super) fn flow_power(&mut self, now: i32, around: &Around) -> i32 {
        if now % 128 == 0 {
            self.water = around.water_blocks;
        }
        self.water = self.water * WATER_PERCENT / 100;
        if self.water > 0 {
            self.micro += self.water;
        }
        let production = self.micro / 100;
        self.micro -= production * 100;
        production
    }

    pub(super) fn wind_gain(
        &mut self,
        now: i32,
        around: &Around,
        work: &mut dyn Work,
        done: &mut Done,
    ) -> bool {
        if now % 128 == 0 {
            if now % 1024 == 0 {
                self.obscured = around.obscured;
            }
            let base = around.wind_strength * (around.height - 64 - self.obscured);
            self.subproduction = f64::from(base) / 750.0;
            if self.subproduction <= 0.0 {
                return false;
            }
            if around.thundering {
                self.subproduction *= 1.5;
            } else if around.raining {
                self.subproduction *= 1.2;
            }
            if self.subproduction > 5.0 && f64::from(work.below(5000)) <= self.subproduction - 5.0 {
                self.subproduction = 0.0;
                done.broke = true;
                done.sticks = work.below(5);
                return false;
            }
            self.subproduction = self.subproduction * f64::from(WIND_PERCENT) / 100.0;
        }
        self.carry += self.subproduction;

        let production = i32::from(self.carry as i32 as i16);
        self.rate = Some(production);
        if self.energy + production >= Kind::WindMill.capacity() {
            self.carry = 0.0;
            return false;
        }
        self.energy += production;
        self.carry -= f64::from(production);
        true
    }
}
