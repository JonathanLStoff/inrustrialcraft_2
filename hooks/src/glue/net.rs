use super::cables;
use ic2::Direction;
use ic2::energy::cable::Kind;
use ic2::energy::net::{self, Path, Pos, Sinks, Tile, World};
use mod_api::DimensionKey;
use rekkit_hooks::{Game, eu};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const LOOK_EVERY: i64 = 20;

struct Known {
    at: i64,

    changes: u64,
    packet: i32,
    sides: Vec<Direction>,
    paths: Vec<Path>,
}

#[derive(Default)]
struct Net {

    changes: u64,
    known: HashMap<(DimensionKey, Pos), Known>,

    conducted: HashMap<(DimensionKey, Pos), i64>,

    watched: HashMap<(DimensionKey, Pos), i64>,

    totals: HashMap<(DimensionKey, Pos), Totals>,
}

static NET: LazyLock<Mutex<Net>> = LazyLock::new(Mutex::default);

fn with<R>(f: impl FnOnce(&mut Net) -> R) -> R {
    f(&mut NET.lock().unwrap_or_else(|broken| broken.into_inner()))
}

pub fn changed() {
    with(|net| net.changes += 1);
}

pub fn stopped() {
    with(|net| *net = Net::default());
}

pub const WATCH: i64 = 1200;

#[derive(Clone, Copy, Default)]
pub struct Totals {
    pub emitted: i64,
    pub sunken: i64,
}

pub fn watch(game: &Game, pos: Pos) -> Totals {
    let key = (game.level.dimension(), pos);
    let until = game.game_time() + WATCH;
    with(|net| {
        net.watched.insert(key, until);
        net.totals.get(&key).copied().unwrap_or_default()
    })
}

fn count(now: i64, key: (DimensionKey, Pos), add: impl FnOnce(&mut Totals)) {
    with(|net| {
        if net.watched.get(&key).is_some_and(|&until| now <= until) {
            add(net.totals.entry(key).or_default());
        }
    });
}

pub fn conducted(game: &Game, pos: Pos) -> i64 {
    let key = (game.level.dimension(), pos);
    with(|net| net.conducted.get(&key).copied().unwrap_or(0))
}

struct Seen<'a, 'b>(&'a mut Game<'b>);

impl World for Seen<'_, '_> {
    fn tile(&mut self, pos: Pos, side: Direction) -> Tile {
        let game = &mut *self.0;
        if !game.is_loaded(pos) {
            return Tile::Other;
        }
        if let Some(cable) = cables::cable_at(game, pos) {
            return cable.map_or(Tile::Other, Tile::Cable);
        }
        match eu::tile(game, pos, side) {
            Some(tile) if tile.takes(game.host) => Tile::Sink,
            _ => Tile::Other,
        }
    }
}

struct Ends<'a, 'b> {
    game: &'a mut Game<'b>,

    from: Pos,
}

impl Sinks for Ends<'_, '_> {
    fn demand(&mut self, path: &Path) -> i32 {
        if path.sink == self.from {
            return 0;
        }
        let tile = eu::tile(self.game, path.sink, path.side);
        tile.map_or(0, |tile| tile.demand(self.game.host))
    }

    fn inject(&mut self, path: &Path, packet: i32) -> i32 {
        let tile = eu::tile(self.game, path.sink, path.side);
        let left = tile.map_or(packet, |tile| tile.inject(self.game.host, packet));
        let key = (self.game.level.dimension(), path.sink);
        let taken = i64::from(packet - left);
        count(self.game.game_time(), key, |totals| totals.sunken += taken);
        left
    }
}

pub fn emit(game: &mut Game, from: Pos, sides: &[Direction], packet: i32) -> i32 {
    let now = game.game_time();
    let key = (game.level.dimension(), from);
    let known = with(|net| {
        let changes = net.changes;
        net.known.remove(&key).filter(|known| {
            known.changes == changes
                && known.packet == packet
                && known.sides == sides
                && (0..LOOK_EVERY).contains(&(now - known.at))
        })
    });
    let known = known.unwrap_or_else(|| Known {
        at: now,
        changes: with(|net| net.changes),
        packet,
        sides: sides.to_vec(),
        paths: net::discover(&mut Seen(game), from, sides, packet),
    });
    let mut seed = now as u64 ^ (from[0] as u64) << 40 ^ (from[2] as u64) << 20 ^ from[1] as u64;
    let below = |n: usize| {

        seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (seed ^ seed >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        (mixed >> 33) as usize % n.max(1)
    };
    let sent = net::emit(&known.paths, packet, &mut Ends { game, from }, below);
    let mut shocked: HashMap<mod_api::EntityRef, i32> = HashMap::new();
    let mut melted = Vec::new();
    for &(index, energy) in &sent.carried {
        let path = &known.paths[index];
        for &(at, kind) in &path.cables {
            if kind == Kind::Detector {
                let key = (key.0, at);
                with(|net| *net.conducted.entry(key).or_default() += i64::from(energy));
            }
        }
        if path.shocks(energy) {
            shock(game, path, energy, &mut shocked);
        }
        melted.extend(path.melted(energy));
    }
    for (entity, energy) in shocked {
        let damage = net::shock_damage(energy) as f32;
        entity.hurt(
            game.host,
            "inrustrialcraft_2:electricity",
            damage,
            None,
            None,
        );
    }
    for &at in &melted {
        game.set_block(at, "minecraft:air");
    }
    if melted.is_empty() {
        with(|net| net.known.insert(key, known));
    } else {
        changed();
    }
    let left = sent.left;
    count(now, key, |totals| {
        totals.emitted += i64::from(packet - left)
    });
    left
}

fn shock(game: &Game, path: &Path, energy: i32, all: &mut HashMap<mod_api::EntityRef, i32>) {
    let Some((low, high)) = path.reach() else {
        return;
    };
    let (low, high) = (low.map(f64::from), high.map(f64::from));
    for entity in game
        .level
        .entities_in(game.host, low, high)
        .unwrap_or_default()
    {
        if game.host.living(entity).is_none() {
            continue;
        }
        if let Some([low, high]) = entity.bounding_box(game.host) {
            *all.entry(entity).or_default() += path.shock(energy, low, high);
        }
    }
}
