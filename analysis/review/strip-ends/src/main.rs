#![allow(warnings)]
mod band_round_turn;
mod band_feet_and_mouths;
mod band_bolt_holes;
mod zz_feet;
mod zz_slots;
mod zz_corner;
mod zz_holes;
fn main() { match std::env::args().nth(1).as_deref() { Some("corner") => zz_corner::corner(), Some("outline") => zz_corner::outline(), Some("hair") => zz_corner::hair(), Some("wide") => zz_corner::wide(), _ => zz_holes::holes() } }
