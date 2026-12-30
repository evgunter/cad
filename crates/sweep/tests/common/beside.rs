//! What a door that adds material, a blend or a draft, says of the solids
//! beside the one it changes: a check of what it hands back.

use topo::MadeRead;

/// What a door said of the material it adds and the body's other solids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    /// That it reaches none, by saying nothing.
    Clear,
    /// That whether it reaches one was not decided.
    Undecided,
    /// That it overlaps one.
    Overlap,
}

/// What `made` says, the strongest first.
pub fn said(made: &MadeRead) -> Said {
    if !made.overlaps.is_empty() {
        Said::Overlap
    } else if !made.undecided.is_empty() {
        Said::Undecided
    } else {
        Said::Clear
    }
}
