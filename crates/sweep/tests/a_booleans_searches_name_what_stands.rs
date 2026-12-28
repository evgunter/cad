//! **Each search of a Boolean names the candidates that stand in it**
//! ([`geom_core::k_stats::read_candidate`]): small operands, with the
//! names their searches leave written out. A candidate that an operation
//! builds from, and whose search answers it clear, would leave a drive's
//! leaf nothing to tell it from a witness that builds otherwise.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use std::collections::BTreeMap;

use geom_core::k_stats::Bracket;
use geom_core::test_support::rigid;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{
    ball_poled_z, brick, corners, extruded, finished, prism_on, revolved_about_y, sketch_from_axes,
};
use topo::AtRestBody;

fn tol() -> Tol {
    Tol::witness()
}

type Range = (f64, f64);

const UNIT: Range = (0.0, 1.0);

fn block(x: Range, y: Range, z: Range) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn ball(r: f64, at: (f64, f64, f64)) -> AtRestBody<f64> {
    let at = Vec3::new(at.0, at.1, at.2);
    finished("a ball", ball_poled_z(r, at, tol()), tol())
}

/// A triangular prism along `y`, its ridge down at `(0.5, z)`.
fn tent(z: f64, y: Range) -> AtRestBody<f64> {
    let plane = sketch_from_axes(
        Point3::new(0.0, y.1, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        tol(),
    );
    let sides = corners(&[(0.5, z), (0.8, z + 0.5), (0.2, z + 0.5)]);
    finished("a tent", prism_on(plane, sides, y.1 - y.0, tol()), tol())
}

/// A rod of radius `0.5` through the origin, three long, along `x` or `z`.
fn rod(along_x: bool) -> AtRestBody<f64> {
    let (at, u, v) = if along_x {
        ((-1.5, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
    } else {
        ((0.0, 0.0, -1.5), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0))
    };
    let plane = sketch_from_axes(
        Point3::new(at.0, at.1, at.2),
        Vec3::new(u.0, u.1, u.2),
        Vec3::new(v.0, v.1, v.2),
        tol(),
    );
    let circle = crate::line_contact_support::circle((0.0, 0.0), 0.5, 0.3);
    finished("a rod", extruded(plane, vec![circle], 3.0, tol()), tol())
}

/// An upright rod of radius `r` about `(x, y)`.
fn pillar((x, y): (f64, f64), r: f64, z: Range) -> AtRestBody<f64> {
    let plane = sketch_from_axes(
        Point3::new(0.0, 0.0, z.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        tol(),
    );
    let circle = crate::line_contact_support::circle((x, y), r, 0.3);
    let body = extruded(plane, vec![circle], z.1 - z.0, tol());
    finished("a pillar", body, tol())
}

/// The ring of tube 0.25 about a core of radius 1, about `y` at the origin.
fn ring() -> AtRestBody<f64> {
    let tube = vec![(Point2::new(0.75, 0.0), 1.0), (Point2::new(1.25, 0.0), 1.0)];
    let body = revolved_about_y(tube, sweep::Revolution::Full, tol());
    finished("a ring", body, tol())
}

/// That ring turned upright and moved `x` along: at 1 the two are links of a
/// chain, and at 1.95 they cross.
fn linked(x: f64) -> AtRestBody<f64> {
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
    let map = Affine3::translation(Vec3::new(x, 0.0, 0.0)) * turn;
    let moved = topo::transform_rigid(&ring(), &rigid(&map, tol())).unwrap();
    finished("a ring", moved, tol())
}

/// Candidates by search, each search's in the order read.
type Named = BTreeMap<&'static str, Vec<[u32; 2]>>;

/// The candidates that `run` leaves standing, and the ones it leaves
/// unread or undecided.
fn named(run: impl FnOnce()) -> [Named; 2] {
    let bracket = Bracket::open();
    run();
    let mut out = [Named::new(), Named::new()];
    for mark in bracket.finish().marks {
        if let Some((read, pair)) = mark.candidate() {
            let list = &mut out[usize::from(!read.answered())];
            list.entry(mark.site.name).or_default().push(pair);
        }
    }
    out
}

/// **What stands in a union's searches**: a face resting on another, a
/// ball touching a face, a block crossing one, a ridge resting in a face
/// and running past it, two equal rods crossing, and two blocks apart or
/// one inside the other, which leave no search a pair that stands. Red
/// where a search that finds something answers it clear.
#[test]
fn a_unions_searches_name_the_candidates_that_stand() {
    let unit = || block(UNIT, UNIT, UNIT);
    let inner = (0.25, 0.75);
    type Names = &'static [(&'static str, &'static [[u32; 2]])];
    let rows: [(&str, _, _, Names); 8] = [
        (
            "resting",
            unit(),
            block(inner, inner, (1.0, 2.0)),
            &[
                ("bool_glue_pairs", &[[0, 1]]),
                (
                    "bool_reduce_edge_faces",
                    &[
                        [0, 0],
                        [1, 0],
                        [2, 0],
                        [3, 0],
                        [4, 0],
                        [5, 0],
                        [6, 0],
                        [7, 0],
                    ],
                ),
            ],
        ),
        (
            "touching",
            unit(),
            ball(0.25, (0.5, 0.5, 1.25)),
            &[
                ("bool_point_touch_pairs", &[[0, 0]]),
                ("bool_reduce_edge_faces", &[[0, 0]]),
            ],
        ),
        (
            "crossing",
            unit(),
            block((-1.0, 2.0), inner, (0.5, 2.0)),
            &[(
                "bool_reduce_edge_faces",
                &[
                    [9, 2],
                    [11, 2],
                    [13, 4],
                    [14, 4],
                    [0, 3],
                    [2, 3],
                    [12, 5],
                    [15, 5],
                ],
            )],
        ),
        (
            "a ridge in a face",
            unit(),
            tent(1.0, inner),
            &[
                (
                    "bool_reduce_edge_faces",
                    &[[0, 0], [2, 0], [3, 0], [6, 0], [8, 0]],
                ),
                ("bool_settle_in_face", &[[3, 0]]),
            ],
        ),
        (
            "a ridge past a face",
            tent(1.0, (-0.25, 1.25)),
            unit(),
            &[
                (
                    "bool_reduce_edge_faces",
                    &[
                        [3, 2],
                        [9, 4],
                        [8, 2],
                        [8, 4],
                        [10, 2],
                        [10, 4],
                        [12, 2],
                        [12, 4],
                        [13, 2],
                        [13, 4],
                    ],
                ),
                ("bool_reduce_lying_in", &[[3, 0], [3, 0]]),
                ("bool_settle_in_face", &[[3, 0]]),
            ],
        ),
        (
            "rods",
            rod(true),
            rod(false),
            &[
                ("bool_node_pairs", &[[2, 3], [3, 2]]),
                (
                    "bool_reduce_edge_faces",
                    &[
                        [2, 2],
                        [3, 3],
                        [6, 2],
                        [7, 2],
                        [8, 3],
                        [9, 3],
                        [10, 2],
                        [11, 2],
                        [12, 3],
                        [13, 3],
                        [2, 2],
                        [3, 2],
                        [6, 2],
                        [6, 3],
                        [7, 2],
                        [8, 2],
                        [8, 3],
                        [9, 2],
                        [10, 3],
                        [11, 3],
                        [12, 3],
                        [13, 3],
                    ],
                ),
                ("bool_section_pairs", &[[2, 2], [2, 3], [3, 2], [3, 3]]),
            ],
        ),
        ("apart", unit(), block((5.0, 6.0), UNIT, UNIT), &[]),
        ("inside", unit(), block(inner, inner, inner), &[]),
    ];
    for (label, a, b, stand) in &rows {
        let [names, unread] = named(|| {
            topo::union(a, b, tol()).unwrap_or_else(|e| panic!("{label}: {e}"));
        });
        let stand: BTreeMap<_, _> = stand.iter().map(|(s, p)| (*s, p.to_vec())).collect();
        assert_eq!(names, stand, "{label}");
        // Two cylinders whose axes cross are decided to touch along no curve,
        // so none is left unread. The ball is narrower than the block: one as
        // wide touches the planes of its walls, over them, and how such a
        // touch is read ends on a margin of ε itself, in band or not as it
        // rounds.
        assert_eq!(unread, Named::new(), "{label}: unread");
    }
}

/// **A pair whose pose is decided is left unread by no search**: planes
/// across a rod's axis, which are tangent to its wall nowhere; a ball off a
/// rod's axis, tangent to it along no curve; a ball and a rod beside a ring,
/// as wide as its tube or wider; two rings, linked and crossing; and the walls
/// of two rods on one axis, decided one surface, which has no section to hold a
/// coincidence or a node. A drive certifies no leaf over a pair left unread. Red where the
/// glue door or a section search takes such an answer for a reading that is
/// not built.
#[test]
fn a_pair_of_a_decided_pose_is_left_unread_by_no_search() {
    let wide = (-1.0, 1.0);
    let rows = [
        (
            "a rod through a plate",
            block(wide, wide, UNIT),
            pillar((0.1, 0.2), 0.4, (-0.5, 1.5)),
        ),
        (
            "a ball in a rod's wall",
            pillar((0.0, 0.0), 0.5, wide),
            ball(0.3, (0.55, 0.1, 0.07)),
        ),
        ("a ball beside a ring", ring(), ball(0.3, (1.45, 0.45, 0.0))),
        (
            "a ball of a ring's tube beside it",
            ring(),
            ball(0.25, (1.4, 0.4, 0.0)),
        ),
        (
            "a rod beside a ring",
            ring(),
            pillar((1.45, 0.45), 0.3, (-0.5, 0.5)),
        ),
        (
            "a rod of a ring's bar beside it",
            ring(),
            pillar((1.4, 0.4), 0.25, (-0.5, 0.5)),
        ),
        ("two rings linked", ring(), linked(1.0)),
        ("two rings crossing", ring(), linked(1.95)),
        (
            "a rod on a rod",
            pillar((0.0, 0.0), 0.5, UNIT),
            pillar((0.0, 0.0), 0.5, (1.0, 2.0)),
        ),
    ];
    for (label, a, b) in &rows {
        let [_, unread] = named(|| {
            topo::union(a, b, tol()).unwrap_or_else(|e| panic!("{label}: {e}"));
        });
        assert_eq!(unread, Named::new(), "{label}");
    }
}

/// **A face resting along a wall that it is tangent to stands in the
/// glue's search**: a rod and a block whose side touches it down a line, and
/// one a tenth clear of it, which leaves nothing. Red where a pair found
/// tangent, which the glue holds, is answered clear.
#[test]
fn a_tangency_that_the_glue_finds_stands_in_its_search() {
    let glued = |gap: f64| {
        let wall = (0.5 + gap, 1.5);
        let block = block(wall, (-1.0, 1.0), (-0.5, 0.5));
        let [mut names, _] = named(|| {
            let _ = topo::union(&rod(false), &block, tol());
        });
        names.remove("bool_glue_pairs")
    };
    assert_eq!(glued(0.1), None, "clear of it");
    assert_eq!(glued(0.0), Some(vec![[3, 5]]), "tangent to it");
}

/// **Two rings that share a circle of their tubes are left unread by the
/// glue door**: they touch along it, which no reading there gives. Red where a
/// gap that closes is taken for a touch along no curve.
#[test]
fn two_rings_that_touch_along_a_circle_of_the_tube_are_unread() {
    let aside = Affine3::translation(Vec3::new(2.0, 0.0, 0.0));
    let aside = topo::transform_rigid(&ring(), &rigid(&aside, tol())).unwrap();
    let aside = finished("a ring", aside, tol());
    // Each ring is two faces of one carrier.
    let every = vec![[0, 0], [0, 1], [1, 0], [1, 1]];
    for (a, b) in [(&ring(), &aside), (&aside, &ring())] {
        let [stand, unread] = named(|| {
            let _ = topo::union(a, b, tol());
        });
        let glue = "bool_glue_pairs";
        assert_eq!(stand.get(glue), None);
        assert_eq!(unread.get(glue), Some(&every));
    }
}

/// The solid of `outline` turned about `y`; each corner comes with the bulge of
/// the side that leaves it.
fn turned(outline: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let outline = outline
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x, y), bulge));
    let body = revolved_about_y(outline.collect(), sweep::Revolution::Full, tol());
    finished("a turned solid", body, tol())
}

/// What the glue door leaves unread of a union, in either order alike.
fn unread_by_the_glue(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> usize {
    let [one, other] = [(a, b), (b, a)].map(|(a, b)| {
        let [_, unread] = named(|| {
            let _ = topo::union(a, b, tol());
        });
        unread.get("bool_glue_pairs").map_or(0, Vec::len)
    });
    assert_eq!(one, other, "the order of the operands");
    one
}

/// **A block along a cone's side is clear of it a tenth off, and unread where
/// it touches it along a ruling**: the plane that holds the ruling holds the
/// cone's apex, which nothing else there says. Red where the kinds alone
/// answer the touch, and where nothing answers the gap.
#[test]
fn a_block_along_a_cones_side_is_unread_only_where_the_apex_is_on_it() {
    let cone = turned(&[
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (0.4, 0.8, 0.0),
        (0.0, 0.8, 0.0),
    ]);
    // `up` along the side from its foot, and `out` square to it.
    let at = |up: f64, out: f64| (1.0 - 0.6 * up + 0.8 * out, 0.8 * up + 0.6 * out);
    let beside = |gap: f64| {
        let sides = [at(0.2, gap), at(0.2, 0.5), at(0.8, 0.5), at(0.8, gap)];
        let plane = sketch_from_axes(
            Point3::new(0.0, 0.0, -0.5),
            Vec3::unit_x(),
            Vec3::unit_y(),
            tol(),
        );
        let body = prism_on(plane, corners(&sides), 1.0, tol());
        unread_by_the_glue(&cone, &finished("a block", body, tol()))
    };
    assert_eq!(beside(0.1), 0, "a tenth off it");
    assert!(beside(0.0) > 0, "touching it");
}

/// **Two walls that end on one circle and are not tangent there are read for a
/// touch elsewhere**: a frustum on a rod's rim is clear of the rod, its apex
/// being off it, and a lemon's end there is unread. Red where the reading of
/// the rim answers for the two walls.
#[test]
fn a_rim_that_is_no_touch_answers_for_no_other_curve() {
    let rod = turned(&[
        (0.0, -1.0, 0.0),
        (0.5, -1.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.0, 0.0, 0.0),
    ]);
    let frustum = turned(&[
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.2, 0.4, 0.0),
        (0.0, 0.4, 0.0),
    ]);
    let lemon = turned(&[(0.0, 0.0, 0.0), (0.5, 0.0, 0.1), (0.0, 0.8, 0.0)]);
    assert_eq!(unread_by_the_glue(&rod, &frustum), 0, "a frustum");
    assert!(unread_by_the_glue(&rod, &lemon) > 0, "a lemon");
}

/// **A touch that the band does not decide is unread in the search for
/// point touches**: a ball over a face at a gap between the band's zero and
/// its escalation. What was asked is superseded there, so no escalation
/// says it: the candidate's name is all that does. Red where the pair is
/// answered clear.
#[test]
fn a_point_touch_in_the_band_is_unread() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let gap = 0.5 * (band.zero() + band.escalate());
    let unit = block(UNIT, UNIT, UNIT);
    let over = ball(0.5, (0.5, 0.5, 1.5 + gap));
    let [_, unread] = named(|| {
        let _ = topo::union(&unit, &over, tol());
    });
    assert_eq!(unread.get("bool_point_touch_pairs"), Some(&vec![[0, 0]]));
}

/// **A fold names the members it judged to meet**: the first two of three
/// blocks share a wall, and the third's hull meets both and the block
/// neither. Red where a judgement that glues is answered clear, or where
/// one that finds two members apart is named.
#[test]
fn a_fold_names_the_members_that_meet() {
    let members = [
        block(UNIT, UNIT, UNIT),
        block((1.0, 2.0), UNIT, UNIT),
        ball(0.6, (2.45, 1.45, 1.45)),
    ];
    let members: Vec<topo::NaryMember<'_, f64>> = members
        .iter()
        .map(|body| topo::NaryMember { body, rank: 0 })
        .collect();
    let mut judged = 0;
    let [names, _] = named(|| {
        let run = topo::nary_boolean(
            topo::NaryOp::Union,
            &members,
            topo::SweepStrategy::Realized,
            tol(),
        );
        assert!(matches!(run.end, topo::NaryEnd::Built), "the fold builds");
        judged = run.judgements.len();
    });
    assert_eq!(judged, 2, "the pairs whose hulls meet are judged");
    assert_eq!(
        names.get("nary_judged_pairs"),
        Some(&vec![[0, 1]]),
        "the pair that meets, and not the one apart"
    );
}
/// **Two solids that touch stand in the search for solids that may meet**,
/// by the faces that touch; two apart leave it nothing. Red where either
/// search answers a pair it does not certify clear.
#[test]
fn a_separation_names_the_solids_it_does_not_part() {
    let solids_that_stand = |at: f64| {
        let corner = block((at, at + 1.0), (at, at + 1.0), (at, at + 1.0));
        let both = topo::union(&block(UNIT, UNIT, UNIT), &corner, tol()).expect("they unite");
        let topo::BooleanResult::Body(both) = both else {
            panic!("a union of two blocks is a body");
        };
        let body = both.body;
        let solids: Vec<_> = body.solids().map(|(k, _)| k).collect();
        assert_eq!(solids.len(), 2, "two solids");
        let separation = topo::SolidSeparation::of(&body, tol()).expect("boxes");
        let mut meet = false;
        let [names, _] = named(|| meet = separation.certify(solids[0], solids[1]).is_err());
        (meet, names.into_keys().collect::<Vec<_>>())
    };
    let searches = vec!["separation_solid_faces", "separation_solid_pair"];
    assert_eq!(solids_that_stand(1.0), (true, searches), "corner to corner");
    assert_eq!(solids_that_stand(1.5), (false, vec![]), "apart");
}
