//! **A face of a cut by several solids that touch holds the solids' faces that
//! it lies in, and no other** ([`super::material`]).
//!
//! The union of the tool's solids merges their flush faces, and each face of
//! the cut is a piece of the merged one. Every tool here is of boxes that touch
//! side by side with their undersides on one plane.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Band, Tol};

use super::{BooleanBody, BooleanResult, FaceDescent, FaceSource, Held, RegionCell, subtract};
use crate::body::Body;
use crate::entity::{FaceKey, SolidKey};
use crate::test_support::meeting::{Pose, poses};
use crate::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
use crate::{AtRestBody, ContactRecords};

// Gated to where a cut's holdings are stated in its tool's faces, and read.
test_utils::gated_to![
    "crates/topo/src/boolean/descent.rs",
    "crates/topo/src/boolean/discard.rs",
    "crates/topo/src/boolean/holdings.rs",
    "crates/topo/src/boolean/material.rs",
    "crates/topo/src/boolean/nary.rs",
    "crates/topo/src/boolean/overlap.rs",
];

/// A prism along x: its outline in `(y, z)`, and its span.
type Prism<'a> = (&'a [(f64, f64)], (f64, f64));

fn tol() -> Tol {
    Tol::witness()
}

/// One body of `prisms`, a solid each, placed by `pose`.
fn body(what: &str, prisms: &[Prism<'_>], pose: &Pose) -> AtRestBody<f64> {
    let mut b = Body::<f64>::new();
    for &(outline, x) in prisms {
        let at = |y, z, x| pose.at([x, y, z]);
        prism_ops(&mut b, outline, x, at, FaceGeometry::Certified, tol());
    }
    describe_as_intersections(&mut b, tol());
    finished(what, b, tol())
}

/// The boxes from z = 1 up over each of `spans` in y, one body that holds the
/// contacts between them.
fn tool(spans: &[(f64, f64)], pose: &Pose) -> AtRestBody<f64> {
    let outlines: Vec<_> = spans
        .iter()
        .map(|&(y0, y1)| [(y0, 1.0), (y1, 1.0), (y1, 3.0), (y0, 3.0)])
        .collect();
    let boxes: Vec<Prism<'_>> = outlines.iter().map(|o| (&o[..], (-1.0, 3.0))).collect();
    let bare = body("the tool", &boxes, pose);
    let groups: BTreeMap<SolidKey, u32> = bare.solids().map(|(s, _)| s).zip(0..).collect();
    let recorded = crate::record_at_rest(
        &bare,
        &ContactRecords::default(),
        |records| {
            crate::validate_pseudomanifold(&bare, records, tol())
                .err()
                .unwrap_or_default()
        },
        &|s| groups.get(&s).copied(),
        Band::linear(tol()).unwrap(),
    );
    let built = crate::Built::of(bare.into_body()).recording(recorded.records);
    crate::finish(built, tol()).unwrap()
}

fn cut(part: &AtRestBody<f64>, tool: &AtRestBody<f64>) -> BooleanBody<f64> {
    match subtract(part, tool, tol()) {
        Ok(BooleanResult::Body(out)) => {
            assert!(out.naming.fused_tool.is_some(), "the tool is cut as one");
            out
        }
        other => panic!("the cut builds: {other:?}"),
    }
}

/// The place of the solid that holds `face`, in the order the body was made.
fn solid_of(body: &Body<f64>, face: FaceKey) -> usize {
    let solid = body.solid_of_face(face).unwrap();
    body.solids().position(|(s, _)| s == solid).unwrap()
}

/// Of each face that the tool made, the solids whose faces it holds, the part's
/// and the tool's, sorted. Asserts that [`FaceDescent::held`] says of every face
/// what the holdings say, which is so where the cut substitutes no face for one
/// that it drops: a substituted one is in the holdings alone. No part here has
/// a face on the tool's that faces as it does, which is what that takes.
fn made_by_the_tool(
    out: &BooleanBody<f64>,
    [part, tool]: [&AtRestBody<f64>; 2],
) -> Vec<[BTreeSet<usize>; 2]> {
    let descent = FaceDescent::of(&out.naming);
    let mut made = Vec::new();
    for (f, held) in out.holdings.faces() {
        let Held::Faces(held) = held else {
            panic!("{f:?} is unread: {held:?}")
        };
        let source = descent.held(f).unwrap();
        let source: BTreeSet<_> = source.into_iter().map(FaceSource::member_face).collect();
        assert_eq!(&source, held, "{f:?}: the descent and the holdings");
        let of = |place: usize, body: &AtRestBody<f64>| -> BTreeSet<usize> {
            let faces = held.iter().filter(|m| m.0 == place);
            faces.map(|&(_, f)| solid_of(body, f)).collect()
        };
        let by = [of(0, part), of(1, tool)];
        if !by[1].is_empty() {
            made.push(by);
        }
    }
    made.sort();
    made
}

fn still_and_turned() -> impl Iterator<Item = Pose> {
    let of = |p: &Pose| ["at rest", "turned"].contains(&p.label);
    poses().into_iter().filter(of)
}

const LEFT: [(f64, f64); 4] = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.5), (0.0, 1.5)];
const RIGHT: [(f64, f64); 4] = [(3.0, 0.0), (5.0, 0.0), (5.0, 1.5), (3.0, 1.5)];

/// Two boxes by their spans in y, and which is over the left and which over the
/// right.
type Boxes = ([(f64, f64); 2], [usize; 2]);

/// The box over the left first, and the other way about.
const EITHER_WAY: [Boxes; 2] = [
    ([(-1.0, 2.5), (2.5, 6.0)], [0, 1]),
    ([(2.5, 6.0), (-1.0, 2.5)], [1, 0]),
];

/// **Each of two towers is trimmed by the box over it alone.** Red where a
/// tower holds every face that the material's one is a merge of.
#[test]
fn a_tower_holds_the_box_over_it_and_not_the_next() {
    for pose in still_and_turned() {
        let part = body(
            "towers",
            &[(&LEFT, (0.0, 2.0)), (&RIGHT, (0.0, 2.0))],
            &pose,
        );
        for (spans, [left, right]) in EITHER_WAY {
            let tool = tool(&spans, &pose);
            let out = cut(&part, &tool);
            assert_eq!(made_by_the_tool(&out, [&part, &tool]).len(), 2);
            for (f, held) in out.holdings.faces() {
                let over: BTreeSet<_> = (held.faces().unwrap().iter())
                    .filter(|m| m.0 == 1)
                    .map(|&(_, t)| solid_of(&tool, t))
                    .collect();
                if over.is_empty() {
                    continue;
                }
                // The tower: by a face of its own in the same solid.
                let solid = solid_of(&out.body, f);
                let its_own = |(g, held): (FaceKey, &Held)| {
                    let mut own = held.faces().unwrap().iter().filter(|m| m.0 == 0);
                    own.next()
                        .filter(|_| solid_of(&out.body, g) == solid)
                        .map(|&(_, p)| solid_of(&part, p))
                };
                let tower = out.holdings.faces().find_map(its_own).unwrap();
                let want = BTreeSet::from([[left, right][tower]]);
                assert_eq!(over, want, "{}: {spans:?}, tower {tower}", pose.label);
            }
        }
    }
}

/// **A block under both boxes holds both.** Red where one is taken for the
/// merged face.
#[test]
fn a_block_under_both_boxes_holds_both() {
    let wide = [(0.0, 0.0), (5.0, 0.0), (5.0, 1.5), (0.0, 1.5)];
    for pose in still_and_turned() {
        let part = body("a block", &[(&wide, (0.0, 2.0))], &pose);
        for (spans, _) in EITHER_WAY {
            let tool = tool(&spans, &pose);
            let made = made_by_the_tool(&cut(&part, &tool), [&part, &tool]);
            let both = [BTreeSet::new(), BTreeSet::from([0, 1])];
            assert_eq!(made, [both], "{}: {spans:?}", pose.label);
        }
    }
}

/// **Each half of a top that a groove's apex parts holds the box over it**, and
/// the line that parts it runs along both: the boxes touch over the apex. The
/// step's top beside the right half merges with it.
#[test]
fn each_half_beside_a_grooves_apex_holds_the_box_over_it() {
    let bar = [
        (0.0, 0.0),
        (1.5, 0.0),
        (2.0, 1.0),
        (2.5, 0.0),
        (5.0, 0.0),
        (5.0, 1.0),
        (4.0, 1.0),
        (4.0, 1.5),
        (0.0, 1.5),
    ];
    for pose in still_and_turned() {
        let part = body("a bar", &[(&bar, (0.0, 2.0))], &pose);
        for (spans, [left, right]) in [
            ([(-1.0, 2.0), (2.0, 6.0)], [0, 1]),
            ([(2.0, 6.0), (-1.0, 2.0)], [1, 0]),
        ] {
            let tool = tool(&spans, &pose);
            let out = cut(&part, &tool);
            // The step's top is the part's, so that half holds a face of it.
            let want = [
                [BTreeSet::new(), BTreeSet::from([left])],
                [BTreeSet::from([0]), BTreeSet::from([right])],
            ];
            let made = made_by_the_tool(&out, [&part, &tool]);
            assert_eq!(made, want, "{}: {spans:?}", pose.label);
            let line =
                (out.naming.discards.iter()).position(|d| matches!(d.region, RegionCell::Line(_)));
            let along = out.holdings.lost(line.unwrap()).unwrap().faces().unwrap();
            let along: BTreeSet<_> = (along.iter().filter(|m| m.0 == 1))
                .map(|&(_, f)| solid_of(&tool, f))
                .collect();
            assert_eq!(along, BTreeSet::from([0, 1]), "{}: {spans:?}", pose.label);
        }
    }
}

/// **What is lost of the tool's merged underside holds the boxes that it lay
/// under**, and where that is both, the part under each is read. The towers run
/// past the boxes along x, so what the cut drops of the underside is a strip on
/// either side of them, under one box, and one between, under both. Red where a
/// lost region holds every face that the merged one is made of, and where the
/// parts are left as they were read on the merged face, which has none.
#[test]
fn a_lost_strip_of_the_underside_holds_the_boxes_over_it_in_parts() {
    for pose in still_and_turned() {
        let part = body(
            "wide towers",
            &[(&LEFT, (-2.0, 4.0)), (&RIGHT, (-2.0, 4.0))],
            &pose,
        );
        for (spans, [left, right]) in EITHER_WAY {
            let tool = tool(&spans, &pose);
            let out = cut(&part, &tool);
            let mut strips = Vec::new();
            for (place, row) in out.naming.discards.iter().enumerate() {
                let held = out.holdings.lost(place).unwrap().faces().unwrap();
                let parts = out.lost.parts(place);
                let of_each: BTreeSet<_> = parts.keys().copied().collect();
                let several = if held.len() > 1 {
                    held.clone()
                } else {
                    BTreeSet::new()
                };
                assert_eq!(of_each, several, "{}: {row:?}", pose.label);
                assert!(parts.values().all(Result::is_ok), "{parts:?}");
                let underside = |&(at, f): &(usize, FaceKey)| at == 1 && level(&tool, f, &pose);
                if held.iter().all(underside) {
                    let over = held.iter().map(|&(_, f)| solid_of(&tool, f));
                    strips.push(over.collect::<BTreeSet<_>>());
                }
            }
            strips.sort();
            let mut want = [vec![left], vec![left, right], vec![right]].map(BTreeSet::from_iter);
            want.sort();
            assert_eq!(strips, want, "{}: {spans:?}", pose.label);
        }
    }
}

/// Whether every corner of `face` stands at z = 1 before `pose` placed it.
fn level(body: &Body<f64>, face: FaceKey, pose: &Pose) -> bool {
    let up = pose.at([0.0, 0.0, 1.0]) - pose.at([0.0, 0.0, 0.0]);
    let outer = body.get_face(face).unwrap().outer;
    let corners = body.loop_vertices(outer).unwrap();
    corners.into_iter().all(|v| {
        let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        ((p - pose.at([0.0, 0.0, 1.0])).dot(up)).abs() < 1e-6
    })
}
