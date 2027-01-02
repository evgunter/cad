//! Rows for the booleans' [`Holdings`](super::Holdings) and the
//! [`region_meeting`] door.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::boolean::overlap::OverlapRead;
use std::collections::BTreeSet;

use geom_core::{Band, Tol};

use super::holdings::Held;
use super::overlap::{
    CarrierRegion, HeldPart, OverlapRefusal, RegionCell, RegionMeeting, RegionMeets, region_meeting,
};
use super::{BooleanResult, MemberFace};
use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};
use crate::test_support::holdings::{rejoin_oracle, union_in};
use crate::test_support::meeting::orders;
use crate::test_support::{brick, finished, prism_z};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The face of a prism over `profile`, z 0 to 1 (`up`) or 1 to 2, on
/// the plane z = 1: its top, facing +z, or its bottom, facing −z.
fn at_one(profile: &[(f64, f64)], up: bool) -> (Body<f64>, FaceKey) {
    if up {
        let p = prism_z::<f64>(profile, 0.0, 1.0, tol());
        (p.body, p.top_face)
    } else {
        let p = prism_z::<f64>(profile, 1.0, 2.0, tol());
        (p.body, p.bottom_face)
    }
}

fn rect(x: (f64, f64), y: (f64, f64)) -> Vec<(f64, f64)> {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// The corners of a regular polygon about the origin, radius 1, at
/// every `step`-th of `n` angles, counterclockwise.
fn regular(n: usize, step: usize) -> Vec<(f64, f64)> {
    (0..n)
        .step_by(step)
        .map(|i| {
            let a = core::f64::consts::TAU * i as f64 / n as f64;
            (a.cos(), a.sin())
        })
        .collect()
}

/// Whether two faces meet in area, by the door.
fn overlap(
    (bx, fx): (&Body<f64>, FaceKey),
    (by, fy): (&Body<f64>, FaceKey),
    band: Band,
) -> Result<bool, OverlapRefusal> {
    region_meeting(
        CarrierRegion::face(bx, fx),
        CarrierRegion::face(by, fy),
        band,
    )?
    .at_least(RegionMeets::Area)
}

/// The one piece of a part that is in one.
fn only(mut pieces: Vec<HeldPart<f64>>) -> HeldPart<f64> {
    assert_eq!(pieces.len(), 1, "in one piece");
    pieces.remove(0)
}

/// How `x` and `y` meet, read both ways round, which must agree.
fn meets(x: CarrierRegion<'_, f64>, y: CarrierRegion<'_, f64>) -> RegionMeeting {
    let there = region_meeting(x, y, band()).unwrap();
    let back = region_meeting(y, x, band()).unwrap();
    assert_eq!(there.least, back.least, "read alike in either order");
    assert_eq!(
        there.undecided.is_some(),
        back.undecided.is_some(),
        "open alike in either order: {there:?} / {back:?}"
    );
    there
}

/// [`overlap`] of the tops over `x` and `y`, read both ways round.
fn overlaps(x: &[(f64, f64)], y: &[(f64, f64)]) -> Result<bool, OverlapRefusal> {
    let (bx, fx) = at_one(x, true);
    let (by, fy) = at_one(y, true);
    meets(CarrierRegion::face(&bx, fx), CarrierRegion::face(&by, fy)).at_least(RegionMeets::Area)
}

/// **The part of a region that a face holds is outlined where either's area
/// lies along the other's boundary**, and two parts touch where their outlines
/// do, or where one lies inside the other. The region is `[0,6] × [0,2]`, over a
/// face that runs on past it on both sides of `x = 0` and stops at `x = 2`, one
/// over the rest of it, and one that starts at `x = 3`. A fourth lies inside the
/// first, off its outline.
#[test]
fn a_part_of_a_region_is_outlined_by_the_region_and_by_the_face_that_holds_it() {
    let top = |x, y| {
        let (body, face) = at_one(&rect(x, y), true);
        super::LostRegion::standing(std::sync::Arc::new(body), RegionCell::Face(face), false)
    };
    let region = top((0.0, 6.0), (0.0, 2.0));
    let of = |x, y| only(HeldPart::of(&region, &top(x, y), band()).unwrap());
    let body = region.body();
    let inside = of((0.5, 1.5), (0.5, 1.5));
    let (left, rest, clear) = (
        of((-1.0, 2.0), (0.0, 3.0)),
        of((2.0, 7.0), (0.0, 3.0)),
        of((3.0, 5.0), (-1.0, 3.0)),
    );
    let covered = |part: &HeldPart<f64>| {
        let own = body.edges().map(|(e, _)| part.along(e));
        let length = |s: &super::HeldStretch<f64>| {
            let [p0, _, p1] = s.points();
            (p1 - p0).norm()
        };
        own.flatten().map(length).sum::<f64>()
    };
    // Both long sides under it, and the short one.
    for (part, along) in [(&left, 6.0), (&rest, 10.0), (&clear, 4.0)] {
        let got = covered(part);
        assert!(
            (got - along).abs() < 1e-9,
            "{got} of the region's own edges, not {along}"
        );
    }
    let whole = HeldPart::whole(&region).unwrap();
    assert!((covered(&whole) - 16.0).abs() < 1e-9);
    let touch = |a: &HeldPart<f64>, b: &HeldPart<f64>| {
        let there = a.touches(b, band()).unwrap();
        assert_eq!(
            there,
            b.touches(a, band()).unwrap(),
            "alike in either order"
        );
        there
    };
    assert!(touch(&left, &rest), "along x = 2");
    assert!(!touch(&left, &clear), "a unit apart");
    assert!(touch(&inside, &left), "inside, and off its outline");
    assert!(touch(&inside, &whole), "inside the region");
    assert!(!touch(&inside, &rest), "in the region, and not in the part");
    // An L that holds the region's `x ≤ 2`, and runs on beside it past `y = 2`.
    let ell = vec![
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 2.0),
        (6.0, 2.0),
        (6.0, 3.0),
        (0.0, 3.0),
    ];
    let (body, face) = at_one(&ell, true);
    let ell = super::LostRegion::standing(std::sync::Arc::new(body), RegionCell::Face(face), false);
    let ell = only(HeldPart::of(&region, &ell, band()).unwrap());
    assert!(touch(&ell, &left), "the same part of the region");
    assert!(
        !touch(&ell, &clear),
        "beside the L's arm, and a unit from its part"
    );
}

/// **A part inside another's hole does not touch it**: a ring's part of a
/// region, and that of a face in the ring's hole, a unit from its rim. Over a
/// face without the hole it does.
#[test]
fn a_part_in_the_hole_of_another_stands_apart_from_it() {
    let top = |body, face| {
        super::LostRegion::standing(std::sync::Arc::new(body), RegionCell::Face(face), false)
    };
    let square = |lo, hi| at_one(&rect((lo, hi), (lo, hi)), true);
    let (plate, plate_top) = square(0.0, 7.0);
    let plate = finished("the plate", plate, tol());
    let hole = finished(
        "the hole",
        brick::<f64>((2.0, 5.0), (2.0, 5.0), (-1.0, 2.0), tol()),
        tol(),
    );
    let Ok(BooleanResult::Body(cut)) = super::subtract(&plate, &hole, tol()) else {
        panic!("the hole cuts through");
    };
    let ring = Body::clone(&cut.body);
    let ring_top = crate::test_support::face_facing(&ring, 1.0);
    let (whole, whole_top) = square(0.0, 7.0);
    let region = top(whole, whole_top);
    let of = |body, face| only(HeldPart::of(&region, &top(body, face), band()).unwrap());
    let (disc, disc_top) = square(3.0, 4.0);
    let (ring, disc) = (of(ring, ring_top), of(disc, disc_top));
    let plate = of(Body::clone(&plate), plate_top);
    for (a, b) in [(&ring, &disc), (&disc, &ring)] {
        assert!(!a.touches(b, band()).unwrap(), "in the hole");
    }
    for (a, b) in [(&plate, &disc), (&disc, &plate)] {
        assert!(a.touches(b, band()).unwrap(), "in the plate");
    }
}

/// **A part of a region is as many pieces as it lies in**, whatever loops its
/// outline has: each piece with its holes, one inside another's hole beside it,
/// and a hole whose corner is on the rim no more than a hole. Some of the loops
/// are round. A piece touches what lies in it, and nothing that lies in another
/// piece of the part.
#[test]
fn a_part_of_a_region_is_the_pieces_that_it_lies_in() {
    let top = |body: &Body<f64>| {
        let face = crate::test_support::face_facing(body, 1.0);
        let body = std::sync::Arc::new(Body::clone(body));
        super::LostRegion::standing(body, RegionCell::Face(face), false)
    };
    let plate = |x, y| finished("a plate", at_one(&rect(x, y), true).0, tol());
    let less = |body: &crate::Body<f64>, tool: Body<f64>| {
        let from = finished("a plate", Body::clone(body), tol());
        let tool = finished("a hole", tool, tol());
        match super::subtract(&from, &tool, tol()) {
            Ok(BooleanResult::Body(cut)) => Body::clone(&cut.body),
            other => panic!("the hole cuts through: {other:?}"),
        }
    };
    let hole = |points: &[(f64, f64)]| prism_z::<f64>(points, -1.0, 2.0, tol()).body;
    let pieces = |region: &Body<f64>, face: &Body<f64>| {
        HeldPart::of(&top(region), &top(face), band()).unwrap()
    };
    let nine = plate((0.0, 9.0), (0.0, 9.0));

    let two_holes = less(&nine, hole(&rect((1.0, 3.0), (1.0, 3.0))));
    let two_holes = less(&two_holes, hole(&rect((5.0, 8.0), (4.0, 8.0))));
    assert_eq!(pieces(&nine, &two_holes).len(), 1, "two holes");

    // The hole's corner is on the region's rim, y = 6.
    let wedge = less(&nine, hole(&[(3.0, 2.0), (6.0, 2.0), (4.0, 6.0)]));
    let low = plate((0.0, 9.0), (0.0, 6.0));
    assert_eq!(pieces(&low, &wedge).len(), 1, "a hole that touches the rim");

    // The arms of a U, joined below the region.
    let arms = [
        (0.0, 0.0),
        (9.0, 0.0),
        (9.0, 5.0),
        (6.0, 5.0),
        (6.0, 2.0),
        (4.0, 2.0),
        (4.0, 5.0),
        (0.0, 5.0),
    ];
    let arms = at_one(&arms, true).0;
    let high = plate((1.0, 8.0), (3.0, 9.0));
    let arms = pieces(&high, &arms);
    assert_eq!(arms.len(), 2, "two arms");
    let on_the_left = only(pieces(&high, &plate((2.0, 3.0), (3.5, 4.0))));
    let touched = arms
        .iter()
        .filter(|arm| arm.touches(&on_the_left, band()).unwrap());
    assert_eq!(touched.count(), 1, "in the left arm alone");
    assert!(!arms[0].touches(&arms[1], band()).unwrap());

    // A comb's three teeth: a way from the first to the last crosses the middle one.
    let comb = [
        (0.0, 0.0),
        (9.0, 0.0),
        (9.0, 5.0),
        (7.0, 5.0),
        (7.0, 2.0),
        (5.0, 2.0),
        (5.0, 5.0),
        (4.0, 5.0),
        (4.0, 2.0),
        (2.0, 2.0),
        (2.0, 5.0),
        (0.0, 5.0),
    ];
    let comb = pieces(&high, &at_one(&comb, true).0);
    assert_eq!(comb.len(), 3, "three teeth");
    for (i, a) in comb.iter().enumerate() {
        for b in &comb[..i] {
            assert!(!a.touches(b, band()).unwrap());
        }
    }

    // A moat round an island, with a bridge that the region leaves out.
    let moat = [
        (4.0, 2.0),
        (4.0, 3.0),
        (3.0, 3.0),
        (3.0, 6.0),
        (6.0, 6.0),
        (6.0, 3.0),
        (5.0, 3.0),
        (5.0, 2.0),
        (7.0, 2.0),
        (7.0, 7.0),
        (2.0, 7.0),
        (2.0, 2.0),
    ];
    let moated = less(&nine, hole(&moat));
    let unbridged = less(&nine, hole(&rect((4.0, 5.0), (1.5, 3.5))));
    let island = pieces(&unbridged, &moated);
    assert_eq!(island.len(), 2, "an island in a moat");
    let on_it = only(pieces(&unbridged, &plate((3.5, 5.5), (4.0, 5.0))));
    let touched = island
        .iter()
        .filter(|piece| piece.touches(&on_it, band()).unwrap());
    assert_eq!(touched.count(), 1, "on the island alone");

    // Half a disc, over y ≥ 0, in a region with a hole inside it, and in one
    // whose hole reaches past it both ways.
    let (half, _, _) = crate::test_support_fixtures::half_disc_cap(0.0, tol());
    let ground = prism_z::<f64>(&rect((-3.0, 3.0), (-3.0, 3.0)), -1.0, 0.0, tol()).body;
    for (y, count) in [((0.2, 0.5), 1), ((-1.0, 0.5), 1), ((-1.0, 2.0), 2)] {
        let hole = prism_z::<f64>(&rect((-0.3, 0.4), y), -2.0, 1.0, tol()).body;
        let part = pieces(&less(&ground, hole), &half);
        assert_eq!(part.len(), count, "half a disc, less {y:?}");
    }
}

/// **Where no way between two loops is read they are taken for one piece.** Two
/// arms reach into the region from its sides, and a spike from below stands
/// between them, on a wide foot. Where the width of its shaft is in band, every way
/// from one arm to the other is too, and the arms are one piece: a way
/// to the foot is read, so the spike is another. The band is wide, since no body
/// so thin is made at its own. The region and the face say the same in either
/// place.
#[test]
fn loops_with_no_way_read_between_them_are_one_piece() {
    let wide = Band::new(0.01, 0.1).unwrap();
    let frame = |shaft: Option<f64>| {
        let mut points = vec![
            (-1.0, -1.0),
            (9.0, -1.0),
            (9.0, 8.0),
            (8.0, 8.0),
            (8.0, 6.0),
            (6.0, 6.0),
            (6.0, 5.0),
            (8.0, 5.0),
            (8.0, 0.0),
        ];
        if let Some(width) = shaft {
            points.extend([
                (4.5, 0.0),
                (4.0 + width, 1.0),
                (4.0 + width / 2.0, 9.0),
                (4.0, 1.0),
                (3.0, 0.0),
            ]);
        }
        points.extend([
            (0.0, 0.0),
            (0.0, 5.0),
            (2.0, 5.0),
            (2.0, 6.0),
            (0.0, 6.0),
            (0.0, 8.0),
            (-1.0, 8.0),
        ]);
        let (body, face) = at_one(&points, true);
        super::LostRegion::standing(std::sync::Arc::new(body), RegionCell::Face(face), false)
    };
    let (body, face) = at_one(&rect((0.0, 8.0), (0.0, 10.0)), true);
    let region =
        super::LostRegion::standing(std::sync::Arc::new(body), RegionCell::Face(face), false);
    for (shaft, count) in [(None, 2), (Some(0.5), 3), (Some(0.08), 2)] {
        let frame = frame(shaft);
        for (region, face) in [(&region, &frame), (&frame, &region)] {
            let pieces = HeldPart::of(region, face, wide).unwrap();
            assert_eq!(pieces.len(), count, "a shaft {shaft:?} wide at its foot");
        }
    }
}

/// **Two parts whose outlines run along one circle touch only where their arcs
/// do.** Half a disc, held on either side of a strip: the two parts are 0.7
/// apart, and each has an arc of the one rim.
#[test]
fn two_parts_with_arcs_of_one_circle_can_stand_apart() {
    let top = |body, face| {
        super::LostRegion::standing(std::sync::Arc::new(body), RegionCell::Face(face), false)
    };
    let (half, cap, _) = crate::test_support_fixtures::half_disc_cap(0.0, tol());
    let region = top(half, cap);
    let of = |x: (f64, f64)| {
        let over = prism_z::<f64>(&rect(x, (-1.0, 2.0)), -1.0, 0.0, tol());
        only(HeldPart::of(&region, &top(over.body, over.top_face), band()).unwrap())
    };
    let (left, right) = (of((-2.0, -0.3)), of((0.4, 2.0)));
    let beside = of((-0.3, 0.1));
    for (a, b, touch) in [
        (&left, &right, false),
        (&left, &beside, true),
        (&beside, &right, false),
    ] {
        assert_eq!(a.touches(b, band()).unwrap(), touch);
        assert_eq!(b.touches(a, band()).unwrap(), touch);
    }
}

/// **What does not hold a point says so past another that gave no verdict.** The
/// middles of a post's sides are in band of the region's edge, and clear of the
/// face that holds the part.
#[test]
fn a_point_clear_of_one_holder_is_off_the_part_where_the_other_is_unread() {
    let t = tol();
    let gap = t.eps() * (1.0 + t.k()) / 2.0;
    let top = |x, y| {
        let (body, face) = at_one(&rect(x, y), true);
        super::LostRegion::standing(std::sync::Arc::new(body), RegionCell::Face(face), false)
    };
    let region = top((0.0, 6.0), (0.0, 2.0));
    let part = only(HeldPart::of(&region, &top((-1.0, 2.0), (-1.0, 3.0)), band()).unwrap());
    // From y = 1 to 3, and a hair more.
    let post = HeldPart::whole(&top((4.0, 5.0), (1.0, 3.0 + 2.0 * gap))).unwrap();
    assert!(!part.touches(&post, band()).unwrap());
    assert!(!post.touches(&part, band()).unwrap());
}

/// **The door says how two faces meet**: in area by each kind of witness,
/// along an edge, at a point, or not at all.
#[test]
fn a_meeting_is_in_area_along_an_edge_at_a_point_or_none() {
    let is = |how: Option<RegionMeets>, what: &str, x: Vec<(f64, f64)>, y: Vec<(f64, f64)>| {
        let ((bx, fx), (by, fy)) = (at_one(&x, true), at_one(&y, true));
        let met = meets(CarrierRegion::face(&bx, fx), CarrierRegion::face(&by, fy));
        assert_eq!(met.least, how, "{what}");
        assert!(met.undecided.is_none(), "{what}: {met:?}");
    };
    let yes = |what: &str, x, y| is(Some(RegionMeets::Area), what, x, y);
    yes(
        "a vertex strictly inside",
        rect((0.0, 2.0), (0.0, 2.0)),
        rect((1.0, 3.0), (1.0, 3.0)),
    );
    yes(
        "crossings alone: a cross, no vertex of either inside the other",
        rect((0.0, 3.0), (1.0, 2.0)),
        rect((1.0, 2.0), (0.0, 3.0)),
    );
    yes(
        "crossings alone, every whole edge's middle outside the other face",
        rect((0.0, 10.0), (0.0, 1.0)),
        rect((3.0, 4.0), (-10.0, 1.5)),
    );
    yes(
        "a triangle inscribed in a hexagon: no vertex inside, no crossing",
        regular(6, 2),
        regular(6, 1),
    );
    yes(
        "a piece along its source face's edges from inside",
        rect((0.0, 0.8), (0.0, 2.0)),
        rect((0.0, 1.0), (0.0, 2.0)),
    );
    yes(
        "one face",
        rect((0.0, 1.0), (0.0, 1.0)),
        rect((0.0, 1.0), (0.0, 1.0)),
    );
    is(
        None,
        "apart",
        rect((0.0, 1.0), (0.0, 1.0)),
        rect((2.0, 3.0), (0.0, 1.0)),
    );
    is(
        Some(RegionMeets::Points),
        "touching at a corner",
        rect((0.0, 1.0), (0.0, 1.0)),
        rect((1.0, 2.0), (1.0, 2.0)),
    );
    is(
        Some(RegionMeets::Edges),
        "sharing an edge from either side",
        rect((0.0, 1.0), (0.0, 1.0)),
        rect((1.0, 2.0), (0.0, 1.0)),
    );
    is(
        Some(RegionMeets::Points),
        "a vertex on the other's edge, from outside",
        rect((0.0, 1.0), (0.0, 1.0)),
        vec![(1.0, 0.5), (2.0, 0.0), (2.0, 1.0)],
    );
    is(
        Some(RegionMeets::Edges),
        "sharing part of an edge",
        rect((0.0, 1.0), (0.0, 1.0)),
        rect((1.0, 2.0), (0.5, 3.0)),
    );
}

/// The edge of `body` between two points of the plane z = 1.
fn edge_at_one(body: &Body<f64>, ends: [(f64, f64); 2]) -> EdgeKey {
    let near = |v, (x, y): (f64, f64)| {
        let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        (*p - geom_core::Point3::new(x, y, 1.0)).norm() < 1e-9
    };
    let runs = |e| {
        let (u, w) = body.edge_vertices(e).unwrap();
        (near(u, ends[0]) && near(w, ends[1])) || (near(u, ends[1]) && near(w, ends[0]))
    };
    body.edges().map(|(e, _)| e).find(|&e| runs(e)).unwrap()
}

/// **A line is a region of no area**: it meets a face along itself, at a
/// point, or not at all, and another line likewise.
#[test]
fn a_line_meets_a_region_along_itself_or_at_a_point() {
    let (square, top) = at_one(&rect((0.0, 1.0), (0.0, 1.0)), true);
    let square = CarrierRegion::face(&square, top);
    // A triangle's edge stands for each line.
    let line = |p: (f64, f64), q: (f64, f64)| {
        let off = (p.0 + (p.1 - q.1), p.1 + (q.0 - p.0));
        let (body, _) = at_one(&[p, q, off], true);
        let edge = edge_at_one(&body, [p, q]);
        (body, edge)
    };
    for (how, p, q) in [
        (Some(RegionMeets::Edges), (0.2, 0.5), (0.8, 0.5)),
        (Some(RegionMeets::Edges), (0.5, 0.5), (2.0, 0.5)),
        (Some(RegionMeets::Edges), (0.0, 0.0), (1.0, 0.0)),
        (Some(RegionMeets::Points), (1.0, 0.5), (2.0, 0.5)),
        (Some(RegionMeets::Points), (0.0, 2.0), (2.0, 0.0)),
        (None, (1.5, 0.5), (2.0, 0.5)),
    ] {
        let (body, edge) = line(p, q);
        let met = meets(
            CarrierRegion::new(&body, RegionCell::Line(edge), false),
            square,
        );
        assert_eq!(met.least, how, "the line from {p:?} to {q:?}");
        assert!(met.undecided.is_none(), "{p:?} to {q:?}: {met:?}");
    }
    for (how, p, q) in [
        // On one line: one line twice, end to end at either end, one
        // running past an end of the other or within it, and clear.
        (Some(RegionMeets::Edges), (0.2, 0.5), (0.8, 0.5)),
        (Some(RegionMeets::Edges), (0.8, 0.5), (0.2, 0.5)),
        (Some(RegionMeets::Points), (0.8, 0.5), (1.4, 0.5)),
        (Some(RegionMeets::Points), (1.4, 0.5), (0.8, 0.5)),
        (Some(RegionMeets::Points), (-0.4, 0.5), (0.2, 0.5)),
        (Some(RegionMeets::Points), (0.2, 0.5), (-0.4, 0.5)),
        (Some(RegionMeets::Edges), (0.5, 0.5), (1.1, 0.5)),
        (Some(RegionMeets::Edges), (1.1, 0.5), (0.5, 0.5)),
        (Some(RegionMeets::Edges), (0.3, 0.5), (0.5, 0.5)),
        (Some(RegionMeets::Edges), (0.2, 0.5), (0.5, 0.5)),
        (None, (0.9, 0.5), (1.5, 0.5)),
        (None, (1.5, 0.5), (0.9, 0.5)),
        // Across it, and with an end on it, either end.
        (Some(RegionMeets::Points), (0.5, 0.0), (0.5, 1.0)),
        (Some(RegionMeets::Points), (0.5, 0.5), (0.5, 1.0)),
        (Some(RegionMeets::Points), (0.5, 1.0), (0.5, 0.5)),
        (Some(RegionMeets::Points), (0.8, 0.5), (0.8, 1.0)),
        (None, (0.9, 0.0), (0.9, 1.0)),
    ] {
        let ((bx, ex), (by, ey)) = (line((0.2, 0.5), (0.8, 0.5)), line(p, q));
        let [x, y] =
            [(&bx, ex), (&by, ey)].map(|(b, e)| CarrierRegion::new(b, RegionCell::Line(e), false));
        let met = meets(x, y);
        assert_eq!(met.least, how, "two lines, the second {p:?} to {q:?}");
        assert!(met.undecided.is_none(), "{p:?} to {q:?}: {met:?}");
    }
}

/// **A face read turned meets as its other sense does**: a top and a
/// bottom on one plane are one sense where one of them is turned.
#[test]
fn a_turned_face_is_read_in_its_other_sense() {
    let (bx, fx) = at_one(&rect((0.0, 1.0), (0.0, 1.0)), true);
    for (how, y) in [
        (RegionMeets::Area, rect((0.5, 2.0), (0.0, 1.0))),
        (RegionMeets::Edges, rect((1.0, 2.0), (0.0, 1.0))),
        (RegionMeets::Points, rect((1.0, 2.0), (1.0, 2.0))),
    ] {
        let (by, fy) = at_one(&y, false);
        let met = meets(
            CarrierRegion::face(&bx, fx),
            CarrierRegion::new(&by, RegionCell::Face(fy), true),
        );
        assert_eq!(met.least, Some(how), "{y:?}");
    }
}

/// **A touch that is decided stands beside a reading in band**, which
/// leaves only the more open: a square and a second one with a corner on
/// the first's edge, and another corner in band of it.
#[test]
fn a_decided_touch_stands_beside_a_reading_in_band() {
    let t = tol();
    let gap = t.eps() * (1.0 + t.k()) / 2.0;
    let (bx, fx) = at_one(&rect((0.0, 1.0), (0.0, 4.0)), true);
    let teeth = [
        (1.0, 1.0),
        (2.0, 0.5),
        (3.0, 0.5),
        (3.0, 3.5),
        (2.0, 3.5),
        (1.0 + gap, 3.0),
        (2.0, 2.0),
    ];
    let (by, fy) = at_one(&teeth, true);
    let met = meets(CarrierRegion::face(&bx, fx), CarrierRegion::face(&by, fy));
    assert_eq!(met.least, Some(RegionMeets::Points), "{met:?}");
    assert!(met.clone().at_least(RegionMeets::Points).unwrap());
    assert!(met.at_least(RegionMeets::Area).is_err());
}

/// **Two faces of opposite sense refuse**: the door reads both faces'
/// sides about one normal, which only one sense makes the same.
#[test]
fn overlap_refuses_faces_of_opposite_sense() {
    for (what, x, y) in [
        (
            "one square",
            rect((0.0, 1.0), (0.0, 1.0)),
            rect((0.0, 1.0), (0.0, 1.0)),
        ),
        (
            "a sub-square",
            rect((0.0, 2.0), (0.0, 2.0)),
            rect((0.5, 1.0), (0.5, 1.0)),
        ),
        (
            "an edge shared",
            rect((0.0, 1.0), (0.0, 1.0)),
            rect((1.0, 2.0), (0.0, 1.0)),
        ),
    ] {
        let (bx, fx) = at_one(&x, true);
        let (by, fy) = at_one(&y, false);
        for got in [
            overlap((&bx, fx), (&by, fy), band()),
            overlap((&by, fy), (&bx, fx), band()),
        ] {
            assert!(
                matches!(got, Err(OverlapRefusal::OppositeSenses)),
                "{what}: a top and a bottom on one plane refuse: {got:?}"
            );
        }
    }
}

/// **A margin in band refuses typed where no witness decides**: a face
/// whose edge lies in the band off the other's edge, neither on it nor
/// clear of it.
#[test]
fn overlap_refuses_a_face_in_band_of_the_others_edge() {
    let t = tol();
    let gap = t.eps() * (1.0 + t.k()) / 2.0;
    let got = overlaps(
        &rect((0.0, 1.0), (0.0, 1.0)),
        &rect((1.0 + gap, 2.0), (0.0, 1.0)),
    );
    assert!(
        matches!(
            got,
            Err(OverlapRefusal::Placement(_) | OverlapRefusal::Meeting(_))
        ),
        "an edge {gap} off the other face's edge is in band: {got:?}"
    );
}

/// **A reading in band does not hide a witness that decides**: a
/// triangle mostly inside a rectangle, one corner in the band outside
/// its edge, meets it in area whichever face is read first and wherever
/// its loop starts; so does a rectangle whose first edge runs in the
/// band beside the other's.
#[test]
fn overlap_answers_where_a_witness_decides_beside_a_reading_in_band() {
    let t = tol();
    let gap = t.eps() * (1.0 + t.k()) / 2.0;
    let r = rect((0.0, 2.0), (0.0, 1.0));
    let (p, q, s) = ((0.5, 0.2), (1.5, 0.2), (1.0, 1.0 + gap));
    for tri in [vec![p, q, s], vec![s, p, q]] {
        assert!(
            overlaps(&tri, &r).unwrap(),
            "the triangle {tri:?} meets the rectangle in area"
        );
    }
    // The first edge each face's loop reads runs in band beside the
    // other's, and refuses; a later piece lies inside.
    let low = rect((0.5, 1.5), (-gap, 0.5));
    assert!(
        overlaps(&low, &r).unwrap(),
        "a face whose first edge runs in band beside the other's, a later piece inside it"
    );
}

/// The faces of `body` on the plane z = `z` facing +z, read through the
/// face-normal door.
fn tops_at(body: &Body<f64>, z: f64) -> Vec<FaceKey> {
    facing_at(body, 2, z)
}

/// The faces of `body` on the plane `axis` = `at` facing up that axis.
fn facing_at(body: &Body<f64>, axis: usize, at: f64) -> Vec<FaceKey> {
    let coord = |p: geom_core::Point3<f64>| [p.x, p.y, p.z][axis];
    body.faces()
        .filter(|&(k, f)| {
            let Some(n) = crate::face_normal::face_outward_normal(body, k) else {
                return false;
            };
            let n = n.vec();
            [n.x, n.y, n.z][axis] > 0.5
                && matches!(body.get_surface(f.surface),
                    Ok(crate::Surface::Plane { frame, .. }) if (coord(frame.origin()) - at).abs() < 1e-9)
        })
        .map(|(k, _)| k)
        .collect()
}

/// **The pair door reads a sunk coplanar tile's top as held through the
/// substitution**: the union of a brick and a tile sunk under its top
/// has one top face, which holds both tops, A's and B's.
#[test]
fn the_pair_door_holds_a_sunk_tiles_top_through_its_substitution() {
    let t = tol();
    let p = finished("P", brick::<f64>((0.0, 1.0), (0.0, 2.0), (0.0, 1.0), t), t);
    let tile = finished("T", brick::<f64>((0.2, 0.6), (0.5, 1.5), (0.5, 1.0), t), t);
    let Ok(BooleanResult::Body(out)) = super::union(&p, &tile, t) else {
        panic!("the union builds");
    };
    let root_b = |f| out.naming.face_fragments_b.root(f);
    assert!(
        out.naming
            .substituted
            .iter()
            .any(|s| tops_at(&tile, 1.0).contains(&root_b(s.face))),
        "the tile's top reaches the result through a substitution row"
    );
    let finished_tops = tops_at(&out.body, 1.0);
    assert_eq!(finished_tops.len(), 1, "one top face");
    assert_eq!(
        out.holdings.of(finished_tops[0]),
        Some(&Held::Faces(BTreeSet::from([
            (0, tops_at(&p, 1.0)[0]),
            (1, tops_at(&tile, 1.0)[0]),
        ]))),
        "the top holds the brick's top and the tile's"
    );
    assert_eq!(
        out.holdings.lost_rows().len(),
        out.naming.discards.len(),
        "one lost region per discard row"
    );
}

/// **The pair door reads an uncut row's kept face as holding the dropped
/// face, as it reads a substitution's** (rows restated by hand: no
/// fixture of the corpus makes an uncut row), and keys the region the dropped
/// face lost outside its kept faces to that face: the sunk tile's union
/// with its substitution rows restated as the uncut row a containment
/// fallback records where it cannot divide the tile's top.
#[test]
fn the_pair_door_reads_an_uncut_row_as_a_substitution() {
    let t = tol();
    let p = finished("P", brick::<f64>((0.0, 1.0), (0.0, 2.0), (0.0, 1.0), t), t);
    let tile = finished("T", brick::<f64>((0.2, 0.6), (0.5, 1.5), (0.5, 1.0), t), t);
    let Ok(BooleanResult::Body(mut out)) = super::union(&p, &tile, t) else {
        panic!("the union builds");
    };
    let tile_top = tops_at(&tile, 1.0)[0];
    let n = &mut out.naming;
    let (rows, kept): (Vec<_>, Vec<_>) = n.substituted.drain(..).partition(|s| {
        s.operand == super::Operand::B && n.face_fragments_b.root(s.face) == tile_top
    });
    n.substituted = kept;
    assert!(!rows.is_empty(), "the tile's top is substituted");
    n.uncut = rows
        .iter()
        .map(|s| super::UncutFace {
            operand: s.operand,
            face: tile_top,
            by: s.by,
            kind: super::BooleanErrorKind::JoinDesync,
            what: "restated for the row".to_owned(),
        })
        .collect();
    n.uncut.dedup();
    let holdings = super::Holdings::of_records(
        super::BooleanOp::Union,
        &out.naming,
        &out.body,
        [&p, &tile],
        band(),
    );
    let top = tops_at(&out.body, 1.0)[0];
    assert_eq!(
        holdings.of(top),
        Some(&Held::Faces(BTreeSet::from([
            (0, tops_at(&p, 1.0)[0]),
            (1, tile_top),
        ]))),
        "the top holds the tile's top through the uncut row"
    );
    assert_eq!(
        holdings.uncut_rows(),
        vec![Held::Faces(BTreeSet::from([(1, tile_top)])); out.naming.uncut.len()],
        "each uncut row keys the tile's top"
    );
}

/// A prism over the `(x, y)` `profile`, z 0 to 2: a tile sunk under the
/// plane y = 1, its top there, joined by a bridge to a keel whose tip
/// line lies in that plane at x = `tip`.
fn tile_and_keel(mirror: bool) -> Body<f64> {
    let profile = [
        (0.2, 0.5),
        (0.6, 0.5),
        (0.6, 1.0),
        (1.3, 1.5),
        (1.5, 1.0),
        (1.7, 1.5),
        (1.7, 2.0),
        (0.4, 2.0),
        (0.4, 1.0),
        (0.2, 1.0),
    ];
    let mut profile: Vec<(f64, f64)> = profile.to_vec();
    if mirror {
        profile = profile.iter().rev().map(|&(x, y)| (2.0 - x, y)).collect();
    }
    prism_z::<f64>(&profile, 0.0, 2.0, tol()).body
}

/// **A face the parting divides after a substitution holds the dropped
/// face only where its region meets it**: a brick under a body holding a
/// tile sunk under the brick's face y = 1 and a keel whose tip lies in
/// that face from edge to edge. The keel parts the face in two, and of
/// the two only the piece over the tile holds the tile's top, the tile
/// on either side of the keel.
#[test]
fn a_face_parted_after_a_substitution_holds_the_tile_only_where_it_lies() {
    let t = tol();
    let block = finished(
        "block",
        brick::<f64>((0.0, 2.0), (0.0, 1.0), (0.0, 2.0), t),
        t,
    );
    for mirror in [false, true] {
        let other = finished("tile and keel", tile_and_keel(mirror), t);
        let Ok(BooleanResult::Body(out)) = super::union(&block, &other, t) else {
            panic!("mirror {mirror}: the union builds");
        };
        let tile_top = facing_at(&other, 1, 1.0);
        assert_eq!(tile_top.len(), 1, "mirror {mirror}: the tile has one top");
        let faces_up = facing_at(&out.body, 1, 1.0);
        assert_eq!(
            faces_up.len(),
            2,
            "mirror {mirror}: the keel parts the block's face in two"
        );
        let tile_x = if mirror { 1.7 } else { 0.3 };
        let block_top = (0, facing_at(&block, 1, 1.0)[0]);
        for f in faces_up {
            let xs: Vec<f64> = out
                .body
                .vertex_points()
                .filter(|&(v, _)| out.body.faces_of_vertex(v).unwrap().contains(&f))
                .map(|(_, p)| p.x)
                .collect();
            let (lo, hi) = xs
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
            let over_tile = lo < tile_x && tile_x < hi;
            let mut want = BTreeSet::from([block_top]);
            if over_tile {
                want.insert((1, tile_top[0]));
            }
            assert_eq!(
                out.holdings.of(f),
                Some(&Held::Faces(want)),
                "mirror {mirror}: the piece over x {lo}..{hi} holds the tile's top: {over_tile}"
            );
        }
    }
}

/// **A subtract's finished face holds the tool's face it lies under**,
/// read against that face turned as the result holds it: a block less a
/// T whose leg parts the block's face y = 1 in two and whose cap's
/// underside lies on it, each piece holding the block's face and the
/// cap's underside over it.
#[test]
fn a_subtracts_pieces_hold_the_tools_face_they_lie_under() {
    let t = tol();
    let block = finished(
        "block",
        brick::<f64>((0.0, 2.0), (0.0, 1.0), (0.0, 2.0), t),
        t,
    );
    let tee = [
        (0.9, 0.5),
        (1.1, 0.5),
        (1.1, 1.0),
        (1.5, 1.0),
        (1.5, 1.5),
        (0.5, 1.5),
        (0.5, 1.0),
        (0.9, 1.0),
    ];
    let tee = finished("tee", prism_z::<f64>(&tee, 0.0, 2.0, t).body, t);
    let Ok(BooleanResult::Body(out)) = super::subtract(&block, &tee, t) else {
        panic!("the subtract builds");
    };
    let block_top = (0, facing_at(&block, 1, 1.0)[0]);
    let x_span = |body: &Body<f64>, f: FaceKey| {
        body.vertex_points()
            .filter(|&(v, _)| body.faces_of_vertex(v).unwrap().contains(&f))
            .fold((f64::MAX, f64::MIN), |(a, b), (_, p)| {
                (a.min(p.x), b.max(p.x))
            })
    };
    // The cap's underside: the tee's faces on y = 1 facing −y.
    let under: Vec<FaceKey> = tee
        .faces()
        .map(|(k, _)| k)
        .filter(|&k| {
            crate::face_normal::face_outward_normal(&tee, k).is_some_and(|n| n.vec().y < -0.5)
                && x_span(&tee, k).1 <= 1.5 + 1e-9
                && tee
                    .vertex_points()
                    .filter(|&(v, _)| tee.faces_of_vertex(v).unwrap().contains(&k))
                    .all(|(_, p)| (p.y - 1.0).abs() < 1e-9)
        })
        .collect();
    assert_eq!(
        under.len(),
        2,
        "the cap's underside is two faces, either side of the leg"
    );
    let pieces = facing_at(&out.body, 1, 1.0);
    assert_eq!(pieces.len(), 2, "the leg parts the block's face in two");
    for f in pieces {
        let (lo, hi) = x_span(&out.body, f);
        let mut want = BTreeSet::from([block_top]);
        for &u in &under {
            let (ulo, uhi) = x_span(&tee, u);
            if ulo < hi && lo < uhi {
                want.insert((1, u));
            }
        }
        assert_eq!(
            want.len(),
            2,
            "the piece over x {lo}..{hi} lies under one cap face"
        );
        assert_eq!(
            out.holdings.of(f),
            Some(&Held::Faces(want)),
            "the piece over x {lo}..{hi} holds the block's face and the cap's underside over it"
        );
    }
}

/// **A union's holdings read alike in every member order**, and match
/// the finished body: the planar probe's left top face holds P's top
/// and the sunk tile's, the right Q's alone.
#[test]
fn a_unions_holdings_read_alike_in_every_member_order() {
    let t = tol();
    let b = |x, y, z| finished("b", brick::<f64>(x, y, z, t), t);
    let bodies = vec![
        b((0.0, 1.0), (0.0, 2.0), (0.0, 1.0)),
        b((1.0, 2.0), (0.0, 2.0), (0.0, 1.0)),
        b((0.8, 1.2), (-1.0, 3.0), (0.5, 2.0)),
        b((0.2, 0.6), (0.5, 1.5), (0.5, 1.0)),
    ];
    let top_of = |i: usize| (i, tops_at(&bodies[i], 1.0)[0]);
    let mut tables = BTreeSet::new();
    let mut losses = BTreeSet::new();
    for order in orders(bodies.len()) {
        let (result, held, lost) = union_in(&bodies, &order, t);
        assert!(
            lost.contains(&top_of(0)) && lost.contains(&top_of(1)),
            "order {order:?}: P's top and Q's lose the strip under the bar"
        );
        assert!(
            !lost.contains(&top_of(3)),
            "order {order:?}: the tile's top loses no area, though the bar cuts a face that \
             holds it"
        );
        losses.insert(lost);
        let mut tops: Vec<BTreeSet<MemberFace>> = tops_at(&result, 1.0)
            .into_iter()
            .map(|f| held[&f].clone())
            .collect();
        tops.sort();
        assert_eq!(
            tops,
            vec![
                BTreeSet::from([top_of(0), top_of(3)]),
                BTreeSet::from([top_of(1)]),
            ],
            "order {order:?}: the left top holds P's top and T's, the right Q's"
        );
        rejoin_oracle(&bodies, &order, &result, &held, (true, t));
        let mut table: Vec<BTreeSet<MemberFace>> = held.into_values().collect();
        table.sort();
        tables.insert(table);
    }
    assert_eq!(tables.len(), 1, "one holdings table in every member order");
    assert_eq!(
        losses.len(),
        1,
        "the same member faces lose area in every member order"
    );
}

/// The plane `face` of `body` lies on: a point of it and its unit normal.
fn plane_of(body: &Body<f64>, face: FaceKey) -> ([f64; 3], [f64; 3]) {
    let f = body.get_face(face).expect("the face resolves");
    match body.get_surface(f.surface) {
        Ok(crate::Surface::Plane { frame, .. }) => {
            let (origin, normal) = (frame.origin(), frame.axis());
            let n = normal.normalize();
            ([origin.x, origin.y, origin.z], [n.x, n.y, n.z])
        }
        other => panic!("a brick's face lies on a plane, not {other:?}"),
    }
}

/// Whether member face `m` of `member` lies on the plane of finished face
/// `f` of `body`, in either sense: read off the planes' data, not the
/// carrier ladder the door reads them through.
fn coplanar((body, f): (&Body<f64>, FaceKey), (member, m): (&Body<f64>, FaceKey)) -> bool {
    let ((o, n), (p, k)) = (plane_of(body, f), plane_of(member, m));
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let off = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    (dot(n, k).abs() - 1.0).abs() < 1e-9 && dot(off, n).abs() < 1e-9
}

/// **Every face a boolean of bricks finishes holds only member faces on
/// its own plane**, and every holding reads: a plate, the plate less a
/// slot, and each of those subtracted from, joined to and met with a
/// grid of brick tools. A substitution row naming a face across a
/// corner (a fate edge's half read through the null scaffolding the
/// join sets between two pieces of the dropped face) made the cut slot's
/// floor hold a tool's side wall; the door now reads every row against
/// the geometry, so such a record refuses rather than names.
#[test]
fn every_brick_booleans_face_holds_only_member_faces_on_its_plane() {
    let t = tol();
    let plate = finished(
        "plate",
        brick::<f64>((0.0, 3.0), (0.0, 3.0), (0.0, 1.0), t),
        t,
    );
    let slot = finished(
        "slot",
        brick::<f64>((1.0, 2.0), (-1.0, 4.0), (0.5, 1.5), t),
        t,
    );
    let Ok(BooleanResult::Body(cut)) = super::subtract(&plate, &slot, t) else {
        panic!("the slot cuts the plate");
    };
    let cut = finished("cut", cut.body.clone().into_body(), t);
    let xs = [-1.0, 0.0, 1.0, 2.0, 3.0];
    let ys = [-1.0, 0.0, 1.0, 2.0];
    let spans = |at: &[f64]| -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        for (i, &lo) in at.iter().enumerate() {
            for &hi in &at[i + 1..] {
                out.push((lo, hi));
            }
        }
        out
    };
    let ops: [(&str, BoolFn); 3] = [
        ("subtract", super::subtract),
        ("union", super::union),
        ("intersect", super::intersect),
    ];
    let (mut read, mut wrong) = (0, Vec::new());
    for (base_name, base) in [("plate", &plate), ("plate less slot", &cut)] {
        for x in spans(&xs) {
            for y in spans(&ys) {
                for z in [(0.5, 1.5), (0.25, 1.5)] {
                    let tool = finished("tool", brick::<f64>(x, y, z, t), t);
                    for (op_name, op) in ops {
                        let Ok(BooleanResult::Body(out)) = op(base, &tool, t) else {
                            continue;
                        };
                        let at = format!("{base_name} {op_name} brick {x:?}x{y:?}x{z:?}");
                        for (f, held) in out.holdings.faces() {
                            let Held::Faces(members) = held else {
                                wrong.push(format!("{at}: face {f:?} refuses: {held:?}"));
                                continue;
                            };
                            read += 1;
                            for &(place, m) in members {
                                let member = if place == 0 { base } else { &tool };
                                if !coplanar((&out.body, f), (member, m)) {
                                    wrong.push(format!(
                                        "{at}: face {f:?} holds member face {:?} off its plane",
                                        (place, m)
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} faces misread:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(read > 6_000, "the sweep reads the holdings of {read} faces");
}

type BoolFn = fn(
    &crate::validate::AtRestBody<f64>,
    &crate::validate::AtRestBody<f64>,
    Tol,
) -> Result<BooleanResult<f64>, super::BooleanError>;

/// **Two faces on one plane read their senses at the face's reach, not
/// at a unit arm.** Coincident 1 × 2 rectangles, their senses read under
/// the band `(1.1, 11)`: the cosine of their normals is 1, levered at
/// the face's boundary reach from its first edge's middle (`√2` or
/// `√4.25`, whichever edge is first, past the zero either way), so the
/// reading is in band and escalates. At a unit
/// arm it would read 1, inside the zero, and refuse as square normals.
/// No face a certified body holds is narrow enough to show this at the
/// run's own band: its edges are definitely longer than the band, so
/// its reach is too. Red where the senses are levered at a unit arm.
#[test]
fn a_faces_senses_are_levered_at_its_reach() {
    let (bx, fx) = at_one(&rect((0.0, 1.0), (0.0, 2.0)), true);
    let (by, fy) = at_one(&rect((0.0, 1.0), (0.0, 2.0)), true);
    let wide = Band::new(1.1, 11.0).unwrap();
    let got = overlap((&bx, fx), (&by, fy), wide);
    assert!(
        matches!(&got, Err(OverlapRefusal::Senses(diag)) if diag.predicate == OverlapRead::Senses.erased()),
        "the senses read in band at the face's reach: {got:?}"
    );
}

/// **A face's senses are levered at its reach from the point they are
/// read at.** The row above's rectangles, a hundred metres along `x̂`:
/// from the middle of their first edge the reach is the same `√2` or
/// `√4.25`, and the reading is in band. From the world origin it would
/// be about 102, past the escalation, and the senses would read
/// definite. Red where the reach is read from anywhere but `p`.
#[test]
fn a_faces_senses_are_levered_from_where_they_are_read() {
    let (bx, fx) = at_one(&rect((100.0, 101.0), (0.0, 2.0)), true);
    let (by, fy) = at_one(&rect((100.0, 101.0), (0.0, 2.0)), true);
    let wide = Band::new(1.1, 11.0).unwrap();
    let got = overlap((&bx, fx), (&by, fy), wide);
    assert!(
        matches!(&got, Err(OverlapRefusal::Senses(diag)) if diag.predicate == OverlapRead::Senses.erased()),
        "the senses read in band at the face's reach from its edge: {got:?}"
    );
}

/// The straight edge of `body` between the points `ends`, carried by the
/// cubic whose place along it is `s³ + creep·s`, `s` over `(-1, 1)`: it
/// slows to `creep` of its half length at its middle parameter, and runs
/// three times it at its ends.
pub(super) fn slow_edge(body: &mut Body<f64>, ends: [geom_core::Point3<f64>; 2], creep: f64) {
    use geom_brep::{CurveSelector, EdgeDescription, EdgeDescriptionSpec};
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let near = |v, p: geom_core::Point3<f64>| (at(v) - p).norm() < 1e-3;
    let (edge, from, to) = body
        .edges()
        .find_map(|(e, _)| {
            let (a, b) = body.edge_vertices(e).unwrap();
            let [p, q] = ends;
            ((near(a, p) && near(b, q)) || (near(a, q) && near(b, p))).then(|| (e, at(a), at(b)))
        })
        .expect("an edge between the two points");
    let mid = from + (to - from) * 0.5;
    // On the net, `s³` is (-1, 1, -1, 1) and `s` (-1, -1/3, 1/3, 1).
    let inner = (1.0 - creep / 3.0) / (1.0 + creep);
    let net = [-1.0, inner, -inner, 1.0]
        .map(|x| mid + (to - from) * (0.5 * x))
        .to_vec();
    let knots =
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
            .unwrap();
    let slow = geom::NurbsCurve3::new(knots, net, vec![1.0; 4]).unwrap();
    let slow = geom::Curve3::Nurbs(std::sync::Arc::new(slow));
    let curve = body.get_edge(edge).unwrap().curve;
    let EdgeDescription::Intersection { pair, .. } = *body
        .get_curve_geom(curve)
        .unwrap()
        .certified()
        .unwrap()
        .description()
    else {
        panic!("a prism's edge is its faces' intersection")
    };
    let spec = crate::EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair,
            selector: CurveSelector::Witness(slow.eval(0.5)),
        },
        carrier: geom_brep::StatedCurve::new(slow),
        param_start: 0.0,
        param_end: 1.0,
    };
    body.set_edge_curve(edge, spec, tol()).unwrap();
}

/// A tile's corners, the first standing past `y = 0`.
const TILE: [(f64, f64); 4] = [
    (0.125, 0.025),
    (-0.625, -0.725),
    (0.125, -1.475),
    (0.875, -0.725),
];

/// **Two faces meeting in a corner that only slow edges bound meet in
/// area**: a tile's corner stands a twentieth of a metre wide past a bar's
/// far edge, and that edge and the tile's two all but stop at their
/// middles. The corner lies in the face past the bar, whose near edge is
/// the bar's far one. Red where an edge's cuts are metred at its middle's
/// speed: each edge's cuts read as one, no piece in the corner is read,
/// and the door answers that the faces share no area.
#[test]
fn a_corner_bounded_by_slow_edges_is_an_overlap() {
    let creep = 10.0 * tol().eps();
    let at = |(x, y): (f64, f64)| geom_core::Point3::new(x, y, 1.0);
    let (mut x, fx) = at_one(&TILE, true);
    slow_edge(&mut x, [at(TILE[0]), at(TILE[1])], creep);
    slow_edge(&mut x, [at(TILE[3]), at(TILE[0])], creep);
    let (mut y, fy) = at_one(&rect((-1.0, 1.0), (0.0, 1.0)), true);
    slow_edge(&mut y, [at((-1.0, 0.0)), at((1.0, 0.0))], creep);
    let got = overlap((&x, fx), (&y, fy), band());
    assert!(matches!(got, Ok(true)), "{got:?}");
}

/// **A union past a corner that slow spline edges bound refuses**: a tile
/// lies flush in a block's top, its two top edges to one corner splines,
/// and a bar set on the block covers it but for that corner, its foot a
/// spline there. The judgement of the block with the bar stops at the
/// bar's foot, since no join is read along a spline edge of one solid
/// alone (`EdgeCarrierSite::GermFrame`). Where one is, this union builds, its
/// bare top holds the block's and the tile's
/// ([`a_corner_bounded_by_slow_edges_is_an_overlap`]), and this row pins
/// that and the solid's volume, 19.2.
#[test]
fn a_union_past_a_corner_bounded_by_slow_edges_refuses_at_a_spline_edge() {
    use crate::boolean::nary::{NaryEnd, NaryMember, NaryOp, NaryRefusal, nary_boolean};
    let t = tol();
    let creep = 10.0 * t.eps();
    let at = |(x, y): (f64, f64)| geom_core::Point3::new(x, y, 1.0);
    let mut tile = prism_z::<f64>(&TILE, 0.5, 1.0, t).body;
    slow_edge(&mut tile, [at(TILE[0]), at(TILE[1])], creep);
    slow_edge(&mut tile, [at(TILE[3]), at(TILE[0])], creep);
    let mut bar = brick::<f64>((-1.0, 1.0), (-1.6, 0.0), (1.0, 2.0), t);
    slow_edge(&mut bar, [at((-1.0, 0.0)), at((1.0, 0.0))], creep);
    let bodies = [
        finished(
            "block",
            brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), t),
            t,
        ),
        finished("tile", tile, t),
        finished("bar", bar, t),
    ];
    let members: Vec<NaryMember<'_, f64>> = (0..)
        .zip(&bodies)
        .map(|(rank, body)| NaryMember { body, rank })
        .collect();
    let run = nary_boolean(
        NaryOp::Union,
        &members,
        crate::boolean::SweepStrategy::Realized,
        t,
    );
    let NaryEnd::Refused(NaryRefusal::Judgement { a: 0, b: 2, error }) = &run.end else {
        panic!("{:?}", run.end)
    };
    assert!(
        matches!(
            **error,
            crate::boolean::BooleanError::EdgeCarrierUnsupported {
                site: crate::boolean::EdgeCarrierSite::GermFrame,
                ..
            }
        ),
        "{error:?}"
    );
}

/// **Two faces that share a run whose end is in band share area as their
/// sides say**: the unit square, and one longer by `3ε` at both ends. No
/// piece of either is strictly inside the other, and the two short sides are
/// in band, so the middle of a long side is the only witness.
/// Red where an end left undecided beside a run leaves the middle unread.
#[test]
fn a_run_with_an_end_in_band_is_read_by_its_middle() {
    let past = 3.0 * tol().eps();
    let (short, long) = (
        rect((0.0, 1.0), (0.0, 1.0)),
        rect((-past, 1.0 + past), (0.0, 1.0)),
    );
    let read = overlaps(&short, &long);
    assert!(matches!(read, Ok(true)), "{read:?}");
    // The premise: a side of the one shares a run with one of the other, and
    // their meetings are not all read.
    let ((x, fx), (y, fy)) = (at_one(&short, true), at_one(&long, true));
    let sides = crate::face_boundary::face_boundary(&x, fx)
        .unwrap()
        .unwrap();
    let other = crate::face_boundary::face_boundary(&y, fy)
        .unwrap()
        .unwrap();
    let open = sides.courses().iter().any(|(_, side)| {
        other.courses().iter().any(|(_, along)| {
            let met = geom_brep::curve_pair::meet(side, along, band());
            met.is_ok_and(|met| met.shares_a_run() && met.undecided.is_some())
        })
    });
    assert!(open, "an end left undecided beside a run");
}

/// **A point in another face's hole shows no shared area, and neither does one
/// in the band of its rim**: a square that fills the hole of a plate, one that
/// stops short of it by a unit, and one by `ε`, which is left open. Each shares
/// area with the plate where the plate has no hole. A square past the hole's rim by a unit
/// shares area with the plate, though the middle of the one is in the hole.
#[test]
fn a_point_in_the_hole_of_another_face_shows_no_area() {
    let (plate, plate_top) = at_one(&rect((0.0, 9.0), (0.0, 9.0)), true);
    let hole = brick::<f64>((3.0, 6.0), (3.0, 6.0), (-1.0, 2.0), tol());
    let solid = finished("the plate", Body::clone(&plate), tol());
    let Ok(BooleanResult::Body(cut)) =
        super::subtract(&solid, &finished("the hole", hole, tol()), tol())
    else {
        panic!("the hole cuts through");
    };
    let ring = Body::clone(&cut.body);
    let ring_top = crate::test_support::face_facing(&ring, 1.0);
    for (out, shares) in [
        (-1.0, Some(false)),
        (-tol().eps(), None),
        (0.0, Some(false)),
        (1.0, Some(true)),
    ] {
        let side = (3.0 - out, 6.0 + out);
        let (square, top) = at_one(&rect(side, side), true);
        for (a, b, want) in [
            ((&square, top), (&ring, ring_top), shares),
            ((&ring, ring_top), (&square, top), shares),
            ((&square, top), (&plate, plate_top), Some(true)),
            ((&plate, plate_top), (&square, top), Some(true)),
        ] {
            assert_eq!(overlap(a, b, band()).ok(), want, "{out}");
        }
    }
}

/// **That two faces share area is one answer on the record, whichever reading
/// shows it**, over a box as at its members. Two squares of side 4, the one slid
/// along the other: at a slide of 8/3 the first's middle leaves the second, and
/// at 4/3 the second's leaves the first. Over a box about 8/3 no point shows the
/// area, their outlines do, and a member on the one side of it has its point.
#[test]
fn a_shared_area_is_one_answer_over_a_box_as_at_its_members() {
    use geom_core::{
        Interval, ParamSymbol, Real as _, RigidMotion, Sym, SymBudget, SymRules, Vec3, k_stats,
    };
    fn read<T: geom_core::Decide + crate::props::AtRestPolicy>(
        by: T,
    ) -> (
        Vec<(geom_core::decision::Predicate, geom_core::Sign)>,
        usize,
    ) {
        let square = prism_z::<T>(&rect((0.0, 4.0), (0.0, 4.0)), 0.0, 1.0, tol());
        let slide = RigidMotion::translation(Vec3::new(by, T::zero(), T::zero())).unwrap();
        let moved = crate::transform_rigid(&square.body, &slide).unwrap();
        let face = |body| CarrierRegion::face(body, square.top_face);
        let (read, run) =
            k_stats::detached(|| region_meeting(face(&square.body), face(&moved), band()));
        assert!(read.unwrap().at_least(RegionMeets::Area).unwrap());
        let recorded = run.recorded();
        let verdicts = recorded.verdicts.iter();
        let verdicts = verdicts.map(|v| (v.predicate, v.sign)).collect();
        (verdicts, recorded.escalations.len())
    }
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let half = 0.01;
    for at in [8.0 / 3.0, 4.0 / 3.0, 1.0] {
        let (over, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
            let t = Interval::from_bounds(-half, half);
            let t = Sym::<Interval>::param_over(ParamSymbol::new(1), t, -half, half);
            read(Sym::from_f64(at) + t)
        });
        assert_eq!(over.1, 0, "nothing is left open at {at}");
        for share in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            assert_eq!(over, read::<f64>(at + share * half), "{at} at {share}");
        }
    }
}

/// A square of side 4, and one slid by `by` along it with a point drawn in it:
/// what the door says of the pair in either order, and how many readings that
/// leaves open. The outlines refuse the second.
fn beside_a_dotted_square<T: geom_core::Decide + crate::props::AtRestPolicy>(
    by: T,
) -> [(Result<bool, OverlapRefusal>, usize); 2] {
    use geom_core::{Point3, RigidMotion, Vec3, k_stats};
    let square = prism_z::<T>(&rect((0.0, 4.0), (0.0, 4.0)), 0.0, 1.0, tol());
    let slide = RigidMotion::translation(Vec3::new(by, T::zero(), T::zero())).unwrap();
    let mut dotted = crate::transform_rigid(&square.body, &slide).unwrap();
    let dot = [0.5, 3.5, 1.0].map(geom_core::test_support::fixture::<T>);
    let dot = Point3::from_array(dot) + Vec3::new(by, T::zero(), T::zero());
    crate::live::point_loop_rows::ringed(&mut dotted, square.top_face, dot);
    let face = |body| CarrierRegion::face(body, square.top_face);
    let (plain, dotted) = (face(&square.body), face(&dotted));
    [(plain, dotted), (dotted, plain)].map(|(a, b)| {
        let (read, run) = k_stats::detached(|| {
            region_meeting(a, b, band()).and_then(|met| met.at_least(RegionMeets::Area))
        });
        (read, run.recorded().escalations.len())
    })
}

/// **A face with a point drawn in it is read alike in either order.** The first
/// square's middle, 8/3 along it, shows shared area where it is well inside the
/// second. Where it is outside, or inside by less than the band, nothing does,
/// and the outlines refuse. Red where the sense is asked of the first alone, and
/// where a point inside by `2ε` is taken for one well inside.
#[test]
fn a_face_with_a_point_drawn_in_it_is_read_alike_in_either_order() {
    let middle = 8.0 / 3.0;
    for (by, shares) in [
        (1.0, true),
        (middle - 0.01, true),
        (middle - 2.0 * tol().eps(), false),
        (middle + 0.01, false),
    ] {
        for (read, _) in beside_a_dotted_square::<f64>(by) {
            let refused = matches!(
                read,
                Err(OverlapRefusal::Unread(super::OverlapUnread::LoneVertex))
            );
            assert!(
                if shares {
                    matches!(read, Ok(true))
                } else {
                    refused
                },
                "{by}: {read:?}"
            );
        }
    }
}

/// **A point left open stands where the outlines refuse**: over a box about the
/// slide at which the first square's middle leaves the second, a member has its
/// point and answers, so the box is split and not refused outright. Red where the
/// search for a point leaves nothing whatever the outlines say.
#[test]
fn a_point_left_open_over_a_box_stands_where_the_outlines_refuse() {
    use geom_core::{Interval, ParamSymbol, Real as _, Sym, SymBudget, SymRules};
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let half = 0.01;
    let (over, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let t = Interval::from_bounds(-half, half);
        let t = Sym::<Interval>::param_over(ParamSymbol::new(1), t, -half, half);
        beside_a_dotted_square(Sym::from_f64(8.0 / 3.0) + t).map(|(read, open)| (read.ok(), open))
    });
    for (read, open) in over {
        assert_eq!(read, None, "the box is not answered");
        assert!(open > 0, "and says what a split may decide");
    }
}
