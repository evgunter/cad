//! Review probe (PR 10814, reviewer R2): the overlap door on the cases of
//! `census::arc_interiors::review_10814_r2_probe`, each face in a body of its
//! own, both orders. Reads `R2_CASES`, writes `R2_DOOR_OUT`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fmt::Write as _;

use geom_core::{Band, Tol};

use super::overlap::overlap;
use crate::census::arc_interiors::review_10814_r2_probe::two_bodies;

#[test]
fn review_10814_r2_asks_the_overlap_door() {
    let (Ok(path), Ok(out_path)) = (std::env::var("R2_CASES"), std::env::var("R2_DOOR_OUT")) else {
        return;
    };
    let band = Band::linear(Tol::witness()).unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let mut out = String::new();
    for line in text.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.first() != Some(&"F") {
            continue;
        }
        let run = std::panic::catch_unwind(|| {
            let [(ba, fa), (bb, fb)] = two_bodies(&tokens);
            let said = |read: Result<bool, super::overlap::OverlapRefusal>| match read {
                Ok(true) => "T".to_string(),
                Ok(false) => "F".to_string(),
                Err(why) => format!("U:{why:?}")
                    .replace(' ', "")
                    .chars()
                    .take(40)
                    .collect(),
            };
            format!(
                "door_ab={} door_ba={}",
                said(overlap((&ba, fa), (&bb, fb), band)),
                said(overlap((&bb, fb), (&ba, fa), band))
            )
        });
        match run {
            Ok(said) => writeln!(out, "F {} {said}", tokens[1]).unwrap(),
            Err(_) => writeln!(out, "F {} PANIC", tokens[1]).unwrap(),
        }
    }
    std::fs::write(out_path, out).unwrap();
}
