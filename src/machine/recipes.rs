use rekkit_core::eu::recipes::{self, List};

use super::Kind;

pub use recipes::{never_scrap, Recipe};

pub fn find(
    kind: Kind,
    item: &str,
    count: u32,
    tagged: &dyn Fn(&str) -> bool,
) -> Option<&'static Recipe> {
    let list = match kind {
        Kind::Macerator => List::Macerator,
        Kind::Extractor => List::Extractor,
        Kind::Compressor => List::Compressor,
        Kind::ElectricFurnace | Kind::Recycler => return None,
    };
    recipes::find(list, item, count, tagged)
}
