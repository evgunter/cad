//! **A spheroid's face whose hole stands past its rim is refused at tier 3**,
//! by a few bands or by thousands, prolate and oblate to 100:1, and so is a
//! face of one loop whose own edges cross. Short of the rim the same body
//! passes.
//!
//! Each body is a zone of a ball with a wedge cut out of it, finished, then
//! stretched and its notch moved, with every edge certified again: so its
//! shape is all that tier 3 has to refuse.
//!
//! Where a hole's edges cross the rim's, the measure's question is what finds
//! it (`EdgesApart`, `geom-brep`'s `props/curved/spheroid/apart.rs`). The
//! point readers find it too on most faces. They do not at ε = 1e-6 on radii
//! 1 by 0.01, whose least radius of curvature is 100 ε, and at no ε on a face
//! of one loop, which has no other loop to be read against.
//!
//! So each row asks for a refusal and not for which. A face of one loop that
//! is thousands of ε past is refused before its measure is asked for, as one
//! with a pole that is no vertex.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom_core::{Arc2, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{Revolution, RevolveAxis};
use topo::Body;
use topo::test_support as ts;

fn tol() -> Tol {
    Tol::witness()
}

/// The heights on the unit ball of the zone's two rims and of the notch's
/// floor and top, before any is moved.
const RIMS: [f64; 2] = [0.05, 0.61];
const NOTCH: [f64; 2] = [0.13, 0.37];
/// Where the notch's two sides stand about the axis, and the end of a zone of
/// part of a turn.
const SIDES: [f64; 3] = [0.4, 1.4, 2.0];
const RATIOS: [f64; 4] = [10.0, 100.0, 0.1, 0.01];

fn revolved(chain: Vec<(Point2<f64>, Segment<f64>)>, turn: Revolution<f64>) -> Body<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![RawLoop::new(chain)]);
    let about = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let profile = profile.validate(tol()).unwrap();
    let made = sweep::revolve(&profile, about, turn, tol()).unwrap();
    made.body.into_body()
}

/// How many ε past the rim the notch stands, or short of it. Nearer than 30
/// short, a sound body may be left undecided at the least ε.
const STANDS: [(f64, bool); 5] = [
    (12.0, true),
    (90.0, true),
    (3000.0, true),
    (30.0, false),
    (3000.0, false),
];

/// The radius at a height on the unit ball.
fn out(y: f64) -> f64 {
    (1.0 - y * y).sqrt()
}

/// The ball's zone between [`RIMS`] over `turn`, less a wedge between
/// [`SIDES`] from `floor` to `top`.
fn notched(turn: Revolution<f64>, (floor, top): (f64, f64)) -> Body<f64> {
    let p = |x: f64, y: f64| Point2::new(x, y);
    let [lo, hi] = RIMS;
    let wall = Segment::Arc(Arc2 {
        centre: p(0.0, 0.0),
        radius: 1.0,
        sweep: hi.asin() - lo.asin(),
    });
    let zone = revolved(
        vec![
            (p(0.0, lo), Segment::Line),
            (p(out(lo), lo), wall),
            (p(out(hi), hi), Segment::Line),
            (p(0.0, hi), Segment::Line),
        ],
        turn,
    );
    let corners = [p(0.05, floor), p(2.0, floor), p(2.0, top), p(0.05, top)];
    let wedge = revolved(
        corners.map(|c| (c, Segment::Line)).to_vec(),
        Revolution::Partial(SIDES[1] - SIDES[0]),
    );
    let axis = UnitVec3::along(Vec3::unit_y());
    let turned = RigidMotion::rotation_about_axis(Point3::origin(), axis, SIDES[0]).unwrap();
    let wedge = topo::transform_rigid(&wedge, &turned).unwrap();
    let held = |body| ts::finished("operand", body, tol());
    let cut = topo::subtract(&held(zone), &held(wedge), tol()).unwrap();
    Body::clone(&cut.body().unwrap().body)
}

/// `body` stretched by `ratio` along the axis, each height `y` of the ball
/// moved to its `z`: every stored number that follows from a height with it.
fn moved(body: &Body<f64>, ratio: f64, heights: &[(f64, f64)]) -> Result<Body<f64>, String> {
    let axis = (Point3::origin(), Vec3::unit_y());
    let mut body = ts::stretched_along(body, axis, ratio, tol());
    let mut table = Vec::new();
    for &(y, z) in heights {
        table.push((ratio * y, ratio * z));
        table.push((out(y), out(z)));
        for side in SIDES {
            for part in [side.cos(), side.sin()] {
                table.push((out(y) * part, out(z) * part));
            }
        }
        for quarter in -4..=4 {
            let quarter = f64::from(quarter) * FRAC_PI_2;
            table.push((quarter + y.asin(), quarter + z.asin()));
            table.push((quarter - y.asin(), quarter - z.asin()));
        }
    }
    ts::restate_geometry(&mut body, |_, x| {
        let of = |a: f64| (x.abs() - a.abs()).abs() < 1e-11 * a.abs().max(1.0);
        let to = table.iter().find(|(a, _)| of(*a));
        to.map_or(x, |&(a, b)| (b / a) * x)
    });
    ts::certified_again(body, tol())
}

/// The height, on the ball, `far` ε along the stretched meridian from `y`.
fn along(y: f64, ratio: f64, far: f64) -> f64 {
    y + far * tol().eps() * out(y) / y.hypot(ratio * out(y))
}

/// Holds `body`, which `past` tells to be unsound or sound, to tier 3.
fn held(name: &str, body: &Body<f64>, past: bool) {
    let got = topo::validate_geometric(body, tol());
    assert_eq!(got.is_err(), past, "{name}: {got:?}");
}

/// Mutant: `edges_apart` not asked, at ε = 1e-6 (12 to 90 ε at 0.01).
#[test]
fn a_hole_past_its_faces_rim_is_refused_at_rest() {
    let body = notched(Revolution::Full, (NOTCH[0], NOTCH[1]));
    held("the ball", &body, false);
    for ratio in RATIOS {
        let rim = 0.9;
        for (far, past) in STANDS {
            let top = along(rim, ratio, if past { far } else { -far });
            let to = [(RIMS[1], rim), (NOTCH[0], 0.1), (NOTCH[1], top)];
            let name = format!("ratio {ratio}, rim {rim}, {far} ε, past {past}");
            let body = moved(&body, ratio, &to).unwrap_or_else(|e| panic!("{name}: {e}"));
            held(&name, &body, past);
        }
        // A hole that is past the rim whole, and crosses nothing.
        let to = [
            (RIMS[1], rim),
            (NOTCH[0], rim + 0.01),
            (NOTCH[1], rim + 0.05),
        ];
        let body = moved(&body, ratio, &to).unwrap();
        held(&format!("ratio {ratio}, rim {rim}, whole"), &body, true);
    }
}

/// Mutant: `edges_apart` not asked, or asked of two loops alone.
#[test]
fn a_spheroid_face_of_one_loop_that_crosses_itself_is_refused_at_rest() {
    let body = notched(Revolution::Partial(SIDES[2]), (NOTCH[0], 0.9));
    held("the ball", &body, false);
    for ratio in RATIOS {
        let rim = 0.4;
        for (far, past) in STANDS {
            let floor = along(rim, ratio, if past { -far } else { far });
            let to = [(RIMS[0], rim), (RIMS[1], 0.9), (NOTCH[0], floor)];
            let name = format!("ratio {ratio}, rim {rim}, {far} ε, past {past}");
            let body = moved(&body, ratio, &to).unwrap_or_else(|e| panic!("{name}: {e}"));
            held(&name, &body, past);
        }
    }
}
