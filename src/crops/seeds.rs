use super::cards::{self, Card};
use super::plant::{roll, Rng};
use serde::{Deserialize, Serialize};

pub const SEED_ITEM: &str = "inrustrialcraft_2:unknown_seeds";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Seed {
    pub card: String,
    pub growth: i32,
    pub gain: i32,
    pub resistance: i32,
    pub scan: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stack {
    pub item: String,
    pub count: i32,
    pub seed: Option<Seed>,
}

impl Stack {

    pub fn plain(item: &str, count: i32) -> Self {
        Self {
            item: item.to_string(),
            count,
            seed: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseSeed {
    pub item: &'static str,
    pub card: &'static str,
    pub size: i32,
    pub growth: i32,
    pub gain: i32,
    pub resistance: i32,
    pub stack_size: i32,
}

pub const BASE_SEEDS: &[BaseSeed] = &[
    BaseSeed {
        item: "minecraft:wheat_seeds",
        card: "wheat",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:pumpkin_seeds",
        card: "pumpkin",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:melon_seeds",
        card: "melon",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:nether_wart",
        card: "nether_wart",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "inrustrialcraft_2:terra_wart",
        card: "terra_wart",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "inrustrialcraft_2:coffee_beans",
        card: "coffee",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:sugar_cane",
        card: "reed",
        size: 1,
        growth: 3,
        gain: 0,
        resistance: 2,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:cocoa_beans",
        card: "cocoa",
        size: 1,
        growth: 0,
        gain: 0,
        resistance: 0,
        stack_size: 1,
    },

    BaseSeed {
        item: "minecraft:poppy",
        card: "rose",
        size: 4,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 4,
    },
    BaseSeed {
        item: "minecraft:dandelion",
        card: "dandelion",
        size: 4,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 4,
    },
    BaseSeed {
        item: "minecraft:carrot",
        card: "carrots",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
    BaseSeed {
        item: "minecraft:potato",
        card: "potato",
        size: 1,
        growth: 1,
        gain: 1,
        resistance: 1,
        stack_size: 1,
    },
];

pub fn base_seed(item: &str) -> Option<&'static BaseSeed> {
    BASE_SEEDS.iter().find(|b| b.item == item)
}

pub fn seed_drop(
    card: &Card,
    growth: i32,
    gain: i32,
    resistance: i32,
    scan: i32,
    rng: Rng<'_>,
) -> Stack {
    if let Some((item, lo, hi)) = card.low_seed {
        if gain <= 1 && growth <= 1 && resistance <= 1 {
            let count = if hi > lo {
                lo + roll(rng, (hi - lo + 1) as u32)
            } else {
                lo
            };
            return Stack::plain(item, count);
        }
    }
    Stack {
        item: SEED_ITEM.to_string(),
        count: 1,
        seed: Some(Seed {
            card: card.name.to_string(),
            growth,
            gain,
            resistance,
            scan,
        }),
    }
}

pub fn name_key(seed: Option<&Seed>) -> String {
    match seed {
        None => "item.cropSeedUn".to_string(),
        Some(s) if s.scan == 0 => "item.cropSeedUn".to_string(),
        Some(s) if s.scan < 0 => "item.cropSeedInvalid".to_string(),
        Some(s) => match cards::card(&s.card) {
            Some(c) => format!("item.cropSeed{}", c.id),
            None => "item.cropSeedInvalid".to_string(),
        },
    }
}

pub fn tooltip(seed: &Seed) -> Vec<String> {
    if seed.scan < 4 {
        return Vec::new();
    }
    vec![
        format!("Gr {}", seed.growth),
        format!("Ga {}", seed.gain),
        format!("Re {}", seed.resistance),
    ]
}

pub fn scan_charge(level: i32) -> Option<i32> {
    match level {
        4 => None,
        1 => Some(90),
        2 => Some(900),
        3 => Some(9000),
        _ => Some(10),
    }
}

const ROMAN: [&str; 16] = [
    "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV",
    "XVI",
];

pub fn tier_text(tier: i32) -> &'static str {
    if (1..=16).contains(&tier) {
        ROMAN[(tier - 1) as usize]
    } else {
        "0"
    }
}

pub fn scanned_text(
    card: Option<&Card>,
    growth: i32,
    gain: i32,
    resistance: i32,
    scan: i32,
) -> Option<String> {
    let card = card?;
    if scan <= 0 {
        return None;
    }
    Some(if scan >= 4 {
        format!(
            "{} - Gr: {} Ga: {} Re: {}",
            card.title, growth, gain, resistance
        )
    } else {
        card.title.to_string()
    })
}

pub const LABELS: [&str; 6] = [
    "UNKNOWN",
    "Tier: ",
    "Discovered by:",
    "Growth:",
    "Gain:",
    "Resis.:",
];
