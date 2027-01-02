//! **A face lends its loops whatever made its body** (`editor_core::FaceLoop`;
//! `names/README.md`, N1 "a face's own loop"): a turned part, whose circles
//! are one closed edge each; a body whose outline a blend smooths; a face
//! that stands off its body's own axes; and a body that later operations
//! changed under the hole's edge.
//!
//! The doors are those of [`crate::a_profile_holds_its_faces_own_loop`].

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err
)]

use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use editor_core::names::{EntityKey, EntityRef, Entry};
use editor_core::{
    Bodies, BodyRead, CancelToken, CapEnd, DocEdit, EntityKind, EvalOptions, Evaluation, FaceLoop,
    FaceLoopFault, FaceLoopKind, Formula, LoftMatch, LoftSection, LoopAtEdge, LoopAtEdgeError,
    LoopProgram, MeridianEnd, Node, NodeErrorKind, OnFace, Operand, Pose2Def, ProfileDoc,
    ProfileEdgeRef, ProfileProgram, ProfileVertexRef, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, Resolution, ResolveError, RoleSeg, RunCtx, ScrewStance, SketchAxis, StableName,
    StepId, SweepMotion, Took,
};
use geom_core::{Decide, Point3, Real, Tol};
use topo::AtRestPolicy;

use crate::a_faces_loop_as_a_reader_meets_it::{
    NARROW, a_pipe, at_interval, body, cap, circle, cut, end_cap, extruded, in_the_replay, loops,
    run, set, slot, table, var,
};
use crate::a_profile_holds_its_faces_own_loop::{
    Held, OUTLINE, draw, hole, hole_of, names, near, raised, refused, step_of, volume,
};
use crate::fixture::{against, ang, insert, len, len2, revolve_about, scl, slid};

fn drawn_profile(doc: ProfileDoc, loops: Vec<Held>) -> (ProfileDoc, RecipeNodeId) {
    let program = ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    };
    insert(doc, Node::Profile(program))
}

/// A name of `kind` that `node` minted at one segment.
fn named(kind: EntityKind, node: RecipeNodeId, seg: RoleSeg) -> StableName {
    StableName {
        kind,
        node,
        path: vec![seg],
    }
}

/// The planar faces of `node`, each by its name.
fn planar(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<StableName> {
    (editor_core::all_faces(ev, node).into_iter())
        .filter(|f| {
            editor_core::face_carrier_kind(ev, node, f) == Ok(geom::SurfaceKind::Plane)
                && matches!(table(ev, node).lookup(f), Some(Entry::Unique(_)))
        })
        .collect()
}

/// The area of `face` off its edges alone, lines and circles.
fn area(ev: &Evaluation<f64>, node: RecipeNodeId, face: &StableName) -> f64 {
    let Some(Entry::Unique(EntityRef {
        key: EntityKey::Face(face),
        ..
    })) = table(ev, node).lookup(face)
    else {
        panic!("one face")
    };
    let b = body(ev, node);
    let pose = topo::readback::face_pose(b, *face).unwrap();
    let (n, o) = (pose.axis, pose.origin);
    let turn = |c: Point3<f64>, p: Point3<f64>, q: Point3<f64>| {
        let (u, w) = (p - c, q - c);
        u.cross(w).dot(n).atan2(u.dot(w))
    };
    let mut twice = 0.0;
    for (l, _) in b.face(*face).unwrap().cycle_loops() {
        let sides = l.sides();
        for (i, &(v, e)) in sides.iter().enumerate() {
            let end = |v| topo::readback::vertex_point(b, v).unwrap();
            let (a, z) = (end(v), end(sides[(i + 1) % sides.len()].0));
            let curve = b.edge(e).unwrap().certified().unwrap();
            twice += match curve.carrier() {
                topo::Curve3::Line(_) => (a - o).cross(z - o).dot(n),
                topo::Curve3::Circle(circle) => {
                    let about = topo::readback::edge_pose(b, e).unwrap();
                    let (c, r) = (about.origin, circle.radius());
                    let swept = if sides.len() == 1 {
                        let half = b.get_half_edge(b.get_edge(e).unwrap().he_plus).unwrap();
                        let with = half.parent_loop == l.key();
                        if with == (about.axis.dot(n) > 0.0) {
                            TAU
                        } else {
                            -TAU
                        }
                    } else {
                        let m = curve.mid_point();
                        turn(c, a, m) + turn(c, m, z)
                    };
                    r * r * swept + (c - o).cross(z - a).dot(n)
                }
                other => panic!("a side neither straight nor round: {other:?}"),
            };
        }
    }
    (twice / 2.0).abs()
}

/// `face` of `node` with all its loops, each hole by its edge `pick`, raised
/// by a quarter: the document, the profile and the solid.
fn whole_raised(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    face: &StableName,
    pick: usize,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let rings = loops(ev, node, face);
    let holes = (rings[1..].iter()).map(|(_, ring)| hole(node, &ring[pick % ring.len()]));
    let held = std::iter::once(OUTLINE).chain(holes).collect();
    let (doc, profile) = draw(doc, node, face, held).unwrap();
    let (doc, solid) = raised(doc, profile, 0.25);
    (doc, profile, solid)
}

/// Every planar face of `node`, raised whole ([`whole_raised`]), is a prism
/// on that face's own area. The number of faces.
fn every_face_raises(what: &str, doc: &ProfileDoc, node: RecipeNodeId) -> usize {
    let ev = run(doc);
    let faces = planar(&ev, node);
    for face in &faces {
        let most = (loops(&ev, node, face).iter())
            .map(|(_, ring)| ring.len())
            .max();
        for pick in 0..most.unwrap().min(2) {
            let (doc, _, solid) = whole_raised(doc, &ev, node, face, pick);
            near(
                volume(&run(&doc), solid),
                area(&ev, node, face) * 0.25,
                &format!("{what}: {face:?}"),
            );
        }
    }
    faces.len()
}

/// The body of `node`, a revolve, which has an axis to read too.
fn out(node: RecipeNodeId) -> BodyRead<Formula> {
    BodyRead::plain(Operand::output(node, 0))
}

/// The upright edges of the prism `node`.
fn uprights(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<StableName> {
    (table(&run(doc), node).iter())
        .map(|(name, _)| name.clone())
        .filter(|name| matches!(name.path.as_slice(), [RoleSeg::LateralEdge(_)]))
        .collect()
}

/// Why `node` refused, in words.
fn why<T: Real + AtRestPolicy + Decide>(ev: &Evaluation<T>, node: RecipeNodeId) -> String {
    ev.node_error(node).unwrap().kind.to_string()
}

// ---- A closed circular edge.

/// The rod of radius `R` = 1, or the pipe bored at `r` = 0.8 out of it, `d`
/// = 2 long, turned about the sketch's `y` in one whole turn, so that each
/// of its circles is one closed edge. Its ends are bare planes.
struct Turned {
    doc: ProfileDoc,
    node: RecipeNodeId,
    ends: Vec<StableName>,
    bored: bool,
}

fn turned(bored: bool) -> Turned {
    let doc = ProfileDoc::empty_derived("own-loop-turned", Tol::witness());
    let (doc, half) = if bored {
        let (doc, x) = var(doc, "x", 0.9, NARROW);
        let section = LoopProgram::Rectangle {
            centre: [x, len(1.0)],
            width: len(0.2),
            height: len(2.0),
        };
        drawn_profile(doc, vec![section.into()])
    } else {
        let (doc, d) = var(doc, "d", 2.0, NARROW);
        let section = LoopProgram::Rectangle {
            centre: [len(0.5), len(1.0)],
            width: len(1.0),
            height: d,
        };
        drawn_profile(doc, vec![section.into()])
    };
    let whole = revolve_about(half, (0.0, 0.0), ang(FRAC_PI_2), ang(TAU));
    let (doc, node) = insert(doc, whole);
    let ends = planar(&run(&doc), node);
    assert_eq!(ends.len(), 2, "two ends");
    Turned {
        doc,
        node,
        ends,
        bored,
    }
}

impl Turned {
    /// The loops that an end lends, `holes` of them holes.
    fn held(&self, end: &StableName, holes: bool) -> Vec<Held> {
        let rings = loops(&run(&self.doc), self.node, end);
        assert!(rings.iter().all(|(_, ring)| ring.len() == 1), "closed");
        assert_eq!(rings.len(), 1 + usize::from(self.bored));
        let holes = rings[1..].iter().filter(|_| holes);
        std::iter::once(OUTLINE)
            .chain(holes.map(|(_, ring)| hole(self.node, &ring[0])))
            .collect()
    }
}

/// How many entities each of the rows of `node` in a role that `of` answers
/// is on.
fn ties<T: Real + AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
    of: impl Fn(&RoleSeg) -> bool,
) -> Vec<usize> {
    (table(ev, node).iter())
        .filter(|(name, _)| name.node == node && of(&name.path[0]))
        .map(|(_, entry)| match entry {
            Entry::Unique(_) => 1,
            Entry::Tied(all) => all.len(),
        })
        .collect()
}

/// **A turned part's end lends its circles, each one closed edge**: swept
/// straight, round a bend and right round, off either end, with its bore or
/// without. A circle is swept as two halves that nothing tells apart (N2),
/// so all that stands over one is a tie of two: its walls, their rims and
/// the edges between them, and the vertices.
#[test]
fn a_turned_parts_ends_lend_their_closed_circles() {
    for bored in [false, true] {
        let part = turned(bored);
        for end in &part.ends {
            for holes in [false, bored] {
                let held = part.held(end, holes);
                let circles = held.len();
                let section = if holes { PI * (1.0 - 0.64) } else { PI };
                let (doc, profile) = draw(&part.doc, part.node, end, held).unwrap();
                let (doc, straight) = raised(doc, profile, 0.5);
                let about = |angle| revolve_about(profile, (3.0, 0.0), ang(FRAC_PI_2), ang(angle));
                let (doc, bend) = insert(doc, about(1.0));
                let (doc, ring) = insert(doc, about(TAU));
                let ev = run(&doc);
                near(volume(&ev, straight), section * 0.5, "straight");
                near(volume(&ev, bend), section * 3.0, "a bend");
                near(volume(&ev, ring), section * 3.0 * TAU, "a ring");
                let over = |node, of: fn(&RoleSeg) -> bool, each: usize| {
                    assert_eq!(ties(&ev, node, of), vec![2; circles * each]);
                };
                over(straight, |s| matches!(s, RoleSeg::Lateral(_)), 1);
                over(straight, |s| matches!(s, RoleSeg::LateralEdge(_)), 1);
                over(straight, |s| matches!(s, RoleSeg::RimEdge(..)), 2);
                over(straight, |s| matches!(s, RoleSeg::CapVertex(..)), 2);
                over(bend, |s| matches!(s, RoleSeg::Band(_)), 1);
                over(bend, |s| matches!(s, RoleSeg::BandRim(_)), 1);
                over(bend, |s| matches!(s, RoleSeg::Meridian(..)), 2);
                over(bend, |s| matches!(s, RoleSeg::MeridianVertex(..)), 2);
                over(ring, |s| matches!(s, RoleSeg::Band(_)), 1);
                over(ring, |s| matches!(s, RoleSeg::BandRim(_)), 1);
                over(ring, |s| matches!(s, RoleSeg::Meridian(..)), 1);
                over(ring, |s| matches!(s, RoleSeg::MeridianVertex(..)), 1);
            }
        }
    }
}

/// What the edge `edge` of `body` is to `profile`, as `ev` has the body
/// (`editor_core::eval::loop_at_edge`).
fn at_edge(
    (doc, ev): (&ProfileDoc, &Evaluation<f64>),
    profile: RecipeNodeId,
    (body, edge): (RecipeNodeId, &StableName),
) -> Result<LoopAtEdge<Operand>, LoopAtEdgeError> {
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("a profile")
    };
    let edge = Operand::select(Operand::output(body, 0), vec![edge.clone()]);
    editor_core::eval::loop_at_edge(doc, ev, program, &edge)
}

/// **A loop that a profile holds is not offered again, nor is one of a face
/// it is not drawn on**: a plate with one hole, and a profile on its top that
/// holds the outline.
#[test]
fn only_a_free_loop_of_the_sketched_face_is_offered() {
    let doc = ProfileDoc::empty_derived("own-loop-offered", Tol::witness());
    let rings = vec![
        slot((0.0, 0.0), (4.0, 3.0)).into(),
        slot((0.0, 0.0), (2.0, 1.0)).into(),
    ];
    let (doc, plate) = extruded(doc, rings, len(1.0));
    let top = end_cap(&doc, plate);
    let (doc, profile) = draw(&doc, plate, &top, vec![OUTLINE]).unwrap();
    let ev = run(&doc);
    let at = |edge: &StableName| at_edge((&doc, &ev), profile, (plate, edge)).unwrap();
    let on_top = loops(&ev, plate, &top);
    let outline = LoopAtEdge::Held {
        loop_: 0,
        of: FaceLoopKind::Outline,
    };
    assert_eq!(at(&on_top[0].1[1]), outline);
    let side = &on_top[1].1[2];
    let edge = Operand::select(Operand::output(plate, 0), vec![side.clone()]);
    assert_eq!(at(side), LoopAtEdge::Free(FaceLoop::Hole { edge }));
    for (_, ring) in loops(&ev, plate, &cap(&doc, plate, CapEnd::Start)) {
        assert_eq!(at(&ring[0]), LoopAtEdge::NotOnTheFace);
    }
}

/// **The end of what is swept from a face's closed circles lends its own in
/// turn.** Each rim there is two edges under one name, a tie, and both are in
/// one loop, so either picks that loop out: it is offered, it is held, and it
/// sweeps, however many times over.
#[test]
fn the_end_of_a_swept_closed_circle_lends_its_loops_in_turn() {
    let part = turned(true);
    let end = &part.ends[0];
    let (doc, first) = draw(&part.doc, part.node, end, part.held(end, true)).unwrap();
    let (doc, straight) = raised(doc, first, 0.5);
    let bend = revolve_about(first, (3.0, 0.0), ang(FRAC_PI_2), ang(1.0));
    let (mut doc, bend) = insert(doc, bend);
    for mut on in [straight, bend] {
        for _ in 0..2 {
            let ev = run(&doc);
            let end = far_end(&ev, on);
            let rims = tied_rims(&ev, on, &end);
            let held = vec![OUTLINE, hole(on, &rims[1])];
            let (drawn, none) = draw(&doc, on, &end, Vec::new()).unwrap();
            let (drawn, both) = draw(&drawn, on, &end, held).unwrap();
            let (swept, next) = raised(drawn, both, 0.25);
            let ev = run(&swept);
            let at = |profile, rim| at_edge((&swept, &ev), profile, (on, rim)).unwrap();
            assert_eq!(at(none, &rims[0]), LoopAtEdge::Free(FaceLoop::Outline));
            let hole = at(none, &rims[1]);
            assert!(matches!(hole, LoopAtEdge::Free(FaceLoop::Hole { .. })));
            let kinds = [FaceLoopKind::Outline, FaceLoopKind::Hole];
            for (loop_, (rim, of)) in (0..).zip(rims.iter().zip(kinds)) {
                assert_eq!(at(both, rim), LoopAtEdge::Held { loop_, of });
            }
            let ring = PI * (1.0 - 0.64);
            near(volume(&ev, next), ring * 0.25, "the next length of pipe");
            (doc, on) = (swept, next);
        }
    }
}

/// The far end of the sweep `on`, off the run: what its region is named by
/// is read off the face that lends the loops.
fn far_end(ev: &Evaluation<f64>, on: RecipeNodeId) -> StableName {
    let end = |name: &StableName| {
        use RoleSeg::{Cap, RevolveCap};
        matches!(
            name.path[..],
            [Cap(CapEnd::End, _) | RevolveCap(MeridianEnd::End, _)]
        )
    };
    (planar(ev, on).into_iter()).find(end).expect("a far end")
}

/// The names of the two rims of `end`, each a tie of its two halves.
fn tied_rims(ev: &Evaluation<f64>, on: RecipeNodeId, end: &StableName) -> [StableName; 2] {
    let rims = loops(ev, on, end);
    let [(_, outer), (_, bore)] = rims.as_slice() else {
        panic!("a pipe's end has two rims: {rims:?}")
    };
    [outer, bore].map(|rim| {
        assert_eq!((rim.len(), &rim[0]), (2, &rim[1]), "one name, twice");
        let row = table(ev, on).lookup(&rim[0]);
        assert!(matches!(row, Some(Entry::Tied(all)) if all.len() == 2));
        rim[0].clone()
    })
}

/// **A tie whose places are in two loops picks out neither**: a pipe's end
/// slotted across where its halves meet, so that each half of a rim bounds a
/// face of its own. The edge is on the face all the same, and is none of
/// another face's.
#[test]
fn a_tie_over_two_faces_picks_out_no_loop() {
    let part = turned(true);
    let end = &part.ends[0];
    let (doc, first) = draw(&part.doc, part.node, end, part.held(end, true)).unwrap();
    let (doc, pipe) = raised(doc, first, 0.5);
    let ev = run(&doc);
    let [rim, _] = tied_rims(&ev, pipe, &far_end(&ev, pipe));
    // A slot across the far end, on the plane where the halves meet.
    let across = slot((0.0, -0.5), (4.0, 0.5));
    let (doc, tool) = extruded(doc, vec![across.into()], len(0.2));
    let (doc, tool) = slid(doc, pipe, tool, [0.0, 0.0, -0.1]);
    let parted = Node::Subtract {
        from: pipe.into(),
        tool: tool.into(),
    };
    let (doc, parted) = insert(doc, parted);
    let ev = run(&doc);
    let faces = planar(&ev, parted);
    let has = |face: &StableName| (loops(&ev, parted, face).iter()).any(|(_, r)| r.contains(&rim));
    let (on, off): (Vec<_>, Vec<_>) = faces.iter().partition(|face| has(face));
    let ([half, _], [elsewhere, ..]) = (on.as_slice(), off.as_slice()) else {
        panic!("a half of the rim on each of two faces: {on:?}, {off:?}")
    };
    let (doc, empty) = draw(&doc, parted, half, Vec::new()).unwrap();
    let (doc, other) = draw(&doc, parted, elsewhere, Vec::new()).unwrap();
    let ev = run(&doc);
    let at = |profile| at_edge((&doc, &ev), profile, (parted, &rim));
    let refused = at(empty).unwrap_err();
    assert!(matches!(refused, LoopAtEdgeError::Tied(_)), "{refused:?}");
    assert!(refused.is_on_the_face());
    assert_eq!(at(other).unwrap(), LoopAtEdge::NotOnTheFace);

    // A hole written by it refuses as any reference to one of a tie does.
    let (doc, written) = draw(&doc, parted, half, vec![hole(parted, &rim)]).unwrap();
    let ev = run(&doc);
    match ev.node_error(written).map(|error| &error.kind) {
        Some(NodeErrorKind::SelectResolve { error, .. }) => {
            assert!(
                matches!(**error, ResolveError::Ambiguous { .. }),
                "{error:?}"
            );
        }
        other => panic!("no one hole: {other:?}"),
    }
}

/// A path that runs 1 straight and then a quarter turn of radius 3.
fn a_bent_path(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let chain = vec![
        ProgramStep::Start(len2([0.0, 0.0])),
        ProgramStep::Angle(ang(0.0)),
        ProgramStep::Line(len(1.0)),
        ProgramStep::Tangent,
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point(len2([4.0, 3.0])),
        }),
    ];
    let program = ProfileProgram {
        loops: vec![LoopProgram::Chain(chain).into()],
        ids: Vec::new(),
        on: None,
    };
    insert(doc, Node::Path(program))
}

/// `first` and `then`, a unit above it, joined point by point.
fn lofted(doc: ProfileDoc, first: RecipeNodeId, then: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let station = vec![editor_core::StationMove::Slide {
        along: editor_core::Axis3::Z,
        by: len(1.0),
    }];
    let then = vec![LoftSection {
        id: None,
        profile: then.into(),
        station,
    }];
    let loft = Node::Loft {
        first: first.into(),
        first_id: None,
        then,
        matching: LoftMatch::InOrder,
        v_degree: editor_core::Formula::count(1),
    };
    insert(doc, loft)
}

/// **A closed circle runs along a path and through a loft too**: a pipe run
/// off a turned pipe's end ties each leg's two halves. In a loft to a ring
/// that its author drew, the ring's halves are two steps' pieces and tell the
/// walls apart, so each has a name.
#[test]
fn a_closed_circle_runs_along_a_path_and_through_a_loft() {
    let part = turned(true);
    let end = &part.ends[0];
    let (doc, profile) = draw(&part.doc, part.node, end, part.held(end, true)).unwrap();
    let (doc, path) = a_bent_path(doc);
    let along_it = Node::Sweep {
        section: profile.into(),
        motion: SweepMotion::Path {
            path: path.into(),
            heading: ang(0.0),
        },
    };
    let (doc, along) = insert(doc, along_it);
    let rings = [1.0, 0.8].map(|r| circle([0.0; 2], len(r)).into()).to_vec();
    let (doc, drawn) = drawn_profile(doc, rings);
    let (doc, onto) = lofted(doc, profile, drawn);
    let ev = run(&doc);
    let section = PI * (1.0 - 0.64);
    near(
        volume(&ev, along),
        section * (1.0 + 3.0 * FRAC_PI_2),
        "the run",
    );
    near(volume(&ev, onto), section, "the loft");
    let walls = |node| {
        let wall = |seg: &RoleSeg| !matches!(seg, RoleSeg::Cap(..));
        let named = |(name, entry): (&StableName, &Entry)| {
            let faces = match entry {
                Entry::Unique(_) => 1,
                Entry::Tied(all) => all.len(),
            };
            (name.kind == EntityKind::Face && wall(&name.path[0])).then_some(faces)
        };
        table(&ev, node)
            .iter()
            .filter_map(named)
            .collect::<Vec<_>>()
    };
    // Two legs of two circles, and one slab of them, where the loft builds
    // each half as two walls.
    assert_eq!(walls(along), [2; 4]);
    assert_eq!(walls(onto), [1; 8]);
}

/// **A closed circle is coiled along a screw**: a spring's wire off a turned
/// rod's end, and a hose off a turned pipe's. The halves of each circle are a
/// tie as they are in an extrude.
#[test]
fn a_closed_circle_is_coiled_along_a_screw() {
    for bored in [false, true] {
        let part = turned(bored);
        let end = &part.ends[0];
        let (doc, profile) = draw(&part.doc, part.node, end, part.held(end, bored)).unwrap();
        let still = Formula::zero(editor_core::Dimension::Angle);
        let axis = Pose2Def::moved(SketchAxis::Y, [len(4.0), len(0.0)], still);
        let coil = Node::Sweep {
            section: profile.into(),
            motion: SweepMotion::Screw {
                stance: ScrewStance::Beside { axis: axis.into() },
                climb: len(3.0),
                extent: editor_core::ScrewExtent::Turns(scl(0.5)),
            },
        };
        let (doc, wire) = insert(doc, coil);
        let ev = run(&doc);
        // Pappus's, since the climb runs along the section.
        let (circles, section) = if bored { (2, PI * 0.36) } else { (1, PI) };
        let (coiled, exact) = (volume(&ev, wire), section * PI * 4.0);
        assert!(
            (coiled - exact).abs() < 1e-3 * exact,
            "{coiled} against {exact}"
        );
        let over = |of: fn(&RoleSeg) -> bool| ties(&ev, wire, of);
        assert_eq!(over(|s| matches!(s, RoleSeg::Lateral(_))), vec![2; circles]);
        assert_eq!(
            over(|s| matches!(s, RoleSeg::LateralEdge(_))),
            vec![2; circles]
        );
        assert_eq!(
            over(|s| matches!(s, RoleSeg::RimEdge(..))),
            vec![2; 2 * circles]
        );
        assert_eq!(
            over(|s| matches!(s, RoleSeg::CapVertex(..))),
            vec![2; 2 * circles]
        );
    }
}

/// **What is built on a turned pipe's end joins it**: the elbow that leaves
/// it, and the straight run past the elbow's own far end, whose circles are
/// two edges each.
#[test]
fn an_elbow_on_a_turned_pipe_is_one_solid_with_it() {
    let part = turned(true);
    let end = &part.ends[1];
    let (doc, profile) = draw(&part.doc, part.node, end, part.held(end, true)).unwrap();
    // One of the two headings bends away from the pipe.
    let section = PI * (1.0 - 0.64);
    let joined: Vec<f64> = [-FRAC_PI_2, FRAC_PI_2]
        .into_iter()
        .filter_map(|angle| {
            let turned = revolve_about(profile, (3.0, 0.0), ang(FRAC_PI_2), ang(angle));
            let (doc, bend) = insert(doc.clone(), turned);
            let members = Bodies::spelled(vec![out(part.node), out(bend)]);
            let (doc, joined) = insert(doc, Node::Union { members });
            let ev = run(&doc);
            ev.node_error(joined).is_none().then(|| volume(&ev, joined))
        })
        .collect();
    let whole = section * (2.0 + 3.0 * FRAC_PI_2);
    assert!(
        joined.iter().any(|v| (v - whole).abs() < 1e-9 * whole),
        "{joined:?} against {whole}"
    );
}

/// `read` of `doc` at `f64`, `Interval` and the replay, all alike.
fn alike<R: PartialEq + core::fmt::Debug>(
    doc: &ProfileDoc,
    at_f64: impl Fn(&Evaluation<f64>) -> R,
    interval: impl Fn(&Evaluation<geom_core::Interval>) -> R,
    replay: impl Fn(&Evaluation<geom_core::Sym<f64>>) -> R,
) {
    let read = at_f64(&run(doc));
    assert_eq!(interval(&at_interval(doc)), read);
    assert_eq!(in_the_replay(doc, replay), read);
}

/// Every row of `node`, a tie by how many share it.
fn rows<T: Real + AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> BTreeSet<(StableName, usize)> {
    (table(ev, node).iter())
        .map(|(name, entry)| match entry {
            Entry::Unique(_) => (name.clone(), 1),
            Entry::Tied(all) => (name.clone(), all.len()),
        })
        .collect()
}

/// **A tied wall is carried on by what is built past it**: a block bored by a
/// turned pipe's bore, its edge filleted, a key cut and a boss joined
/// elsewhere, at `f64`, `Interval` and the replay. A selection of the tied
/// wall is ambiguous, and never one of the two halves.
#[test]
fn a_tied_wall_is_carried_on_and_never_chosen_between() {
    let part = turned(true);
    let end = &part.ends[1];
    let rings = loops(&run(&part.doc), part.node, end);
    let held = vec![
        slot((0.0, 0.0), (4.0, 3.0)).into(),
        hole(part.node, &rings[1].1[0]),
    ];
    let (doc, profile) = draw(&part.doc, part.node, end, held).unwrap();
    let (doc, block) = raised(doc, profile, 1.0);
    let bore = step_of(&doc, profile, 1);
    let edges = uprights(&doc, block);
    let drawn = |edge: &&StableName| {
        !matches!(
            edge.path.as_slice(),
            [RoleSeg::LateralEdge(ProfileVertexRef::Between { .. })]
        )
    };
    let one = edges.iter().find(drawn).unwrap().clone();
    let (doc, filleted) = insert(doc, Node::fillet(block, len(0.2), vec![one]));
    let far = (planar(&run(&doc), block).into_iter())
        .find(|f| matches!(f.path[0], RoleSeg::Cap(CapEnd::End, _)))
        .unwrap();
    // Both stand on the block's far end: a key through it and a boss.
    let on_the_end = |doc: ProfileDoc, at, (w, h), by| {
        let square = slot(at, (w, h)).into();
        let (doc, profile) = draw(&doc, block, &far, vec![square]).unwrap();
        raised(doc, profile, by)
    };
    let (doc, key) = on_the_end(doc, (-1.6, 0.0), (0.4, 0.4), -1.0);
    let (doc, keyed) = insert(
        doc,
        Node::Subtract {
            from: filleted.into(),
            tool: key.into(),
        },
    );
    let (doc, boss) = on_the_end(doc, (1.5, 0.0), (0.5, 0.5), 0.5);
    let members = Bodies::spelled(vec![keyed.into(), boss.into()]);
    let (doc, joined) = insert(doc, Node::Union { members });
    let ev = run(&doc);
    let solid = 12.0 - PI * 0.64;
    near(volume(&ev, block), solid, "the block");
    let solid = solid - 0.04 * (1.0 - PI / 4.0);
    near(volume(&ev, filleted), solid, "filleted");
    near(volume(&ev, keyed), solid - 0.16, "keyed");
    near(volume(&ev, joined), solid - 0.16 + 0.125, "with a boss");
    for node in [block, filleted, keyed, joined] {
        let halves = |ev: &Evaluation<f64>| {
            (rows(ev, node).into_iter())
                .filter(|(name, _)| name.kind == EntityKind::Face)
                .filter(|(_, n)| *n == 2)
                .count()
        };
        assert_eq!(halves(&ev), 1, "the bore's two halves are one name");
    }
    let built = [block, filleted, keyed, joined];
    alike(
        &doc,
        |ev| built.map(|node| rows(ev, node)),
        |ev| built.map(|node| rows(ev, node)),
        |ev| built.map(|node| rows(ev, node)),
    );

    let wall = (table(&ev, block).iter())
        .map(|(name, _)| name.clone())
        .find(|name| {
            matches!(name.path.as_slice(), [RoleSeg::Lateral(run)]
                if run.pieces()[0].step() == Some(bore))
        })
        .unwrap();
    let ctx = RunCtx {
        doc: &doc,
        eval: &ev,
    };
    let at = doc.output(block, 0).unwrap();
    match editor_core::resolve(ctx, at, &wall).unwrap() {
        Resolution::Failed(failure) => {
            assert!(matches!(failure.error, ResolveError::Ambiguous { .. }));
        }
        other => panic!("two walls have the name: {other:?}"),
    }
    let rim = named(
        EntityKind::Edge,
        block,
        RoleSeg::RimEdge(CapEnd::End, wall_run(&wall)),
    );
    let (doc, chosen) = insert(doc, Node::fillet(block, len(0.05), vec![rim]));
    let ev = run(&doc);
    let kind = &ev.node_error(chosen).unwrap().kind;
    assert!(
        matches!(kind, NodeErrorKind::SelectResolve { error, .. }
            if matches!(**error, ResolveError::Ambiguous { .. })),
        "{kind}"
    );
}

/// The run that `wall` stands over.
fn wall_run(wall: &StableName) -> editor_core::PieceRun {
    match wall.path.as_slice() {
        [RoleSeg::Lateral(run)] => run.clone(),
        other => panic!("a wall: {other:?}"),
    }
}

// ---- A smooth outline that a blend made.

/// **A rounded top lends its smooth outline**: a box with its uprights
/// filleted, and its top's rim then filleted or chamfered. Two of the rim's
/// bands meet along the section where both end, which is a row of both and
/// where they touch, so the outline runs on there.
#[test]
fn a_rounded_tops_outline_is_smooth_where_two_bands_meet() {
    let base = ProfileDoc::empty_derived("own-loop-rounded", Tol::witness());
    let (base, plate) = extruded(base, vec![slot((0.0, 0.0), (4.0, 3.0)).into()], len(1.0));
    let edges = uprights(&base, plate);
    let top = end_cap(&base, plate);
    for (upright, rim) in [(0.3, 0.05), (0.3, 0.1), (0.25, 0.12), (0.4, 0.15)] {
        let (doc, sides) = insert(
            base.clone(),
            Node::fillet(plate, len(upright), edges.clone()),
        );
        let ring = loops(&run(&doc), sides, &top)[0].1.clone();
        for round in [Node::fillet, Node::chamfer] {
            let (doc, rounded) = insert(doc.clone(), round(sides, len(rim), ring.clone()));
            let (doc, _, solid) = whole_raised(&doc, &run(&doc), rounded, &top, 0);
            let corner = upright - rim;
            let area = (4.0 - 2.0 * rim) * (3.0 - 2.0 * rim) - (4.0 - PI) * corner * corner;
            near(volume(&run(&doc), solid), area * 0.25, "the top's prism");
        }
    }
}

/// The same outline at a point, at `Interval` and in the replay. Over a box the
/// blend under it alone takes minutes, and a filleted box's outline is read
/// there (`a_profile_holds_its_faces_own_loop`).
#[test]
fn a_rounded_tops_outline_reads_alike_off_its_points() {
    let doc = ProfileDoc::empty_derived("own-loop-rounded", Tol::witness());
    let (doc, plate) = extruded(doc, vec![slot((0.0, 0.0), (4.0, 3.0)).into()], len(1.0));
    let (edges, top) = (uprights(&doc, plate), end_cap(&doc, plate));
    let (doc, r) = var(doc, "r", 0.3, 1e-12);
    let (doc, sides) = insert(doc, Node::fillet(plate, r, edges));
    let ring = loops(&run(&doc), sides, &top)[0].1.clone();
    let (doc, rounded) = insert(doc, Node::fillet(sides, len(0.05), ring));
    let (doc, _, solid) = whole_raised(&doc, &run(&doc), rounded, &top, 0);
    let read = names(&run(&doc), solid);
    assert_eq!(names(&at_interval(&doc), solid), read);
    assert_eq!(in_the_replay(&doc, |ev| names(ev, solid)), read);
}

/// **A corner that another edge ends at says so, by its sides' names**: a
/// side wall of a box whose uprights and top rim are filleted, where the two
/// fillets meet beside it.
#[test]
fn a_corner_that_a_fillet_ends_at_is_said_by_its_sides() {
    let doc = ProfileDoc::empty_derived("own-loop-fourth", Tol::witness());
    let (doc, plate) = extruded(doc, vec![slot((0.0, 0.0), (4.0, 3.0)).into()], len(1.0));
    let edges = uprights(&doc, plate);
    let (doc, sides) = insert(doc, Node::fillet(plate, len(0.3), edges));
    let ring = loops(&run(&doc), sides, &end_cap(&doc, plate))[0].1.clone();
    let (doc, rounded) = insert(doc, Node::fillet(sides, len(0.1), ring));
    let ev = run(&doc);
    let side = (planar(&ev, rounded).into_iter())
        .find(|f| matches!(f.path.as_slice(), [RoleSeg::Lateral(_)]))
        .unwrap();
    let edges = loops(&ev, rounded, &side)[0].1.clone();
    let (doc, profile) = draw(&doc, rounded, &side, vec![OUTLINE]).unwrap();
    let (loop_, of, fault) = refused(&doc, profile);
    assert_eq!((loop_, of), (0, FaceLoopKind::Outline));
    let FaceLoopFault::Joint {
        between,
        why: unread,
        ..
    } = fault
    else {
        panic!("a joint refuses: {fault:?}")
    };
    assert!(matches!(
        *unread,
        topo::LoopJointRefusal::Valence { valence: 4, .. }
    ));
    let at = edges.iter().position(|e| *e == *between[0]).unwrap();
    assert_eq!(*between[1], edges[(at + 1) % edges.len()]);
    let said = why(&run(&doc), profile);
    for words in [
        "where the surviving part of the trim edge on the side wall",
        "meets the mate-side trim edge of the blend band",
        "another edge, often a fillet's, ends at that corner",
    ] {
        assert!(said.contains(words), "{said}");
    }
}

// ---- A face that stands off its body's axes.

/// A plate with an off-centre three-sided hole, and `at` on it turned by
/// `angle` about `x` cut away above.
fn a_plate() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("own-loop-placed", Tol::witness());
    let hole = LoopProgram::polygon([(0.2, 0.1), (1.4, 0.3), (0.5, 0.9)]).unwrap();
    extruded(
        doc,
        vec![slot((0.0, 0.0), (4.0, 3.0)).into(), hole.into()],
        len(1.0),
    )
}

/// How many faces `node` has.
fn faces(ev: &Evaluation<f64>, node: RecipeNodeId) -> usize {
    editor_core::all_faces(ev, node).len()
}

/// **The loops stand where the face does**: raised off a plate's underside,
/// off its side, off a slanted cut, or off the plate turned in space, they
/// cover the face exactly, so the two are one solid. Its walls run on past
/// the underside and the side, and at the slant the raised ones are new.
#[test]
fn a_loop_stands_where_its_face_does() {
    let (doc, plate) = a_plate();
    let joined = |doc: &ProfileDoc, node, face: &StableName| {
        let (doc, _, solid) = whole_raised(doc, &run(doc), node, face, 0);
        let members = Bodies::spelled(vec![node.into(), solid.into()]);
        let (doc, both) = insert(doc, Node::Union { members });
        let ev = run(&doc);
        near(
            volume(&ev, both),
            volume(&ev, node) + area(&ev, node, face) * 0.25,
            "both",
        );
        (faces(&ev, both), faces(&ev, node))
    };
    let under = cap(&doc, plate, CapEnd::Start);
    assert_eq!(joined(&doc, plate, &under), (9, 9));
    let sides: Vec<StableName> = (planar(&run(&doc), plate).into_iter())
        .filter(|f| matches!(f.path.as_slice(), [RoleSeg::Lateral(_)]))
        .collect();
    assert_eq!(sides.len(), 7);
    for side in &sides {
        // A side of the plate runs on along itself; the hole's own sides
        // raise into the hole.
        let ev = run(&doc);
        if loops(&ev, plate, side)[0]
            .1
            .iter()
            .any(|edge| loops(&ev, plate, &end_cap(&doc, plate))[0].1.contains(edge))
        {
            assert_eq!(joined(&doc, plate, side), (9, 9), "{side:?}");
        }
    }

    let (doc, slab) = extruded(doc, vec![slot((0.0, 0.0), (9.0, 9.0)).into()], len(3.0));
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let tilt =
        editor_core::rotate_then_translate([1.0, 0.0, 0.0], 0.2, [0.0, 0.0, 0.6], band).unwrap();
    let whole = Operand::output(plate, 0);
    let (doc, slab) = against(doc, whole.clone(), slab, &tilt);
    let (doc, slant) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(whole),
            tool: slab.into(),
        },
    );
    let ev = run(&doc);
    let slanted = (planar(&ev, slant).into_iter())
        .find(|f| !matches!(f.path[0], RoleSeg::Lateral(_) | RoleSeg::Cap(..)))
        .unwrap();
    assert_eq!(loops(&ev, slant, &slanted).len(), 2, "with its hole");
    // The slant is covered. Two of the prism's seven walls run on along the
    // plate's sides that the slant's axis is square to, and five and its end
    // are new.
    assert_eq!(joined(&doc, slant, &slanted), (14, 9));

    let (doc, turned) = crate::fixture::xform(doc, plate, [1.0, 2.0, 3.0], [1.0, 1.0, 0.5], 1.1);
    for end in [CapEnd::Start, CapEnd::End] {
        let cap = cap(&doc, plate, end);
        assert_eq!(joined(&doc, turned, &cap), (9, 9));
    }
}

/// **Every planar face of a body lends its loops**, a hole by any of its
/// edges: of a shelled box, a turned segment, a union and an intersection.
#[test]
fn every_planar_face_of_a_body_lends_its_loops() {
    let doc = ProfileDoc::empty_derived("own-loop-shelled", Tol::witness());
    let (doc, plate) = extruded(doc, vec![slot((0.0, 0.0), (3.0, 2.0)).into()], len(1.0));
    let edges = uprights(&doc, plate);
    let (doc, rounded) = insert(doc, Node::fillet(plate, len(0.3), edges));
    let top = end_cap(&doc, plate);
    let (doc, open) = insert(
        doc,
        Node::shell(rounded, len(0.1), crate::fixture::flat(vec![top])),
    );
    assert_eq!(every_face_raises("an open box", &doc, open), 11);

    let doc = ProfileDoc::empty_derived("own-loop-segment", Tol::witness());
    let section = vec![
        slot((1.0, 0.5), (0.6, 1.0)).into(),
        circle([1.0, 0.5], len(0.2)).into(),
    ];
    let (doc, section) = drawn_profile(doc, section);
    for angle in [1.3, -1.3] {
        let segment = revolve_about(section, (0.0, 0.0), ang(FRAC_PI_2), ang(angle));
        let (doc, segment) = insert(doc.clone(), segment);
        assert_eq!(every_face_raises("a segment", &doc, segment), 4);
    }

    let doc = ProfileDoc::empty_derived("own-loop-joined", Tol::witness());
    let bored = |x, w: LoopProgram<_>, r| vec![w.into(), circle([x, 0.0], len(r)).into()];
    let (doc, a) = extruded(
        doc,
        bored(-0.5, slot((0.0, 0.0), (2.0, 2.0)), 0.3),
        len(1.0),
    );
    let round = circle([1.0, 0.0], len(0.8));
    let (doc, b) = extruded(doc, bored(1.0, round, 0.2), len(1.0));
    let (doc, b) = slid(doc, a, b, [0.0; 3]);
    let members = || Bodies::spelled(vec![a.into(), b.into()]);
    let (doc, joined) = insert(doc, Node::Union { members: members() });
    let (doc, met) = insert(doc, Node::Intersect { members: members() });
    assert!(every_face_raises("a union", &doc, joined) >= 5);
    // Its two ends. Its flat side is parted by the hole into two faces of one
    // name.
    assert_eq!(every_face_raises("an intersection", &doc, met), 2);
    let parted = |(name, n): &(StableName, usize)| name.kind == EntityKind::Face && *n == 2;
    assert_eq!(
        rows(&run(&doc), met).iter().filter(|r| parted(r)).count(),
        1
    );
}

// ---- What names say of an edge.

/// The lune between two circles that kiss at the origin, its first leg
/// ending in the cusp, so that the side it is named first by starts there on
/// one of its two ends.
fn a_lune_drawn_to_its_cusp(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let end = |target| ProgramStep::ArcTo(ProgramArcData::End { target });
    let chain = vec![
        ProgramStep::Start(len2([0.0, 2.0])),
        ProgramStep::Angle(ang(0.0)),
        end(ProgramTarget::Point(len2([0.0, 0.0]))),
        ProgramStep::Cusp,
        end(ProgramTarget::Point(len2([0.0, 4.0]))),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    extruded(doc, vec![LoopProgram::Chain(chain).into()], len(1.0))
}

/// **The steps never start at a cusp**, whichever side's name comes first:
/// a lune's two ends are walked opposite ways, and on one of them the first
/// side in name order leaves the cusp.
#[test]
fn a_loop_whose_first_side_leaves_a_cusp_starts_elsewhere() {
    let doc = ProfileDoc::empty_derived("own-loop-cusp", Tol::witness());
    let (doc, lune) = a_lune_drawn_to_its_cusp(doc);
    assert_eq!(every_face_raises("a lune", &doc, lune), 3);
}

/// **A wall over several sides says them as a set, in name order** (N1): a
/// loft's arc is cut into three parts, each an edge of its end, on one
/// circle. The loft's two ends are walked opposite ways round the parts, so on
/// one of them the walk is not in name order, and a wall over all of them is
/// said alike.
#[test]
fn a_wall_over_a_lofts_arcs_says_them_in_name_order() {
    let doc = ProfileDoc::empty_derived("own-loop-arcs", Tol::witness());
    let flatted = |doc, r: f64| {
        let chain = vec![
            ProgramStep::Start(len2([-0.6 * r, -0.8 * r])),
            ProgramStep::Angle(ang(-0.6f64.atan2(0.8))),
            ProgramStep::ArcTo(ProgramArcData::End {
                target: ProgramTarget::Point(len2([-0.6 * r, 0.8 * r])),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ];
        drawn_profile(doc, vec![LoopProgram::Chain(chain).into()])
    };
    let (doc, low) = flatted(doc, 2.0);
    let (doc, high) = flatted(doc, 1.0);
    let (doc, loft) = lofted(doc, low, high);
    for (end, r) in [(CapEnd::Start, 2.0), (CapEnd::End, 1.0)] {
        let face = cap(&doc, loft, end);
        let parts = loops(&run(&doc), loft, &face)[0].1.len() - 1;
        assert!(parts > 2, "the arc is in {parts} parts");
        let (doc, _, solid) = whole_raised(&doc, &run(&doc), loft, &face, 0);
        let ev = run(&doc);
        let area = r * r * (PI - 0.6f64.acos() + 0.48);
        near(volume(&ev, solid), area * 0.25, "a disc with a flat");
        let runs: Vec<Vec<ProfileEdgeRef>> = (names(&ev, solid).iter())
            .filter(|name| matches!(name.path.as_slice(), [RoleSeg::Lateral(_)]))
            .map(|name| wall_run(name).pieces().to_vec())
            .collect();
        assert!(runs.iter().any(|run| run.len() == parts), "{runs:?}");
        for run in &runs {
            assert!(run.is_sorted(), "{run:?}");
        }
    }
}

/// **A corner beside a side that a cut joined is offered to what named it
/// before**: a bore's two arcs, joined by a key into one, and a selection of
/// each corner that stands where it stood.
#[test]
fn a_corner_beside_a_joined_side_is_offered() {
    let (doc, pipe) = a_pipe();
    let cap = end_cap(&doc, pipe);
    let bore = loops(&run(&doc), pipe, &cap)[1].1.clone();
    // A key over the vertices at both ends of the bore's arcs, and, once it
    // is shorter, over the one at +x alone.
    let (doc, long) = var(doc, "long", 1.6, NARROW);
    let (doc, mid) = var(doc, "mid", 0.0, NARROW);
    let key = LoopProgram::Rectangle {
        centre: [mid, len(0.0)],
        width: long,
        height: len(0.3),
    };
    let (doc, across) = cut(doc, pipe, pipe, key);
    let (doc, profile) = draw(&doc, across, &cap, vec![OUTLINE, hole(across, &bore[0])]).unwrap();
    let (doc, swept) = raised(doc, profile, 0.5);
    let ends = |ev: &Evaluation<f64>| -> Vec<(StableName, [i64; 2])> {
        let b = body(ev, swept);
        (table(ev, swept).iter())
            .filter(|(name, _)| {
                matches!(name.path.as_slice(), [RoleSeg::CapVertex(CapEnd::End, _)])
            })
            .map(|(name, entry)| {
                let Entry::Unique(EntityRef {
                    key: EntityKey::Vertex(v),
                    ..
                }) = entry
                else {
                    panic!("one vertex: {name:?}")
                };
                let p = topo::readback::vertex_point(b, *v).unwrap();
                (name.clone(), [p.x, p.y].map(|c| (c * 1e6).round() as i64))
            })
            .collect()
    };
    let before = ends(&run(&doc));
    let doc = set(&set(&doc, "long", 0.8), "mid", 0.4);
    let ev = run(&doc);
    let after = ends(&ev);
    let ctx = RunCtx {
        doc: &doc,
        eval: &ev,
    };
    let at = doc.output(swept, 0).unwrap();
    let mut offered = 0;
    for (name, place) in &before {
        let Some((now, _)) = after.iter().find(|(_, there)| there == place) else {
            continue;
        };
        match editor_core::resolve(ctx, at, name).unwrap() {
            Resolution::Resolved(_) => assert_eq!(name, now),
            Resolution::Failed(failure) => {
                assert_eq!(failure.offers, std::slice::from_ref(now), "{name:?}");
                offered += 1;
            }
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(offered, 2, "the arcs' two corners at the key");
}

// ---- Edges that name no one hole.

/// **An edge that a cut shortened refuses past a union**, which keeps no
/// record of its stretches: the plate's hole notched, a lug joined
/// elsewhere, and the hole asked for by the side that the notch shortened.
/// By an edge that the hole has now it is found.
#[test]
fn a_shortened_edge_refuses_past_a_union() {
    let doc = ProfileDoc::empty_derived("own-loop-unfollowed", Tol::witness());
    let rings = vec![
        slot((0.0, 0.0), (4.0, 3.0)).into(),
        slot((0.0, 0.0), (2.0, 1.0)).into(),
    ];
    let (doc, plate) = extruded(doc, rings, len(1.0));
    let top = end_cap(&doc, plate);
    let ring = loops(&run(&doc), plate, &top)[1].1.clone();
    let (doc, notched) = cut(doc, plate, plate, slot((0.0, 0.5), (0.4, 0.4)));
    let left = loops(&run(&doc), notched, &top)[1].1.clone();
    let short: Vec<&StableName> = ring.iter().filter(|side| !left.contains(side)).collect();
    let [short] = short[..] else {
        panic!("the notch shortens one side: {short:?}")
    };
    let (doc, lug) = extruded(doc, vec![slot((2.2, 0.0), (1.0, 0.5)).into()], len(0.5));
    let (doc, lug) = slid(doc, plate, lug, [0.0, 0.0, 0.2]);
    let members = Bodies::spelled(vec![notched.into(), lug.into()]);
    let (doc, joined) = insert(doc, Node::Union { members });
    let read = doc.output(notched, 0).unwrap();
    let worn = |name: &StableName| {
        let of = name.clone().into();
        named(name.kind, joined, RoleSeg::From { read, of })
    };
    let holed = |edge: &StableName| {
        draw(&doc, joined, &worn(&top), vec![OUTLINE, hole(joined, edge)]).unwrap()
    };
    let (by_the_old, profile) = holed(&worn(short));
    assert_eq!(
        refused(&by_the_old, profile),
        (1, FaceLoopKind::Hole, FaceLoopFault::Unfollowed)
    );
    let now = loops(&run(&doc), joined, &worn(&top))[1].1.clone();
    let (by_one_it_has, profile) = holed(&now[0]);
    let (by_one_it_has, solid) = raised(by_one_it_has, profile, 0.5);
    near(
        volume(&run(&by_one_it_has), solid),
        (12.0 - 2.0 - 0.4 * 0.2) * 0.5,
        "the top's prism",
    );
}

/// **Two members of a family are two bodies**: a hole of one, asked of a
/// profile drawn on another, refuses at the evaluation, which alone knows
/// their indices' values.
#[test]
fn a_hole_of_another_member_refuses() {
    let (doc, plate) = a_plate();
    let ring = loops(&run(&doc), plate, &end_cap(&doc, plate))[1].1.clone();
    let (doc, _, row) = crate::fixture::linear(doc, plate, [1.0, 0.0, 0.0], 6.0, 3);
    let drawn = |of: u32| {
        let edge = crate::fixture::read_member(row, &[of], ring[0].clone());
        editor_core::draw_on_face(
            &doc,
            BodyRead::member(row, &[1]),
            end_cap(&doc, plate),
            vec![OUTLINE, hole_of(edge)],
            OnFace::nearest(),
            &EvalOptions::default(),
            &CancelToken::new(),
            Tol::witness(),
        )
        .unwrap()
    };
    let own = drawn(1);
    let (doc, solid) = raised(own.doc, own.profile, 0.5);
    let ev = run(&doc);
    let face = area(&ev, plate, &end_cap(&doc, plate));
    near(volume(&ev, solid), face * 0.5, "the member's own hole");
    let other = drawn(2);
    assert_eq!(
        refused(&other.doc, other.profile),
        (1, FaceLoopKind::Hole, FaceLoopFault::OtherBody)
    );
}

/// **A step that turns from a face's loop into a drawn one, or back, takes
/// what was named by what it was**: its pieces are edges of the face in one
/// and the step's own in the other, whichever kept the id.
#[test]
fn a_step_that_changes_kind_takes_its_pieces() {
    let (doc, pipe) = a_pipe();
    let round = || -> Held { circle([0.0; 2], len(0.3)).into() };
    for (first, then) in [(OUTLINE, round()), (round(), OUTLINE)] {
        let (doc, profile) = draw(&doc, pipe, &end_cap(&doc, pipe), vec![first.clone()]).unwrap();
        let (doc, swept) = raised(doc, profile, 0.5);
        let rim = names(&run(&doc), swept)
            .into_iter()
            .find(|name| matches!(name.path.as_slice(), [RoleSeg::RimEdge(CapEnd::End, _)]))
            .unwrap();
        let (doc, _) = insert(doc, Node::fillet(swept, len(0.05), vec![rim]));
        let id: StepId = step_of(&doc, profile, 0);
        let took = |to: Held| -> Vec<Took> {
            let edit = DocEdit::SetProgram {
                node: profile,
                loops: vec![to],
                ids: vec![vec![Some(id)]],
                fresh: Vec::new(),
            };
            let rows = doc.apply(&edit, Tol::witness()).unwrap().maintenance;
            (rows.iter())
                .filter_map(|row| match row {
                    editor_core::Maintenance::Strand { took, .. }
                    | editor_core::Maintenance::StrandedSelection { took, .. } => Some(*took),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(took(then), [Took::Piece]);
        assert!(took(first).is_empty());
    }
}
