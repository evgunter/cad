//! **A strut is where the picture showed it** (`viewer::loftmatch`): a
//! point clicked on a section where the loft tool stands it is the point
//! the loft built from the stored match passes through, whichever way the
//! section's loops are drawn, whatever carries the first section, and
//! however the later one stands.

#![allow(clippy::expect_used, clippy::panic)]

use pncad::document::{
    Axis3, Dimension, Doc, DrawnOn, Formula, LoftMatch, LoftSection, LoopProgram, Node, Operand,
    ProfileProgram, RecipeNodeId, StationMove,
};
use pncad::geom_core::{Point2, Point3};
use pncad::profile::{ArcData, Step, Target};
use viewer::display::DisplayView;
use viewer::input::ViewportSize;
use viewer::loftmatch::{MatchChoice, MatchDraft, Side, place, under};
use viewer::session::{DocSession, SessionOp};
use viewer::test_support::{inserted, len};

/// A D on `s` metres: a flat side from its lower to its upper corner by
/// way of two sides, closed by an arc; `turned` draws it the other way.
fn d_shape(s: f64, turned: bool) -> LoopProgram<Formula> {
    let arc = |target, b| Step::ArcTo(ArcData::Bulge { target, b });
    let p = |x: f64, y: f64| Point2::new(s * x, s * y);
    let steps = if turned {
        vec![
            Step::Start(p(-1.0, -1.0)),
            arc(Target::Point(p(-1.0, 1.0)), -0.5),
            Step::LineTo(Target::Point(p(1.0, 1.0))),
            Step::LineTo(Target::Point(p(1.0, -1.0))),
            Step::LineTo(Target::Start),
        ]
    } else {
        vec![
            Step::Start(p(-1.0, -1.0)),
            Step::LineTo(Target::Point(p(1.0, -1.0))),
            Step::LineTo(Target::Point(p(1.0, 1.0))),
            Step::LineTo(Target::Point(p(-1.0, 1.0))),
            arc(Target::Start, 0.5),
        ]
    };
    crate::common::shape(&steps)
}

/// [`holed_on`] with the second section free, the first on the world or on
/// the turned datum.
fn holed(on_datum: bool) -> (Doc<ProfileProgram>, [RecipeNodeId; 2], RecipeNodeId) {
    holed_on([on_datum, false])
}

/// A loft of two holed Ds in order, each free or, where `on_datum` says so,
/// drawn on a turned datum, the second slid and spun about two axes: the
/// document, its profiles, the loft. No two sides are parallel, so no wall is
/// flat, and a strut part way along any side is a seam of the body.
fn holed_on(on_datum: [bool; 2]) -> (Doc<ProfileProgram>, [RecipeNodeId; 2], RecipeNodeId) {
    let tol = pncad::tolerance::witness();
    let mut doc = Doc::<ProfileProgram>::empty_derived("loft-match-places", tol);
    let turn = |a: f64| Formula::literal(a, Dimension::Angle).expect("an angle");
    let mut on = None;
    if on_datum.contains(&true) {
        use pncad::document::{Coord, Placed, TargetAxis, VarId};
        let values = vec![
            (Coord::Spin(Some(TargetAxis::X)), turn(0.5)),
            (Coord::Spin(Some(TargetAxis::Y)), turn(-0.8)),
            (Coord::Spin(Some(TargetAxis::Z)), turn(0.0)),
            (Coord::slide(TargetAxis::X), len(0.01)),
            (Coord::slide(TargetAxis::Y), len(0.02)),
            (Coord::slide(TargetAxis::Z), len(-0.03)),
        ];
        let bundle = Placed::of(&doc, Vec::new(), values).bundle();
        let (with, datum) = inserted(&doc, Node::datum(Operand::Var(VarId::WORLD), bundle), tol);
        doc = with;
        on = Some(DrawnOn {
            frame: Operand::Var(doc.output(datum, 0).expect("its frame")),
            faces: Vec::new(),
        });
    }
    let hole = |r| crate::common::circle_at([0.0, 0.0], r);
    let profile = |loops, on| {
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on,
        })
    };
    let (doc, a) = inserted(
        &doc,
        profile(
            vec![d_shape(0.02, false).into(), hole(0.006).into()],
            on.clone().filter(|_| on_datum[0]),
        ),
        tol,
    );
    let (doc, b) = inserted(
        &doc,
        profile(
            vec![d_shape(0.015, true).into(), hole(0.004).into()],
            on.filter(|_| on_datum[1]),
        ),
        tol,
    );
    let station = vec![
        StationMove::Slide {
            along: Axis3::Z,
            by: len(0.02),
        },
        StationMove::Spin {
            about: Axis3::X,
            by: turn(0.1),
        },
        StationMove::Spin {
            about: Axis3::Z,
            by: turn(0.05),
        },
        StationMove::Slide {
            along: Axis3::X,
            by: len(0.003),
        },
    ];
    let (doc, loft) = inserted(
        &doc,
        Node::Loft {
            first: a.into(),
            first_id: None,
            then: vec![LoftSection {
                id: None,
                profile: b.into(),
                station,
            }],
            matching: LoftMatch::InOrder,
            v_degree: Formula::count(1),
        },
        tol,
    );
    (doc, [a, b], loft)
}

/// The point `at` of the way along `side` as it is flattened, by length.
fn part_way(side: &Side, at: f64) -> Point3<f64> {
    let long: f64 = side.points.windows(2).map(|p| (p[1] - p[0]).norm()).sum();
    let mut left = long * at;
    for pair in side.points.windows(2) {
        let leg = (pair[1] - pair[0]).norm();
        if left <= leg {
            return pair[0] + (pair[1] - pair[0]) * (left / leg);
        }
        left -= leg;
    }
    *side.points.last().expect("a side has points")
}

/// Side `k` of the first section's fellow on the second: the Ds are one
/// shape walked one way round from different starts, so they are lined up
/// by their arcs, and the holes are drawn alike.
fn like(sections: &[Vec<Side>], k: usize) -> &Side {
    let arc = |section: &[Side]| {
        (section.iter())
            .position(|side| side.points.len() > 2)
            .expect("an arc")
    };
    let step = arc(&sections[1]) + 4 - arc(&sections[0]);
    &sections[1][if k < 4 { (k + step) % 4 } else { k }]
}

/// *Red if* the tool stands a section where evaluation does not, counts a
/// fraction from the other end of a side of a loop walked backwards, takes
/// a hole's point for the outline's, or measures a part of an arc by
/// anything but its length.
#[test]
fn a_clicked_point_is_where_the_built_strut_ends() {
    for on_datum in [false, true] {
        let (doc, profiles, loft) = holed(on_datum);
        let mut session = DocSession::inline(doc, pncad::tolerance::witness());
        session.pump();
        let planes = editor_core::eval::loft_section_planes(session.committed_doc(), loft)
            .expect("both sections stand");
        let (doc, evaluation) = session.landed_pair().expect("landed");
        let sections = viewer::sketch::loft_sections(
            doc,
            evaluation,
            &profiles,
            &planes,
            &DisplayView::none(),
            1e-6,
        )
        .expect("both sections are drawn");
        assert_eq!(
            sections.iter().map(Vec::len).collect::<Vec<_>>(),
            [6, 6],
            "a D of four sides and a hole of two"
        );
        assert_ne!(
            sections[0][0].reversed, sections[1][0].reversed,
            "one D is walked against the way it is drawn"
        );

        let mut bounds = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
        for point in sections.iter().flatten().flat_map(|side| &side.points) {
            for (k, x) in point.to_array().into_iter().enumerate() {
                bounds[0][k] = bounds[0][k].min(x);
                bounds[1][k] = bounds[1][k].max(x);
            }
        }
        let [[min_x, min_y, min_z], [max_x, max_y, max_z]] = bounds;
        let viewport = ViewportSize {
            width_px: 2400.0,
            height_px: 1800.0,
        };
        let camera = viewer::camera::Camera::framing(
            Some(bvh::Aabb {
                min_x,
                min_y,
                min_z,
                max_x,
                max_y,
                max_z,
            }),
            viewport.aspect().expect("an aspect"),
        )
        .expect("framed");
        let projector = camera
            .projector(viewport.aspect().expect("an aspect"))
            .expect("projects");
        let click = |section: usize, at: Point3<f64>| {
            let ndc = projector.project(at).expect("finite").expect("in front");
            let cursor = viewport.cursor_of([ndc[0], ndc[1]]).expect("a pixel");
            let point = under(&sections, |k| k == section, &camera, viewport, cursor)
                .expect("a point is under the click");
            assert_eq!(point.section, section);
            point.end
        };

        // The D's own corners and the hole's joints, each to the like one,
        // and a point part way along every kind of side.
        let mut draft = MatchDraft::default();
        draft.choose(MatchChoice::Points);
        let mut shown = Vec::new();
        for (k, side) in sections[0].iter().enumerate() {
            for at in [0.0, 0.25] {
                let here = part_way(side, at);
                let there = part_way(like(&sections, k), at);
                let end = click(0, here);
                let placed = place(doc, &sections[0], &end).expect("drawn");
                assert!(
                    (placed - here).norm() < 2e-4,
                    "{on_datum} {k} {at}: {placed:?} {here:?}"
                );
                draft.point(0, end, 2);
                shown.push(placed);
                let end = click(1, there);
                let placed = place(doc, &sections[1], &end).expect("drawn");
                assert!(
                    (placed - there).norm() < 2e-4,
                    "{on_datum} {k} {at}: {placed:?} {there:?}"
                );
                draft.point(1, end, 2);
                shown.push(placed);
            }
        }
        let matching = draft.stated(None).expect("whole");
        let outcome = session.perform(SessionOp::SetLoftMatch {
            node: loft,
            matching,
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
        let run = session.evaluation().expect("a run");
        // failure-read: admitted — the message of a loft that should build.
        let failed = run.node_error(loft).map(|error| error.kind.to_string());
        assert_eq!(failed, None, "{on_datum}");
        let index = crate::common::index_of(&session, crate::common::asm::delta());
        let built = index.body_points(loft, 0, &DisplayView::none());
        for at in shown {
            let nearest = (built.iter())
                .map(|&p| (p - at).norm())
                .fold(f64::INFINITY, f64::min);
            assert!(
                nearest < 2e-6,
                "{on_datum}: a strut shown at {at:?} is {nearest} off"
            );
        }
    }
}

/// **An end on a piece that its step no longer draws is told apart from
/// one that is there**: a circle written in fewer pieces keeps its step,
/// and a strut on a piece past the last has no point in the picture.
///
/// *Red if* the strut's row says such an end as it says one that stands.
#[test]
fn an_end_on_a_piece_its_step_dropped_is_not_said_as_one_that_stands() {
    use pncad::document::{DrawnPiece, LoftStrutEnd};
    use pncad::select::PieceRole;
    let tol = pncad::tolerance::witness();
    let doc = Doc::<ProfileProgram>::empty_derived("loft-match-dropped", tol);
    let four = LoopProgram::circle_split(0.0, 0.0, 0.01, 4, 0.0).expect("four pieces");
    let (doc, ring) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![four.into()],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let Some(Node::Profile(program)) = doc.node(ring) else {
        panic!("a profile")
    };
    let end = |piece| LoftStrutEnd::Vertex {
        piece: DrawnPiece {
            step: program.ids[0][0],
            role: PieceRole::Piece(piece),
            member: Vec::new(),
        },
    };
    let mut session = DocSession::inline(doc.clone(), tol);
    session.pump();
    let said = |piece| viewer::loftmatch::end_said(&doc, session.evaluation(), &end(piece), ring);
    assert_eq!(said(3), "start of piece 3 of step 0");
    assert!(
        said(5).contains("no longer") || said(5).contains("not draw"),
        "piece 5 of four is said as if it stood: {}",
        said(5)
    );
}

/// **A corner in view is picked however close the camera is**: zoomed in
/// on a corner, the side's other end is behind the eye.
///
/// *Red if* a side partly out of view is passed over whole.
#[test]
fn a_corner_in_view_is_picked_with_the_rest_of_its_side_behind_the_eye() {
    let (doc, profiles, loft) = holed(false);
    let mut session = DocSession::inline(doc, pncad::tolerance::witness());
    session.pump();
    let planes = editor_core::eval::loft_section_planes(session.committed_doc(), loft)
        .expect("both sections stand");
    let (doc, evaluation) = session.landed_pair().expect("landed");
    let sections = viewer::sketch::loft_sections(
        doc,
        evaluation,
        &profiles,
        &planes,
        &DisplayView::none(),
        1e-5,
    )
    .expect("both sections are drawn");
    let viewport = ViewportSize {
        width_px: 1200.0,
        height_px: 900.0,
    };
    let mut missed = Vec::new();
    // Four millimetres in view, of sides forty long.
    let near = 2e-3;
    for (k, side) in sections[0].iter().enumerate() {
        let Point3 { x, y, z } = side.points[0];
        let extent = bvh::Aabb {
            min_x: x - near,
            min_y: y - near,
            min_z: z - near,
            max_x: x + near,
            max_y: y + near,
            max_z: z + near,
        };
        let aspect = viewport.aspect().expect("an aspect");
        let camera = viewer::camera::Camera::framing(Some(extent), aspect).expect("framed");
        let ndc = (camera.project(side.points[0], aspect))
            .expect("finite")
            .expect("in front of the eye");
        let cursor = viewport.cursor_of([ndc[0], ndc[1]]).expect("a pixel");
        let picked = under(&sections, |_| true, &camera, viewport, cursor);
        if picked.is_none_or(|point| {
            Some(point.end.piece()) != side.vertex.as_ref() || point.section != 0
        }) {
            missed.push(k);
        }
    }
    assert!(
        missed.is_empty(),
        "in the middle of the view, and not picked: {missed:?}"
    );
}

/// **The tool stands the sections that evaluation stands**: a later
/// section drawn on a datum stands there, and at no station.
///
/// *Red if* the picture offers points on a section that the loft refuses
/// before it reads the match.
#[test]
fn a_section_the_loft_cannot_stand_is_stood_nowhere() {
    use pncad::document::NodeErrorKind;
    for (on, stands) in [([true, false], true), ([false, true], false)] {
        let (doc, _, loft) = holed_on(on);
        let mut session = DocSession::inline(doc, pncad::tolerance::witness());
        session.pump();
        let planes = editor_core::eval::loft_section_planes(session.committed_doc(), loft);
        assert_eq!(planes.is_some(), stands, "{on:?}");
        let run = session.evaluation().expect("a run");
        // failure-read: admitted — whether the loft refused a section outright
        let failed = run.node_error(loft).map(|error| &error.kind);
        let refused = matches!(failed, Some(NodeErrorKind::WrongOperand { .. }));
        assert_eq!(refused, !stands, "{on:?}: {failed:?}");
    }
}

/// The struts that the built `loft` has, where the picture draws a loft
/// that starts at `first`.
fn built_struts(
    session: &DocSession,
    first: RecipeNodeId,
    loft: RecipeNodeId,
) -> Vec<Vec<Point3<f64>>> {
    let (doc, evaluation) = session.landed_pair().expect("landed");
    let into = viewer::sketch::loft_carry(doc, evaluation, first, &DisplayView::none())
        .expect("the first section is drawn");
    (editor_core::eval::loft_struts(doc, evaluation, loft).iter())
        .map(|strut| strut.iter().map(|&at| into(at)).collect())
        .collect()
}

/// How far `at` is from the segment `a` to `b`.
fn off_the_segment(at: Point3<f64>, [a, b]: [Point3<f64>; 2]) -> f64 {
    let along = b - a;
    let long = along.dot(along);
    let part = if long > 0.0 {
        ((at - a).dot(along) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (at - (a + along * part)).norm()
}

/// How far each of `struts` is from the nearest edge drawn of the body of
/// `loft`: its ends from the edge's two, and each point between them from
/// the edge.
fn off_the_picture(
    session: &DocSession,
    loft: RecipeNodeId,
    struts: &[Vec<Point3<f64>>],
) -> Vec<f64> {
    let view = DisplayView::none();
    let index = crate::common::index_of(session, crate::common::asm::delta());
    let edges: Vec<Vec<Point3<f64>>> = (index.edges_in(loft, 0).iter())
        .map(|&edge| index.edge_polyline_for(edge, &view))
        .filter(|line| line.len() > 1)
        .collect();
    let apart = |a: Point3<f64>, b: Point3<f64>| (a - b).norm();
    let off = |strut: &[Point3<f64>], edge: &[Point3<f64>]| {
        let (&[a, .., b], &[p, .., q]) = (strut, edge) else {
            panic!("a strut and an edge have two ends: {strut:?}, {edge:?}")
        };
        let forward = apart(p, a).max(apart(q, b));
        let ends = forward.min(apart(p, b).max(apart(q, a)));
        (strut.iter())
            .map(|&at| {
                (edge.windows(2))
                    .map(|leg| off_the_segment(at, [leg[0], leg[1]]))
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(ends, f64::max)
    };
    (struts.iter())
        .map(|strut| {
            (edges.iter())
                .map(|edge| off(strut, edge))
                .fold(f64::INFINITY, f64::min)
        })
        .collect()
}

/// **The struts drawn for `In order` are the seams of the loft it
/// builds**, one for each vertex of a section, and all that it has.
///
/// *Red if* a strut is drawn from one section's vertex to another's than
/// the one the loft joins it to, or the struts read off a built loft hold
/// a seam within a wall.
#[test]
fn the_struts_drawn_in_order_are_the_lofts_own_seams() {
    let (doc, profiles, loft) = holed(false);
    let mut session = DocSession::inline(doc, pncad::tolerance::witness());
    session.pump();
    let planes = editor_core::eval::loft_section_planes(session.committed_doc(), loft)
        .expect("both sections stand");
    let (doc, evaluation) = session.landed_pair().expect("landed");
    let view = DisplayView::none();
    let sections = viewer::sketch::loft_sections(doc, evaluation, &profiles, &planes, &view, 1e-5)
        .expect("both sections are drawn");
    let struts = viewer::loftmatch::in_order(&sections).expect("as many of each");
    assert_eq!(struts.len(), sections[0].len());
    let off = off_the_picture(&session, loft, &struts);
    assert!(off.iter().all(|&off| off < 2e-6), "{off:?}");
    assert_eq!(
        built_struts(&session, profiles[0], loft).len(),
        struts.len()
    );
}

/// **The struts drawn for `Wrap` are the seams of the loft it builds**, on
/// a first section drawn on a turned datum: from a rectangle to a circle,
/// two a corner, to the points of the circle that face as the sides there
/// do.
///
/// *Red if* the picture draws a strut that the kernel did not give, leaves
/// one out, or carries them otherwise than the sections.
#[test]
fn the_struts_drawn_for_wrap_are_the_lofts_own_seams() {
    let tol = pncad::tolerance::witness();
    let (doc, [first, _], _) = holed(true);
    let Some(Node::Profile(program)) = doc.node(first) else {
        panic!("a profile")
    };
    let frame = program.on.as_ref().expect("on the datum").frame;
    let (x, y, r) = (0.02, 0.015, 0.008);
    let to = |x: f64, y: f64| Step::LineTo(Target::Point(Point2::new(x, y)));
    let rectangle = crate::common::shape(&[
        Step::Start(Point2::new(-x, -y)),
        to(x, -y),
        to(x, y),
        to(-x, y),
        Step::LineTo(Target::Start),
    ]);
    let profile = |shape, on| {
        Node::Profile(ProfileProgram {
            loops: vec![shape],
            ids: Vec::new(),
            on,
        })
    };
    let on = DrawnOn {
        frame: Operand::Var(frame),
        faces: Vec::new(),
    };
    let (doc, a) = inserted(&doc, profile(rectangle.into(), Some(on)), tol);
    let circle = crate::common::circle_at([0.0, 0.0], r);
    let (doc, b) = inserted(&doc, profile(circle.into(), None), tol);
    let up = 0.01;
    let station = vec![StationMove::Slide {
        along: Axis3::Z,
        by: len(up),
    }];
    let node = Node::Loft {
        first: a.into(),
        first_id: None,
        then: vec![LoftSection {
            id: None,
            profile: b.into(),
            station,
        }],
        matching: LoftMatch::Wrap,
        v_degree: Formula::count(1),
    };
    let (doc, loft) = inserted(&doc, node, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let struts = built_struts(&session, a, loft);
    let off = off_the_picture(&session, loft, &struts);
    assert!(off.iter().all(|&off| off < 2e-6), "{off:?}");

    let (doc, evaluation) = session.landed_pair().expect("landed");
    let into = viewer::sketch::loft_carry(doc, evaluation, a, &DisplayView::none())
        .expect("the first section is drawn");
    let mut missing = Vec::new();
    for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let corner = into(Point3::new(sx * x, sy * y, 0.0));
        for facing in [[sx * r, 0.0], [0.0, sy * r]] {
            let on = into(Point3::new(facing[0], facing[1], up));
            let runs = |strut: &Vec<Point3<f64>>| {
                let near = |a: Point3<f64>, b: Point3<f64>| (a - b).norm() < 1e-9;
                (near(strut[0], corner) && near(strut[strut.len() - 1], on))
                    || (near(strut[strut.len() - 1], corner) && near(strut[0], on))
            };
            if struts.iter().filter(|strut| runs(strut)).count() != 1 {
                missing.push((corner, on));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?} of {struts:?}");
    assert_eq!(struts.len(), 8);
}

/// **A seam that turns is drawn whole**: a rectangle under a circle turned
/// so that each corner between two walls goes from convex to concave part
/// way up, where the kernel ends the seam. Both pieces are struts of the
/// picture, and they meet.
///
/// *Red if* the picture leaves out a strut that the loft parted, or one of
/// its pieces.
#[test]
fn a_strut_that_turns_is_drawn_in_both_its_pieces() {
    let tol = pncad::tolerance::witness();
    let doc = Doc::<ProfileProgram>::empty_derived("a-strut-that-turns", tol);
    let (x, y) = (0.02, 0.015);
    let to = |x: f64, y: f64| Step::LineTo(Target::Point(Point2::new(x, y)));
    let rectangle = crate::common::shape(&[
        Step::Start(Point2::new(-x, -y)),
        to(x, -y),
        to(x, y),
        to(-x, y),
        Step::LineTo(Target::Start),
    ]);
    let circle = crate::common::shape(&[Step::CircleSplit {
        centre: Point2::origin(),
        radius: 0.008,
        n: 4,
        phase: -30.0_f64.to_radians(),
    }]);
    let profile = |shape| {
        Node::Profile(ProfileProgram {
            loops: vec![shape],
            ids: Vec::new(),
            on: None,
        })
    };
    let (doc, a) = inserted(&doc, profile(rectangle.into()), tol);
    let (doc, b) = inserted(&doc, profile(circle.into()), tol);
    let up = 0.01;
    let node = Node::Loft {
        first: a.into(),
        first_id: None,
        then: vec![LoftSection {
            id: None,
            profile: b.into(),
            station: vec![StationMove::Slide {
                along: Axis3::Z,
                by: len(up),
            }],
        }],
        matching: LoftMatch::InOrder,
        v_degree: Formula::count(1),
    };
    let (doc, loft) = inserted(&doc, node, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let struts = built_struts(&session, a, loft);
    let off = off_the_picture(&session, loft, &struts);
    assert!(off.iter().all(|&off| off < 2e-6), "{off:?}");
    assert_eq!(struts.len(), 8, "two pieces of each of four");
    // By length, every strut is there from the rectangle to the circle.
    let long: f64 = (struts.iter())
        .flat_map(|strut| strut.windows(2))
        .map(|leg| (leg[1] - leg[0]).norm())
        .sum();
    let want: f64 = [(-x, -y), (x, -y), (x, y), (-x, y)]
        .iter()
        .zip([-30.0_f64, 60.0, 150.0, 240.0])
        .map(|(&(px, py), at)| {
            let (sin, cos) = at.to_radians().sin_cos();
            Point3::new(px, py, 0.0) - Point3::new(0.008 * cos, 0.008 * sin, up)
        })
        .map(|strut| strut.norm())
        .sum();
    assert!((long - want).abs() < 1e-9, "{long} against {want}");
}
