use super::fields;
use mod_api::*;
use rekkit_core::eu::detonation::{Cell, Point};
use rekkit_hooks::Game;
use rekkit_hooks::detonation::{self, Ordnance, Responder};

pub use detonation::{center_of, register_burst};

pub const NUKE: &str = "inrustrialcraft_2:nuke";
const RADIATION: &str = "inrustrialcraft_2:radiation";

const RADIATION_TICKS: i64 = 25;

pub const INDUSTRIAL_TNT_BLAST: Ordnance = Ordnance {
    strength: 5.5,
    salvage_rate: 0.9,
    ..Ordnance::OVERLOAD
};

pub const NUKE_BLAST: Ordnance = Ordnance {
    strength: 35.0,
    salvage_rate: 0.05,
    damage_type: NUKE,
};

pub fn laser_burst(strength: f32) -> Ordnance {
    Ordnance {
        strength,
        salvage_rate: 0.85,
        ..Ordnance::OVERLOAD
    }
}

pub fn meltdown(strength: f32) -> Ordnance {
    Ordnance {
        strength,
        salvage_rate: 0.01,
        damage_type: NUKE,
    }
}

fn overload_of(machine: &str) -> Ordnance {
    let (strength, salvage_rate) = match machine {
        "inrustrialcraft_2:luminator" => (0.5, 0.85),
        "inrustrialcraft_2:mass_fabricator" => (15.0, 0.01),
        _ => return Ordnance::OVERLOAD,
    };
    Ordnance {
        strength,
        salvage_rate,
        ..Ordnance::OVERLOAD
    }
}

struct ChainReaction {
    fallout_at: Option<Point>,
}

impl ChainReaction {
    fn from(epicenter: Point, ordnance: &Ordnance) -> Self {
        Self {
            fallout_at: (ordnance.damage_type == NUKE).then_some(epicenter),
        }
    }
}

impl Responder for ChainReaction {
    fn before_impact(&mut self, game: &mut Game) {
        if let Some(epicenter) = self.fallout_at {
            fallout(game, epicenter);
        }
    }

    fn claims(&mut self, game: &mut Game, cell: Cell, block: &str) -> bool {
        super::explosives::caught(game, cell, block)
    }
}

pub fn detonate(game: &mut Game, epicenter: Point, ordnance: &Ordnance) {
    let mut reaction = ChainReaction::from(epicenter, ordnance);
    detonation::detonate(game, epicenter, ordnance, &mut reaction);
}

pub fn overload(game: &mut Game, cell: Cell) {
    let ordnance = overload_of(&game.native_block(cell));
    let mut reaction = ChainReaction::from(center_of(cell), &ordnance);
    detonation::overload_as(game, cell, &ordnance, &mut reaction);
}

fn fallout(game: &mut Game, center: [f64; 3]) {
    let box_of = |by: f64| center.map(|c| c + by);
    let near = game
        .level
        .entities_in(game.host, box_of(-100.0), box_of(100.0));
    for entity in near.unwrap_or_default() {
        let (Some(living), Some(at)) = (game.host.living(entity), entity.position(game.host))
        else {
            continue;
        };
        if fields::in_hazmat(game, living) {
            continue;
        }
        let far = (0..3)
            .map(|i| (at[i] - center[i]).powi(2))
            .sum::<f64>()
            .sqrt();
        for (effect, ticks) in [
            ("minecraft:hunger", 120.0 * (100.0 - far)),
            (RADIATION, 80.0 * (30.0 - far)),
        ] {
            if ticks < 1.0 {
                continue;
            }
            if let Some(key) = game.host.effect_key(effect) {
                let effect = ActiveEffect::new(key, ticks as i32, 0, false, true, true);
                living.add_effect(game.host, &effect);
            }
        }
    }
}

pub fn irradiate(host: &mut dyn ServerHost, id: u32) {
    let Some(game) = Game::new(host) else {
        return;
    };
    if (game.game_time() + i64::from(id)) % RADIATION_TICKS != 0 {
        return;
    }
    let host = game.host;
    let Some(entity) = host.entity(id) else {
        return;
    };
    let (Some(living), Some(key)) = (host.living(entity), host.effect_key(RADIATION)) else {
        return;
    };
    let effects = living.effects(&*host).unwrap_or_default();
    if let Some(effect) = effects.iter().find(|effect| effect.id == key) {
        entity.hurt(host, RADIATION, (effect.amplifier + 1) as f32, None, None);
    }
}
