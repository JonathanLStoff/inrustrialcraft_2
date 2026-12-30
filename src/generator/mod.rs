mod kinds;

pub use kinds::{sun_visible, Wind};

use serde::{Deserialize, Serialize};

pub const CHARGE_SLOT: u32 = 0;

pub const FUEL_SLOT: u32 = 1;

pub const TIER: i32 = 1;

pub const MAX_LAVA: i32 = 24000;

pub const MAX_WATER: i32 = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Generator,
    Geothermal,
    WaterMill,
    SolarPanel,
    WindMill,
}

impl Kind {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "inrustrialcraft_2:generator" => Some(Self::Generator),
            "inrustrialcraft_2:geothermal_generator" => Some(Self::Geothermal),
            "inrustrialcraft_2:water_mill" => Some(Self::WaterMill),
            "inrustrialcraft_2:solar_panel" => Some(Self::SolarPanel),
            "inrustrialcraft_2:wind_mill" => Some(Self::WindMill),
            _ => None,
        }
    }

    pub const fn production(self) -> i32 {
        match self {
            Self::Generator => 10,
            Self::Geothermal => 20,
            Self::WaterMill => 2,
            Self::SolarPanel => 1,
            Self::WindMill => 4,
        }
    }

    pub const fn capacity(self) -> i32 {
        match self {
            Self::Generator => 4000,
            Self::Geothermal => 32,
            Self::WaterMill => 2,
            Self::SolarPanel => 1,
            Self::WindMill => 4,
        }
    }

    pub const fn slots(self) -> u32 {
        match self {
            Self::Generator | Self::Geothermal | Self::WaterMill => 2,
            Self::SolarPanel | Self::WindMill => 1,
        }
    }

    pub const fn burns(self) -> bool {
        matches!(self, Self::Generator | Self::Geothermal | Self::WaterMill)
    }

    pub const fn delays_active(self) -> bool {
        matches!(self, Self::WaterMill | Self::SolarPanel | Self::WindMill)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Around {

    pub water_blocks: i32,

    pub sun_visible: bool,

    pub height: i32,

    pub obscured: i32,

    pub raining: bool,

    pub thundering: bool,

    pub wind_strength: i32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fuel {

    pub amount: i32,

    pub rate: Option<i32>,
}

pub trait Work {

    fn burn(&mut self) -> Fuel;

    fn charge(&mut self, available: i32, tier: i32) -> i32;

    fn below(&mut self, n: u32) -> u32;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {

    pub active_changed: bool,

    pub broke: bool,

    pub sticks: u32,

    pub offer: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Generator {

    pub fuel: i32,

    pub energy: i32,

    pub active: bool,

    ticker: i32,

    rate: Option<i32>,

    carry: f64,

    subproduction: f64,

    water: i32,

    micro: i32,

    sun: bool,

    obscured: i32,

    meter: i32,

    since: i32,
}

impl Generator {

    pub fn looks(&self, kind: Kind) -> bool {
        match kind {
            Kind::SolarPanel | Kind::WindMill => self.ticker % 128 == 0,
            Kind::WaterMill => self.ticker % 128 == 0 && self.fuel <= 0,
            Kind::Generator | Kind::Geothermal => false,
        }
    }

    pub fn counts_obscured(&self) -> bool {
        self.ticker % 1024 == 0
    }

    pub fn tick(&mut self, kind: Kind, around: &Around, work: &mut dyn Work) -> Done {
        let now = self.ticker;
        self.ticker = now.wrapping_add(1);
        let mut done = Done::default();

        if kind.burns() && self.needs_fuel(kind) {
            let room = kind != Kind::Geothermal || self.fuel <= MAX_LAVA - 1000;
            let fuel = if room { work.burn() } else { Fuel::default() };
            if fuel.amount > 0 {
                self.fuel += fuel.amount;
                self.rate = fuel.rate.or(self.rate);
            } else if kind == Kind::WaterMill && self.fuel <= 0 {
                let production = self.flow_power(now, around);
                self.rate = Some(production);
                if production > 0 {
                    self.fuel += 1;
                }
            }
        }

        let new_active = match kind {
            Kind::SolarPanel => self.solar_gain(now, around),
            Kind::WindMill => self.wind_gain(now, around, work, &mut done),
            Kind::Generator | Kind::Geothermal | Kind::WaterMill => self.base_gain(kind),
        };

        let capacity = kind.capacity();
        if self.energy > capacity {
            self.energy = capacity;
        }

        if self.energy > 0 {
            let used = work.charge(self.energy, TIER);
            self.energy -= used;
            let output = self.production(kind).min(self.energy);
            if output > 0 {
                done.offer = output;
            }
        }

        let changed = if kind.delays_active() {
            self.meter += if new_active { 1 } else { -1 };
            self.since = self.since.wrapping_add(1);
            if self.since % 256 == 0 {
                let active = self.meter > 0;
                self.meter = 0;
                Some(active)
            } else {
                None
            }
        } else {
            Some(new_active)
        };
        if let Some(active) = changed {
            done.active_changed = active != self.active;
            self.active = active;
        }
        done
    }

    pub fn sent(&mut self, consumed: i32) {
        self.energy -= consumed;
    }

    pub const fn sun(&self) -> bool {
        self.sun
    }

    pub const fn wind_power(&self) -> f64 {
        self.subproduction
    }

    fn production(&self, kind: Kind) -> i32 {
        self.rate.unwrap_or(kind.production())
    }

    fn needs_fuel(&self, kind: Kind) -> bool {
        match kind {
            Kind::Generator => {
                self.fuel <= 0 && self.energy + self.production(kind) <= kind.capacity()
            }
            Kind::Geothermal => self.fuel <= MAX_LAVA,
            Kind::WaterMill => self.fuel <= MAX_WATER,
            Kind::SolarPanel | Kind::WindMill => true,
        }
    }

    fn base_gain(&mut self, kind: Kind) -> bool {
        let production = self.production(kind);
        if self.fuel > 0 && self.energy + production <= kind.capacity() {
            self.energy += production;
            self.fuel -= 1;
            true
        } else {
            false
        }
    }
}
