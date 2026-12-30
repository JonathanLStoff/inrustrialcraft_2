use super::{kit, scaffold};
use ic2::gear::worn::{self, Airborne, Flight, Jet, Jump, Speed, Stride};
use mod_api::*;
use std::sync::Mutex;

pub const ELECTRIC_JETPACK: &str = "inrustrialcraft_2:electric_jetpack";
pub const JETPACK: &str = "inrustrialcraft_2:jetpack";
const LEGGINGS: &str = "inrustrialcraft_2:quantumsuit_leggings";
const BOOTS: &str = "inrustrialcraft_2:quantumsuit_boots";

const JETPACK_FUEL: i32 = 18_000;

#[derive(Default)]
pub struct Moves {
    jump: Jump,
    speed: Speed,
    jet: Jet,
}

pub struct Input {
    pub on_ground: bool,
    pub in_water: bool,
    pub sprinting: bool,
    pub sneaking: bool,
    pub jump: bool,
    pub forward: bool,
    pub y: f64,
    pub motion: [f64; 3],
    pub view: [f64; 3],
}

#[derive(Default)]
pub struct Costs {
    pub chest: i32,
    pub legs: i32,
    pub feet: i32,
    pub flew: bool,
    pub message: Option<&'static str>,
}

pub fn fuel_of(item: &ItemStack, electric: bool) -> i32 {
    if electric {
        kit::charge_of(item)
    } else {
        (JETPACK_FUEL - item.damage() as i32 - 1).max(0)
    }
}

fn push(input: &mut Input, amount: f64) {
    let [x, _, z] = input.view;
    let across = x.hypot(z);
    if across > 0.0 {
        input.motion[0] += x / across * amount;
        input.motion[2] += z / across * amount;
    }
}

pub fn step(
    moves: &mut Moves,
    input: &mut Input,
    worn: impl Fn(EquipmentSlot) -> Option<(String, ItemStack)>,
) -> Costs {
    let mut costs = Costs::default();
    let jetpack =
        worn(EquipmentSlot::Chest).filter(|(id, _)| id == JETPACK || id == ELECTRIC_JETPACK);
    if let Some((id, pack)) = jetpack {
        let electric = id == ELECTRIC_JETPACK;
        costs.message = worn::jet_toggle(&mut moves.jet, input.jump, input.sneaking);
        let flight = Flight {
            electric,
            charge: fuel_of(&pack, electric),
            hover: moves.jet.hover,
            forward: input.forward,
            jump: input.jump,
            y: input.y,
            motion_y: input.motion[1],
        };
        let fires = worn::jet_fires(&moves.jet, input.jump, input.motion[1]);
        if let Some(thrust) = fires.then(|| worn::thrust(&flight)).flatten() {
            costs.chest = thrust.fuel;
            costs.flew = true;

            input.motion[1] = match thrust.cap_y {
                Some(_) => thrust.motion_y.min(0.0),
                None => thrust.motion_y,
            };
            push(input, thrust.push);
        }
    }
    if let Some((_, legs)) = worn(EquipmentSlot::Legs).filter(|(id, _)| id == LEGGINGS) {
        let stride = Stride {
            on_ground: input.on_ground,
            swimming: input.in_water,
            horizontal: input.motion[0].hypot(input.motion[2]),
            sprinting: input.sprinting,
            boost_key: false,
            sprint_trigger: true,
            jump: input.jump,
        };
        let tick = worn::quantum_stride(&mut moves.speed, kit::charge_of(&legs), &stride);
        costs.legs = tick.eu;
        input.motion[1] += tick.lift;
        push(input, tick.push);
    }
    if let Some((_, boots)) = worn(EquipmentSlot::Feet).filter(|(id, _)| id == BOOTS) {
        let air = Airborne {
            on_ground: input.on_ground,
            motion_y: input.motion[1],
            in_water: input.in_water,
            jump: input.jump,
            boost: input.sprinting,
        };
        let leap = worn::quantum_leap(&mut moves.jump, kit::charge_of(&boots), &air);
        costs.feet = leap.eu;
        input.motion[0] *= leap.horizontal;
        input.motion[2] *= leap.horizontal;
        input.motion[1] += leap.lift;
    }
    costs
}

const FORWARD_KEY: i32 = 1;
const JUMP_KEY: i32 = 16;

static KEYS: Mutex<Vec<(u128, i32)>> = Mutex::new(Vec::new());

pub fn pressed(player: u128, flags: i32) {
    let Ok(mut keys) = KEYS.lock() else {
        return;
    };
    keys.retain(|(id, _)| *id != player);
    keys.push((player, flags));
}

pub fn keys_of(player: u128) -> Option<i32> {
    let keys = KEYS.lock().ok()?;
    keys.iter()
        .find(|(id, _)| *id == player)
        .map(|&(_, flags)| flags)
}

pub fn input(
    host: &dyn Host,
    living: LivingRef,
    motion: [f64; 3],
    keys: Option<i32>,
) -> Option<Input> {
    let entity = living.entity();
    Some(Input {
        on_ground: entity.on_ground(host).unwrap_or(false),
        in_water: entity.is_in_water(host).unwrap_or(false),
        sprinting: entity.is_sprinting(host).unwrap_or(false),
        sneaking: entity.is_shift_key_down(host).unwrap_or(false),
        jump: living.is_jumping(host).unwrap_or(false)
            || keys.is_some_and(|keys| keys & JUMP_KEY != 0),
        forward: keys.map_or_else(scaffold::forward_held, |keys| keys & FORWARD_KEY != 0),
        y: entity.position(host)?[1],
        motion,
        view: entity.view_vector(host)?,
    })
}

static OWN: Mutex<Option<Moves>> = Mutex::new(None);

pub fn client(host: &mut dyn ClientHost, player: PlayerRef) {
    if host.local_player() != Some(player) {
        return;
    }
    let entity = player.entity();
    let (Some(living), Some(motion)) = (host.living(entity), entity.velocity(&*host)) else {
        return;
    };
    let Some(mut input) = input(&*host, living, motion, None) else {
        return;
    };

    input.on_ground = host.local_is_on_ground();
    let Ok(mut own) = OWN.lock() else {
        return;
    };
    let costs = step(own.get_or_insert_default(), &mut input, |slot| {
        let item = host.local_equipment(slot)?;
        Some((item.item().id(&*host).to_string(), item))
    });
    drop(own);
    kit::carried(host, costs.flew, "tools.jetpack.jetpack_loop");
    if input.motion != motion {
        host.set_local_player_velocity(input.motion);
    }
}
