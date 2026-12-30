use super::Buffer;
use serde::{Deserialize, Serialize};

const INHIBIT: i32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    BatBox,
    Mfe,
    Mfsu,
}

impl Kind {

    pub const fn tier(self) -> i32 {
        match self {
            Self::BatBox => 1,
            Self::Mfe => 2,
            Self::Mfsu => 3,
        }
    }

    pub const fn output(self) -> i32 {
        match self {
            Self::BatBox => 32,
            Self::Mfe => 128,
            Self::Mfsu => 512,
        }
    }

    pub const fn capacity(self) -> i32 {
        match self {
            Self::BatBox => 40_000,
            Self::Mfe => 600_000,
            Self::Mfsu => 10_000_000,
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "inrustrialcraft_2:batbox" => Some(Self::BatBox),
            "inrustrialcraft_2:mfe" => Some(Self::Mfe),
            "inrustrialcraft_2:mfsu" => Some(Self::Mfsu),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RedstoneMode {
    #[default]
    Nothing,
    EmitIfFull,
    EmitIfPartial,
    EmitIfEmpty,
    NoOutput,
    NoOutputUnlessFull,
}

impl RedstoneMode {

    pub const fn next(self) -> Self {
        match self {
            Self::Nothing => Self::EmitIfFull,
            Self::EmitIfFull => Self::EmitIfPartial,
            Self::EmitIfPartial => Self::EmitIfEmpty,
            Self::EmitIfEmpty => Self::NoOutput,
            Self::NoOutput => Self::NoOutputUnlessFull,
            Self::NoOutputUnlessFull => Self::Nothing,
        }
    }

    pub const fn text(self) -> &'static str {
        match self {
            Self::Nothing => "Redstone Behavior: Nothing",
            Self::EmitIfFull => "Redstone Behavior: Emit if full",
            Self::EmitIfPartial => "Redstone Behavior: Emit if partially filled",
            Self::EmitIfEmpty => "Redstone Behavior: Emit if empty",
            Self::NoOutput => "Redstone Behavior: Do not output energy",
            Self::NoOutputUnlessFull => "Redstone Behavior: Do not output energy unless full",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Storage {
    pub energy: i32,
    pub mode: RedstoneMode,

    pub emits_redstone: bool,

    pub inhibit: i32,
}

impl Default for Storage {
    fn default() -> Self {
        Self {
            energy: 0,
            mode: RedstoneMode::default(),
            emits_redstone: false,
            inhibit: INHIBIT,
        }
    }
}

impl Storage {

    pub fn buffer(&self, kind: Kind) -> Buffer {
        Buffer {
            energy: self.energy,
            capacity: kind.capacity(),
            max_in: kind.output(),
            over: kind.output() - 1,
        }
    }

    pub fn may_emit(&self, kind: Kind, powered: bool) -> bool {
        if self.energy < kind.output() {
            return false;
        }
        match self.mode {
            RedstoneMode::NoOutput => !powered,
            RedstoneMode::NoOutputUnlessFull => !powered || self.energy >= kind.capacity(),
            _ => true,
        }
    }

    pub fn sent(&mut self, consumed: i32) {
        self.energy -= consumed;
    }

    fn wants_redstone(&self, kind: Kind) -> bool {
        let (energy, output, capacity) = (self.energy, kind.output(), kind.capacity());
        match self.mode {
            RedstoneMode::Nothing | RedstoneMode::NoOutput | RedstoneMode::NoOutputUnlessFull => {
                false
            }
            RedstoneMode::EmitIfFull => energy >= capacity,
            RedstoneMode::EmitIfPartial => energy > output && energy < capacity,
            RedstoneMode::EmitIfEmpty => energy < output,
        }
    }

    pub fn update_redstone(&mut self, kind: Kind) -> bool {
        let wanted = self.wants_redstone(kind);
        if wanted == self.emits_redstone {
            self.inhibit = INHIBIT;
            return false;
        }
        if self.inhibit > 0 {
            self.inhibit -= 1;
            return false;
        }
        self.emits_redstone = wanted;
        self.inhibit = INHIBIT;
        true
    }
}

pub fn fuel_value(item_id: &str) -> Option<i32> {
    match item_id {
        "minecraft:redstone" => Some(500),
        "inrustrialcraft_2:single_use_battery" => Some(1_000),
        _ => None,
    }
}
