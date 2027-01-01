use crate::energy::electric_item;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Potion {
    Poison,
    Wither,
    Radiation,
    Blindness,
    NightVision,
    FireResistance,
    Other,
}

const QUANTUM_EU: i32 = 1_000;

const JETPACK_FUEL_MAX: i32 = 18_000;

const ELECTRIC_JETPACK: &str = "inrustrialcraft_2:electric_jetpack";

const ELECTRIC_MAX_HEIGHT: f64 = 200.0;

const WORLD_MAX_HEIGHT: f64 = 256.0;

pub fn quantum_air(charge: i32, breath: i32) -> Option<i32> {
    (charge >= QUANTUM_EU && breath < 100).then_some(200)
}

pub fn quantum_eat(charge: i32, food_needs: bool, has_can: bool) -> bool {
    charge >= QUANTUM_EU && food_needs && has_can
}

pub fn starving(level: i32, refilled: bool) -> bool {
    level <= 0 && !refilled
}

pub fn potion_cost(potion: Potion, amplifier: i32) -> i32 {
    let base = match potion {
        Potion::Poison | Potion::Radiation => 10_000,
        Potion::Wither => 25_000,
        _ => 0,
    };
    base * (amplifier + 1)
}

pub fn cure(charge: i32, effects: &[(Potion, i32)]) -> (i32, Vec<usize>) {
    let mut left = charge;
    let mut removed = Vec::new();
    for (i, &(potion, amplifier)) in effects.iter().enumerate() {
        let cost = potion_cost(potion, amplifier);
        if cost > 0 && left >= cost {
            left -= cost;
            removed.push(i);
        }
    }
    (charge - left, removed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HazmatTick {
    pub effect: Option<(Potion, i32, i32)>,
    pub breath_added: i32,
    pub use_cell: bool,
}

pub fn hazmat_helmet_tick(in_lava: bool, breath: i32, has_cell: bool) -> HazmatTick {
    let use_cell = breath <= 100 && has_cell;
    HazmatTick {
        effect: in_lava.then_some((Potion::FireResistance, 20, 0)),
        breath_added: if use_cell { 150 } else { 0 },
        use_cell,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stride {
    pub on_ground: bool,

    pub swimming: bool,

    pub horizontal: f64,
    pub sprinting: bool,
    pub boost_key: bool,

    pub sprint_trigger: bool,
    pub jump: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StrideTick {

    pub eu: i32,

    pub push: f64,

    pub lift: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Speed {
    pub ticks: u32,
}

pub fn quantum_stride(speed: &mut Speed, charge: i32, s: &Stride) -> StrideTick {
    let trigger = if s.sprint_trigger {
        s.sprinting
    } else {
        s.boost_key
    };
    let moving = (s.on_ground && s.horizontal > 0.1) || s.swimming;
    if charge < QUANTUM_EU || !moving || !trigger {
        return StrideTick::default();
    }
    speed.ticks += 1;
    let eu = if speed.ticks >= 10 {
        speed.ticks = 0;
        QUANTUM_EU
    } else {
        0
    };
    let (push, lift) = match (s.swimming, s.jump) {
        (true, true) => (0.1, 0.1),
        (true, false) => (0.1, 0.0),
        (false, _) => (0.22, 0.0),
    };
    StrideTick { eu, push, lift }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Jump {
    #[serde(default = "full_charge")]
    pub charge: f64,
}

fn full_charge() -> f64 {
    1.0
}

impl Default for Jump {
    fn default() -> Self {
        Jump { charge: 1.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Airborne {
    pub on_ground: bool,
    pub motion_y: f64,
    pub in_water: bool,
    pub jump: bool,
    pub boost: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leap {

    pub eu: i32,

    pub lift: f64,

    pub horizontal: f64,
}

pub fn quantum_leap(state: &mut Jump, charge: i32, a: &Airborne) -> Leap {
    let mut out = Leap {
        eu: 0,
        lift: 0.0,
        horizontal: 1.0,
    };
    if a.on_ground && state.charge < 1.0 && charge >= QUANTUM_EU {
        state.charge = 1.0;
        out.eu = QUANTUM_EU;
    }
    if a.motion_y >= 0.0 && !a.in_water && a.jump && a.boost && state.charge > 0.0 {
        if state.charge == 1.0 {
            out.horizontal = 3.5;
        }
        out.lift = state.charge * 0.3;
        state.charge *= 0.75;
    } else if a.motion_y >= 0.0 && !a.in_water && !(a.jump && a.boost) && state.charge < 1.0 {

        state.charge = 0.0;
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Jet {
    pub hover: bool,
    pub toggle_timer: u32,
}

pub fn jet_toggle(jet: &mut Jet, jump: bool, mode_key: bool) -> Option<&'static str> {
    jet.toggle_timer = jet.toggle_timer.saturating_sub(1);
    if !(jump && mode_key && jet.toggle_timer == 0) {
        return None;
    }
    jet.hover = !jet.hover;
    jet.toggle_timer = 10;
    Some(if jet.hover {
        "Jetpack: holding height"
    } else {
        "Jetpack: free flight"
    })
}

pub fn jet_fires(jet: &Jet, jump: bool, motion_y: f64) -> bool {
    jump || (jet.hover && motion_y < -0.35)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    pub electric: bool,

    pub charge: i32,
    pub hover: bool,
    pub forward: bool,
    pub jump: bool,
    pub y: f64,
    pub motion_y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thrust {

    pub fuel: i32,

    pub push: f64,

    pub motion_y: f64,

    pub cap_y: Option<f64>,
}

fn fuel_capacity(electric: bool) -> i32 {
    if electric {
        electric_item::spec(ELECTRIC_JETPACK).map_or(0, |s| s.max_charge)
    } else {
        JETPACK_FUEL_MAX
    }
}

pub fn thrust(f: &Flight) -> Option<Thrust> {
    if f.charge <= 0 {
        return None;
    }
    let (base, fade) = if f.electric { (0.7, 0.05) } else { (1.0, 0.2) };
    let low = f64::from(fuel_capacity(f.electric)) * fade;
    let mut power: f64 = base;
    if f64::from(f.charge) < low {
        power *= f64::from(f.charge) / low;
    }
    let ceiling = if f.electric {
        ELECTRIC_MAX_HEIGHT
    } else {
        WORLD_MAX_HEIGHT
    };
    if f.y > ceiling - 25.0 {
        power *= ((ceiling - f.y) / 25.0).clamp(0.0, 1.0);
    }
    let cap_y = (f.y > ceiling).then_some(ceiling);
    let push = if f.forward {
        let retruster = (if f.hover { 0.5 } else { 0.15 }) + if f.electric { 0.15 } else { 0.0 };
        0.4 * power * retruster * 2.0
    } else {
        0.0
    };
    let mut motion_y = (f.motion_y + power * 0.2).min(0.6);
    if f.hover {
        let cap = if f.electric && f.jump { 0.1 } else { -0.1 };
        motion_y = motion_y.min(cap).max(f.motion_y);
    }
    let fuel = match (f.electric, f.hover) {
        (false, false) => 9,
        (false, true) => 6,
        (true, false) => 7,
        (true, true) => 4,
    };
    Some(Thrust {
        fuel,
        push,
        motion_y,
        cap_y,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sight {
    pub eu: i32,
    pub add: Option<(Potion, i32)>,
    pub remove: Option<Potion>,
}

pub fn nightvision(charge: i32, sees_sky: bool, sky_light: i32) -> Option<Sight> {
    if charge < 1 {
        return None;
    }
    let none = Sight {
        eu: 1,
        add: None,
        remove: None,
    };
    Some(if !sees_sky {
        Sight {
            add: Some((Potion::NightVision, 250)),
            remove: Some(Potion::Blindness),
            ..none
        }
    } else if sky_light > 12 {
        Sight {
            add: Some((Potion::Blindness, 100 + (sky_light - 13) * 50)),
            remove: Some(Potion::NightVision),
            ..none
        }
    } else {
        none
    })
}

pub fn solar_eu(chest_electric: bool, sun_visible: bool) -> i32 {
    i32::from(chest_electric && sun_visible)
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Walk {
    pub origin: Option<(f64, f64)>,
}

pub fn static_walk(
    walk: &mut Walk,
    x: f64,
    z: f64,
    not_walking: bool,
    chest_electric: bool,
) -> i32 {
    if !chest_electric {
        return 0;
    }
    let origin = match walk.origin {
        Some(origin) if !not_walking => origin,
        _ => {
            walk.origin = Some((x, z));
            return 0;
        }
    };
    let distance = (x - origin.0).hypot(z - origin.1);
    if distance < 5.0 {
        return 0;
    }
    walk.origin = Some((x, z));
    ((distance as i32) / 5).min(3)
}
