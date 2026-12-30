use super::fields;
use mod_api::*;
use rekkit_hooks::{Game, eu_machine};

pub use eu_machine::{Charge, MACHINE, register};

pub const NUKE: &str = "inrustrialcraft_2:nuke";
const RADIATION: &str = "inrustrialcraft_2:radiation";

const RADIATION_TICKS: i64 = 25;

pub fn explode(game: &mut Game, center: [f64; 3], charge: &Charge) {
    let mut first = |game: &mut Game| {
        if charge.damage == NUKE {
            fallout(game, center);
        }
    };
    let mut caught =
        |game: &mut Game, pos: [i32; 3], id: &str| super::explosives::caught(game, pos, id);
    eu_machine::explode_with(game, center, charge, &mut first, &mut caught);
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
