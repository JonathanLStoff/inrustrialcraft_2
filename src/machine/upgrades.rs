use super::Kind;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub overclockers: u32,
    pub transformers: u32,
    pub storage: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rates {

    pub eu_per_tick: i32,

    pub length: i32,

    pub max_in: i32,

    pub capacity: i32,

    pub tier: i32,
}

pub const MAX_OVERCLOCKERS: u32 = 32;

pub const MAX_TRANSFORMERS: u32 = 10;

const STORAGE_STEP: i64 = 10_000;

pub fn rates(kind: Kind, counts: Counts) -> Rates {
    let overclockers = counts.overclockers.min(MAX_OVERCLOCKERS);
    let transformers = counts.transformers.min(MAX_TRANSFORMERS);
    let oc = overclockers as i32;

    let eu_per_tick = (f64::from(kind.eu_per_tick()) * 1.6_f64.powi(oc)) as i32;
    let length = ((f64::from(kind.length()) * 0.7_f64.powi(oc) + 0.5).floor() as i32).max(1);
    let max_in = kind.max_in() << (2 * transformers);

    let default_storage = i64::from(kind.eu_per_tick()) * i64::from(kind.length());
    let capacity =
        default_storage + i64::from(counts.storage) * STORAGE_STEP + i64::from(max_in) - 1;

    Rates {
        eu_per_tick,
        length,
        max_in,
        capacity: capacity.min(i64::from(i32::MAX)) as i32,
        tier: transformers as i32 + 1,
    }
}

pub fn rescale_progress(progress: i32, old_length: i32, new_length: i32) -> i32 {
    if old_length <= 0 {
        return 0;
    }
    let fraction = f64::from(progress) / f64::from(old_length);
    (fraction * f64::from(new_length) + 0.5).floor() as i32
}
