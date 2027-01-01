use super::{cables, items, net, wrench};
use ic2::Direction;
use ic2::energy::cable::Kind;
use mod_api::*;
use rekkit_hooks::{Game, bridge, eu};
use std::collections::HashMap;

const READER: &str = "inrustrialcraft_2:eu_reader";

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(READER);
    r.item_part(item, Reader);

    let mut ids: Vec<String> =
        Vec::from(Kind::ALL.map(|kind| format!("inrustrialcraft_2:{}", kind.name())));
    ids.push(cables::FOAMED.to_string());
    ids.extend(
        wrench::BLOCKS
            .iter()
            .map(|(name, _)| format!("inrustrialcraft_2:{name}")),
    );
    for id in ids {
        let block = r.block_key(&id);
        r.block_part(block, MeterFirst);
    }
}

struct Reader;

struct MeterFirst;

struct Last {
    pos: [i32; 3],
    time: i64,
    totals: net::Totals,
}

fn read(stack: &ItemStack) -> Option<Last> {
    let data = bridge::custom_data(stack);
    let num = |key: &str| data.get(key)?.parse::<i64>().ok();
    Some(Last {
        pos: [num("x")? as i32, num("y")? as i32, num("z")? as i32],
        time: num("time")?,
        totals: net::Totals {
            emitted: num("emitted")?,
            sunken: num("sunken")?,
        },
    })
}

fn store(stack: &mut ItemStack, pos: [i32; 3], time: i64, totals: net::Totals) {
    let entries = HashMap::from([
        ("x".to_string(), pos[0].to_string()),
        ("y".to_string(), pos[1].to_string()),
        ("z".to_string(), pos[2].to_string()),
        ("time".to_string(), time.to_string()),
        ("emitted".to_string(), totals.emitted.to_string()),
        ("sunken".to_string(), totals.sunken.to_string()),
    ]);
    bridge::set_custom_data(stack, &entries, None);
}

fn shown(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn measure(game: &mut Game, stack: &ItemStack, pos: [i32; 3]) -> bool {
    let energy = cables::cable_at(game, pos).is_some()
        || Direction::ALL
            .into_iter()
            .any(|side| eu::tile(game, pos, side).is_some());
    if !energy {
        return false;
    }
    let now = game.game_time();
    let totals = net::watch(game, pos);
    let message = match read(stack) {
        Some(last) if last.pos == pos && now - last.time <= net::WATCH => {
            let ticks = (now - last.time).max(1);
            let period = ticks as f64;
            let sunken = (totals.sunken - last.totals.sunken) as f64 / period;
            let emitted = (totals.emitted - last.totals.emitted) as f64 / period;
            format!(
                "EU per tick here: +{} taken, -{} given, {} net ({ticks}-tick mean)",
                shown(sunken),
                shown(emitted),
                shown(sunken - emitted)
            )
        }
        _ => "Meter reset. Click again for a reading.".to_string(),
    };
    game.native_chat(&message);
    items::change_held(game, |item| store(item, pos, now, totals));
    true
}

#[mod_api::horizon_part]
impl ItemPart for Reader {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        measure(&mut game, event.stack, event.pos).then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockPart for MeterFirst {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let game = Game::new(host)?;
        if game.item_id(held.item()) != READER {
            return None;
        }
        let mut game = game.with_player(event.click.player, Some(held));
        measure(&mut game, held, event.click.pos).then_some(InteractionResult::Success)
    }
}
