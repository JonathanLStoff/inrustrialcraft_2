use serde::{Deserialize, Serialize};

pub const EXPLOSION_STRENGTH: f32 = 5.0;

pub const HORIZONTAL_EU: i32 = 3000;

pub const STEEP_MESSAGE: &str = "Aim the laser flatter for this mode";

pub const UNLIMITED: f32 = f32::MAX;

pub const UNLIMITED_BLOCKS: i32 = i32::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Mining = 0,
    LowFocus = 1,
    LongRange = 2,
    Horizontal = 3,
    SuperHeat = 4,
    Scatter = 5,
    Explosive = 6,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shot {

    pub range: f32,
    pub power: f32,

    pub block_breaks: i32,
    pub explosive: bool,
    pub smelt: bool,

    pub scatter: bool,
}

const fn plain(power: f32) -> Shot {
    Shot {
        range: UNLIMITED,
        power,
        block_breaks: UNLIMITED_BLOCKS,
        explosive: false,
        smelt: false,
        scatter: false,
    }
}

impl Mode {

    pub fn from_setting(setting: u8) -> Mode {
        match setting % 7 {
            0 => Mode::Mining,
            1 => Mode::LowFocus,
            2 => Mode::LongRange,
            3 => Mode::Horizontal,
            4 => Mode::SuperHeat,
            5 => Mode::Scatter,
            _ => Mode::Explosive,
        }
    }

    pub fn setting(self) -> u8 {
        self as u8
    }

    pub fn next(self) -> Mode {
        Mode::from_setting(self as u8 + 1)
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Mining => "Mining",
            Mode::LowFocus => "Low-Focus",
            Mode::LongRange => "Long-Range",
            Mode::Horizontal => "Horizontal",
            Mode::SuperHeat => "Super-Heat",
            Mode::Scatter => "Scatter",
            Mode::Explosive => "Explosive",
        }
    }

    pub fn eu(self) -> i32 {
        match self {
            Mode::Mining => 1250,
            Mode::LowFocus => 100,
            Mode::LongRange => 5000,
            Mode::Horizontal => 0,
            Mode::SuperHeat => 2500,
            Mode::Scatter => 10000,
            Mode::Explosive => 5000,
        }
    }

    pub fn shot(self) -> Option<Shot> {
        Some(match self {
            Mode::Mining => plain(5.0),
            Mode::LowFocus => Shot {
                range: 4.0,
                block_breaks: 1,
                ..plain(5.0)
            },
            Mode::LongRange => plain(20.0),
            Mode::Horizontal => return None,
            Mode::SuperHeat => Shot {
                smelt: true,
                ..plain(8.0)
            },
            Mode::Scatter => Shot {
                scatter: true,
                ..plain(12.0)
            },
            Mode::Explosive => Shot {
                explosive: true,
                ..plain(12.0)
            },
        })
    }

    pub fn sound(self) -> &'static str {
        match self {
            Mode::Mining | Mode::Horizontal | Mode::SuperHeat => {
                "Tools/MiningLaser/MiningLaser.ogg"
            }
            Mode::LowFocus => "Tools/MiningLaser/MiningLaserLowFocus.ogg",
            Mode::LongRange => "Tools/MiningLaser/MiningLaserLongRange.ogg",
            Mode::Scatter => "Tools/MiningLaser/MiningLaserScatter.ogg",
            Mode::Explosive => "Tools/MiningLaser/MiningLaserExplosive.ogg",
        }
    }
}

pub fn horizontal_shot() -> Shot {
    plain(5.0)
}

pub fn horizontal_in_reach(eye_y: f64, block_y: i32) -> bool {
    (eye_y - 0.1 - (f64::from(block_y) + 0.5)).abs() < 1.5
}

pub fn scatter_offsets() -> Vec<(f32, f32)> {
    let mut offsets = Vec::with_capacity(25);
    for x in -2..=2 {
        for y in -2..=2 {
            offsets.push((20.0 * x as f32, 20.0 * y as f32));
        }
    }
    offsets
}

#[derive(Debug, Clone, PartialEq)]
pub enum Hit {
    Nothing,

    Entity,
    Block(BlockHit),
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockHit {
    pub block_id: i32,

    pub can_mine: bool,

    pub resistance: f32,

    pub leaves: bool,

    pub notify: bool,

    pub flammable: bool,

    pub smelted: Vec<Option<(i32, i32)>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Nothing,

    Explode {
        strength: f32,
    },

    Entity {
        damage: i32,
    },
    Block(BlockBreak),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockBreak {

    pub remove: bool,

    pub drop_loot: bool,

    pub fire: bool,

    pub place: Option<usize>,

    pub spawn: Vec<usize>,

    pub notify: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub effect: Effect,
    pub ends: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Beam {
    pub range: f32,
    pub power: f32,
    pub block_breaks: i32,
    pub explosive: bool,
    pub smelt: bool,
}

impl Beam {

    pub fn new(shot: Shot) -> Beam {
        Beam {
            range: shot.range,
            power: shot.power,
            block_breaks: shot.block_breaks,
            explosive: shot.explosive,
            smelt: shot.smelt,
        }
    }

    pub fn step(&mut self, hit: Hit, in_water: bool, rng: &mut dyn FnMut(u32) -> u32) -> Step {
        if self.range < 1.0 || self.power <= 0.0 || self.block_breaks <= 0 {
            let effect = if self.explosive {
                Effect::Explode {
                    strength: EXPLOSION_STRENGTH,
                }
            } else {
                Effect::Nothing
            };
            return Step { effect, ends: true };
        }
        let effect = match hit {
            Hit::Nothing => Effect::Nothing,
            _ if self.explosive => {
                return Step {
                    effect: Effect::Explode {
                        strength: EXPLOSION_STRENGTH,
                    },
                    ends: true,
                };
            }
            Hit::Entity => {
                let points = self.power as i32;
                let damage = if points > 0 {
                    points * if self.smelt { 2 } else { 1 }
                } else {
                    0
                };
                return Step {
                    effect: Effect::Entity { damage },
                    ends: true,
                };
            }
            Hit::Block(block) => {
                if !block.can_mine {
                    return Step {
                        effect: Effect::Nothing,
                        ends: true,
                    };
                }
                self.power -= (block.resistance + 0.3) / 10.0;
                if self.power >= 0.0 {
                    Effect::Block(self.break_block(&block, rng))
                } else {
                    Effect::Nothing
                }
            }
        };

        self.range -= 1.0;
        Step {
            effect,
            ends: in_water,
        }
    }

    fn break_block(&mut self, block: &BlockHit, rng: &mut dyn FnMut(u32) -> u32) -> BlockBreak {
        let mut out = BlockBreak {
            remove: true,
            drop_loot: true,
            fire: false,
            place: None,
            spawn: Vec::new(),
            notify: block.notify,
        };
        if block.notify {

        } else if self.smelt && block.leaves {
            out.drop_loot = false;
        } else if self.smelt && !block.smelted.is_empty() {
            out.drop_loot = false;
            self.power = 0.0;
            for (i, result) in block.smelted.iter().enumerate() {
                match result {
                    Some((id, _)) if out.place.is_none() && *id != block.block_id => {
                        out.place = Some(i);
                        out.remove = false;
                    }
                    _ => out.spawn.push(i),
                }
            }
        }
        if out.remove {

            out.fire = rng(10) == 0 && block.flammable;
        }
        self.block_breaks -= 1;
        out
    }
}
