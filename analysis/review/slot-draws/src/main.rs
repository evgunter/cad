#![allow(warnings)]
mod band_round_turn;
#[path = "zz_feet.rs"]
mod zz_feet;
mod zz_slots;
fn main() { match std::env::args().nth(1).as_deref() { Some("ladder") => zz_feet::zz_ladder(), Some("plain") => zz_feet::zz_plain(), Some("feet") => zz_feet::zz_draws(), _ => zz_slots::zz_slots() } }
