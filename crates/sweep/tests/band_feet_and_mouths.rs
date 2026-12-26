//! **The foot of a boss and the mouth of a pocket, whole, over straight
//! outlines**: the shared face lies round the outline and points in at every
//! corner that points out of the boss. The face's other edges run aslant to
//! most of the outline's, and are far off.
//!
//! # The oracle
//!
//! The section a height `h` from the face is the outline moved out by `w(h)`
//! with its corners mitred: it gains `P·w + w²·Σ tan(θᵢ/2)`, `P` the perimeter
//! and `θᵢ` the turn at each corner, less than nothing at one that points in.
//! `w = s − h` for a chamfer, `s − √(s² − (s − h)²)` for a fillet.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/sweep/src/blend/",
    "crates/sweep/tests/band_round_turn.rs",
];

use core::f64::consts::PI;

use geom_core::{Point3, Vec3};
use sweep::blend::BlendError;
use sweep::test_support::{at_rest, sketch_from_axes};
use topo::{AtRestBody, ContactRecords, validate_geometric, validate_pseudomanifold};

use super::band_round_turn::{Outline, VERBS, Verb, at_height, edges_where, prism, tol, volume};

/// `∫w` and `∫w²` over a band's height, at size 1.
fn profile(verb: Verb) -> (f64, f64) {
    match verb {
        Verb::Chamfer => (0.5, 1.0 / 3.0),
        Verb::Fillet => (1.0 - PI / 4.0, 5.0 / 3.0 - PI / 2.0),
    }
}

/// What the whole foot or mouth of `o` moves at the size `s`.
fn moves(verb: Verb, o: &[(f64, f64)], s: f64) -> f64 {
    let n = o.len();
    let side = |i: usize| (o[(i + 1) % n].0 - o[i].0, o[(i + 1) % n].1 - o[i].1);
    let round: f64 = (0..n).map(|i| side(i).0.hypot(side(i).1)).sum();
    let turns: f64 = (0..n)
        .map(|i| {
            let (a, b) = (side((i + n - 1) % n), side(i));
            let turn = (a.0 * b.1 - a.1 * b.0).atan2(a.0 * b.0 + a.1 * b.1);
            (0.5 * turn).tan()
        })
        .sum();
    let (once, twice) = profile(verb);
    round * once * s.powi(2) + turns * twice * s.powi(3)
}

/// The outlines, each with the size up to which its bands stand apart round
/// it, where a corner that points in closes them.
fn outlines() -> Vec<(&'static str, Vec<(f64, f64)>, f64)> {
    let square = |c: [f64; 4]| {
        // Clipped by `c` at each corner, from the lower right round.
        let mut o = Vec::new();
        for (k, (x, y)) in [(2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (0.0, 0.0)]
            .into_iter()
            .enumerate()
        {
            let (into, out) = [
                ((-1.0, 0.0), (0.0, 1.0)),
                ((0.0, -1.0), (-1.0, 0.0)),
                ((1.0, 0.0), (0.0, -1.0)),
                ((0.0, 1.0), (1.0, 0.0)),
            ][k];
            if c[k] == 0.0 {
                o.push((x, y));
            } else {
                o.push((x + c[k] * into.0, y + c[k] * into.1));
                o.push((x + c[k] * out.0, y + c[k] * out.1));
            }
        }
        o
    };
    vec![
        ("one clip", square([0.2, 0.0, 0.0, 0.0]), 1.0),
        ("four clips", square([0.2; 4]), 1.0),
        (
            "a skewed post",
            vec![(1.0, 0.5), (1.5, 0.8), (1.5, 3.5), (1.0, 3.5)],
            0.6,
        ),
        (
            "a post skewed the other way",
            vec![(1.0, 0.5), (1.5, 0.2), (1.5, 3.5), (1.0, 3.5)],
            0.6,
        ),
        (
            "a triangular post",
            vec![(2.0, 1.0), (4.0, 1.0), (2.5, 2.8)],
            0.6,
        ),
        (
            "a pentagonal post",
            vec![(2.0, 1.0), (3.5, 1.0), (4.0, 2.0), (3.0, 3.0), (2.0, 2.5)],
            0.6,
        ),
        (
            "an L clipped inside",
            vec![
                (0.0, 0.0),
                (2.0, 0.0),
                (2.0, 0.8),
                (1.0, 0.8),
                (0.8, 1.0),
                (0.8, 2.0),
                (0.0, 2.0),
            ],
            0.3,
        ),
        (
            "an arrow",
            vec![(0.0, 0.0), (2.0, 1.0), (0.0, 2.0), (0.6, 1.0)],
            0.3,
        ),
    ]
}

/// The boss or the pocket over `o`, on a block 13 by 11 that stands askew of
/// it by `askew`, its face at height 1 of the frame `(foot, u, v)`.
fn holds(what: &str, (o, boss): (&[(f64, f64)], bool), askew: f64, turned: bool, sizes: &[f64]) {
    let (foot, u, v) = if turned {
        let n = Vec3::new(0.3, -0.5, 0.8).normalize();
        let u = n.cross(Vec3::new(0.2, 1.0, 0.1)).normalize();
        (Point3::new(0.3, -0.2, 0.7), u, n.cross(u))
    } else {
        (
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        )
    };
    let n = u.cross(v);
    let slab = |o: &Outline, from: f64, to: f64| {
        let plane = sketch_from_axes(foot + n * from, u, v, tol());
        at_rest(&prism::<f64>(o, plane, to - from), tol())
    };
    let (sin, cos) = askew.sin_cos();
    let block: Outline = [(-6.0, -5.0), (7.0, -5.0), (7.0, 6.0), (-6.0, 6.0)]
        .into_iter()
        .map(|(x, y): (f64, f64)| (x * cos - y * sin, x * sin + y * cos, 0.0))
        .collect();
    let o_: Outline = o.iter().map(|&(x, y)| (x, y, 0.0)).collect();
    let block = slab(&block, -2.0, 1.0);
    let made = if boss {
        topo::boolean::union(&block, &slab(&o_, 0.0, 4.0), tol())
    } else {
        topo::boolean::subtract(&block, &slab(&o_, -3.0, 2.0), tol())
    };
    let body: AtRestBody<f64> = at_rest(&made.unwrap().body().expect("a body").body, tol());
    let rim = edges_where(&body, |p| {
        ((p - foot).dot(n) - 1.0).abs() < 1e-9
            && o.iter()
                .any(|&(x, y)| (p - (foot + u * x + v * y + n)).norm() < 1e-9)
    });
    assert_eq!(rim.len(), o.len(), "FIXTURE: {what}'s rim");
    for verb in VERBS {
        for &size in sizes {
            let out = verb
                .apply::<f64>(&body, &rim, size)
                .unwrap_or_else(|e| panic!("{what}, {verb:?} {size}: {e}"));
            validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            validate_pseudomanifold(&out.body, &ContactRecords::default(), tol())
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let ((v0, w0), (v1, w1)) = (volume::<f64>(&body), volume::<f64>(&out.body));
            let truth = moves(verb, o, size);
            assert!(
                ((v1 - v0).abs() - truth).abs() <= w0 + w1 + 1e-9,
                "{what}, {verb:?} {size}: moved {}, not {truth}",
                (v1 - v0).abs()
            );
        }
    }
}

#[test]
fn a_whole_foot_and_a_whole_mouth_build_over_any_outline() {
    for (what, o, limit) in outlines() {
        for boss in [true, false] {
            let what = format!("{what}, {}", if boss { "a boss" } else { "a pocket" });
            holds(&what, (&o, boss), 0.0, false, &[0.02, 0.1, 0.9 * limit]);
        }
    }
}

/// Neither how the block stands to the outline nor how both stand in space
/// changes that.
#[test]
fn a_clipped_foot_builds_on_a_block_at_any_angle_and_turned() {
    let clipped = &outlines()[0].1;
    for askew in [0.3, 0.785, 1.2] {
        holds("askew", (clipped, true), askew, false, &[0.1, 0.4]);
        holds("askew", (clipped, false), askew, false, &[0.1, 0.4]);
    }
    holds("turned", (clipped, true), 0.3, true, &[0.1, 0.4]);
    holds("turned", (clipped, false), 0.3, true, &[0.1, 0.4]);
}

/// **An edge that does cut what the blend takes refuses still**, and the
/// refusal states no distance that is none: the block's rim runs aslant past
/// the end of a square boss's side, 0.05 off it at 0.1 from its end, and on
/// behind it.
#[test]
fn an_edge_that_cuts_the_strip_aslant_refuses_and_states_no_false_distance() {
    let block: Outline = vec![
        (-6.0, -2.42, 0.0),
        (7.0, 1.48, 0.0),
        (7.0, 6.0, 0.0),
        (-6.0, 6.0, 0.0),
    ];
    let boss: Outline = vec![
        (0.0, 0.0, 0.0),
        (2.0, 0.0, 0.0),
        (2.0, 2.0, 0.0),
        (0.0, 2.0, 0.0),
    ];
    let slab = |o: &Outline, from: f64, to: f64| {
        at_rest(&prism::<f64>(o, at_height(from), to - from), tol())
    };
    let made = topo::boolean::union(&slab(&block, -2.0, 1.0), &slab(&boss, 0.0, 4.0), tol());
    let body = at_rest(&made.unwrap().body().expect("a body").body, tol());
    let foot = edges_where(&body, |p| {
        (p.z - 1.0).abs() < 1e-9 && p.x > -0.1 && p.x < 2.1 && p.y > -0.01 && p.y < 2.1
    });
    assert_eq!(foot.len(), 4, "FIXTURE: the boss's foot");
    for verb in VERBS {
        // Clear by the block's own slant, and not.
        verb.apply::<f64>(&body, &foot, 0.01).expect("clear of it");
        let e = match verb.apply::<f64>(&body, &foot, 0.1) {
            Err(e) => e,
            Ok(_) => panic!("{verb:?}: built over the block's rim"),
        };
        assert!(
            matches!(e, BlendError::FaceClearanceUncertified { .. }),
            "{verb:?}: {e:?}"
        );
        let told = e.to_string();
        assert!(!told.contains("the -"), "{told}");
        assert!(told.contains("reaches a boundary of the face"), "{told}");
    }
}

/// **Two edges alone at a sharp corner that points in**: a bar whose second
/// leg leaves the first at 60°, its two top edges in the crook, each ending
/// square at its leg's end.
#[test]
fn two_edges_in_a_sharp_crook_build() {
    let crook = (1.2_f64, 1.0_f64);
    let s60 = 0.75_f64.sqrt();
    let tip = (crook.0 + 1.0, crook.1 + 2.0 * s60);
    let bar: Outline = vec![
        (0.0, 0.0, 0.0),
        (3.0, 0.0, 0.0),
        (3.0, 1.0, 0.0),
        (crook.0, crook.1, 0.0),
        (tip.0, tip.1, 0.0),
        (tip.0 - 1.2 * s60, tip.1 + 0.6, 0.0),
    ];
    let body = at_rest(&prism::<f64>(&bar, at_height(0.0), 1.0), tol());
    let near = |p: Point3<f64>, q: (f64, f64)| (p.x - q.0).hypot(p.y - q.1) < 1e-9;
    let edges = edges_where(&body, |p| {
        (p.z - 1.0).abs() < 1e-9 && (near(p, (3.0, 1.0)) || near(p, crook) || near(p, tip))
    });
    assert_eq!(edges.len(), 2, "FIXTURE: the crook's two edges");
    // Each band's section over its edge, and what both take past both ends:
    // the mitred corner of an offset that turns by 120° the other way.
    let turn = (0.5 * 120.0_f64.to_radians()).tan();
    for verb in VERBS {
        for size in [0.02, 0.1, 0.2] {
            let out = verb
                .apply::<f64>(&body, &edges, size)
                .unwrap_or_else(|e| panic!("{verb:?} {size}: {e}"));
            validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{size}: {e:?}"));
            let (once, twice) = profile(verb);
            let truth = (1.8 + 2.0) * once * size.powi(2) + turn * twice * size.powi(3);
            let ((v0, w0), (v1, w1)) = (volume::<f64>(&body), volume::<f64>(&out.body));
            assert!(
                (v0 - v1 - truth).abs() <= w0 + w1 + 1e-9,
                "{verb:?} {size}: moved {}, not {truth}",
                v0 - v1
            );
        }
    }
}
