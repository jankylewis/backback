//! Lazy folder and solution explorer model.

mod bb_entry;
#[path = "tree/children.rs"]
mod children;
mod ignore_rules;
#[path = "tree/bb_model.rs"]
mod model;
#[path = "tree/names.rs"]
mod names;

pub use bb_entry::{Entry, EntryKind};
pub use model::{Explorer, ExplorerError};
pub use names::matching_names;

#[cfg(test)]
mod tests;
