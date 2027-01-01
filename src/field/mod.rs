pub mod miner;
pub mod teleporter;
pub mod terraformer;

use crate::Stack;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liquid {
    Water,
    Lava,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fluid {
    pub kind: Liquid,
    pub source: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub id: u64,
    pub pos: [f64; 3],
    pub kind: BodyKind,

    pub has_rider: bool,

    pub hazmat: bool,

    pub height_offset: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BodyKind {
    Player {
        stack_fills: Vec<f64>,
    },

    Item {
        fill: f64,
    },

    Living {
        class_weight: i32,
        stack_fills: Vec<f64>,
    },
}

pub trait World {
    fn block_id(&self, pos: [i32; 3]) -> String;

    fn state(&self, pos: [i32; 3]) -> i32;
    fn set_block(&mut self, pos: [i32; 3], id: &str, state: i32);

    fn hardness(&self, pos: [i32; 3]) -> f32;

    fn can_drill(&self, pos: [i32; 3], drill: &str) -> bool;

    fn is_valuable(&self, pos: [i32; 3]) -> bool;

    fn drops(&self, pos: [i32; 3], fortune: i32) -> Vec<Stack>;

    fn fortune(&self, drill: &Stack) -> i32;

    fn liquid(&self, pos: [i32; 3]) -> Option<Fluid>;

    fn is_solid(&self, pos: [i32; 3]) -> bool;

    fn can_place(&self, pos: [i32; 3], id: &str) -> bool;

    fn placeable_block(&self, item_id: &str) -> Option<String>;

    fn min_y(&self) -> i32;

    fn max_y(&self) -> i32;

    fn powered(&self, pos: [i32; 3]) -> bool;

    fn random(&mut self, n: u32) -> u32;

    fn drop_items(&mut self, pos: [i32; 3], items: Vec<Stack>);

    fn bodies_in(&self, min: [f64; 3], max: [f64; 3]) -> Vec<Body>;

    fn damage(&mut self, id: u64, amount: i32);

    fn move_body(&mut self, id: u64, to: [f64; 3]);

    fn chat(&mut self, id: u64, text: &str);

    fn teleporter(&self, pos: [i32; 3]) -> Option<teleporter::Teleporter>;
    fn set_teleporter(&mut self, pos: [i32; 3], teleporter: teleporter::Teleporter);

    fn pump(&self, pos: [i32; 3]) -> Option<miner::Pump>;
    fn set_pump(&mut self, pos: [i32; 3], pump: miner::Pump);

    fn energy_source(&self, pos: [i32; 3], teleporter: [i32; 3]) -> Option<i32>;
    fn drain_source(&mut self, pos: [i32; 3], teleporter: [i32; 3], amount: i32);

    fn geo_takes_lava(&mut self, pos: [i32; 3], amount: i32) -> Option<i32>;

    fn chest_has_bucket(&self, pos: [i32; 3]) -> bool;

    fn chest_fill_bucket(&mut self, pos: [i32; 3], filled: &str) -> bool;

    fn grow_sapling(&mut self, pos: [i32; 3]);

    fn grow_mushroom(&mut self, pos: [i32; 3]) -> bool;

    fn set_biome(&mut self, x: i32, z: i32, biome: &str);

    fn start_rain(&mut self);
}

pub fn neighbours(pos: [i32; 3]) -> [[i32; 3]; 6] {
    let [x, y, z] = pos;
    [
        [x, y + 1, z],
        [x, y - 1, z],
        [x + 1, y, z],
        [x - 1, y, z],
        [x, y, z + 1],
        [x, y, z - 1],
    ]
}
