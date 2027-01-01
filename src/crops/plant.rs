use super::cards::{self, Card, Rule, DIRT, FARMLAND, GRASS, SOUL_SAND, TERRA_BLOCK};
use super::seeds::{self, BaseSeed, Seed, Stack};
use serde::{Deserialize, Serialize};

pub type Rng<'a> = &'a mut dyn FnMut(u32) -> u32;

pub const WEST: usize = 0;
pub const EAST: usize = 1;
pub const NORTH: usize = 2;
pub const SOUTH: usize = 3;

const TICK_RATE: i32 = 256;

const CROP_STICKS: &str = "inrustrialcraft_2:crop";

const MAX_DROPS: i32 = 64;
const WEED: &str = "weed";

pub fn unit(rng: Rng<'_>) -> f32 {
    rng(1_000_000) as f32 / 1_000_000.0
}

pub fn roll(rng: Rng<'_>, n: u32) -> i32 {
    rng(n) as i32
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Cell {
    Crop(Plant),

    Air {
        ground: String,
    },

    #[default]
    Other,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Around {
    pub light: i32,

    pub below_meta: i32,

    pub block_below: String,

    pub biome_humidity: i32,
    pub biome_nutrients: i32,

    pub dirt_below: i32,

    pub y: i32,

    pub sky_above: bool,

    pub blocked: i32,

    pub cells: [Cell; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entity {
    Mob,
    Player { sneaking: bool },
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Spread {
    Crop { side: usize, plant: Plant },

    Ground { side: usize },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Contact {
    pub trampled: bool,
    pub poison: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Click {
    pub poison: Option<i32>,
    pub items: Vec<Stack>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plant {
    pub card: Option<String>,
    pub size: i32,

    pub growth: i32,
    pub gain: i32,
    pub resistance: i32,
    pub scan: i32,
    pub growth_points: i32,

    pub nutrients: i32,
    pub water: i32,
    pub ex: i32,

    pub humidity: i32,
    pub env_nutrients: i32,
    pub air: i32,

    pub ticker: i32,

    pub upgraded: bool,
}

impl Default for Plant {
    fn default() -> Self {
        Self {
            card: None,
            size: 0,
            growth: 0,
            gain: 0,
            resistance: 0,
            scan: 0,
            growth_points: 0,
            nutrients: 0,
            water: 0,
            ex: 0,
            humidity: -1,
            env_nutrients: -1,
            air: -1,
            ticker: 0,
            upgraded: false,
        }
    }
}

impl Plant {
    pub fn card(&self) -> Option<&'static Card> {
        self.card.as_deref().and_then(cards::card)
    }

    pub fn reset(&mut self) {
        self.card = None;
        self.size = 0;
        self.growth = 0;
        self.gain = 0;
        self.resistance = 0;
        self.scan = 0;
        self.humidity = -1;
        self.env_nutrients = -1;
        self.air = -1;
        self.growth_points = 0;
        self.upgraded = false;
    }

    pub fn has_ex(&self) -> bool {
        self.ex > 0
    }

    pub fn is_weed(&self) -> bool {
        let Some(card) = self.card() else {
            return false;
        };
        if card.rule == Rule::Venomilia {
            return self.size == 5 && self.growth >= 8;
        }

        self.size >= 2 && (card.name == WEED || self.growth >= 24)
    }

    pub fn emits_redstone(&self) -> bool {
        self.size == 7 && self.card.as_deref() == Some("redwheat")
    }

    pub fn emitted_light(&self) -> i32 {
        if self.emits_redstone() {
            7
        } else {
            0
        }
    }

    fn grows(&self, card: &Card, env: &Around) -> bool {
        card.can_grow(self.size, env.light, self.env_nutrients, &env.block_below)
    }

    pub fn is_due(&self) -> bool {
        (self.ticker + 1) % TICK_RATE == 0
    }

    fn resolve_env(&mut self, env: &Around) {
        if self.humidity == -1 {
            self.humidity = sample_humidity(self, env);
        }
        if self.env_nutrients == -1 {
            self.env_nutrients = sample_nutrients(self, env);
        }
        if self.air == -1 {
            self.air = sample_air(env);
        }
    }

    pub fn tick(&mut self, env: &Around, rng: Rng<'_>) -> Option<Spread> {
        let period = TICK_RATE * 4;
        self.ticker = (self.ticker + 1) % period;
        if self.ticker == 0 {
            self.humidity = sample_humidity(self, env);
        }
        if (self.ticker + TICK_RATE) % period == 0 {
            self.env_nutrients = sample_nutrients(self, env);
        }
        if (self.ticker + 2 * TICK_RATE) % period == 0 {
            self.air = sample_air(env);
        }
        if self.ticker % TICK_RATE != 0 {
            return None;
        }

        if self.card.is_none() && (!self.upgraded || !self.attempt_crossing(env, rng)) {
            if roll(rng, 100) != 0 || self.has_ex() {
                if self.ex > 0 && roll(rng, 10) == 0 {
                    self.ex -= 1;
                }
                return None;
            }
            self.reset();
            self.card = Some(WEED.to_string());
            self.size = 1;
        }
        self.resolve_env(env);
        let card = self.card()?;

        let half = match card.rule {
            Rule::NetherWart | Rule::TerraWart => {
                let (own, other, to) = if card.rule == Rule::NetherWart {
                    (SOUL_SAND, TERRA_BLOCK, "terra_wart")
                } else {
                    (TERRA_BLOCK, SOUL_SAND, "nether_wart")
                };
                if env.block_below == own && self.grows(card, env) {
                    true
                } else {
                    if env.block_below == other && roll(rng, 300) == 0 {
                        self.card = Some(to.to_string());
                    }
                    false
                }
            }
            _ => false,
        };
        if half {
            let rate = self.growth_rate(card, rng);
            self.growth_points += rate / 2;
        }

        if let Some(card) = self.card() {
            if self.grows(card, env) {
                let before = self.growth_points;
                let rate = self.growth_rate(card, rng);
                self.growth_points = before + rate;
                if self.card.is_some() && self.growth_points >= card.growth_duration(self.size) {
                    self.growth_points = 0;
                    self.size += 1;
                }
            }
        }

        if self.nutrients > 0 {
            self.nutrients -= 1;
        }
        if self.water > 0 {
            self.water -= 1;
        }

        if self.is_weed() && roll(rng, 50) - self.growth <= 2 {
            return self.generate_weed(env, rng);
        }
        None
    }

    fn growth_rate(&mut self, card: &Card, rng: Rng<'_>) -> i32 {
        let mut base = 3 + roll(rng, 7) + self.growth;
        let need = ((card.tier - 1) * 4 + self.growth + self.gain + self.resistance).max(0);
        let have = card.influence(self.humidity, self.env_nutrients, self.air) * 5;
        if have >= need {
            base = base * (100 + (have - need)) / 100;
        } else {
            let neg = (need - have) * 4;
            if neg > 100 && roll(rng, 32) > self.resistance {
                self.reset();
                return 0;
            }
            base = (base * (100 - neg) / 100).max(0);
        }
        base
    }

    fn generate_weed(&self, env: &Around, rng: Rng<'_>) -> Option<Spread> {
        let side = match roll(rng, 4) {
            1 => WEST,
            3 => NORTH,
            _ => return None,
        };
        match &env.cells[side] {
            Cell::Crop(target) => {
                let takes = target.card.is_none()
                    || (!target.is_weed()
                        && roll(rng, 32) >= target.resistance
                        && !target.has_ex());
                if !takes {
                    return None;
                }
                let mut growth = self.growth.max(target.growth);
                if growth < 31 && roll(rng, 2) == 1 {
                    growth += 1;
                }
                let mut plant = target.clone();
                plant.reset();
                plant.card = Some(WEED.to_string());
                plant.size = 1;
                plant.growth = growth;
                Some(Spread::Crop { side, plant })
            }
            Cell::Air { ground } if matches!(ground.as_str(), DIRT | GRASS | FARMLAND) => {
                Some(Spread::Ground { side })
            }
            _ => None,
        }
    }

    pub fn attempt_crossing(&mut self, env: &Around, rng: Rng<'_>) -> bool {
        if roll(rng, 3) != 0 {
            return false;
        }
        let parents: Vec<&Plant> = env
            .cells
            .iter()
            .filter_map(|c| match c {
                Cell::Crop(p) if p.card.is_some() && p.size >= 3 => Some(p),
                _ => None,
            })
            .collect();
        if parents.len() < 2 {
            return false;
        }

        let mut pool: Vec<(&'static Card, i32)> = Vec::new();
        for card in cards::CARDS
            .iter()
            .filter(|c| c.id > 0 && self.grows(c, env))
        {
            let ratio: i32 = parents
                .iter()
                .filter_map(|p| p.card())
                .map(|b| cards::cross_ratio(card, b))
                .sum();
            pool.push((card, ratio));
        }
        let total: i32 = pool.iter().map(|&(_, r)| r).sum();

        if total <= 0 {
            return false;
        }
        let mut pick = roll(rng, total as u32);
        let mut chosen = None;
        for &(card, ratio) in &pool {
            if ratio > 0 && ratio > pick {
                chosen = Some(card);
                break;
            }
            pick -= ratio;
        }
        let Some(card) = chosen else {
            return false;
        };

        let n = parents.len() as i32;
        let (mut growth, mut gain, mut resistance) = (0, 0, 0);
        for p in &parents {
            growth += p.growth;
            gain += p.gain;
            resistance += p.resistance;
        }
        self.upgraded = false;
        self.card = Some(card.name.to_string());
        self.size = 1;
        self.growth = (growth / n + roll(rng, (1 + 2 * n) as u32) - n).clamp(0, 31);
        self.gain = (gain / n + roll(rng, (1 + 2 * n) as u32) - n).clamp(0, 31);
        self.resistance = (resistance / n + roll(rng, (1 + 2 * n) as u32) - n).clamp(0, 31);
        true
    }

    pub fn left_click(&mut self, player: Entity, rng: Rng<'_>) -> Click {
        let mut click = Click::default();
        if self.card.is_none() {
            if self.upgraded {
                self.upgraded = false;
                click.items.push(Stack::plain(CROP_STICKS, 1));
            }
            return click;
        }
        if self.card().is_some_and(|c| c.rule == Rule::Weed) {
            self.reset();
        } else {
            click.poison = self.pre_click(player, rng);
            click.items = self.pick(true, rng);
        }
        click
    }

    pub fn right_click(&mut self, player: Entity, rng: Rng<'_>) -> Click {
        let mut click = Click::default();
        if self.card.is_some() {
            click.poison = self.pre_click(player, rng);
            click.items = self.harvest(rng).1;
        }
        click
    }

    fn pre_click(&mut self, player: Entity, rng: Rng<'_>) -> Option<i32> {
        if player == (Entity::Player { sneaking: false }) {
            self.sting(player, rng)
        } else {
            None
        }
    }

    fn sting(&mut self, entity: Entity, rng: Rng<'_>) -> Option<i32> {
        let venomilia = self.card().is_some_and(|c| c.rule == Rule::Venomilia);
        if !venomilia || self.size != 5 {
            return None;
        }
        if entity == Entity::Other {
            return None;
        }
        if entity == (Entity::Player { sneaking: true }) && roll(rng, 50) != 0 {
            return None;
        }
        self.size = 4;
        Some((roll(rng, 10) + 5) * 20)
    }

    pub fn collide(&mut self, entity: Entity, rng: Rng<'_>) -> Contact {
        let poison = self.sting(entity, rng);
        let trampled = match self.card() {
            Some(card) if card.collides() && entity == Entity::Mob => self.trample(rng),
            _ => false,
        };
        Contact { trampled, poison }
    }

    fn trample(&mut self, rng: Rng<'_>) -> bool {
        if roll(rng, 100) == 0 && roll(rng, 40) > self.resistance {
            self.reset();
            true
        } else {
            false
        }
    }

    fn harvest(&mut self, rng: Rng<'_>) -> (bool, Vec<Stack>) {
        let Some(card) = self.card() else {
            return (false, Vec::new());
        };
        if !card.can_harvest(self.size) {
            return (false, Vec::new());
        }
        let mut chance = card.gain_chance() * 1.03f32.powi(self.gain);
        let mut drops = 0;
        while chance > 0.0 && drops < MAX_DROPS {
            drops += 1;
            chance -= unit(rng);
        }
        let mut items = Vec::new();
        for _ in 0..drops {
            if let Some((item, count)) = card.gain_drop(self.size, rng) {
                let bonus = i32::from(roll(rng, 100) <= self.gain);
                items.push(Stack::plain(item, count + bonus));
            }
        }
        self.size = card.after_harvest_size(self.size, rng);
        (true, items)
    }

    pub fn pick(&mut self, manual: bool, rng: Rng<'_>) -> Vec<Stack> {
        let Some(card) = self.card() else {
            return Vec::new();
        };
        let (harvested, mut items) = self.harvest(rng);
        let first = card.seed_chance(self.size) * 1.1f32.powi(self.resistance);
        let mut n_seeds = 0;
        if harvested {
            if unit(rng) <= (first + 1.0) * 0.8 {
                n_seeds += 1;
            }
            let mut chance = card.seed_chance(self.size) + self.growth as f32 / 100.0;
            if !manual {
                chance *= 0.8;
            }

            for _ in 23..self.gain {
                chance *= 0.95;
            }
            if unit(rng) <= chance {
                n_seeds += 1;
            }
        } else if unit(rng) <= first * 1.5 {
            n_seeds += 1;
        }
        for _ in 0..n_seeds {
            items.push(seeds::seed_drop(
                card,
                self.growth,
                self.gain,
                self.resistance,
                self.scan,
                rng,
            ));
        }
        self.reset();
        items
    }

    pub fn plant(&mut self, seed: &Seed, size: i32, env: &Around) -> bool {
        let Some(card) = cards::card(&seed.card) else {
            return false;
        };
        if self.card.is_some() || self.upgraded || card.id <= 0 || size <= 0 {
            return false;
        }
        self.resolve_env(env);
        if !self.grows(card, env) {
            return false;
        }
        self.reset();
        self.card = Some(card.name.to_string());
        self.size = size;
        self.growth = seed.growth;
        self.gain = seed.gain;
        self.resistance = seed.resistance;
        self.scan = seed.scan;
        true
    }

    pub fn plant_base(&mut self, base: &BaseSeed, env: &Around) -> bool {
        let seed = Seed {
            card: base.card.to_string(),
            growth: base.growth,
            gain: base.gain,
            resistance: base.resistance,
            scan: 0,
        };
        self.plant(&seed, base.size, env)
    }

    pub fn apply_fertilizer(&mut self, manual: bool) -> bool {
        if self.nutrients >= 100 {
            return false;
        }
        self.nutrients += if manual { 100 } else { 90 };
        true
    }

    pub fn apply_hydration(&mut self, manual: bool, cell_water: i32) -> i32 {
        if !(manual || self.water < 180) || self.water >= 200 {
            return 0;
        }
        let want = if manual {
            200 - self.water
        } else {
            180 - self.water
        };
        let apply = want.min(cell_water).max(0);
        self.water += apply;
        apply
    }

    pub fn apply_weed_ex(&mut self, manual: bool, rng: Rng<'_>) -> bool {
        if !((self.ex < 100 || !manual) && self.ex < 150) {
            return false;
        }
        self.ex += 50;
        let triggered = roll(rng, if manual { 5 } else { 3 }) == 0;
        if triggered && self.ex >= 75 && self.card().is_some_and(|c| c.id > 0) {
            let step = roll(rng, 5);
            if step == 0 {
                lower(&mut self.growth);
            }
            if step <= 1 {
                lower(&mut self.gain);
            }
            lower(&mut self.resistance);
        }
        true
    }
}

fn sample_humidity(plant: &Plant, env: &Around) -> i32 {
    let mut value = env.biome_humidity;
    if env.below_meta >= 7 {
        value += 2;
    }
    if plant.water >= 5 {
        value += 2;
    }
    value + (plant.water + 24) / 25
}

fn sample_nutrients(plant: &Plant, env: &Around) -> i32 {
    env.biome_nutrients + env.dirt_below + (plant.nutrients + 19) / 20
}

fn sample_air(env: &Around) -> i32 {
    let height = ((env.y - 64) / 15).clamp(0, 4);
    let fresh = 9 - env.blocked;
    let sky = if env.sky_above { 2 } else { 0 };
    height + fresh / 2 + sky
}

fn lower(stat: &mut i32) {
    if *stat > 0 {
        *stat -= 1;
    }
}
