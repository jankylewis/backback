//! The window's top and bottom edges: the title bar (the folder's name and
//! Back / Forward, as Rider's, and the git branch) and the status bar.

mod bb_title;
mod branch;
pub(crate) mod status;
#[cfg(test)]
mod tests;

pub(crate) use bb_title::{title_bar, TitleDrag};
pub(crate) use branch::{current_branch, head_state};
