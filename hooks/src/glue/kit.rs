use super::label;
use ic2::Direction;
use ic2::energy::electric_item::{self, Spec};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, Stack, bridge};
use std::collections::HashMap;
use std::sync::Mutex;

pub const SIZE: [f32; 2] = [176.0, 166.0];

pub const MENU: usize = 9;
const CHARGE: &str = "charge";

pub fn charge_of(item: &ItemStack) -> i32 {
    let data = bridge::custom_data(item);
    data.get(CHARGE)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

pub fn set_charge(item: &mut ItemStack, charge: i32) {
    let entry = HashMap::from([(CHARGE.to_string(), charge.to_string())]);
    bridge::set_custom_data(item, &entry, None);
}

fn electric(game: &Game, slot: Option<&ItemStack>) -> Option<Spec> {
    let item = slot.filter(|item| item.count() == 1)?;
    electric_item::spec(&game.item_id(item.item()))
}

pub fn charge(game: &Game, slot: &mut Option<ItemStack>, energy: i32, tier: i32) -> i32 {
    let Some(spec) = electric(game, slot.as_ref()) else {
        return 0;
    };
    let Some(item) = slot else { return 0 };
    let held = charge_of(item);
    let took = electric_item::charge(spec, held, energy, tier, false);
    if took > 0 {
        set_charge(item, held + took);
    }
    took
}

pub fn discharge(
    game: &Game,
    slot: &mut Option<ItemStack>,
    room: i32,
    tier: i32,
    single: impl Fn(&str) -> Option<i32>,
) -> i32 {
    let Some(item) = slot else { return 0 };
    if let Some(value) = single(&game.item_id(item.item())) {
        *slot = less(game, item, 1);
        return value;
    }
    let Some(spec) = electric(game, slot.as_ref()).filter(|spec| spec.provides) else {
        return 0;
    };
    let Some(item) = slot else { return 0 };
    let held = charge_of(item);
    let gave = electric_item::discharge(spec, held, room, tier, false);
    if gave > 0 {
        set_charge(item, held - gave);
    }
    gave
}

pub fn single_use(capacity: i32) -> impl Fn(&str) -> Option<i32> {
    move |id| match id {
        "minecraft:redstone" => Some(capacity),
        "inrustrialcraft_2:single_use_battery" => Some(1000),
        _ => None,
    }
}

pub fn is_battery(id: &str) -> bool {
    single_use(0)(id).is_some() || electric_item::spec(id).is_some_and(|spec| spec.provides)
}

pub fn is_electric(id: &str) -> bool {
    electric_item::spec(id).is_some()
}

pub fn less(game: &Game, item: &ItemStack, count: u32) -> Option<ItemStack> {
    let mut rest = game.stack(item);
    rest.count = rest.count.checked_sub(count).filter(|&left| left > 0)?;
    game.engine(&rest)
}

pub fn tagged(game: &Game, item: ItemKey, tag: &str) -> bool {
    let tags = game.host.tags();
    let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
    key.and_then(|key| tags.is_in_tag(item, key)) == Some(true)
}

pub fn seen(game: &Game, item: &ItemStack) -> ic2::Stack {
    let mut stack = bridge::stack(&game.stack(item));
    stack.max_stack_size = game.host.max_stack_size(item.item()).unwrap_or(64);
    stack
}

pub fn made(id: &str, count: u32) -> Stack {
    Stack {
        item: id.to_string(),
        count,
        damage: 0,
        extra: None,
    }
}

pub fn facing(game: &Game, pos: [i32; 3]) -> Direction {
    let name = game.native_block_property(pos, "facing");
    let mut sides = Direction::ALL.into_iter();
    let side = sides.find(|&side| name.as_deref() == Some(label(side)));
    side.unwrap_or(Direction::North)
}

pub fn set_active(game: &mut Game, pos: [i32; 3], on: bool) {
    let on = if on { "true" } else { "false" };
    if game.native_block_property(pos, "active").as_deref() != Some(on) {
        game.native_set_block_property(pos, "active", on);
    }
}

pub fn sound(game: &mut Game, pos: [i32; 3], name: &str) {
    let center = pos.map(|c| f64::from(c) + 0.5);
    game.play_sound(&format!("inrustrialcraft_2:{name}"), center, 1.0, 1.0);
}

pub fn container(r: &mut dyn Registrar, name: &str, slots: usize, sides: [&[usize]; 3]) {
    let block = r.block_key(&format!("inrustrialcraft_2:{name}"));
    let [below, above, around] = sides.map(<[usize]>::to_vec);
    let around = std::array::from_fn::<_, 4, _>(|_| around.clone());
    let [north, south, west, east] = around;
    r.block_container(
        &block,
        ModContainer {
            slots: MENU,
            menu: Some("inrustrialcraft_2:generic_9x1".into()),
            inputs: (0..slots).collect(),
            outputs: (0..slots).collect(),
            faces: [below, above, north, south, west, east],
        },
    );
}

pub fn screen(places: &[[f32; 2]]) -> Screen {
    let mut slots: Vec<_> = places.iter().copied().map(Some).collect();
    slots.resize(MENU, None);
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots,
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn scaled(part: i32, whole: i32, size: i32) -> i32 {
    (i64::from(part.max(0)) * i64::from(size) / i64::from(whole.max(1))).min(i64::from(size)) as i32
}

pub fn bolt(page: &mut Page, at: [f32; 2], height: i32) {
    let height = height as f32;
    if height > 0.0 {
        let part = [at[0], at[1] + 14.0 - height];
        page.part(part, [176.0, 14.0 - height], [14.0, height]);
    }
}

pub fn labels(page: &mut Page, title: &str) {
    page.title(title, SIZE[0], 6.0);
    page.text("Inventory", [8.0, SIZE[1] - 94.0], LABEL);
}

pub fn ticked(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
    tick: impl FnOnce(&mut Game, [i32; 3], &mut Entity),
) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
    tick(&mut game, event.pos, &mut entity);
    if *entity != *event.entity {
        *event.entity = (*entity).clone();
    }
}

struct Hum {
    sound: SoundRef,

    seen: u64,
}

#[derive(Default)]
struct Hums {
    now: u64,
    playing: HashMap<([i32; 3], &'static str), Hum>,
}

static HUMS: Mutex<Option<Hums>> = Mutex::new(None);

fn hums<R>(f: impl FnOnce(&mut Hums) -> R) -> R {
    let mut hums = HUMS.lock().unwrap_or_else(|broken| broken.into_inner());
    f(hums.get_or_insert_default())
}

pub fn hum(host: &mut dyn ClientHost, pos: [i32; 3], active: bool, name: &'static str) {
    let center = pos.map(|c| f64::from(c) + 0.5);
    let id = format!("inrustrialcraft_2:{name}");
    let play = SoundPlay::at(&id, SoundSource::Blocks, center);
    repeat(host, (pos, name), active, play);
}

pub fn carried(host: &mut dyn ClientHost, active: bool, name: &'static str) -> bool {
    repeat(host, ([i32::MIN; 3], name), active, own_sound(name))
}

pub fn own_sound(name: &str) -> SoundPlay {
    let id = format!("inrustrialcraft_2:{name}");
    let mut play = SoundPlay::at(&id, SoundSource::Players, [0.0; 3]);
    play.relative = true;
    play
}

fn repeat(
    host: &mut dyn ClientHost,
    key: ([i32; 3], &'static str),
    active: bool,
    play: SoundPlay,
) -> bool {
    hums(|hums| {
        let now = hums.now;
        match (hums.playing.get_mut(&key), active) {
            (Some(hum), true) => hum.seen = now,
            (Some(hum), false) => {
                hum.sound.stop(host);
                hums.playing.remove(&key);
                return true;
            }
            (None, true) => {
                if let Some(sound) = host.play_local_sound(&play.looping(0), 0) {
                    hums.playing.insert(key, Hum { sound, seen: now });
                }
            }
            (None, false) => {}
        }
        false
    })
}

pub fn hush(host: &dyn ClientHost) {
    hums(|hums| {
        hums.now += 1;
        let now = hums.now;
        hums.playing.retain(|_, hum| {
            let stays = now - hum.seen < 3;
            if !stays {
                hum.sound.stop(host);
            }
            stays
        });
    });
}

pub fn burn_time(game: &Game, item: &ItemStack) -> i32 {
    game.host.item_burn_time(item.item()).unwrap_or(0)
}

pub fn roll(game: &mut Game, n: u32) -> u32 {
    let bound = i32::try_from(n).unwrap_or(i32::MAX);
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_int_bound(bound));
    let roll = roll.and_then(Result::ok);
    roll.map_or(0, i32::unsigned_abs)
}

pub fn toward_player(
    level: &dyn LevelHost,
    event: &StateForPlacementEvent<'_>,
) -> Option<BlockState> {
    let pitch = event.context.pitch;
    if pitch.abs() < 65.0 {
        return level_toward_player(level, event);
    }
    let side = if pitch > 0.0 { "up" } else { "down" };
    let states = level.block_states();
    event.state.with(&states, "facing", side).ok()
}

pub fn level_toward_player(
    level: &dyn LevelHost,
    event: &StateForPlacementEvent<'_>,
) -> Option<BlockState> {
    let side = match (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => Direction::North,
        1 => Direction::East,
        2 => Direction::South,
        _ => Direction::West,
    };
    let states = level.block_states();
    event.state.with(&states, "facing", label(side)).ok()
}

pub struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        let (MenuContainer::Main, Some(pos)) = (event.container, event.context.pos) else {
            return;
        };
        let player = event.context.player.and_then(|id| host.player(id));
        let level = player.and_then(|player| player.level(host));
        let block = level
            .and_then(|level| level.block(host, pos))
            .map(|key| key.id(host));
        let Some(name) = block
            .as_deref()
            .and_then(|id| id.strip_prefix("inrustrialcraft_2:"))
        else {
            return;
        };
        let id = event.stack.item().id(host).to_string();
        event.may_place &= super::slot_takes(name, event.slot, &id);
    }
}

pub fn player(game: &Game) -> Option<LivingRef> {
    let player = game.player()?;
    let entity = game.level.entity_by_uuid(&*game.host, EntityUuid(player))?;
    game.host.living(entity)
}

pub fn burns(id: &str) -> bool {
    let ends = ["_wool", "_carpet", "_leaves", "_planks", "_log", "_wood"];
    ends.iter().any(|end| id.ends_with(end))
}
