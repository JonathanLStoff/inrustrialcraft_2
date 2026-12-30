use super::worn::Potion;

const SABER_EU_PER_UNIT: i32 = 8;

const NANO_PIECE_LOSS: i32 = 4_800;

const QUANTUM_PIECE_LOSS: i32 = 30_000;

pub const HAZMAT_MAX: i32 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saber {
    Off,
    On,
}

impl Saber {

    pub fn right_click(self, charge: i32) -> Saber {
        match self {
            Saber::On => Saber::Off,
            Saber::Off if charge >= 16 => Saber::On,
            Saber::Off => Saber::Off,
        }
    }

    pub fn dig_speed(self) -> f32 {
        match self {
            Saber::On => 4.0,
            Saber::Off => 1.0,
        }
    }

    pub fn damage(self) -> i32 {
        match self {
            Saber::On => 20,
            Saber::Off => 4,
        }
    }

    pub fn break_units(self) -> i32 {
        match self {
            Saber::On => 10,
            Saber::Off => 0,
        }
    }

    pub fn after_drain(self, paid: bool) -> Saber {
        if paid {
            self
        } else {
            Saber::Off
        }
    }
}

pub fn drain_eu(units: i32) -> i32 {
    units * SABER_EU_PER_UNIT
}

pub fn hit_drain_eu(nano_pieces: u32) -> i32 {
    drain_eu(5) + nano_pieces as i32 * drain_eu(2)
}

pub fn hit_piece_loss(quantum: bool) -> i32 {
    if quantum {
        QUANTUM_PIECE_LOSS
    } else {
        NANO_PIECE_LOSS
    }
}

pub fn hold_units(enabled: bool, in_hotbar: bool, ticker: u32) -> i32 {
    if !enabled {
        0
    } else if in_hotbar && ticker.is_multiple_of(16) {
        64
    } else if ticker.is_multiple_of(64) {
        16
    } else {
        0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Helmet,
    Chest,
    Legs,
    Boots,
}

impl Slot {

    pub fn base_ratio(self) -> f32 {
        match self {
            Slot::Helmet => 0.15,
            Slot::Chest => 0.4,
            Slot::Legs => 0.3,
            Slot::Boots => 0.15,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suit {
    Nano,
    Quantum,
}

impl Suit {

    pub fn energy_per_damage(self) -> i32 {
        match self {
            Suit::Nano => 800,
            Suit::Quantum => 900,
        }
    }

    pub fn ratio(self, slot: Slot) -> f32 {
        match (self, slot) {
            (Suit::Nano, _) => 0.9,
            (Suit::Quantum, Slot::Chest) => 1.1,
            (Suit::Quantum, _) => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub suit: Suit,
    pub slot: Slot,
}

impl Piece {

    pub fn from_id(item_id: &str) -> Option<Piece> {
        let name = item_id.strip_prefix("inrustrialcraft_2:")?;
        let (suit, part) = match name.split_once('_') {
            Some(("nanosuit", part)) => (Suit::Nano, part),
            Some(("quantumsuit", part)) => (Suit::Quantum, part),
            _ => return None,
        };
        let slot = match part {
            "helmet" => Slot::Helmet,
            "bodyarmor" => Slot::Chest,
            "leggings" => Slot::Legs,
            "boots" => Slot::Boots,
            _ => return None,
        };
        Some(Piece { suit, slot })
    }

    pub fn protection(
        self,
        charge: i32,
        source: Source,
        unblockable: bool,
        damage: i32,
    ) -> Protection {
        let max_absorbed = 25 * charge / self.suit.energy_per_damage();
        if unblockable {
            return Protection {
                ratio: 0.0,
                priority: 0,
                max_absorbed: 0,
            };
        }
        let fall = match (self.suit, self.slot, source) {
            (Suit::Nano, Slot::Boots, Source::Fall) => Some(if damage < 8 { 1.0 } else { 0.875 }),
            (Suit::Quantum, Slot::Boots, Source::Fall) => Some(1.0),
            _ => None,
        };
        match fall {
            Some(ratio) => Protection {
                ratio,
                priority: 10,
                max_absorbed,
            },
            None => Protection {
                ratio: self.slot.base_ratio() * self.suit.ratio(self.slot),
                priority: 0,
                max_absorbed,
            },
        }
    }

    pub fn armour_eu(self, damage: i32) -> i32 {
        damage * self.suit.energy_per_damage()
    }

    pub fn display(self, charge: i32) -> i32 {
        if charge < self.suit.energy_per_damage() {
            0
        } else {
            (20.0 * self.slot.base_ratio() * self.suit.ratio(self.slot)).round() as i32
        }
    }

    pub fn fall_cost(self, distance: f32, charge: i32) -> Option<i32> {
        if self.slot != Slot::Boots {
            return None;
        }
        let points = distance as i32 - 3;
        if self.suit == Suit::Nano && points >= 8 {
            return None;
        }
        let cost = points * self.suit.energy_per_damage();
        (charge >= cost).then_some(cost)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    InFire,
    InWall,
    OnFire,
    Lava,
    Fall,
    Electricity,
    Radiation,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Protection {

    pub ratio: f32,

    pub priority: i32,

    pub max_absorbed: i32,
}

pub fn hazmat_absorbs(source: Source) -> bool {
    matches!(
        source,
        Source::InFire
            | Source::InWall
            | Source::OnFire
            | Source::Lava
            | Source::Electricity
            | Source::Radiation
    )
}

pub fn hazmat_protection(
    slot: Slot,
    source: Source,
    complete: bool,
    used: i32,
    damage: i32,
) -> Protection {
    let left = HAZMAT_MAX - used;
    if slot == Slot::Boots && source == Source::Fall {
        let ratio = if damage < 8 { 1.0 } else { 0.875 };
        return Protection {
            ratio,
            priority: 10,
            max_absorbed: (left + 1) * 2 * 25,
        };
    }
    if slot == Slot::Helmet && complete && hazmat_absorbs(source) {
        return Protection {
            ratio: 1.0,
            priority: 10,
            max_absorbed: i32::MAX,
        };
    }
    Protection {
        ratio: 1.0,
        priority: 0,
        max_absorbed: (left + 1) / 2 * 25,
    }
}

pub fn hazmat_helmet_effect(
    slot: Slot,
    source: Source,
    complete: bool,
) -> Option<(Potion, i32, i32)> {
    let fire = matches!(source, Source::InFire | Source::Lava);
    (slot == Slot::Helmet && complete && hazmat_absorbs(source) && fire).then_some((
        Potion::FireResistance,
        60,
        1,
    ))
}

pub fn hazmat_wear(slot: Slot, source: Source, complete: bool, damage: i32) -> i32 {
    if slot == Slot::Boots && source == Source::Fall {
        (damage + 1) / 2
    } else if hazmat_absorbs(source) && complete {
        0
    } else {
        damage * 2
    }
}

pub fn hazmat_fall(distance: f32, remaining: i32) -> Option<i32> {
    let points = distance as i32 - 3;
    if points >= 8 {
        return None;
    }
    let wear = (points + 1) / 2;
    (0..=remaining).contains(&wear).then_some(wear)
}

pub fn absorb(damage: f32, worn: &[Protection]) -> (f32, Vec<i32>) {
    let mut left = damage * 25.0;
    let mut paid = vec![0; worn.len()];
    let mut priorities: Vec<i32> = worn.iter().map(|piece| piece.priority).collect();
    priorities.sort_unstable_by(|a, b| b.cmp(a));
    priorities.dedup();
    for priority in priorities {
        if left <= 0.0 {
            break;
        }
        let share = |piece: &Protection| piece.ratio.min(piece.max_absorbed as f32 / left);
        let group = || {
            worn.iter()
                .enumerate()
                .filter(|(_, piece)| piece.priority == priority)
        };
        let total: f32 = group().map(|(_, piece)| share(piece)).sum();
        let scale = 1.0 / total.max(1.0);
        for (index, piece) in group() {
            let absorbed = left * share(piece) * scale;
            if absorbed > 0.0 {
                paid[index] = (absorbed / 25.0).max(1.0) as i32;
            }
        }
        left -= left * total * scale;
    }
    ((left / 25.0).max(0.0), paid)
}

pub fn bronze_points(slot: Slot) -> i32 {
    match slot {
        Slot::Helmet => 3,
        Slot::Chest => 8,
        Slot::Legs => 6,
        Slot::Boots => 3,
    }
}

pub fn bronze_ratio(slot: Slot) -> f32 {
    bronze_points(slot) as f32 / 25.0
}
