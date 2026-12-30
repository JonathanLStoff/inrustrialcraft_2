pub const PRICE: i32 = 1000;

const BUFFER: i32 = 10_000;
const OUTPUT: i32 = 32;

pub const LUMINATOR_CAPACITY: i32 = 10_000;
pub const LUMINATOR_MAX_IN: i32 = 32;

pub fn claim(owner: &mut Option<u128>, player: u128) -> bool {
    match owner {
        None => {
            *owner = Some(player);
            true
        }
        Some(owner) => *owner == player,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pile<'a> {
    pub item: &'a str,
    pub count: u32,
    pub max: u32,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Room {

    pub input: u32,

    pub stock: u32,
}

pub fn room(slots: &[Option<Pile>], want: &str, want_max: u32, offer: &str) -> Room {
    let mut room = Room::default();
    for slot in slots {
        match slot {
            None => room.input += want_max,
            Some(pile) => {
                if pile.item == want {
                    room.input += pile.max.saturating_sub(pile.count);
                }
                if pile.item == offer {
                    room.stock += pile.count;
                }
            }
        }
    }
    room
}

pub fn output_room(output: Option<(u32, u32)>, offer_max: u32) -> u32 {
    output.map_or(offer_max, |(count, max)| max.saturating_sub(count))
}

pub fn trades(input: u32, want: u32, room: &Room, output_room: u32, offer: u32) -> u32 {
    if want == 0 || offer == 0 {
        return 0;
    }
    (input / want)
        .min(room.input / want)
        .min(output_room / offer)
        .min(room.stock / offer)
}

pub fn price(offer: i32, delta: i32) -> i32 {
    match offer.saturating_add(delta) {
        moved if moved > 0 => moved,
        _ => offer,
    }
}

pub fn demand(paid: i32, energy: i32, max: i32) -> i32 {
    paid.min(max - energy).max(0)
}

pub fn buffer_max(storage: u32) -> i32 {
    BUFFER * (storage as i32 + 1)
}

pub fn output_rate(transformers: u32) -> i32 {
    OUTPUT * 4_i32.pow(transformers.min(4))
}

pub fn paid(price: i32, want: u32, pay: u32) -> i32 {
    price / want.max(1) as i32 * pay as i32
}

pub fn burn(energy: i32, game_time: i64) -> i32 {
    if game_time.rem_euclid(4) == 0 {
        (energy - 1).max(0)
    } else {
        energy
    }
}
