use super::{neighbours, Body, BodyKind, World};
use crate::energy::{Buffer, Injected};
use serde::{Deserialize, Serialize};

const IRON_FENCE: &str = "inrustrialcraft_2:iron_fence";

const MAGNETIZED: i32 = 15;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Teleporter {
    pub target_set: bool,
    pub target: [i32; 3],

    pub active: bool,
}

impl Teleporter {

    pub fn set_target(&mut self, at: [i32; 3]) {
        self.target_set = true;
        self.target = at;
    }

    pub fn tick(&mut self, world: &mut dyn World, pos: [i32; 3]) -> bool {
        self.active = false;
        if !world.powered(pos) || !self.target_set {
            return false;
        }
        if world.teleporter(self.target).is_none() {
            self.target_set = false;
            return false;
        }
        self.active = true;
        let [x, y, z] = pos.map(f64::from);
        let bodies = world.bodies_in([x - 1.0, y, z - 1.0], [x + 2.0, y + 3.0, z + 2.0]);

        let centre = [x, y + 1.0, z];
        let closest = bodies
            .into_iter()
            .filter(|body| !body.has_rider)
            .min_by(|a, b| distance2(a.pos, centre).total_cmp(&distance2(b.pos, centre)));
        match closest {
            Some(user) => self.teleport(world, pos, &user),
            None => false,
        }
    }

    pub fn teleport(&self, world: &mut dyn World, pos: [i32; 3], user: &Body) -> bool {
        let [tx, ty, tz] = self.target;
        let [x, y, z] = pos;
        let distance =
            (f64::from(x - tx).powi(2) + f64::from(y - ty).powi(2) + f64::from(z - tz).powi(2))
                .sqrt();
        let weight = weight_of(&user.kind);
        if weight == 0 {
            return false;
        }

        let cost = (f64::from(weight) * (distance + 10.0).powf(0.7) * 5.0) as i32;
        if cost > available(&*world, pos) {
            return false;
        }
        consume(world, pos, cost);
        world.move_body(
            user.id,
            [
                f64::from(tx) + 0.5,
                f64::from(ty) + 1.5 + user.height_offset,
                f64::from(tz) + 0.5,
            ],
        );
        true
    }
}

fn distance2(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

pub fn weight_of(kind: &BodyKind) -> i32 {
    let fills = |fills: &[f64]| fills.iter().map(|fill| (100.0 * fill) as i32).sum::<i32>();
    match kind {
        BodyKind::Player { stack_fills } => 1000 + fills(stack_fills),
        BodyKind::Item { fill } => (100.0 * fill) as i32,
        BodyKind::Living {
            class_weight,
            stack_fills,
        } => class_weight + fills(stack_fills),
    }
}

fn sources(world: &dyn World, pos: [i32; 3]) -> Vec<([i32; 3], i32)> {
    neighbours(pos)
        .into_iter()
        .filter_map(|side| {
            world
                .energy_source(side, pos)
                .filter(|&stored| stored > 0)
                .map(|stored| (side, stored))
        })
        .collect()
}

fn available(world: &dyn World, pos: [i32; 3]) -> i32 {
    sources(world, pos).iter().map(|&(_, stored)| stored).sum()
}

fn consume(world: &mut dyn World, pos: [i32; 3], cost: i32) {
    let found = sources(&*world, pos);
    let mut left = cost;
    let mut count = found.len() as i32;
    for (side, stored) in found {
        if left <= 0 || count == 0 {
            break;
        }
        let share = ((left + count - 1) / count).min(stored);
        world.drain_source(side, pos, share);
        left -= share;
        count -= 1;
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Transmitter {
    pub target_set: bool,
    pub target: [i32; 3],
}

impl Transmitter {

    pub fn use_on(
        &mut self,
        world: &mut dyn World,
        at: [i32; 3],
        player: u64,
    ) -> Option<&'static str> {
        let mut here = world.teleporter(at)?;
        if self.target_set && world.teleporter(self.target).is_none() {
            self.target_set = false;
        }
        let message = if !self.target_set {
            self.target_set = true;
            self.target = at;
            "First pad stored. Now click the second one."
        } else if at == self.target {
            "That is the pad you stored. Pick another."
        } else if here.target_set && here.target == self.target {
            "These two pads already share a route."
        } else {
            here.set_target(self.target);
            world.set_teleporter(at, here);

            if let Some(mut far) = world.teleporter(self.target) {
                if !far.target_set {
                    far.set_target(at);
                    world.set_teleporter(self.target, far);
                }
            }
            "Route opened: you can beam between both pads."
        };
        world.chat(player, message);
        Some(message)
    }

    pub fn unlink(&mut self, world: &mut dyn World, player: u64) -> Option<&'static str> {
        if !self.target_set {
            return None;
        }
        self.target_set = false;
        let message = "Stored pad forgotten.";
        world.chat(player, message);
        Some(message)
    }
}

pub fn inject(energy: &mut i32, capacity: i32, max_in: i32, packet: i32) -> Injected {
    let mut buffer = Buffer {
        energy: *energy,
        capacity,
        max_in,
        over: max_in - 1,
    };
    let result = buffer.inject(packet);
    *energy = buffer.energy;
    result
}

pub const TESLA_CAPACITY: i32 = 10_000;
pub const TESLA_MAX_INPUT: i32 = 128;

const SHOCK_COST: i32 = 400;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tesla {
    pub ticker: i32,
}

impl Tesla {

    pub fn tick(&mut self, world: &mut dyn World, pos: [i32; 3], energy: &mut i32) -> bool {
        if !world.powered(pos) || *energy < SHOCK_COST {
            return false;
        }
        let damage = *energy / SHOCK_COST;
        *energy -= 1;
        let count = self.ticker;
        self.ticker += 1;
        if count % 32 == 0 && shock(world, pos, damage) {
            *energy = 0;
            return true;
        }
        false
    }

    pub fn is_working(world: &dyn World, pos: [i32; 3], energy: i32) -> bool {
        world.powered(pos) && energy >= SHOCK_COST
    }
}

fn shock(world: &mut dyn World, pos: [i32; 3], damage: i32) -> bool {
    let [x, y, z] = pos.map(f64::from);
    let bodies = world.bodies_in([x - 4.0, y - 4.0, z - 4.0], [x + 5.0, y + 5.0, z + 5.0]);
    let mut hit = false;
    for body in bodies {
        if matches!(body.kind, BodyKind::Item { .. }) || body.hazmat {
            continue;
        }
        hit = true;
        world.damage(body.id, damage);
    }
    hit
}

pub const MAGNET_CAPACITY: i32 = 100;
pub const MAGNET_MAX_INPUT: i32 = 32;

const IDLE_TICKS: i32 = 10;
const MAGNET_REACH: i32 = 20;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Magnetizer {
    pub ticker: i32,
}

impl Magnetizer {

    pub fn tick(&mut self, world: &mut dyn World, pos: [i32; 3], energy: &mut i32) {
        let due = self.ticker <= 0;
        self.ticker -= 1;
        if !due {
            return;
        }
        let mut change = false;
        let [x, y0, z] = pos;
        let mut y = y0 - 1;
        while y > 0
            && y >= y0 - MAGNET_REACH
            && *energy > 0
            && world.block_id([x, y, z]) == IRON_FENCE
        {
            change |= magnetize(world, [x, y, z], energy);
            y -= 1;
        }
        let mut y = y0 + 1;
        while y < world.max_y()
            && y <= y0 + MAGNET_REACH
            && *energy > 0
            && world.block_id([x, y, z]) == IRON_FENCE
        {
            change |= magnetize(world, [x, y, z], energy);
            y += 1;
        }
        if !change {
            self.ticker = IDLE_TICKS;
        }
    }
}

fn magnetize(world: &mut dyn World, at: [i32; 3], energy: &mut i32) -> bool {
    let state = world.state(at);
    let need = MAGNETIZED - state;
    if need <= 0 {
        return false;
    }
    if need > *energy {
        *energy = need;
    }
    world.set_block(at, IRON_FENCE, state + need);
    *energy -= need;
    true
}
