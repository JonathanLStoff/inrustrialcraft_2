const CHAINSAW_HIT: i32 = 9;

pub const INSULATE_DAMAGE: i32 = 1;

pub const CUT_DAMAGE: i32 = 3;

pub const CUTTER_MAX_DAMAGE: i32 = 512;

const BRONZE_DURABILITY: i32 = 350;

const TREETAP_DURABILITY: i32 = 16;

const BRONZE_SPEED: f32 = 5.0;

const BRONZE_SWORD_DAMAGE: i32 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Digs {
    Pickaxe,
    Axe,
    Shovel,
    Hoe,

    Listed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    MiningDrill,
    DiamondDrill,
    Chainsaw,
    ElectricHoe,
    ElectricTreetap,
    Treetap,
    InsulationCutter,
    BronzePickaxe,
    BronzeAxe,
    BronzeShovel,
    BronzeSword,
    BronzeHoe,
}

impl Tool {

    pub fn from_id(item_id: &str) -> Option<Tool> {
        let name = item_id.strip_prefix("inrustrialcraft_2:")?;
        Some(match name {
            "mining_drill" => Tool::MiningDrill,
            "diamond_drill" => Tool::DiamondDrill,
            "chainsaw" => Tool::Chainsaw,
            "electric_hoe" => Tool::ElectricHoe,
            "electric_treetap" => Tool::ElectricTreetap,
            "treetap" => Tool::Treetap,
            "insulation_cutter" => Tool::InsulationCutter,
            "bronze_pickaxe" => Tool::BronzePickaxe,
            "bronze_axe" => Tool::BronzeAxe,
            "bronze_shovel" => Tool::BronzeShovel,
            "bronze_sword" => Tool::BronzeSword,
            "bronze_hoe" => Tool::BronzeHoe,
            _ => return None,
        })
    }

    pub fn cost(self) -> i32 {
        match self {
            Tool::MiningDrill | Tool::ElectricHoe | Tool::ElectricTreetap => 50,
            Tool::DiamondDrill => 80,
            Tool::Chainsaw => 100,
            _ => 0,
        }
    }

    pub fn digs(self) -> Option<Digs> {
        match self {
            Tool::MiningDrill | Tool::DiamondDrill | Tool::Chainsaw | Tool::ElectricHoe => {
                Some(Digs::Listed)
            }
            Tool::BronzePickaxe => Some(Digs::Pickaxe),
            Tool::BronzeAxe => Some(Digs::Axe),
            Tool::BronzeShovel => Some(Digs::Shovel),
            Tool::BronzeHoe => Some(Digs::Hoe),
            _ => None,
        }
    }

    pub fn efficiency(self) -> Option<f32> {
        match self {
            Tool::MiningDrill => Some(8.0),
            Tool::DiamondDrill => Some(16.0),
            Tool::Chainsaw => Some(12.0),
            Tool::ElectricHoe => Some(16.0),
            Tool::BronzePickaxe | Tool::BronzeAxe | Tool::BronzeShovel => Some(BRONZE_SPEED),
            _ => None,
        }
    }

    pub fn dig_speed(self, powered: bool, effective: bool) -> f32 {
        match self.efficiency() {
            Some(speed) if powered && effective => speed,
            _ => 1.0,
        }
    }

    pub fn break_cost(self, hardness: f32) -> i32 {
        if hardness == 0.0 {
            0
        } else {
            self.cost()
        }
    }

    pub fn hit_damage(self, paid: bool) -> Option<i32> {
        match self {
            Tool::Chainsaw => Some(if paid { CHAINSAW_HIT } else { 0 }),
            Tool::BronzeSword => Some(BRONZE_SWORD_DAMAGE),
            _ => None,
        }
    }

    pub fn durability(self) -> Option<i32> {
        match self {
            Tool::Treetap => Some(TREETAP_DURABILITY),
            Tool::InsulationCutter => Some(CUTTER_MAX_DAMAGE),
            Tool::BronzePickaxe
            | Tool::BronzeAxe
            | Tool::BronzeShovel
            | Tool::BronzeSword
            | Tool::BronzeHoe => Some(BRONZE_DURABILITY),
            _ => None,
        }
    }

    pub fn use_sound(self) -> Option<&'static str> {
        match self {
            Tool::Treetap | Tool::ElectricTreetap => Some("Tools/Treetap.ogg"),
            Tool::InsulationCutter => Some("Tools/InsulationCutters.ogg"),
            _ => None,
        }
    }
}

pub fn drill_sound_due(calls: u32) -> bool {
    calls.is_multiple_of(4)
}

pub fn chainsaw_use_sound(rng: &mut dyn FnMut(u32) -> u32) -> &'static str {
    if rng(2) == 0 {
        "Tools/Chainsaw/ChainsawUseOne.ogg"
    } else {
        "Tools/Chainsaw/ChainsawUseTwo.ogg"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tap {

    pub meta: Option<u8>,

    pub ejected: u32,

    pub listed: u32,

    pub hit: bool,
}

pub fn damage_cutter(damage: i32, stack: i32, amount: i32) -> (i32, i32) {
    let next = damage + amount;
    if next > CUTTER_MAX_DAMAGE {
        (0, (stack - 1).max(0))
    } else {
        (next, stack)
    }
}
