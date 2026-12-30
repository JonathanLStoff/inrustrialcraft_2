use serde::Deserialize;
use std::collections::HashSet;
use std::sync::LazyLock;

use super::Kind;

#[derive(Debug, Deserialize)]
pub struct Recipe {
    pub input: String,
    pub input_count: u32,
    pub output: String,
    pub output_count: u32,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Table {
    macerator: Vec<Recipe>,
    extractor: Vec<Recipe>,
    compressor: Vec<Recipe>,
    recycler_blacklist: HashSet<String>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {

    serde_json::from_str(include_str!("recipes.json")).expect("recipes.json")
});

pub fn find(
    kind: Kind,
    item: &str,
    count: u32,
    tagged: &dyn Fn(&str) -> bool,
) -> Option<&'static Recipe> {
    let recipes = match kind {
        Kind::Macerator => &TABLE.macerator,
        Kind::Extractor => &TABLE.extractor,
        Kind::Compressor => &TABLE.compressor,
        Kind::ElectricFurnace | Kind::Recycler => return None,
    };
    recipes.iter().find(|recipe| {
        recipe.input_count <= count
            && match recipe.input.strip_prefix('#') {
                Some(tag) => tagged(tag),
                None => recipe.input == item,
            }
    })
}

pub fn never_scrap(item: &str) -> bool {
    TABLE.recycler_blacklist.contains(item)
}
