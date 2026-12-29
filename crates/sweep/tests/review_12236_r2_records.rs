//! Review probe (R2, PR 12236): a recorded pair of opposed flat faces, read
//! by the confirm pass, against what the two truly share.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use crate::common::arc_seats::{at_height, prism};
use geom_core::Tol;

const SQ: &[(f64, f64, f64)] = &[(0.0, 0.0, 0.0), (4.0, 0.0, 0.0), (4.0, 4.0, 0.0), (0.0, 4.0, 0.0)];

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<(f64, f64, f64)> {
    vec![(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)]
}

fn disc(cx: f64, cy: f64, r: f64) -> Vec<(f64, f64, f64)> {
    vec![(cx - r, cy, 1.0), (cx + r, cy, 1.0)]
}

/// A disc drawn from another start.
fn disc_y(cx: f64, cy: f64, r: f64) -> Vec<(f64, f64, f64)> {
    vec![(cx, cy - r, 1.0), (cx, cy + r, 1.0)]
}

/// The half disc on the chord from (x, y0) up to (x, y1), bulging toward +x
/// (`right`) or -x.
fn half(x: f64, y0: f64, y1: f64, right: bool) -> Vec<(f64, f64, f64)> {
    if right {
        vec![(x, y1, 0.0), (x, y0, 1.0)]
    } else {
        vec![(x, y0, 0.0), (x, y1, 1.0)]
    }
}

/// What the confirm pass says of the recorded seat pair: "stale", "named"
/// (a refusal or escalation that names both faces), or "kept".
fn read(a: &[(f64, f64, f64)], b: &[(f64, f64, f64)]) -> (&'static str, usize) {
    let mut body = prism::<f64>(a, 0.0, 1.0);
    topo::graft_disjoint(&mut body, &prism::<f64>(b, 1.0, 1.0)).unwrap();
    let seat = at_height(&body, 1.0);
    let [x, y] = seat[..] else {
        panic!("two faces at the seat: {seat:?}")
    };
    let mut records = topo::ContactRecords::default();
    records.extend([topo::Cited::new(
        topo::Contact::new(&body, topo::Cell::Face(x), topo::Cell::Face(y)).unwrap(),
        topo::Cites::decided(0),
    )]);
    let errors = match topo::validate_pseudomanifold(&body, &records, Tol::witness()) {
        Ok(()) => return ("kept", 0),
        Err(e) => e,
    };
    let text: Vec<String> = errors.iter().map(|e| format!("{e:?}")).collect();
    let (fx, fy) = (format!("{x:?}"), format!("{y:?}"));
    let names = |t: &String| t.contains(&fx) && t.contains(&fy);
    if text.iter().any(|t| t.starts_with("StaleContactDeclaration")) {
        ("stale", errors.len())
    } else if text.iter().any(|t| {
        names(t) && (t.contains("FacePair") || (t.starts_with("CensusEscalated") && t.contains("a: Face") && t.contains("b: Face")))
    }) {
        ("named", errors.len())
    } else {
        ("kept", errors.len())
    }
}

#[test]
fn r2_a_recorded_seat_is_stale_only_where_no_area_is_shared() {
    let e = Tol::witness().eps();
    let big_disc = disc(2.0, 2.0, 2.0);
    let cases: Vec<(&str, Vec<(f64, f64, f64)>, Vec<(f64, f64, f64)>, bool)> = vec![
        ("the same square", SQ.to_vec(), SQ.to_vec(), true),
        ("a square in a corner", SQ.to_vec(), rect(0.0, 0.0, 2.0, 2.0), true),
        ("a square inside", SQ.to_vec(), rect(1.0, 1.0, 3.0, 3.0), true),
        ("a square over a side, flush sides", SQ.to_vec(), rect(2.0, 0.0, 6.0, 4.0), true),
        ("a square over a side", SQ.to_vec(), rect(2.0, 1.0, 6.0, 3.0), true),
        ("a square lapped by 30 eps", SQ.to_vec(), rect(4.0 - 30.0 * e, 0.0, 6.0, 4.0), true),
        ("a square lapped by 1e-3", SQ.to_vec(), rect(4.0 - 1e-3, 1.0, 6.0, 3.0), true),
        ("a disc inside", SQ.to_vec(), disc(2.0, 2.0, 0.5), true),
        ("a disc tangent inside a side", SQ.to_vec(), disc(0.5, 2.0, 0.5), true),
        ("a disc tangent inside a side, seam elsewhere", SQ.to_vec(), disc_y(0.5, 2.0, 0.5), true),
        ("a disc inscribed", SQ.to_vec(), big_disc.clone(), true),
        ("a disc inscribed, seam elsewhere", SQ.to_vec(), disc_y(2.0, 2.0, 2.0), true),
        ("a disc half over a side", SQ.to_vec(), disc(4.0, 2.0, 0.5), true),
        ("a disc half over a side, seam on it", SQ.to_vec(), disc_y(4.0, 2.0, 0.5), true),
        ("a half disc inside, flat on the side", SQ.to_vec(), half(4.0, 1.5, 2.5, false), true),
        ("a disc lapped by 30 eps", SQ.to_vec(), disc(4.5 - 30.0 * e, 2.0, 0.5), true),
        ("a disc lapped by 1e-3", SQ.to_vec(), disc(4.5 - 1e-3, 2.0, 0.5), true),
        ("the same disc", big_disc.clone(), big_disc.clone(), true),
        ("the same disc, seams apart", big_disc.clone(), disc_y(2.0, 2.0, 2.0), true),
        ("a disc tangent inside a disc", big_disc.clone(), disc(1.0, 2.0, 1.0), true),
        ("a disc tangent inside a disc, seams apart", big_disc.clone(), disc_y(1.0, 2.0, 1.0), true),
        ("a half disc and its disc", big_disc.clone(), half(2.0, 0.0, 4.0, true), true),
        ("discs lapped by 1e-3", big_disc.clone(), disc(5.0 - 1e-3, 2.0, 1.0), true),
        // No area.
        ("a square against a side", SQ.to_vec(), rect(4.0, 0.0, 6.0, 4.0), false),
        ("a square against part of a side", SQ.to_vec(), rect(4.0, 1.0, 6.0, 3.0), false),
        ("a square at a corner", SQ.to_vec(), rect(4.0, 4.0, 6.0, 6.0), false),
        ("a square off by 30 eps", SQ.to_vec(), rect(4.0 + 30.0 * e, 0.0, 6.0, 4.0), false),
        ("a square well off", SQ.to_vec(), rect(5.0, 0.0, 6.0, 4.0), false),
        ("a disc tangent outside a side", SQ.to_vec(), disc(4.5, 2.0, 0.5), false),
        ("a disc tangent outside a side, seam on it", SQ.to_vec(), disc(4.5, 2.0, 0.5).into_iter().rev().map(|(x, y, b)| (x, y, b)).collect(), false),
        ("a disc on a corner, outside", SQ.to_vec(), disc(4.0 + 0.5 * core::f64::consts::FRAC_1_SQRT_2, 4.0 + 0.5 * core::f64::consts::FRAC_1_SQRT_2, 0.5), false),
        ("a half disc outside, flat on the side", SQ.to_vec(), half(4.0, 1.5, 2.5, true), false),
        ("a disc off by 30 eps", SQ.to_vec(), disc(4.5 + 30.0 * e, 2.0, 0.5), false),
        ("discs tangent outside", big_disc.clone(), disc(5.0, 2.0, 1.0), false),
        ("discs tangent outside, seams apart", big_disc.clone(), disc_y(5.0, 2.0, 1.0), false),
        ("half discs back to back", half(2.0, 0.0, 4.0, true), half(2.0, 0.0, 4.0, false), false),
        ("discs well apart", big_disc, disc(6.0, 2.0, 1.0), false),
    ];
    let mut wrong = Vec::new();
    for (name, a, b, shares) in cases {
        let got = std::panic::catch_unwind(|| read(&a, &b));
        let Ok((said, n)) = got else {
            println!("PANIC {name}");
            continue;
        };
        let bad = (shares && said == "stale") || (!shares && said == "kept");
        println!("{} {name}: shares={shares} said={said} findings={n}", if bad { "WRONG" } else { "ok" });
        if bad {
            wrong.push(name);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
