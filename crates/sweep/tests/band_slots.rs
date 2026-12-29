//! **A slot's two sides stand a half turn apart**, joined by its round end,
//! and which way their strips run decides whether the width between them is a
//! question. Round the slot's mouth, over the block, they run away from each
//! other and any size goes; over a bar as wide as the slot they run toward
//! each other and meet at half its width (`blend::strips`). The volumes are
//! those of [`super::band_feet_and_mouths`] and [`super::band_round_turn`].

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/sweep/src/blend/",
    "crates/sweep/tests/band_feet_and_mouths.rs",
    "crates/sweep/tests/band_round_turn.rs",
];

use geom_core::{Point3, Vec3};
use sweep::blend::{BlendError, UnbuiltEnd};
use sweep::test_support::{at_rest, sketch_from_axes};
use topo::validate_geometric;

use super::band_feet_and_mouths::{block, holds, stands};
use super::band_round_turn::{Outline, VERBS, arc, edges_where, moves_by, prism, tol};

/// A straight slot 0.8 wide with round ends of the bulge `end`.
fn slot_ended(end: f64) -> Outline {
    vec![
        (0.0, 0.0, 0.0),
        (1.0, 0.0, end),
        (1.0, 0.8, 0.0),
        (0.0, 0.8, end),
    ]
}

/// The slot whose ends turn by a half turn exactly.
fn slot() -> Outline {
    slot_ended(1.0)
}

/// A slot 0.8 wide that goes a quarter round the origin.
fn curved() -> Outline {
    vec![
        (2.8, 0.0, arc(90.0)),
        (0.0, 2.8, 1.0),
        (0.0, 2.0, -arc(90.0)),
        (2.0, 0.0, 1.0),
    ]
}

#[test]
fn a_slots_whole_mouth_and_foot_build_past_half_its_width() {
    for (what, o) in [
        ("a straight slot", slot()),
        // `tan(180°/4)`, a rounding short of the half turn.
        (
            "its ends drawn by their angle",
            slot_ended(1.0_f64.next_down()),
        ),
        ("a curved slot", curved()),
    ] {
        for boss in [true, false] {
            for turned in [true, false] {
                let sizes = [0.1, 0.45, 0.7];
                holds(what, (&o, boss), &block(0.3), turned, &sizes);
            }
        }
    }
}

/// Three poses of a sketch plane.
fn poses() -> [(Point3<f64>, Vec3<f64>, Vec3<f64>); 3] {
    [
        (Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0)),
        (Vec3::new(0.3, -0.5, 0.8), Vec3::new(0.2, 1.0, 0.1)),
        (Vec3::new(-0.7, 0.2, -0.4), Vec3::new(0.1, 0.3, 1.0)),
    ]
    .map(|(n, y)| {
        let n = n.normalize();
        let u = y.cross(n).normalize();
        (Point3::new(0.3, -0.2, 0.7), u, n.cross(u))
    })
}

/// **A slot open at one side of a plate**: the chain is its two sides and the
/// round end between, cut off at the plate's front, and neither end square
/// where the front runs aslant.
#[test]
fn a_slot_in_a_plates_side_builds_past_half_its_width() {
    for slant in [0.0, 0.5] {
        // The slot runs up from the front, 0.8 wide, its round end on top.
        let o: Outline = vec![
            (-3.0, -3.0 * slant, 0.0),
            (-0.4, -0.4 * slant, 0.0),
            (-0.4, 1.2, -1.0),
            (0.4, 1.2, 0.0),
            (0.4, 0.4 * slant, 0.0),
            (3.0, 3.0 * slant, 0.0),
            (3.0, 5.0, 0.0),
            (-3.0, 5.0, 0.0),
        ];
        for (foot, u, v) in poses() {
            let n = u.cross(v);
            let body = at_rest(
                &prism::<f64>(&o, sketch_from_axes(foot, u, v, tol()), 1.5),
                tol(),
            );
            let run = edges_where(&body, |p| {
                let p = p - foot;
                (p.dot(n) - 1.5).abs() < 1e-9
                    && o[1..5]
                        .iter()
                        .any(|&(x, y, _)| (p - u * x - v * y - n * 1.5).norm() < 1e-9)
            });
            let run: Vec<_> = run
                .into_iter()
                .filter(|&e| {
                    let (a, b) = body.edge_vertices(e).unwrap();
                    let across = |v| (super::band_round_turn::point(&body, v) - foot).dot(u);
                    (across(a) + across(b)).abs() > 0.7
                        || super::band_round_turn::point(&body, a)
                            .distance(super::band_round_turn::point(&body, b))
                            < 0.81
                })
                .collect();
            assert_eq!(run.len(), 3, "FIXTURE: two sides and the round end");
            for verb in VERBS {
                for size in [0.1, 0.45, 0.6] {
                    let what = format!("slant {slant}, {verb:?} {size}");
                    let out = verb
                        .apply::<f64>(&body, &run, size)
                        .unwrap_or_else(|e| panic!("{what}: {e}"));
                    validate_geometric(&out.body, tol())
                        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                    let truth = verb.moves_along(&o, &|i| (1..4).contains(&i), size, 1.0);
                    moves_by::<f64>(&what, &body, &out, truth);
                }
            }
        }
    }
}

/// **A bar with round ends still closes at half its width**, in every pose.
#[test]
fn a_bar_as_wide_as_the_slot_closes_at_half_its_width() {
    for o in [slot(), curved()] {
        for (foot, u, v) in poses() {
            let n = u.cross(v);
            let body = at_rest(
                &prism::<f64>(&o, sketch_from_axes(foot, u, v, tol()), 1.5),
                tol(),
            );
            let rim = edges_where(&body, |p| ((p - foot).dot(n) - 1.5).abs() < 1e-9);
            assert_eq!(rim.len(), 4, "FIXTURE: the rim");
            for verb in VERBS {
                verb.apply::<f64>(&body, &rim, 0.19).expect("room for it");
                let e = match verb.apply::<f64>(&body, &rim, 0.41) {
                    Err(e) => e,
                    Ok(_) => panic!("{verb:?}: built past the middle"),
                };
                assert!(
                    matches!(
                        e,
                        BlendError::FaceClearanceUncertified { .. }
                            | BlendError::FaceClearance { .. }
                            | BlendError::SpineIrregular { .. }
                            | BlendError::RadiusHeadroom { .. }
                            | BlendError::UnbuiltEnd(UnbuiltEnd::FaceCloses { .. })
                    ),
                    "{verb:?}: {e:?}"
                );
            }
        }
    }
}

/// A slot 0.2 wide that goes `deg` degrees round the origin at the radius 1,
/// so that its two round ends face each other over the gap it leaves.
fn nearly_a_ring(deg: f64) -> Outline {
    let (sin, cos) = deg.to_radians().sin_cos();
    vec![
        (1.1, 0.0, arc(deg)),
        (1.1 * cos, 1.1 * sin, 1.0),
        (0.9 * cos, 0.9 * sin, -arc(deg)),
        (0.9, 0.0, 1.0),
    ]
}

/// **Two round ends that face each other** close at half the gap between
/// them: just under it the whole mouth and the whole foot build, and just over
/// it the refusal says so, however little the two overlap.
#[test]
fn a_curved_slots_two_round_ends_close_where_they_meet() {
    for deg in [300.0_f64, 310.0] {
        let o = nearly_a_ring(deg);
        let room = (deg / 2.0).to_radians().sin() - 0.1;
        for boss in [true, false] {
            for turned in [true, false] {
                holds(
                    "round ends",
                    (&o, boss),
                    &block(0.3),
                    turned,
                    &[room - 1e-4],
                );
                let (body, rim) = stands((&o, boss), &block(0.3), turned);
                for verb in VERBS {
                    for over in [1e-4, 1e-3] {
                        let what = format!("{deg}, boss {boss}, turned {turned}, {verb:?} {over}");
                        match verb.apply::<f64>(&body, &rim, room + over) {
                            Err(
                                BlendError::FaceClearance { .. }
                                | BlendError::FaceClearanceUncertified { .. },
                            ) => {}
                            Err(e) => panic!("{what}: {e:?}"),
                            Ok(_) => panic!("{what}: built over the other end"),
                        }
                    }
                }
            }
        }
    }
}

/// **A boss with one flat end, that end left out**: its two sides' bands would
/// stop over the open block, which builds at no size. That is what the refusal
/// says at any size, and past half the width too, where the two sides stand
/// nearer than both setbacks: a smaller size would not help, and the edge left
/// out does.
#[test]
fn a_flat_end_left_out_is_told_and_not_the_room_between_the_sides() {
    let o: Outline = vec![
        (0.0, 0.0, 0.0),
        (1.5, 0.0, 1.0),
        (1.5, 0.8, 0.0),
        (0.3, 0.8, 0.0),
    ];
    for boss in [true, false] {
        for turned in [true, false] {
            let (body, rim) = stands((&o, boss), &block(0.3), turned);
            let flat = as_long(&body, &rim, 0.3_f64.hypot(0.8));
            let left: Vec<_> = rim.iter().copied().filter(|e| !flat.contains(e)).collect();
            assert_eq!(left.len(), 3, "FIXTURE: all but the flat end");
            for verb in VERBS {
                for size in [0.1, 0.45, 0.7] {
                    verb.apply::<f64>(&body, &rim, size).expect("all of it");
                    let e = verb.apply::<f64>(&body, &left, size).err();
                    assert!(
                        matches!(
                            e,
                            Some(BlendError::UnbuiltEnd(UnbuiltEnd::FootInsideAFace { .. }))
                        ),
                        "boss {boss}, turned {turned}, {verb:?} {size}: {e:?}"
                    );
                }
            }
        }
    }
}

/// Two posts with a rib 0.4 thick between them whose two sides bulge, the
/// posts' walls along the arcs' radii where the rib meets them, so that a band
/// along an arc can end on them. The arcs are sides 2 and 8.
fn ribbed() -> Outline {
    let (reach, half, bulge) = (0.8, 0.2, 0.1_f64);
    let (sin, cos) = (2.0 * bulge.atan()).sin_cos();
    // The arc's radius at its end, from its centre.
    let (x, y) = (1.0 + reach * sin, half + reach * cos);
    vec![
        (-x - 1.0, -y, 0.0),
        (-x, -y, 0.0),
        (-1.0, -half, bulge),
        (1.0, -half, 0.0),
        (x, -y, 0.0),
        (x + 1.0, -y, 0.0),
        (x + 1.0, y, 0.0),
        (x, y, 0.0),
        (1.0, half, bulge),
        (-1.0, half, 0.0),
        (-x, y, 0.0),
        (-x - 1.0, y, 0.0),
    ]
}

/// The edges of `rim` whose ends stand `span` apart.
fn as_long(body: &topo::AtRestBody<f64>, rim: &[topo::EdgeKey], span: f64) -> Vec<topo::EdgeKey> {
    let at = |v| super::band_round_turn::point(body, v);
    let long = |e| {
        let (a, b) = body.edge_vertices(e).unwrap();
        at(a).distance(at(b))
    };
    let mut found = rim.to_vec();
    found.retain(|&e| (long(e) - span).abs() < 1e-9);
    found
}

/// **The two bulging sides of a rib are no two ends that face each other**: each
/// holds the point of its circle nearest the other's centre, and what is
/// between them is the rib. Their strips run apart, and they build.
#[test]
fn a_ribs_two_bulging_sides_build() {
    let o = ribbed();
    for boss in [true, false] {
        for turned in [true, false] {
            let (body, rim) = stands((&o, boss), &block(0.3), turned);
            let sides = as_long(&body, &rim, 2.0);
            assert_eq!(sides.len(), 2, "FIXTURE: the rib's two sides");
            for verb in VERBS {
                for size in [0.02, 0.1] {
                    let what = format!("rib, boss {boss}, turned {turned}, {verb:?} {size}");
                    let out = verb
                        .apply::<f64>(&body, &sides, size)
                        .unwrap_or_else(|e| panic!("{what}: {e}"));
                    validate_geometric(&out.body, tol())
                        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                    let truth = verb.moves_along(&o, &|i| i == 2 || i == 8, size, -1.0);
                    moves_by::<f64>(&what, &body, &out, truth);
                }
            }
        }
    }
}

/// **A barrel's two bulging sides say what stops them**, which is how their
/// flat ends stand and not the room between the two.
#[test]
fn a_barrels_two_bulging_sides_refuse_for_their_ends() {
    let o: Outline = vec![
        (-1.0, -0.2, 0.1),
        (1.0, -0.2, 0.0),
        (1.0, 0.2, 0.1),
        (-1.0, 0.2, 0.0),
    ];
    for boss in [true, false] {
        for turned in [true, false] {
            let (body, rim) = stands((&o, boss), &block(0.3), turned);
            let sides = as_long(&body, &rim, 2.0);
            assert_eq!(sides.len(), 2, "FIXTURE: the barrel's two sides");
            for verb in VERBS {
                for size in [0.02, 0.1] {
                    let e = verb.apply::<f64>(&body, &sides, size).err();
                    assert!(
                        matches!(
                            e,
                            Some(BlendError::UnbuiltEnd(UnbuiltEnd::ObliqueEndFace { .. }))
                        ),
                        "boss {boss}, turned {turned}, {verb:?} {size}: {e:?}"
                    );
                }
            }
        }
    }
}
