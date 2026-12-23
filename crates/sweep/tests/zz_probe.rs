//! **A probe, not for main**: the lofted cylinder less a ball on its axis,
//! asked the embedding question whole and pair by pair.
//!
//! `cargo test -p sweep --test zz_probe -- --nocapture`, with
//! - `UNCUT=1`: the cylinder before the cut;
//! - `PAIRS=1`: every pair of faces alone;
//! - `DEPTH=n`: the depth floor, the default's 40 unless given;
//! - `TR=1`: each cell pair that no first-order arm certifies, and what each
//!   face's presentation reads there (`injective::first_order`'s hook).
#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::use_debug)]

use geom_core::{Band, Tol, Vec3};
use sweep::test_support::{ball_poled_z, finished, lofted_cylinder};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};

#[test]
fn probe() {
    let set = |k: &str| std::env::var_os(k).is_some();
    let t = Tol::witness();
    let cylinder = finished("the cylinder", lofted_cylinder(2.0, t), t);
    let ball = finished(
        "the ball",
        ball_poled_z(1.5, Vec3::new(0.0, 0.0, 2.0), t),
        t,
    );
    let body = if set("UNCUT") {
        cylinder
    } else {
        let cut = topo::subtract(&cylinder, &ball, t).unwrap();
        cut.body().unwrap().body.clone()
    };
    let of = body.geometric();
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    for &k in &faces {
        let s = format!("{:?}", body.face_surface(k).unwrap());
        println!("FACE {k:?} {}", s.split([' ', '(']).next().unwrap());
    }
    for (e, _) in body.edges() {
        println!("EDGE {e:?} {:?}", of.facts().class(e));
    }
    let depth = std::env::var("DEPTH").map_or(DEFAULT_MAX_CELL_DEPTH, |d| d.parse().unwrap());
    let ask = |what: String, faces| {
        let budgets = Budgets {
            max_cell_depth: depth,
            max_cell_pairs: 65_536,
        };
        let r = embedded(&of, faces, Band::linear(t).unwrap(), budgets);
        println!("ASK {what}: {:?} {:?}", r.verdict, r.receipt);
    };
    if set("PAIRS") {
        for (i, &a) in faces.iter().enumerate() {
            for &b in &faces[i + 1..] {
                ask(format!("{a:?} {b:?}"), vec![a, b]);
            }
        }
    } else {
        ask("whole".into(), faces);
    }
}
