#![allow(warnings)]
mod band_round_turn;
#[path = "zz_feet.rs"]
mod zz_feet;
fn main() { match std::env::args().nth(1).as_deref() { Some("plain") => zz_feet::zz_plain(), Some("ladder") => zz_feet::zz_ladder(), _ => zz_feet::zz_draws() } }
