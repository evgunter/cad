//! **Holes and second bosses beside a blended foot or mouth.** Every corner of
//! a boss's foot, and of a pocket's mouth, points into the face round it, so
//! the face runs on past the end of every side, and a bolt hole may stand in
//! line with a side, clear of it. What the blend takes there ends at the
//! corner, and the hole is read against that and not against the side's line.
//!
//! The volume moved is [`super::band_feet_and_mouths::moves`]'s: a feature that
//! the blend does not meet changes nothing of it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/sweep/src/blend/",
    "crates/sweep/tests/band_feet_and_mouths.rs",
    "crates/sweep/tests/band_round_turn.rs",
];

use geom_core::{Point3, Vec3};
use sweep::blend::BlendError;
use sweep::test_support::{at_rest, sketch_from_axes};
use topo::{AtRestBody, ContactRecords, validate_geometric, validate_pseudomanifold};

use super::band_feet_and_mouths::moves;
use super::band_round_turn::{Outline, VERBS, Verb, arc, edges_where, prism, tol, volume};

/// What stands on the face beside the outline.
#[derive(Clone, Copy, Debug)]
enum Feature {
    /// A hole through the block.
    Hole,
    /// A hole that ends in it.
    Blind,
    /// A boss.
    Boss,
}

/// A round of radius `r` about `(x, y)`.
fn round(x: f64, y: f64, r: f64) -> Outline {
    vec![(x - r, y, 1.0), (x + r, y, 1.0)]
}

/// A square of half-diagonal `r` about `(x, y)`, turned by `by`.
fn square(x: f64, y: f64, r: f64, by: f64) -> Outline {
    (0..4)
        .map(|k| {
            let (sin, cos) = (by + f64::from(k) * core::f64::consts::FRAC_PI_2).sin_cos();
            (x + r * cos, y + r * sin, 0.0)
        })
        .collect()
}

/// A slot of half-width `r` from `(x, y)` along by `(dx, dy)`.
fn slot((x, y): (f64, f64), (dx, dy): (f64, f64), r: f64) -> Outline {
    let long = dx.hypot(dy);
    let (nx, ny) = (-dy / long * r, dx / long * r);
    vec![
        (x - nx, y - ny, 0.0),
        (x + dx - nx, y + dy - ny, 1.0),
        (x + dx + nx, y + dy + ny, 0.0),
        (x + nx, y + ny, 1.0),
    ]
}

/// A post 2 across.
fn post() -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]
}

/// The same with one corner clipped, turned by 0.4.
fn clipped() -> Vec<(f64, f64)> {
    let (sin, cos) = 0.4_f64.sin_cos();
    [(0.0, 0.0), (1.7, 0.0), (2.0, 0.3), (2.0, 2.0), (0.0, 2.0)]
        .map(|(x, y)| (x * cos - y * sin, x * sin + y * cos))
        .to_vec()
}

/// The pose: a frame's origin and its two directions in the face's plane.
type Frame = (Point3<f64>, Vec3<f64>, Vec3<f64>);

fn poses() -> [Frame; 2] {
    let n = Vec3::new(0.3, -0.5, 0.8).normalize();
    let u = n.cross(Vec3::new(0.2, 1.0, 0.1)).normalize();
    [
        (Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
        (Point3::new(0.3, -0.2, 0.7), u, n.cross(u)),
    ]
}

/// The boss, or the pocket, over `o` on a block whose face stands at height 1
/// of the frame, with `features` on that face.
fn scene(
    (o, boss): (&[(f64, f64)], bool),
    features: &[(Outline, Feature)],
    (foot, u, v): Frame,
) -> (AtRestBody<f64>, Vec<topo::EdgeKey>) {
    let n = u.cross(v);
    let slab = |o: &Outline, from: f64, to: f64| {
        let plane = sketch_from_axes(foot + n * from, u, v, tol());
        at_rest(&prism::<f64>(o, plane, to - from), tol())
    };
    let made = |r: Result<_, _>| {
        let made: topo::boolean::BooleanResult<f64> = r.expect("FIXTURE: the scene's Booleans");
        at_rest(&made.body().expect("a body").body, tol())
    };
    let ring: Outline = o.iter().map(|&(x, y)| (x, y, 0.0)).collect();
    let block: Outline = [(-6.0, -5.0), (7.0, -5.0), (7.0, 6.0), (-6.0, 6.0)]
        .map(|(x, y)| (x, y, 0.0))
        .to_vec();
    let block = slab(&block, -2.0, 1.0);
    let mut body = if boss {
        made(topo::boolean::union(&block, &slab(&ring, 0.0, 3.0), tol()))
    } else {
        made(topo::boolean::subtract(
            &block,
            &slab(&ring, -3.0, 2.0),
            tol(),
        ))
    };
    for (at, what) in features {
        body = made(match what {
            Feature::Hole => topo::boolean::subtract(&body, &slab(at, -3.0, 4.0), tol()),
            Feature::Blind => topo::boolean::subtract(&body, &slab(at, 0.2, 4.0), tol()),
            Feature::Boss => topo::boolean::union(&body, &slab(at, 0.0, 1.6), tol()),
        });
    }
    let rim = edges_where(&body, |p| {
        ((p - foot).dot(n) - 1.0).abs() < 1e-9
            && o.iter()
                .any(|&(x, y)| (p - (foot + u * x + v * y + n)).norm() < 1e-9)
    });
    assert_eq!(rim.len(), o.len(), "FIXTURE: the whole rim");
    (body, rim)
}

/// The blend builds and moves `truth`.
fn builds(
    what: &str,
    (body, rim): &(AtRestBody<f64>, Vec<topo::EdgeKey>),
    verb: Verb,
    size: f64,
    truth: f64,
) {
    let out = verb
        .apply::<f64>(body, rim, size)
        .unwrap_or_else(|e| panic!("{what}, {verb:?} {size}: {e}"));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    validate_pseudomanifold(&out.body, &ContactRecords::default(), tol())
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let ((v0, w0), (v1, w1)) = (volume::<f64>(body), volume::<f64>(&out.body));
    assert!(
        ((v1 - v0).abs() - truth).abs() <= w0 + w1 + 1e-9,
        "{what}, {verb:?} {size}: moved {}, not {truth}",
        (v1 - v0).abs()
    );
}

/// **A block, a post and one bolt hole in line with the post's side**, far
/// off, and nearer; round, square and long; through and blind; and a second
/// boss there.
#[test]
fn a_feature_in_line_with_a_side_leaves_the_foot_to_build() {
    for (what, at) in [
        ("a round one far off", round(5.0, 0.1, 0.3)),
        ("a round one near", round(2.9, 1.9, 0.3)),
        ("a square one", square(-1.2, 2.05, 0.25, 0.3)),
        ("a long one", slot((3.0, -0.1), (1.0, 0.5), 0.2)),
        (
            "a long one along the side's line",
            slot((3.0, 0.0), (2.0, 0.0), 0.1),
        ),
    ] {
        for feature in [Feature::Hole, Feature::Blind, Feature::Boss] {
            for boss in [true, false] {
                for frame in poses() {
                    let made = scene((&post(), boss), &[(at.clone(), feature)], frame);
                    for verb in VERBS {
                        for size in [0.05, 0.4] {
                            let what = format!("{what}, {feature:?}, boss {boss}");
                            builds(&what, &made, verb, size, moves(verb, &post(), size));
                        }
                    }
                }
            }
        }
    }
}

/// **Four bolt holes round a clipped post**, each in line with a side and off
/// a corner.
#[test]
fn four_bolt_holes_round_a_post_leave_its_foot_to_build() {
    let holes: Vec<_> = [(-1.2, -0.4), (2.4, -0.6), (2.2, 3.4), (-1.9, 2.2)]
        .map(|(x, y)| (round(x, y, 0.3), Feature::Hole))
        .to_vec();
    for boss in [true, false] {
        for frame in poses() {
            let made = scene((&clipped(), boss), &holes, frame);
            for verb in VERBS {
                for size in [0.05, 0.3] {
                    builds(
                        "four holes",
                        &made,
                        verb,
                        size,
                        moves(verb, &clipped(), size),
                    );
                }
            }
        }
    }
}

/// **A hole beside the corner's own corner**: the blend's outline is mitred
/// there and comes out to `(2 + s, −s)`. A hole a hair past that point, off
/// both sides' ends, is clear; one a hair short of it is cut.
#[test]
fn a_hole_at_the_mitres_tip_is_read_against_the_mitre() {
    const SIZE: f64 = 0.4;
    // The hole's own corner toward the post, on the diagonal.
    let past = |by: f64| {
        let r = 0.2;
        let at = by / 2.0_f64.sqrt() + SIZE;
        let away = r / 2.0_f64.sqrt();
        square(
            2.0 + at + away,
            -(at + away),
            r,
            0.75 * core::f64::consts::PI,
        )
    };
    // A round one there, its nearest point the same.
    let past_round = |by: f64| {
        let out = (by + 0.2) / 2.0_f64.sqrt() + SIZE;
        round(2.0 + out, -out, 0.2)
    };
    for boss in [true, false] {
        for frame in poses() {
            for near in [&past as &dyn Fn(f64) -> Outline, &past_round] {
                let clear = scene((&post(), boss), &[(near(1e-3), Feature::Hole)], frame);
                let cut = scene((&post(), boss), &[(near(-1e-3), Feature::Hole)], frame);
                for verb in VERBS {
                    builds(
                        "past the tip",
                        &clear,
                        verb,
                        SIZE,
                        moves(verb, &post(), SIZE),
                    );
                    refuses("short of the tip", &cut, verb, SIZE);
                }
            }
        }
    }
}

/// **A hole beside a sharp corner**: the strips of a wedge's two long sides
/// end there on a mitre that slants far along them, and a hole beside that
/// slant stands in the rectangle round a strip and off the strip.
#[test]
fn a_hole_beside_a_sharp_corners_slant_leaves_the_foot_to_build() {
    let wedge = vec![(0.0, 0.0), (3.0, 0.0), (3.0, 1.2)];
    for boss in [true, false] {
        for frame in poses() {
            // The tip at the origin is mitred out along (−cos, −sin) of half
            // its angle. Each hole stands in the rectangle of one long side's
            // strip and past its slant, the one the other's mirror in the wedge.
            for (x, y) in [(-1.2, -0.08), (-1.143_9, -0.371_4)] {
                let holes = [(round(x, y, 0.05), Feature::Hole)];
                let made = scene((&wedge, boss), &holes, frame);
                for verb in VERBS {
                    builds(
                        "beside the slant",
                        &made,
                        verb,
                        0.3,
                        moves(verb, &wedge, 0.3),
                    );
                }
            }
            // And in it.
            let holes = [(round(-0.6, -0.12, 0.05), Feature::Hole)];
            let made = scene((&wedge, boss), &holes, frame);
            for verb in VERBS {
                refuses("in the mitre", &made, verb, 0.3);
            }
        }
    }
}

/// **A round hole beside a corner of the strip**, off it by a hundredth: the
/// way from the hole to the strip's middle does not part them, and the way to
/// that corner does.
#[test]
fn a_round_hole_beside_a_strips_corner_leaves_the_mouth_to_build() {
    let four = vec![
        (0.2, 0.0),
        (1.8, 0.0),
        (2.0, 0.2),
        (2.0, 1.8),
        (1.8, 2.0),
        (0.2, 2.0),
        (0.0, 1.8),
        (0.0, 0.2),
    ];
    let holes = [(round(-0.124_9, 0.128_9, 0.08), Feature::Hole)];
    for boss in [true, false] {
        for frame in poses() {
            let made = scene((&four, boss), &holes, frame);
            for verb in VERBS {
                builds(
                    "beside a clip",
                    &made,
                    verb,
                    0.054,
                    moves(verb, &four, 0.054),
                );
            }
        }
    }
}

/// **A wide hole that comes into the strip by a hundredth, between the places
/// that the sampled screen looks at**: the ring's own reading refuses it. One
/// of its two arcs stands far apart from the strip, and does not clear the
/// other.
#[test]
fn a_wide_hole_a_hundredth_into_the_strip_refuses_as_a_ring() {
    const R: f64 = 1.5;
    let (sin, cos) = 0.2_f64.sin_cos();
    let y = -(0.4 + R - 0.01);
    let hole = vec![
        (1.0 - R * cos, y - R * sin, 1.0),
        (1.0 + R * cos, y + R * sin, 1.0),
    ];
    for frame in poses() {
        let (body, rim) = scene((&post(), true), &[(hole.clone(), Feature::Hole)], frame);
        for verb in VERBS {
            let got = verb.apply::<f64>(&body, &rim, 0.4);
            assert!(
                matches!(got, Err(BlendError::RingClearance { .. })),
                "{verb:?}: {:?}",
                got.err()
            );
            let truth = moves(verb, &post(), 0.38);
            builds(
                "clear of it",
                &(body.clone(), rim.clone()),
                verb,
                0.38,
                truth,
            );
        }
    }
}

/// The blend refuses for what stands in its way.
fn refuses(what: &str, (body, rim): &(AtRestBody<f64>, Vec<topo::EdgeKey>), verb: Verb, size: f64) {
    match verb.apply::<f64>(body, rim, size) {
        Err(
            BlendError::RingClearance { .. }
            | BlendError::FaceClearance { .. }
            | BlendError::FaceClearanceUncertified { .. }
            | BlendError::WhollyInside { .. },
        ) => {}
        Err(e) => panic!("{what}, {verb:?} {size}: {e:?}"),
        Ok(_) => panic!("{what}, {verb:?} {size}: built over it"),
    }
}

/// **A feature that the strip meets refuses still**: across its outer edge,
/// wholly inside it (which an outer cycle's edges never are), and across the
/// corner where two strips meet.
#[test]
fn a_feature_in_the_strip_refuses() {
    for (what, at) in [
        ("across the outer edge", round(1.0, -0.4, 0.1)),
        ("wholly inside", round(1.0, -0.2, 0.05)),
        ("wholly inside, square", square(2.2, 1.0, 0.05, 0.3)),
        ("in the corner", round(2.2, -0.2, 0.05)),
        ("across the corner", round(2.45, -0.3, 0.1)),
        ("along the side", slot((0.3, -0.39), (1.4, 0.0), 0.05)),
    ] {
        for feature in [Feature::Hole, Feature::Blind, Feature::Boss] {
            for boss in [true, false] {
                for frame in poses() {
                    let made = scene((&post(), boss), &[(at.clone(), feature)], frame);
                    for verb in VERBS {
                        let what = format!("{what}, {feature:?}, boss {boss}");
                        refuses(&what, &made, verb, 0.4);
                    }
                }
            }
        }
    }
}

/// A slot 0.1 wide bent round the post's corner at (2, 0), its inner arc of
/// the radius `r`, from 120° short of the front side's line to 30° past it.
fn bent(r: f64) -> Outline {
    let at = |r: f64, deg: f64| {
        let (sin, cos) = deg.to_radians().sin_cos();
        (2.0 + r * cos, r * sin)
    };
    let ((a, b), (c, d)) = (at(r + 0.1, -120.0), at(r + 0.1, 30.0));
    let ((e, f), (g, h)) = (at(r, 30.0), at(r, -120.0));
    let turn = arc(150.0);
    vec![(a, b, turn), (c, d, 1.0), (e, f, -turn), (g, h, 1.0)]
}

/// **A bent slot with a corner of the blend in its crook**: the blend's
/// outline comes out to 0.5657 from the post's corner, and the slot's inner
/// arc goes round it. No one direction parts the two, and each piece of the
/// arc stands clear.
#[test]
fn a_bent_slot_round_a_corner_leaves_the_foot_to_build() {
    for frame in poses() {
        for (r, clear) in [(1.2, true), (0.58, true), (0.55, false)] {
            let made = scene((&post(), true), &[(bent(r), Feature::Hole)], frame);
            for verb in VERBS {
                let what = format!("bent at {r}");
                if clear {
                    builds(&what, &made, verb, 0.4, moves(verb, &post(), 0.4));
                } else {
                    refuses(&what, &made, verb, 0.4);
                }
            }
        }
    }
}

/// **Two sides of a post, the other two left out, say that at any size**: their
/// bands would stop over the open block. Where a second post stands nearer
/// than the size the room between them is short too, and a smaller size is no
/// help, so the end is what is told.
#[test]
fn two_sides_are_told_for_their_ends_and_not_for_a_near_post() {
    let near = square(1.0, -0.5, 0.2, core::f64::consts::FRAC_PI_4);
    for boss in [true, false] {
        for frame in poses() {
            let (foot, u, v) = frame;
            let (body, rim) = scene((&post(), boss), &[(near.clone(), Feature::Boss)], frame);
            let along = |way: Vec3<f64>, at: f64| {
                let mut side = edges_where(&body, |p| ((p - foot).dot(way) - at).abs() < 1e-9);
                side.retain(|e| rim.contains(e));
                side
            };
            let sides = [along(v, 0.0), along(u, 2.0)].concat();
            assert_eq!(sides.len(), 2, "FIXTURE: the front side and the right one");
            for verb in VERBS {
                for size in [0.05, 0.45] {
                    let e = verb.apply::<f64>(&body, &sides, size).err();
                    assert!(
                        matches!(
                            e,
                            Some(BlendError::UnbuiltEnd(
                                sweep::blend::UnbuiltEnd::FootInsideAFace { .. }
                            ))
                        ),
                        "boss {boss}, {verb:?} {size}: {e:?}"
                    );
                }
            }
        }
    }
}
