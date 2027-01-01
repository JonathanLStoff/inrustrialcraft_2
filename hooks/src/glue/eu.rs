use super::detonation::overload;
use mod_api::{BlockEntityTypeKey, Registrar};
use rekkit_hooks::eu_machine;

pub use eu_machine::{Takes, everywhere, load, nowhere, store};

pub fn joins(r: &mut dyn Registrar, kind: &BlockEntityTypeKey, takes: Takes) {
    eu_machine::joins(r, kind, takes, overload);
}
