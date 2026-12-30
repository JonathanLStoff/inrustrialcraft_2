pub mod canner;
pub mod electric;
pub mod furnaces;
pub mod matter;
pub mod recipes;
pub mod upgrades;

use std::ops::Range;

use rekkit_core::side::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    ElectricFurnace,
    Macerator,
    Extractor,
    Compressor,
    Recycler,
}

impl Kind {

    pub const fn name(self) -> &'static str {
        match self {
            Self::ElectricFurnace => "Electric Furnace",
            Self::Macerator => "Macerator",
            Self::Extractor => "Extractor",
            Self::Compressor => "Compressor",
            Self::Recycler => "Recycler",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "inrustrialcraft_2:electric_furnace" => Some(Self::ElectricFurnace),
            "inrustrialcraft_2:macerator" => Some(Self::Macerator),
            "inrustrialcraft_2:extractor" => Some(Self::Extractor),
            "inrustrialcraft_2:compressor" => Some(Self::Compressor),
            "inrustrialcraft_2:recycler" => Some(Self::Recycler),
            _ => None,
        }
    }

    pub const fn eu_per_tick(self) -> i32 {
        match self {
            Self::ElectricFurnace => 3,
            Self::Macerator | Self::Extractor | Self::Compressor => 2,
            Self::Recycler => 1,
        }
    }

    pub const fn length(self) -> i32 {
        match self {
            Self::ElectricFurnace => 130,
            Self::Macerator | Self::Extractor | Self::Compressor => 400,
            Self::Recycler => 45,
        }
    }

    pub const fn max_in(self) -> i32 {
        32
    }

    pub const fn start_sound(self) -> &'static str {
        match self {
            Self::ElectricFurnace => "Machines/Electro Furnace/ElectroFurnaceLoop.ogg",
            Self::Macerator => "Machines/MaceratorOp.ogg",
            Self::Extractor => "Machines/ExtractorOp.ogg",
            Self::Compressor => "Machines/CompressorOp.ogg",
            Self::Recycler => "Machines/RecyclerOp.ogg",
        }
    }

    pub const fn interrupt_sound(self) -> Option<&'static str> {
        match self {
            Self::ElectricFurnace => None,
            _ => Some("Machines/InterruptOne.ogg"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {

    Start,

    Interrupt,

    Finish,
}

pub const INPUT: usize = 0;
pub const POWER: usize = 1;
pub const OUTPUT: usize = 2;
pub const UPGRADES: Range<usize> = 3..7;
pub const SLOT_COUNT: usize = 7;

pub const fn side_slot(side: Direction) -> usize {
    match side {
        Direction::Up => INPUT,
        Direction::Down => POWER,
        Direction::North | Direction::South | Direction::East | Direction::West => OUTPUT,
    }
}
