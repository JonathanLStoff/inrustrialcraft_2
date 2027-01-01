use serde::{Deserialize, Serialize};

pub const NOTHING: i32 = 0;
pub const BEER: i32 = 1;
pub const RUM: i32 = 2;
const CAPACITY: i32 = 32;
const GRAIN_CAPACITY: i32 = 64;
pub const TOOLBOX: &str = "inrustrialcraft_2:toolbox";
const SCAFFOLD: &str = "inrustrialcraft_2:scaffold";
const MINING_PIPE: &str = "inrustrialcraft_2:mining_pipe";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Barrel {
    pub kind: i32,
    pub booze: i32,
    pub age: i32,

    pub detailed: bool,

    pub treetap: i32,
    pub hops: i32,
    pub wheat: i32,
    pub solid: i32,
    pub hop_ratio: i32,
    pub time: i32,
}

impl Default for Barrel {
    fn default() -> Self {
        Self {
            kind: NOTHING,
            booze: 0,
            age: 0,
            detailed: true,
            treetap: 0,
            hops: 0,
            wheat: 0,
            solid: 0,
            hop_ratio: 0,
            time: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Offer {
    Bucket,
    Cell,
    Wheat,
    Hops,
    Sugar,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Potion {
    Mining,
    Strength,
    Slowness,
    Resistance,
    Nausea,
    InstantDamage,
    FireResistance,
    Blindness,
    Poison,
}

impl Potion {
    pub const fn key(self) -> &'static str {
        match self {
            Potion::Mining => "minecraft:mining_fatigue",
            Potion::Strength => "minecraft:strength",
            Potion::Slowness => "minecraft:slowness",
            Potion::Resistance => "minecraft:resistance",
            Potion::Nausea => "minecraft:nausea",
            Potion::InstantDamage => "minecraft:instant_damage",
            Potion::FireResistance => "minecraft:fire_resistance",
            Potion::Blindness => "minecraft:blindness",
            Potion::Poison => "minecraft:poison",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {

    Amplify {
        potion: Potion,
        max: i32,
        intensity: f32,
        duration: i32,
    },

    Give {
        potion: Potion,
        duration: i32,
        amplifier: i32,
    },
}

const SOLID_NAMES: [&str; 8] = [
    "Watery ", "Clear ", "Lite ", "", "Strong ", "Thick ", "Stodge ", "X",
];
const HOPS_NAMES: [&str; 8] = [
    "Soup ", "Alcfree ", "White ", "", "Dark ", "Full ", "Black ", "X",
];
const TIME_NAMES: [&str; 8] = [
    "Brew",
    "Youngster",
    "Beer",
    "Ale",
    "Dragonblood",
    "X",
    "X",
    "X",
];
const SOLID_DURATION: [i32; 7] = [300, 600, 900, 1200, 1600, 2000, 2400];
const TIME_INTENSITY: [f32; 5] = [0.4, 0.75, 1.0, 1.5, 2.0];
const RUM_STACKABILITY: f32 = 2.0;
const RUM_DURATION: i32 = 600;

fn field(value: i32, shift: u32, take: u32) -> i32 {
    (value >> shift) & ((1 << take) - 1)
}

pub fn type_of(value: i32) -> i32 {
    field(value, 0, 2)
}

pub fn amount_of(value: i32) -> i32 {
    if type_of(value) == NOTHING {
        0
    } else {
        field(value, 2, 5) + 1
    }
}

pub fn solid_of(value: i32) -> i32 {
    field(value, 7, 3)
}

pub fn hops_of(value: i32) -> i32 {
    field(value, 10, 3)
}

pub fn time_of(value: i32) -> i32 {
    field(value, 13, 3)
}

fn progress_of(value: i32) -> i32 {
    field(value, 7, 7)
}

pub fn rum_time(amount: i32) -> i32 {
    (f64::from(1200 * amount) * 0.95_f64.powf(f64::from(amount - 1))) as i32
}

pub fn barrel_name(value: i32) -> String {
    match amount_of(value) {
        0 => "Barrel, nothing brewing".to_string(),
        litres => format!("{litres}L Booze Barrel"),
    }
}

pub fn booze_name(value: i32) -> String {
    match type_of(value) {
        BEER if time_of(value) == 5 => "Black Stuff".to_string(),
        BEER => format!(
            "{}{}{}",
            SOLID_NAMES[solid_of(value) as usize],
            HOPS_NAMES[hops_of(value) as usize],
            TIME_NAMES[time_of(value) as usize]
        ),
        RUM => "Rum".to_string(),
        _ => "Zero".to_string(),
    }
}

pub fn can_store_in_toolbox(id: &str, max_stack: u32) -> bool {

    const BOXABLE: [&str; 8] = [
        SCAFFOLD,
        MINING_PIPE,
        "inrustrialcraft_2:dynamite",
        "inrustrialcraft_2:sticky_dynamite",
        "inrustrialcraft_2:re_battery",
        "inrustrialcraft_2:single_use_battery",
        "inrustrialcraft_2:fertilizer",
        "inrustrialcraft_2:empty_fuel_can",
    ];
    let cable = id.starts_with("inrustrialcraft_2:") && id.ends_with("_cable");
    id != TOOLBOX && (max_stack <= 1 || cable || BOXABLE.contains(&id))
}

impl Barrel {

    pub fn from_value(value: i32) -> Self {
        let mut barrel = Self {
            kind: type_of(value),
            ..Self::default()
        };
        if barrel.kind > NOTHING {
            barrel.booze = amount_of(value);
        }
        if barrel.kind == BEER {
            barrel.detailed = false;
            barrel.hop_ratio = hops_of(value);
            barrel.solid = solid_of(value);
            barrel.time = time_of(value);
        }
        if barrel.kind == RUM {
            barrel.detailed = true;
            barrel.age = rum_time(barrel.booze) * progress_of(value) / 100;
        }
        barrel
    }

    pub fn is_empty(&self) -> bool {
        self.kind == NOTHING || self.booze <= 0
    }

    pub fn tick(&mut self) {
        if self.is_empty() || self.treetap >= 2 {
            return;
        }
        self.age += 1;
        if self.kind == BEER && self.time < 5 {
            let mut x = self.time;
            if x == 4 {
                x += 2;
            }
            if f64::from(self.age) >= 24000.0 * 3.0_f64.powi(x) {
                self.age = 0;
                self.time += 1;
            }
        }
    }

    pub fn put(
        &mut self,
        offer: Offer,
        offered: i32,
        sneaking: bool,
        coin: &mut dyn FnMut() -> bool,
    ) -> Option<i32> {
        match offer {
            Offer::Bucket => {
                if !(self.detailed && self.booze < CAPACITY && self.kind <= BEER) {
                    return None;
                }
                self.kind = BEER;
                self.booze += 1;
                Some(1)
            }
            Offer::Cell => {
                if !(self.detailed && self.kind <= BEER) {
                    return None;
                }
                self.kind = BEER;
                let taken = take_count(offered, sneaking, CAPACITY - self.booze)?;
                self.booze += taken;
                Some(taken)
            }
            Offer::Wheat | Offer::Hops => {
                if !(self.detailed && self.kind <= BEER) {
                    return None;
                }
                self.kind = BEER;
                let grain = if offer == Offer::Wheat {
                    self.wheat
                } else {
                    self.hops
                };
                let taken = take_count(offered, sneaking, GRAIN_CAPACITY - grain)?;
                if offer == Offer::Wheat {
                    self.wheat += taken;
                } else {
                    self.hops += taken;
                }
                self.alter(coin);
                Some(taken)
            }
            Offer::Sugar => {
                if !(self.age <= 600 && (self.kind == NOTHING || self.kind == RUM)) {
                    return None;
                }
                self.kind = RUM;
                let taken = take_count(offered, sneaking, CAPACITY - self.booze)?;
                self.booze += taken;
                Some(taken)
            }
        }
    }

    pub fn tap(&mut self, side: i32) -> bool {
        if side > 1 {
            self.treetap = side;
            true
        } else {
            false
        }
    }

    pub fn alter(&mut self, coin: &mut dyn FnMut() -> bool) {
        if self.time == 0 {
            self.age = 0;
        }
        if self.time == 1 {
            if coin() {
                self.time = 0;
            } else if coin() {
                self.time = 5;
            }
        }
        if self.time == 2 && coin() {
            self.time = 5;
        }
        if self.time > 2 {
            self.time = 5;
        }
    }

    pub fn drain(&mut self, amount: i32) -> bool {
        if self.is_empty() || amount > self.booze {
            return false;
        }
        self.enforce_undetailed();
        if self.kind == RUM {
            let progress = self.age * 100 / rum_time(self.booze);
            self.booze -= amount;
            self.age = progress / 100 * rum_time(self.booze);
        } else {
            self.booze -= amount;
        }
        if self.booze <= 0 {
            if self.kind == BEER {
                self.hops = 0;
                self.wheat = 0;
                self.hop_ratio = 0;
                self.solid = 0;
                self.time = 0;
            }
            self.kind = NOTHING;
            self.detailed = true;
            self.booze = 0;
        }
        true
    }

    fn enforce_undetailed(&mut self) {
        if !self.detailed {
            return;
        }
        self.detailed = false;
        if self.kind != BEER {
            return;
        }
        let mut hops = if self.wheat > 0 {
            self.hops as f32 / self.wheat as f32
        } else {
            10.0
        };
        if self.hops <= 0 && self.wheat <= 0 {
            hops = 0.0;
        }
        let solid = if self.booze > 0 {
            (self.hops + self.wheat) as f32 / self.booze as f32
        } else {
            10.0
        };
        if hops <= 0.25 {
            self.hop_ratio = 0;
        }
        if hops > 0.25 && hops <= 0.33333334 {
            self.hop_ratio = 1;
        }
        if hops > 0.33333334 && hops <= 0.5 {
            self.hop_ratio = 2;
        }
        if hops > 0.5 && hops < 2.0 {
            self.hop_ratio = 3;
        }
        if (2.0..3.0).contains(&hops) {
            self.hop_ratio = 4;
        }
        if (3.0..4.0).contains(&hops) {
            self.hop_ratio = 5;
        }
        if (4.0..5.0).contains(&hops) {
            self.hop_ratio = 6;
        }
        if hops >= 5.0 {
            self.time = 5;
        }

        if solid > 0.5 && solid < 1.0 {
            self.solid = 2;
        }
        if solid == 1.0 {
            self.solid = 3;
        }
        if solid > 1.0 && solid < 2.0 {
            self.solid = 4;
        }
        if (2.0..2.4).contains(&solid) {
            self.solid = 5;
        }
        if (2.4..4.0).contains(&solid) {
            self.solid = 6;
        }
        if solid >= 4.0 {
            self.time = 5;
        }
    }

    pub fn meta(&mut self) -> i32 {
        if self.is_empty() {
            return 0;
        }
        if self.kind == BEER {
            self.enforce_undetailed();
            let mut value = self.time;
            value = (value << 3) | self.hop_ratio;
            value = (value << 3) | self.solid;
            value = (value << 5) | (self.booze - 1);
            return (value << 2) | BEER;
        }
        if self.kind == RUM {
            self.enforce_undetailed();
            let progress = (self.age * 100 / rum_time(self.booze)).min(100);
            let value = (progress << 5) | (self.booze - 1);
            return (value << 2) | RUM;
        }
        0
    }
}

fn take_count(offered: i32, sneaking: bool, room: i32) -> Option<i32> {
    let wanted = if sneaking { 1 } else { offered };
    let taken = wanted.min(room);
    (taken > 0).then_some(taken)
}

pub fn feeds(value: i32) -> Option<(i32, f32)> {
    (type_of(value) == BEER && time_of(value) != 5)
        .then(|| (6 - hops_of(value), solid_of(value) as f32 * 0.15))
}

pub fn drink(
    value: i32,
    mining: i32,
    resistance: i32,
    roll: &mut dyn FnMut(u32) -> u32,
) -> Vec<Step> {
    match type_of(value) {
        BEER if time_of(value) == 5 => black_stuff(roll),
        BEER => beer(value, mining, roll),
        RUM if progress_of(value) < 100 => black_stuff(roll),
        RUM => rum(resistance),
        _ => Vec::new(),
    }
}

fn black_stuff(roll: &mut dyn FnMut(u32) -> u32) -> Vec<Step> {
    let give = |potion, duration, amplifier| Step::Give {
        potion,
        duration,
        amplifier,
    };
    match roll(6) {
        1 => vec![give(Potion::Nausea, 1200, 0)],
        2 => vec![give(Potion::Blindness, 2400, 0)],
        3 => vec![give(Potion::Poison, 2400, 0)],
        4 => vec![give(Potion::Poison, 200, 2)],
        5 => vec![give(Potion::InstantDamage, 1, roll(4) as i32)],
        _ => Vec::new(),
    }
}

fn beer(value: i32, mining: i32, roll: &mut dyn FnMut(u32) -> u32) -> Vec<Step> {
    let duration = SOLID_DURATION[(solid_of(value) as usize).min(SOLID_DURATION.len() - 1)];
    let intensity = TIME_INTENSITY[(time_of(value) as usize).min(TIME_INTENSITY.len() - 1)];
    let max = (intensity * (hops_of(value) as f32 * 0.5)) as i32;
    let amplify = |potion, max| Step::Amplify {
        potion,
        max,
        intensity,
        duration,
    };
    let mut steps = vec![amplify(Potion::Mining, max)];
    if mining > -1 {
        steps.push(amplify(Potion::Strength, max));
        if mining > 0 {
            steps.push(amplify(Potion::Slowness, max / 2));
            if mining > 1 {
                steps.push(amplify(Potion::Resistance, max - 1));
                if mining > 2 {
                    steps.push(amplify(Potion::Nausea, 0));
                    if mining > 3 {
                        let amplifier = roll(3) as i32;
                        steps.push(Step::Give {
                            potion: Potion::InstantDamage,
                            duration: 1,
                            amplifier,
                        });
                    }
                }
            }
        }
    }
    steps
}

fn rum(resistance: i32) -> Vec<Step> {
    let amplify = |potion, max| Step::Amplify {
        potion,
        max,
        intensity: RUM_STACKABILITY,
        duration: RUM_DURATION,
    };
    let mut steps = vec![
        amplify(Potion::FireResistance, 0),
        amplify(Potion::Resistance, 2),
    ];
    if resistance >= 0 {
        steps.push(amplify(Potion::Blindness, 0));
    }
    if resistance >= 1 {
        steps.push(amplify(Potion::Nausea, 0));
    }
    steps
}

pub fn amplified(
    current: Option<(i32, i32)>,
    duration: i32,
    max: i32,
    intensity: f32,
) -> (i32, i32) {
    let Some((left, amplifier)) = current else {
        return (duration, 0);
    };
    let room = ((duration as f32 * (1.0 + intensity * 2.0) - left as f32) as i32) / 2;
    let added = duration.min(room.max(0));
    let amplifier = if amplifier < max {
        amplifier + 1
    } else {
        amplifier
    };
    (left + added, amplifier)
}
