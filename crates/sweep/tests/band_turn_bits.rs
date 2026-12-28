//! **What two bands take beside a corner is met before anything is carved**
//! (`reach::turn_reach`): a blind hole that ends in it, or a bit of material
//! that floats in what a band fills, is in neither band's reach over its own
//! edge, and the finished body need not say that it stands outside. The poses
//! are what a sweep over random outlines built wrong in silence while a
//! band's reach at a corner was cut by the other wall's carrier.
//!
//! # The oracle
//!
//! The outline inset at the bit's own height, or the mesh of the same blend
//! without the bit, says which poses are taken. Here a hole is held to a
//! refusal by the reach, and a bit that floats, which is a solid of its own, to
//! an overlap that the blend says it made. The same bit out of what goes or is
//! added is held to a body whose volume is the blend's without it, less or plus
//! the bit's own.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/sweep/src/blend/",
    "crates/sweep/tests/band_round_turn.rs",
    "crates/sweep/tests/common/",
];

use geom_core::{Point3, Vec3};
use sweep::blend::{BlendError, UnbuiltEnd};
use sweep::test_support::{at_rest, sketch_from_axes};
use topo::{AtRestBody, ContactRecords, EdgeKey, validate_geometric, validate_pseudomanifold};

use crate::common::beside::{Said, said};

use super::band_round_turn::{Outline, Verb, at_height, edges_where, prism, tol, volume};

/// Half a bit's side.
const HALF: f64 = 0.001;

/// Where the outline's rim is; it is at height 1 throughout.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    /// The top of a plate.
    Plate,
    /// The mouth of a pocket in a block.
    Mouth,
    /// The floor of one.
    Floor,
    /// The foot of a boss on one.
    Foot,
}
use Of::{Floor, Foot, Mouth, Plate};

impl Of {
    /// Whether its bands add material.
    fn fills(self) -> bool {
        matches!(self, Floor | Foot)
    }

    fn body(self, o: &Outline) -> AtRestBody<f64> {
        let slab = |o: &Outline, from: f64, to: f64| {
            at_rest(&prism::<f64>(o, at_height(from), to - from), tol())
        };
        let block = |to: f64| slab(&square(0.0, 0.0, 4.0), 0.0, to);
        match self {
            Plate => slab(o, 0.0, 1.0),
            Mouth => less(&block(1.0), &slab(o, 0.4, 2.0)),
            Floor => less(&block(2.0), &slab(o, 1.0, 3.0)),
            Foot => {
                // Wide, since the clearance screen reads a strip of the block's
                // top far past an edge's end
                // (`a-concave-rim-round-a-skewed-boss-refuses-clearance-at-a-gap-below-minus-its-setback`).
                let block = slab(&square(0.5, 0.5, 6.5), 0.0, 1.0);
                let made = topo::boolean::union(&block, &slab(o, 0.5, 2.0), tol()).unwrap();
                at_rest(&made.body().expect("a body").body, tol())
            }
        }
    }

    /// `body` with the bit at `(x, y)` whose near face is at height `z`: a
    /// blind hole up from below, or a cube that floats over the face. With
    /// it, the volume it takes or adds.
    fn with_bit(
        self,
        body: &AtRestBody<f64>,
        (x, y, z): (f64, f64, f64),
    ) -> (AtRestBody<f64>, f64) {
        let at = |from: f64, to: f64| {
            at_rest(
                &prism::<f64>(&square(x, y, HALF), at_height(from), to - from),
                tol(),
            )
        };
        let foot = 4.0 * HALF * HALF;
        if self.fills() {
            let made = topo::boolean::union(body, &at(z, z + 2.0 * HALF), tol()).unwrap();
            let body = at_rest(&made.body().expect("a body").body, tol());
            (body, 2.0 * HALF * foot)
        } else {
            (less(body, &at(-0.5, z)), -z * foot)
        }
    }
}

fn square(x: f64, y: f64, h: f64) -> Outline {
    vec![
        (x - h, y - h, 0.0),
        (x + h, y - h, 0.0),
        (x + h, y + h, 0.0),
        (x - h, y + h, 0.0),
    ]
}

fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let made = topo::boolean::subtract(a, b, tol()).unwrap();
    at_rest(&made.body().expect("a body").body, tol())
}

/// The rim of `o` at height 1.
fn rim(body: &AtRestBody<f64>, o: &Outline) -> Vec<EdgeKey> {
    let rim = edges_where(body, |p| {
        (p.z - 1.0).abs() < 1e-9
            && o.iter()
                .any(|&(x, y, _)| (p.x - x).abs() < 1e-9 && (p.y - y).abs() < 1e-9)
    });
    assert_eq!(rim.len(), o.len(), "FIXTURE: the outline's rim");
    rim
}

/// Holds one pose: `bit` is met by the reach, which refuses a hole and says of
/// another solid that the fill overlaps it, and at `clear` of the size from the
/// face the same bit is carried through, with nothing said.
fn is_read(of: Of, verb: Verb, size: f64, o: &Outline, bit: (f64, f64, f64)) {
    let what = format!("{of:?}, {verb:?} {size}, a bit at {bit:?}");
    let plain = of.body(o);
    let out = match verb.apply::<f64>(&plain, &rim(&plain, o), size) {
        Ok(out) => out,
        // Another corner of the outline is near tangent, whose seam a coarse
        // tolerance does not certify.
        Err(BlendError::UnbuiltEnd(UnbuiltEnd::SeamUnread { .. })) if tol().eps() > 1e-8 => return,
        Err(e) => panic!("{what}: without it: {e}"),
    };

    let (body, _) = of.with_bit(&plain, bit);
    let got = verb.apply::<f64>(&body, &rim(&body, o), size);
    let got = got.map(|out| said(&out.made));
    let met = match &got {
        Ok(told) => of.fills() && *told == Said::Overlap,
        Err(why) => {
            !of.fills()
                && matches!(
                    why,
                    BlendError::FaceClearance { .. }
                        | BlendError::FaceClearanceUncertified { .. }
                        | BlendError::WhollyInside { .. }
                )
        }
    };
    assert!(met, "{what}: {got:?}");

    let off = if of.fills() { 1.3 * size } else { -1.3 * size };
    let (body, adds) = of.with_bit(&plain, (bit.0, bit.1, 1.0 + off));
    let kept = verb
        .apply::<f64>(&body, &rim(&body, o), size)
        .unwrap_or_else(|e| panic!("{what}: out of the way: {e}"));
    assert_eq!(said(&kept.made), Said::Clear, "{what}: out of the way");
    validate_geometric(&kept.body, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    // It refuses a hole's end that stands outside, which the other passes.
    validate_pseudomanifold(&kept.body, &ContactRecords::default(), tol())
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let ((v0, w0), (v1, w1)) = (volume::<f64>(&out.body), volume::<f64>(&kept.body));
    assert!(
        (v1 - v0 - adds).abs() <= w0 + w1 + 1e-12,
        "{what}: the bit moved {}, not {adds}",
        v1 - v0
    );
}

#[test]
fn a_blind_hole_beside_a_round_corner_is_read() {
    is_read(
        Plate,
        Verb::Fillet,
        0.137803,
        &vec![
            (0.902123, 0.133136, 0.12939),
            (0.071635, 1.096969, 0.0),
            (-0.3812, 0.793429, -0.42301),
            (-0.790093, 0.339192, 0.640241),
            (-0.529609, -0.811652, 0.0),
        ],
        (-0.749707, 0.314839, 0.958659),
    );
    is_read(
        Plate,
        Verb::Fillet,
        0.56,
        &vec![
            (0.050983, 1.524097, 0.0),
            (-1.443336, -0.233646, -0.101002),
            (-0.77865, -1.284503, -0.157721),
            (0.642273, -1.324278, 1.17785),
        ],
        (-0.235286, -0.885586, 0.972),
    );
    is_read(
        Plate,
        Verb::Chamfer,
        0.269797,
        &vec![
            (1.098357, 1.014277, 0.603401),
            (-0.055294, 0.755625, 0.0),
            (-0.931072, 0.705446, -0.356778),
            (-1.071015, -0.282572, 0.182031),
            (-0.322106, -1.175417, 0.977958),
        ],
        (-0.299869, -1.1346, 0.928656),
    );
}

/// **The other wall of a corner that points out bounds a band only so far**
/// (`reach::walls_near`): not past where the two carriers cross again, nor
/// past the far end of either edge.
#[test]
fn a_wall_of_a_corner_that_points_out_bounds_a_band_only_near_it() {
    // The arc's circle comes back across the first side's line.
    is_read(
        Plate,
        Verb::Fillet,
        0.267522,
        &vec![
            (0.830142, 0.112724, 0.0),
            (-0.187722, 0.575877, 0.0),
            (-0.133914, -1.419838, 0.849808),
        ],
        (-0.0773, 0.3458, 0.9817),
    );
    // The arc is short, and its circle runs on past its far end.
    is_read(
        Plate,
        Verb::Chamfer,
        0.0886,
        &vec![
            (-1.1667, 0.504, 0.0),
            (-0.3506, -0.4895, 0.0),
            (0.0201, -1.4152, 0.4447),
        ],
        (0.0648, -1.0173, 0.9889),
    );
}

/// **Along a straight side, far from any corner**: an arched plate with one
/// clipped corner. The arch's circle cuts across the side beside it, whose
/// band goes on past it.
#[test]
fn a_blind_hole_along_a_side_beside_an_arch_is_read() {
    is_read(
        Plate,
        Verb::Chamfer,
        0.08,
        &vec![
            (0.0, 0.0, 0.0),
            (1.8, 0.0, 0.0),
            (2.0, 0.2, 0.0),
            (2.0, 2.0, 0.5),
            (0.0, 2.0, 0.0),
        ],
        (1.97, 0.45, 0.99),
    );
}

/// Between two straight sides too: at a plate's corner that points in, and
/// at a pocket's mouth, whose corners do seen from the block.
#[test]
fn a_blind_hole_past_a_straight_inward_corner_is_read() {
    is_read(
        Plate,
        Verb::Fillet,
        0.053772,
        &vec![
            (1.410785, 0.440765, 0.749856),
            (0.453914, 1.18332, 0.0),
            (-0.971927, 0.037472, 0.0),
            (-0.560619, -0.197338, 0.0),
            (0.112567, -1.114274, 0.120898),
        ],
        (-0.561808, -0.161986, 0.998692),
    );
    is_read(
        Mouth,
        Verb::Chamfer,
        0.182478,
        &vec![
            (0.931219, 0.879649, 0.0),
            (-0.953542, 0.198276, 0.0),
            (-0.218319, -0.903147, 0.0),
            (0.354998, -0.521003, 0.0),
            (0.500662, -0.282966, 0.600425),
        ],
        (-1.003606, 0.263712, 0.96953),
    );
    // An L of two arms, both verbs.
    let ell = vec![
        (0.0, 0.0, 0.0),
        (2.0, 0.0, 0.0),
        (2.0, 1.0, 0.0),
        (1.0, 1.0, 0.0),
        (1.0, 2.0, 0.0),
        (0.0, 2.0, 0.0),
    ];
    for verb in [Verb::Fillet, Verb::Chamfer] {
        is_read(Plate, verb, 0.2, &ell, (0.95, 0.95, 0.98));
    }
}

#[test]
fn a_bit_floating_in_what_a_corner_fills_is_read() {
    is_read(
        Foot,
        Verb::Chamfer,
        0.053284,
        &vec![
            (0.853992, 0.674521, -0.060178),
            (0.235182, 0.515428, 0.960122),
            (-0.792438, -0.398444, 0.163862),
            (0.318152, -0.561252, 0.72649),
        ],
        (0.174762, 0.609671, 1.005749),
    );
    is_read(
        Floor,
        Verb::Fillet,
        0.0731,
        &vec![
            (0.145438, 0.498547, -0.111256),
            (-0.947104, -0.877384, 0.0),
            (0.586053, -0.302531, 0.455011),
        ],
        (-0.761562, -0.788941, 1.016291),
    );
    // At the foot of a boss with a clip shorter than the size. The bit stands
    // off the boss at the clip's end, past the ends of both edges there, over
    // neither.
    let clipped = vec![
        (0.0, 0.0, 0.0),
        (1.7, 0.0, 0.0),
        (2.0, 0.15, 0.0),
        (2.0, 2.0, 0.35),
        (0.2, 2.0, 0.0),
        (0.0, 1.6, 0.0),
    ];
    for verb in [Verb::Fillet, Verb::Chamfer] {
        is_read(Foot, verb, 0.4, &clipped, (1.735, -0.146, 1.02));
    }
}

/// **A band beside a round rim stops at the other wall of a corner that
/// points out**: two bosses that mirror one another across a gap of a tenth,
/// each with a sharp corner of a straight side and an arc on it, their tops
/// rounded at 0.191, in a turned pose. Run on square to its edge alone, a band
/// at such a corner goes through the air to the other boss, and the reach
/// cannot tell them apart.
#[test]
fn a_boss_beside_a_corner_that_points_out_is_clear() {
    let boss: Outline = vec![
        (0.148332, 0.86992, 0.0),
        (-0.636582, 0.278065, 0.399182),
        (0.639445, -0.702153, -0.404746),
    ];
    let reach = 1.384992;
    let twin = super::band_round_turn::mirrored(&boss)
        .into_iter()
        .map(|(x, y, q)| (x + reach, y, q))
        .collect::<Outline>();
    let (u, v) = (
        Vec3::new(-0.038_059, 0.624_291, -0.780_264).normalize(),
        Vec3::new(-0.620_599, 0.597_226, 0.508_112).normalize(),
    );
    let n = u.cross(v).normalize();
    let foot = Point3::new(0.484_23, -0.176_078, -0.283_809);
    let slab = |o: &Outline, from: f64, to: f64| {
        let plane = sketch_from_axes(foot + n * from, u, v, tol());
        at_rest(&prism::<f64>(o, plane, to - from), tol())
    };
    let body =
        [&boss, &twin]
            .into_iter()
            .fold(slab(&square(0.7, 0.0, 4.0), -0.5, 0.5), |body, o| {
                let made = topo::boolean::union(&body, &slab(o, 0.2, 1.0), tol()).unwrap();
                at_rest(&made.body().expect("a body").body, tol())
            });
    let tops = edges_where(&body, |p| ((p - foot).dot(n) - 1.0).abs() < 1e-9);
    assert_eq!(tops.len(), 6, "FIXTURE: both tops");
    let out = match Verb::Fillet.apply::<f64>(&body, &tops, 0.191) {
        Ok(out) => out,
        // Both bosses' seams at their second corners are not certified in
        // this pose at the finest tolerances.
        Err(BlendError::UnbuiltEnd(UnbuiltEnd::SeamUnread { .. })) if tol().eps() < 1e-11 => return,
        Err(e) => panic!("{e}"),
    };
    let alone = Plate.body(&boss);
    let one = Verb::Fillet
        .apply::<f64>(&alone, &rim(&alone, &boss), 0.191)
        .expect("one alone");
    let moved = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| {
        let ((v0, w0), (v1, w1)) = (volume::<f64>(a), volume::<f64>(b));
        (v0 - v1, w0 + w1)
    };
    let ((both, w), (single, u)) = (moved(&body, &out.body), moved(&alone, &one.body));
    assert!(
        (both - 2.0 * single).abs() <= w + 2.0 * u + 1e-12,
        "{both}, not twice {single}"
    );
}

/// **What a third edge that leans out brings past both ends is read**: a
/// corner whose two walls run out by 0.6 for each unit down, so its third edge
/// goes out from under the vertex. A blind hole just inside that edge stands
/// past the end of either top edge, over neither, and goes.
#[test]
fn a_hole_under_a_corner_whose_third_edge_leans_out_is_read() {
    const LEAN: f64 = 0.6;
    let along = |axis: Vec3<f64>, side: Vec3<f64>| {
        // Everything outside the wall through the axis that runs out along
        // `side`.
        let up = Vec3::new(0.0, 0.0, 1.0);
        let plane = sketch_from_axes(Point3::new(0.0, 0.0, 0.0) - axis * 2.0, side, up, tol());
        let out: Outline = vec![
            (0.1 * -LEAN, 0.1, 0.0),
            (1.1 * LEAN, -1.1, 0.0),
            (3.0, -1.1, 0.0),
            (3.0, 0.1, 0.0),
        ];
        let turn = side.cross(up).dot(axis);
        let h = 5.0;
        let plane = if turn > 0.0 {
            plane
        } else {
            sketch_from_axes(Point3::new(0.0, 0.0, 0.0) + axis * 3.0, side, up, tol())
        };
        at_rest(&prism::<f64>(&out, plane, h), tol())
    };
    let (ex, ey) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let block = vec![
        (-1.0, -1.0, 0.0),
        (2.0, -1.0, 0.0),
        (2.0, 2.0, 0.0),
        (-1.0, 2.0, 0.0),
    ];
    let block = at_rest(&prism::<f64>(&block, at_height(-1.0), 1.0), tol());
    let plain = less(&less(&block, &along(ex, ey)), &along(ey, ex));
    let turning = |body: &AtRestBody<f64>| {
        let mut edges = edges_where(body, |p| p.z.abs() < 1e-9 && p.x < 1e-9 && p.y < 1e-9);
        edges.retain(|&e| {
            let (s, t) = body.edge_vertices(e).unwrap();
            [s, t].into_iter().any(|v| {
                let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                p.x.abs() < 1e-9 && p.y.abs() < 1e-9
            })
        });
        assert_eq!(edges.len(), 2, "FIXTURE: the corner's two top edges");
        edges
    };
    for verb in [Verb::Fillet, Verb::Chamfer] {
        verb.apply::<f64>(&plain, &turning(&plain), 0.3)
            .unwrap_or_else(|e| panic!("{verb:?}, without the hole: {e}"));
        for (deep, goes) in [(0.05, true), (0.4, false)] {
            let at = 0.5 * LEAN * deep;
            let hole = prism::<f64>(&square(at, at, HALF), at_height(-1.5), 1.5 - deep);
            let body = less(&plain, &at_rest(&hole, tol()));
            let got = verb.apply::<f64>(&body, &turning(&body), 0.3);
            assert!(
                match &got {
                    Ok(_) => !goes,
                    Err(BlendError::FaceClearance { .. } | BlendError::WhollyInside { .. }) => goes,
                    Err(_) => false,
                },
                "{verb:?}, {deep} deep: {:?}",
                got.map(|_| "built")
            );
        }
    }
}

/// **What lies past a short side's far end stays**: a side that turns up by
/// 10° for 0.15, and then away. Run on, the first side's band would hold a
/// void over there, inside the short side's wall and far from every edge. The
/// body with the void is the blend without it, less the void.
#[test]
fn a_void_past_the_far_end_of_a_short_side_stays() {
    let (sin, cos) = 10.0_f64.to_radians().sin_cos();
    let far = (1.0 + 0.15 * cos, 0.15 * sin);
    let away = (far.0 + 0.2, far.1 - 0.4 * 0.75_f64.sqrt());
    let o = vec![
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (far.0, far.1, 0.0),
        (away.0, away.1, 0.0),
        (2.0, away.1, 0.0),
        (2.0, 1.5, 0.0),
        (0.0, 1.5, 0.0),
    ];
    let plain = Plate.body(&o);
    let void = prism::<f64>(
        &square(1.3, 0.07, HALF),
        at_height(0.988 - HALF),
        2.0 * HALF,
    );
    let body = less(&plain, &at_rest(&void, tol()));
    for verb in [Verb::Fillet, Verb::Chamfer] {
        let [bare, held] = [&plain, &body].map(|b| {
            verb.apply::<f64>(b, &rim(b, &o), 0.1)
                .unwrap_or_else(|e| panic!("{verb:?}: {e}"))
                .body
        });
        assert_eq!(held.faces().count(), bare.faces().count() + 6, "{verb:?}");
        validate_geometric(&held, tol()).unwrap_or_else(|e| panic!("{verb:?}: {e:?}"));
        let ((v0, w0), (v1, w1)) = (volume::<f64>(&bare), volume::<f64>(&held));
        assert!(
            (v0 - v1 - 8.0 * HALF.powi(3)).abs() <= w0 + w1 + 1e-12,
            "{verb:?}: {}",
            v0 - v1
        );
    }
}
