//! **The Boolean's result gate reads the material of edges that lie on one
//! curve**, as it reads that of edges on one line
//! (`topo`'s `gate_reads_coincident_wedges`): each bounds its own wedge of
//! material (D1), so a result whose wedges overlap along a circle refuses
//! `CoincidentWedges`, and one whose wedges touch only there is built.
//!
//! Four sheets meet along a circle where one operand's rim is the other's
//! crease. The material pairs them into edges there, and the join pairs each
//! operand's sheets with the other's. The volume comes out right either way,
//! and tier 3 passes both.
//!
//! Each pose is asked at four poles, which place the balls' seams and no part
//! of the shape.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled, brick, finished, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanErrorKind, BooleanResult, WedgeFault, WedgeRun};

use crate::common::oracles::{ball_volume, cap_volume};

type Solid = AtRestBody<f64>;

const POLES: [(&str, Vec3<f64>); 4] = [
    ("x", Vec3::new(1.0, 0.0, 0.0)),
    ("y", Vec3::new(0.0, 1.0, 0.0)),
    ("z", Vec3::new(0.0, 0.0, 1.0)),
    ("aslant", Vec3::new(0.48, 0.6, 0.64)),
];

/// The radius of a ball that meets its twin 0.2 along `y` from it in a circle
/// of radius [`CREASE`]: `√(0.8² + 0.1²)`.
const TWIN: f64 = 0.806_225_774_829_855;
/// The radius of the twins' crease, and of the tool's rim on it.
const CREASE: f64 = 0.8;

fn tol() -> Tol {
    Tol::witness()
}

fn ball(r: f64, y: f64, pole: Vec3<f64>) -> Solid {
    let ball = ball_poled(r, Vec3::new(0.0, y, 0.0), pole, tol());
    finished("a ball", ball, tol())
}

/// The full revolve about `y` of the polygon through `profile`, each point
/// `(radius, y)`.
fn turned(profile: &[(f64, f64)]) -> Solid {
    let profile = profile
        .iter()
        .map(|&(r, y)| (Point2::new(r, y), 0.0))
        .collect();
    let body = revolved_about_y(profile, Revolution::Full, tol());
    finished("a turned body", body, tol())
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Solid {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn built(what: &str, out: Result<BooleanResult<f64>, BooleanError>) -> Solid {
    match out {
        Ok(BooleanResult::Body(out)) => out.body,
        other => panic!("{what}: wanted a body, got {other:?}"),
    }
}

/// `out` refuses the overlap along the circle of radius [`CREASE`] about `y`
/// at height `y`.
fn assert_overlap(what: &str, y: f64, out: Result<BooleanResult<f64>, BooleanError>) {
    let Err(BooleanError::CoincidentWedges {
        fault: WedgeFault::Overlap { edges: [a, b] },
        run: WedgeRun::Curve { at },
    }) = out
    else {
        panic!("{what}: wanted an overlap along a curve, got {out:?}");
    };
    assert_ne!(a, b, "{what}: two edges");
    let at: Vec<f64> = at
        .trim_matches(['(', ')'])
        .split(", ")
        .map(|c| c.parse().unwrap_or_else(|e| panic!("{what}: {at}: {e}")))
        .collect();
    let [px, py, pz] = at[..] else {
        panic!("{what}: {at:?} is no point");
    };
    assert!(
        (px.hypot(pz) - CREASE).abs() < 1e-9 && (py - y).abs() < 1e-9,
        "{what}: {at:?} is off the crease"
    );
}

/// **Two pieces joined along a circle refuse.** The lens of two balls about
/// `y = 0.1` and `y = 0.3`, less the cone that stands on its crease: the
/// cone's side leaves the crease inside the lower ball, so what is left is
/// the cap below the crease and the crescent outside the cone, which touch
/// along the crease alone. The join makes them one solid.
#[test]
fn a_lens_less_a_cone_on_its_crease_refuses_the_overlap() {
    let cone = turned(&[(0.0, 0.2), (CREASE, 0.2), (0.0, 1.2)]);
    for (pole, dir) in POLES {
        let (low, high) = (ball(TWIN, 0.1, dir), ball(TWIN, 0.3, dir));
        for (order, a, b) in [("low ∩ high", &low, &high), ("high ∩ low", &high, &low)] {
            let what = format!("the balls poled on {pole}, {order}");
            let lens = built(&what, topo::intersect(a, b, tol()));
            let what = format!("{what}, less the cone");
            assert_overlap(&what, 0.2, topo::subtract(&lens, &cone, tol()));
        }
    }
}

/// **The same crease met from outside.** Two balls united, less a tube whose
/// outer rim is their crease. Poled on `z` it refuses `TornComponent` first: the
/// lower ball also crosses the tube's flat base, in a circle that meets no edge
/// of either body, and the join leaves such a circle uncut. The tube's part
/// inside the ball is then still joined to the rest of it
/// (`work/germ/a-post-less-a-ball-poled-off-its-axis-finishes-with-a-negative-volume.md`).
/// Poled on the others the circle is cut.
#[test]
fn two_balls_less_a_tube_on_their_crease_refuse_the_overlap() {
    let tube = turned(&[(0.3, 0.2), (CREASE, 0.2), (CREASE, 0.7), (0.3, 0.7)]);
    for (pole, dir) in POLES {
        let what = format!("the balls poled on {pole}");
        let (low, high) = (ball(TWIN, 0.6, dir), ball(TWIN, 0.8, dir));
        let both = built(&what, topo::union(&low, &high, tol()));
        let out = topo::subtract(&both, &tube, tol());
        let what = format!("{what}, less the tube");
        if pole == "z" {
            let torn = BooleanErrorKind::TornComponent;
            assert_eq!(out.err().map(|e| e.kind()), Some(torn), "{what}");
        } else {
            assert_overlap(&what, 0.7, out);
        }
    }
}

/// **Two solids that touch only along a circle are built.** A block whose top
/// is dimpled by the unit ball, and the ball's part above that top: the part
/// stands on the dimple's rim with nothing under it. Four sheets meet along
/// the rim, and no two edges' wedges there overlap.
///
/// The union has no record of the touch along the rim, so tier 3′ is not
/// asked here
/// (`work/heldrecords/a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair.md`).
#[test]
fn a_cap_standing_on_the_rim_of_its_own_dimple_is_built() {
    const TOP: f64 = -0.4;
    let cap = cap_volume(1.0, 1.0 + TOP);
    let want = 4.0 * 4.0 * 1.5 - cap + (ball_volume(1.0) - cap);
    let over = block((-6.0, 6.0), (TOP, 6.0), (-6.0, 6.0));
    let slab = block((-2.0, 2.0), (TOP - 1.5, TOP), (-2.0, 2.0));
    for (pole, dir) in POLES {
        let ball = ball(1.0, 0.0, dir);
        let what = format!("the ball poled on {pole}");
        let part = built(&what, topo::intersect(&ball, &over, tol()));
        let dimpled = built(&what, topo::subtract(&slab, &ball, tol()));
        for (order, a, b) in [
            ("part ∪ block", &part, &dimpled),
            ("block ∪ part", &dimpled, &part),
        ] {
            let what = format!("{what}, {order}");
            let out = built(&what, topo::union(a, b, tol()));
            assert_eq!(out.solids().count(), 2, "{what}: solids");
            let read = topo::test_support::pinned_volume(&what, &out, tol());
            let slack = read.volume_pad + 1e-9 * want;
            assert!(
                (read.volume - want).abs() <= slack && slack < 1e-6,
                "{what}: volume {}, not {want} within {slack}",
                read.volume
            );
        }
    }
}

/// **A lens less a drum on its crease is two caps apart**, and keeps building:
/// the drum takes everything between its two planes, so nothing is left at
/// the crease but the lower cap's own rim.
#[test]
fn a_lens_less_a_drum_on_its_crease_is_two_caps() {
    let drum = turned(&[(0.0, 0.2), (CREASE, 0.2), (CREASE, 0.4), (0.0, 0.4)]);
    // The lens is two caps of the twins, each to its own crown.
    let half = cap_volume(TWIN, TWIN - 0.1);
    let above = cap_volume(TWIN, 0.1 + TWIN - 0.4);
    let want = half + above;
    // Poled on `x` and `z` it refuses
    // (`work/germ/a-post-less-a-ball-poled-off-its-axis-finishes-with-a-negative-volume.md`).
    for (pole, dir) in [POLES[1], POLES[3]] {
        let what = format!("the balls poled on {pole}");
        let (low, high) = (ball(TWIN, 0.1, dir), ball(TWIN, 0.3, dir));
        let lens = built(&what, topo::intersect(&low, &high, tol()));
        let out = built(&what, topo::subtract(&lens, &drum, tol()));
        assert_eq!(out.solids().count(), 2, "{what}: solids");
        let read = topo::test_support::pinned_volume(&what, &out, tol());
        let slack = read.volume_pad + 1e-9 * PI;
        assert!(
            (read.volume - want).abs() <= slack && slack < 1e-6,
            "{what}: volume {}, not {want} within {slack}",
            read.volume
        );
    }
}

/// **Two rims a few ε apart that the operation does not touch are carried
/// into its result.** A drum and a ring round the top of it, their nearest
/// rims `gap` apart, and a block far off, which alone is cut.
///
/// Red where the gate refuses every two curved edges whose meeting it does
/// not read.
#[test]
fn a_bystanders_rims_in_band_are_carried() {
    let tol = tol();
    let drum = turned(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    let far = block((9.0, 11.0), (0.0, 2.0), (-1.0, 1.0));
    let bite = block((10.0, 12.0), (1.0, 3.0), (-2.0, 2.0));
    for gap in [1.5, 9.0] {
        let inner = 1.0 + gap * tol.eps();
        let ring = turned(&[(inner, 1.0), (2.0, 1.0), (2.0, 2.0), (inner, 2.0)]);
        let mut all = topo::Body::clone(&drum);
        for part in [&ring, &far] {
            topo::graft_disjoint_all_keyed(&mut all, part).unwrap();
        }
        let all = topo::Assembled::of_solids(all);
        let all = topo::finish_assembled(all, tol).unwrap().body;
        for (what, out, taken) in [
            ("less", topo::subtract(&all, &bite, tol), 2.0),
            ("with", topo::union(&all, &bite, tol), 2.0 - 16.0),
        ] {
            let what = format!("{gap} ε apart, {what} the bite");
            let out = built(&what, out);
            assert_eq!(out.solids().count(), 3, "{what}");
            let read = topo::test_support::pinned_volume(&what, &out, tol);
            let want = PI + 3.0 * PI + 8.0 - taken;
            assert!(
                (read.volume - want).abs() < read.volume_pad + 1e-4,
                "{what}: volume {}, not {want}",
                read.volume
            );
        }
    }
}
