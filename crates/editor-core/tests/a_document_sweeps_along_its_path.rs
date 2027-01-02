//! **A document's sweep builds along its path** (DESIGN
//! `[variables.kinds]`, a path sweep): the path's start frame stands on
//! the profile, its start at the origin, its start tangent along `+z`
//! and its left along `heading`. Each line leg is an extrude, each arc
//! leg a revolve and each corner a pivot about the axis through it,
//! and the body is named per leg.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use editor_core::{
    Evaluation, LoopProgram, Node, NodeErrorKind, PathSweepRefusal, ProfileDoc, ProfileProgram,
    ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, RoleSeg,
};
use geom_core::Tol;

use crate::corpus;
use crate::fixture::{self, ang, insert, len, len2, scl};

/// The body's volume against `expected`: the measured value within its
/// own quadrature pad and a rounding allowance.
fn assert_volume(label: &str, body: &topo::Body<f64>, expected: f64) {
    let body = topo::test_support::finished(label, body.clone(), Tol::witness());
    let m = topo::mass_properties(
        &body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap_or_else(|e| panic!("{label}: the body does not measure: {e:?}"))
    .enclosure;
    let off = (m.volume - expected).abs();
    assert!(
        off <= m.volume_pad + 1e-9 * expected,
        "{label}: volume {} (pad {}) is not Pappus's {expected}: off by {off}",
        m.volume,
        m.volume_pad
    );
}

/// The body's vertices farthest along `axis` (0, 1, 2 for x, y, z), on
/// its positive side or, `negative`, its negative one, sorted, each to
/// the nearest thousandth.
fn end_vertices(body: &topo::Body<f64>, axis: usize, negative: bool) -> Vec<[i64; 3]> {
    let at = |p: geom_core::Point3<f64>| [p.x, p.y, p.z];
    let toward = if negative { -1.0 } else { 1.0 };
    let most = body
        .vertex_points()
        .map(|(_, p)| toward * at(p)[axis])
        .fold(f64::NEG_INFINITY, f64::max);
    let mut far: Vec<[i64; 3]> = body
        .vertex_points()
        .map(|(_, p)| at(p))
        .filter(|p| (toward * p[axis] - most).abs() < 1e-9)
        .map(|p| p.map(|c| (c * 1000.0).round() as i64))
        .collect();
    far.sort_unstable();
    far
}

/// Every corner of the box `x × y × z`, sorted.
fn corners(x: [i64; 2], y: [i64; 2], z: [i64; 2]) -> Vec<[i64; 3]> {
    let mut all = Vec::new();
    for x in x {
        for y in y {
            for z in z {
                all.push([x, y, z]);
            }
        }
    }
    all.sort_unstable();
    all.dedup();
    all
}

/// **The L and the S of the corpus build where their paths say**: each
/// is Pappus's volume, the L ends on the plane `x = 5` its last leg
/// runs to and the S on the plane `z = 8`, five along `y`.
#[test]
fn the_corpus_l_and_s_build_along_their_paths() {
    let d = corpus::path_sweeps::document();
    let ev = corpus::eval::<f64>(&d.doc);
    assert!(
        corpus::failures(&ev).is_empty(),
        "{:?}",
        corpus::failures(&ev)
    );
    let sweeps: Vec<RecipeNodeId> = ev
        .order
        .iter()
        .copied()
        .filter(|id| matches!(d.doc.node(*id), Some(Node::Sweep { .. })))
        .collect();
    let [l, s] = sweeps[..] else {
        panic!("the document holds two sweeps, not {}", sweeps.len())
    };
    let (l, s) = (corpus::body_of(&ev, l), corpus::body_of(&ev, s));
    // Two legs of two, and a quarter turn of radius 3; one leg of
    // one at each end, and two quarter turns.
    assert_volume("the L", &l, 4.0 + FRAC_PI_2 * 3.0);
    assert_volume("the S", &s, 2.0 + PI * 3.0);
    assert_eq!(
        end_vertices(&l, 0, false),
        corners([5000, 5000], [-500, 500], [4500, 5500]),
        "the L's end cap"
    );
    assert_eq!(
        end_vertices(&s, 2, false),
        corners([5500, 6500], [4500, 5500], [8000, 8000]),
        "the S's end cap"
    );
}

/// **The L is named per leg**: each leg's walls and struts carry its
/// leg, the two joints their rings, and the two plane walls that run
/// on across both joints are named once, by the leg they start on.
#[test]
fn the_corpus_l_is_named_per_leg() {
    let d = corpus::path_sweeps::document();
    let ev = corpus::eval::<f64>(&d.doc);
    let l = d.result.expect("the L is the document's result");
    let names: Vec<Vec<RoleSeg>> = fixture::tables(&ev, l)
        .into_iter()
        .flat_map(|t| t.iter())
        .map(|(n, _)| n.path.as_slice().to_vec())
        .collect();
    let tail = |seg: &dyn Fn(&RoleSeg) -> bool, head: &dyn Fn(&RoleSeg) -> bool| {
        names
            .iter()
            .filter(|p| matches!(p.as_slice(), [h, t] if head(h) && seg(t)))
            .count()
    };
    let wall = |s: &RoleSeg| matches!(s, RoleSeg::Lateral(_));
    let strut = |s: &RoleSeg| matches!(s, RoleSeg::LateralEdge(_));
    let leg = |k: u32| move |s: &RoleSeg| matches!(s, RoleSeg::Leg(j) if *j == k);
    let joint = |k: u32| move |s: &RoleSeg| matches!(s, RoleSeg::LegJoint(j) if *j == k);
    // The square's two sides parallel to the bend's plane are plane on
    // every leg, one face each from leg 0; the two across it are a
    // plane or a cylinder per leg.
    assert_eq!(
        [0, 1, 2].map(|k| tail(&leg(k), &wall)),
        [4, 2, 2],
        "walls per leg"
    );
    assert_eq!(
        [0, 1, 2].map(|k| tail(&leg(k), &strut)),
        [4, 4, 4],
        "struts per leg"
    );
    assert_eq!(
        [1, 2].map(|k| tail(&joint(k), &wall)),
        [2, 2],
        "ring edges per joint: the two walls that meet it"
    );
    assert_eq!(
        [1, 2].map(|k| tail(&joint(k), &strut)),
        [4, 4],
        "ring vertices per joint"
    );
}

/// A free unit-square profile `[x0, x0 + 1] × [−½, ½]`.
fn square(doc: ProfileDoc, x0: f64) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(x0, -0.5), (x0 + 1.0, -0.5), (x0 + 1.0, 0.5), (x0, 0.5)])
                    .unwrap()
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    )
}

/// `profile` swept along the path from the origin along `x` whose legs
/// are `steps`, its heading `0`.
fn swept(
    doc: ProfileDoc,
    profile: RecipeNodeId,
    steps: Vec<ProgramStep<editor_core::Formula>>,
) -> (ProfileDoc, RecipeNodeId) {
    let mut chain = vec![
        ProgramStep::Start(len2([0.0, 0.0])),
        ProgramStep::Angle(ang(0.0)),
    ];
    chain.extend(steps);
    let (doc, path) = insert(
        doc,
        Node::Path(ProfileProgram {
            loops: vec![LoopProgram::Chain(chain).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Sweep {
            section: profile.into(),
            motion: editor_core::SweepMotion::Path {
                path: path.into(),
                heading: ang(0.0),
            },
        },
    )
}

/// The sweep's result at `f64`.
fn result_of(doc: &ProfileDoc, sweep: RecipeNodeId) -> (Evaluation<f64>, bool) {
    let ev = corpus::eval::<f64>(doc);
    let ok = ev.usable(sweep).is_ok();
    (ev, ok)
}

/// The refusal the sweep evaluated to.
fn refusal_of(doc: &ProfileDoc, sweep: RecipeNodeId) -> PathSweepRefusal {
    let (ev, _) = result_of(doc, sweep);
    match crate::fixture::own_failure(&ev, sweep) {
        Some(e) => match &e.kind {
            NodeErrorKind::PathSweep(refusal) => refusal.clone(),
            other => panic!("the sweep refused, but not as a path sweep: {other:?}"),
        },
        None => panic!("the sweep did not refuse: {:?}", ev.stand(sweep)),
    }
}

/// The path of a line, a quarter-turn corner by `turn`, and a line.
fn cornered(turn: f64) -> Vec<ProgramStep<editor_core::Formula>> {
    vec![
        ProgramStep::Line(len(1.0)),
        ProgramStep::Turn(ang(turn)),
        ProgramStep::Line(len(1.0)),
    ]
}

/// **A corner is a pivot about the axis through it**: a section wholly
/// outside the bend builds, its wedge Pappus's volume about the corner,
/// for a left turn (the bend toward `heading`, so the section stands on
/// its `−x` side) and a right turn (its `+x` side); a section across the
/// corner's axis refuses as the corner's own refusal, labelled with the
/// corner and naming the fillet.
#[test]
fn a_corner_pivots_the_section_outside_its_bend() {
    for (turn, outside) in [(FRAC_PI_2, -1.25), (-FRAC_PI_2, 0.25)] {
        let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
        let (doc, square_outside) = square(doc, outside);
        let (doc, sweep) = swept(doc, square_outside, cornered(turn));
        let (ev, ok) = result_of(&doc, sweep);
        assert!(ok, "the corner by {turn} builds: {:?}", ev.stand(sweep));
        // The square's centroid stands 0.75 from the corner's axis.
        assert_volume(
            "the corner",
            &corpus::body_of(&ev, sweep),
            2.0 + FRAC_PI_2 * 0.75,
        );

        let (doc, centred) = square(doc, -0.5);
        let (doc, sweep) = swept(doc, centred, cornered(turn));
        let refusal = refusal_of(&doc, sweep);
        match &refusal {
            PathSweepRefusal::Corner { after: 0, source } => assert!(
                matches!(
                    **source,
                    sweep::PathSweepError::Turn {
                        leg: 1,
                        source: sweep::RevolveError::VertexCrossesAxis { .. },
                    }
                ),
                "a centred section crosses the corner's axis: {source:?}"
            ),
            other => panic!("a centred section crosses the corner's axis: {other:?}"),
        }
        let text = refusal.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains("the corner after leg 1 (the sweep's leg 2)")
                && text.contains("\"fillet corner\""),
            "the refusal names the corner and the fillet: {text}"
        );
    }
}

/// **A right turn first bends away from `heading`**: the L mirrored, its
/// arc turning right, ends on the plane `x = −5`, where the left
/// convention puts a path whose left is `+x`.
#[test]
fn a_right_turn_bends_away_from_the_heading() {
    let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
    let (doc, profile) = square(doc, -0.5);
    let (doc, sweep) = swept(
        doc,
        profile,
        vec![
            ProgramStep::Line(len(2.0)),
            ProgramStep::Tangent,
            ProgramStep::ArcTo(ProgramArcData::End {
                target: ProgramTarget::Point(len2([5.0, -3.0])),
            }),
            ProgramStep::Tangent,
            ProgramStep::Line(len(2.0)),
        ],
    );
    let (ev, ok) = result_of(&doc, sweep);
    assert!(ok, "the mirrored L builds: {:?}", ev.stand(sweep));
    let body = corpus::body_of(&ev, sweep);
    assert_volume("the mirrored L", &body, 4.0 + FRAC_PI_2 * 3.0);
    assert_eq!(
        end_vertices(&body, 0, true),
        corners([-5000, -5000], [-500, 500], [4500, 5500]),
        "the mirrored L's end cap"
    );
}

/// **A path sweep never leaves a turn unsaid**: a half-tolerance arc
/// turning an eighth, between legs declared smooth, is refused where the
/// path is written, and the sweep of it with it.
#[test]
fn an_arc_within_tolerance_turns_no_sweep() {
    let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
    let (doc, profile) = square(doc, -1.25);
    let (doc, sweep) = swept(
        doc,
        profile,
        vec![
            ProgramStep::Line(len(4.0)),
            ProgramStep::Tangent,
            ProgramStep::ArcTo(editor_core::ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([4.0, 0.5 * Tol::witness().eps()])),
                b: scl((FRAC_PI_2 / 4.0).tan()),
            }),
            ProgramStep::Tangent,
            ProgramStep::Line(len(3.0)),
        ],
    );
    let (ev, ok) = result_of(&doc, sweep);
    assert!(!ok, "the sweep has no path: {:?}", ev.stand(sweep));
    let refused: Vec<String> = ev
        .order
        .iter()
        .filter_map(|id| crate::fixture::own_failure(&ev, *id))
        .map(|e| format!("{:?}", e.kind))
        .collect();
    assert!(
        matches!(&refused[..], [path] if path.contains("DegenerateArcChord")),
        "the path alone refuses, at its arc: {refused:?}"
    );
}

/// **An ellipse arc in the path refuses, naming its leg**: the chain
/// sweep turns a section about one axis, and an ellipse has none.
#[test]
fn an_ellipse_arc_refuses_typed() {
    let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
    let (doc, profile) = square(doc, -0.5);
    let (doc, sweep) = swept(
        doc,
        profile,
        vec![
            ProgramStep::Line(len(1.0)),
            ProgramStep::EllipseTo {
                c: len2([3.0, 0.0]),
                along: [scl(0.0), scl(1.0)],
                factor: scl(2.0),
                winding: profile::ArcSweep::Cw,
                target: ProgramTarget::Point(len2([3.0, 4.0])),
            },
        ],
    );
    let refusal = refusal_of(&doc, sweep);
    assert!(
        matches!(refusal, PathSweepRefusal::EllipseLeg { leg: 1 }),
        "the ellipse arc refuses as leg 1 from zero: {refusal:?}"
    );
    assert!(
        refusal
            .to_string()
            .contains("leg 2 of the path is an ellipse arc"),
        "spelled from one: {refusal}"
    );
}

/// **A nearly round ellipse arc sweeps as a circle's**: at a factor of 1,
/// and within ε of it on both sides, the body is the arc's own, Pappus's
/// volume over two lines and a quarter turn. Past ε it is an ellipse arc,
/// and refuses.
#[test]
fn a_round_ellipse_arc_sweeps_as_a_circles() {
    let eps = Tol::witness().eps();
    let along = |factor: f64| {
        let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
        let (doc, profile) = square(doc, -0.5);
        swept(
            doc,
            profile,
            vec![
                ProgramStep::Line(len(1.0)),
                ProgramStep::Tangent,
                ProgramStep::EllipseTo {
                    c: len2([1.0, 3.0]),
                    along: [scl(1.0), scl(0.0)],
                    factor: scl(factor),
                    winding: profile::ArcSweep::Ccw,
                    target: ProgramTarget::Point(len2([1.0 + 3.0 * factor, 3.0])),
                },
                ProgramStep::Tangent,
                ProgramStep::Line(len(1.0)),
            ],
        )
    };
    for step in [-0.1, 0.0, 0.1] {
        let (doc, sweep) = along(1.0 + step * eps);
        let (ev, ok) = result_of(&doc, sweep);
        assert!(ok, "{step} from a circle builds: {:?}", ev.stand(sweep));
        let body = corpus::body_of(&ev, sweep);
        assert_volume("the round leg", &body, 2.0 + FRAC_PI_2 * 3.0);
    }
    for step in [-1.0, 1.0] {
        let (doc, sweep) = along(1.0 + step * eps);
        let refusal = refusal_of(&doc, sweep);
        assert!(
            matches!(refusal, PathSweepRefusal::EllipseLeg { leg: 1 }),
            "{step} from a circle: {refusal:?}"
        );
    }
}

/// **A path that sweeps lands where it was drawn**: a round leg that ends an
/// eighth of a turn from its axes, where a circle's tangent is not the
/// ellipse's, and a straight run after it. The far cap stands within ε of
/// the path's own end, and a run too long for that refuses, as an ellipse
/// arc's leg does.
///
/// Red where the leg takes a circle's arc whatever comes after it.
#[test]
fn a_run_after_a_round_leg_ends_where_it_was_drawn() {
    let eps = Tol::witness().eps();
    for (step, run, sweeps) in [
        (0.0, 1.0, true),
        (0.0, 1000.0, true),
        (0.45, 1.0, true),
        (-0.45, 1.0, true),
        (0.45, 10.0, false),
        (-0.45, 1000.0, false),
        (0.02, 10.0, true),
    ] {
        let what = format!("{step} from a circle, and a run of {run}");
        let factor = 1.0 + step * eps;
        let (sin, cos) = (-core::f64::consts::FRAC_PI_4).sin_cos();
        let bend = [1.0 + factor * cos, 1.0 + sin];
        let along = geom_core::Vec2::new(-factor * sin, cos).normalize();
        let end = [bend[0] + along.x * run, bend[1] + along.y * run];
        let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
        let (doc, profile) = square(doc, -0.5);
        let (doc, sweep) = swept(
            doc,
            profile,
            vec![
                ProgramStep::Line(len(1.0)),
                ProgramStep::Tangent,
                ProgramStep::EllipseTo {
                    c: len2([1.0, 1.0]),
                    along: [scl(1.0), scl(0.0)],
                    factor: scl(factor),
                    winding: profile::ArcSweep::Ccw,
                    target: ProgramTarget::Point(len2(bend)),
                },
                ProgramStep::Tangent,
                ProgramStep::Line(len(run)),
            ],
        );
        if !sweeps {
            let refusal = refusal_of(&doc, sweep);
            assert!(
                matches!(refusal, PathSweepRefusal::EllipseLeg { leg: 1 }),
                "{what}: {refusal:?}"
            );
            continue;
        }
        let (ev, ok) = result_of(&doc, sweep);
        assert!(ok, "{what}: {:?}", ev.stand(sweep));
        let body = corpus::body_of(&ev, sweep);
        // The path's x is the body's z and its y the body's x. The far cap's
        // four corners are the farthest along the path's last leg.
        let mut corners: Vec<[f64; 3]> = (body.vertex_points())
            .map(|(_, p)| [p.z, p.x, p.y])
            .collect();
        let onward = |p: &[f64; 3]| p[0] * along.x + p[1] * along.y;
        corners.sort_by(|p, q| onward(q).total_cmp(&onward(p)));
        let middle = [0, 1, 2].map(|k| corners[..4].iter().map(|p| p[k]).sum::<f64>() / 4.0);
        let off = (middle[0] - end[0])
            .hypot(middle[1] - end[1])
            .hypot(middle[2]);
        assert!(off <= eps, "{what}: the far cap is {} ε off", off / eps);
    }
}

/// **A wide section's far corner is swept to within ε of where it was
/// drawn, or the path refuses**: a run after a round leg carries the end
/// off, and a quarter bend after the run turns the section's far side the
/// same way, so what each leaves within ε the two together do not.
///
/// Red where the path reads the greater of the two.
#[test]
fn a_wide_sections_corner_after_a_round_leg_is_where_it_was_drawn() {
    let eps = Tol::witness().eps();
    for (step, run, wide, sweeps) in [
        (0.0, 2.5, 3.5, true),
        (0.45, 0.5, 0.5, true),
        (-0.45, 0.5, 0.5, true),
        (0.45, 2.5, 3.5, false),
        (-0.45, 2.5, 3.5, false),
    ] {
        let what = format!("{step} from a circle, a run of {run}, a section to {wide}");
        let factor = 1.0 + step * eps;
        let (sin, cos) = (-core::f64::consts::FRAC_PI_4).sin_cos();
        let bend = [1.0 + factor * cos, 1.0 + sin];
        let along = geom_core::Vec2::new(-factor * sin, cos).normalize();
        let left = geom_core::Vec2::new(-along.y, along.x);
        let quarter = (along + left) * 0.6;
        let end = [
            bend[0] + along.x * run + quarter.x,
            bend[1] + along.y * run + quarter.y,
        ];
        let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
        let (doc, profile) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::polygon([(-wide, -0.5), (0.5, -0.5), (0.5, 0.5), (-wide, 0.5)])
                        .unwrap()
                        .into(),
                ],
                ids: Vec::new(),
                on: None,
            }),
        );
        let (doc, sweep) = swept(
            doc,
            profile,
            vec![
                ProgramStep::Line(len(1.0)),
                ProgramStep::Tangent,
                ProgramStep::EllipseTo {
                    c: len2([1.0, 1.0]),
                    along: [scl(1.0), scl(0.0)],
                    factor: scl(factor),
                    winding: profile::ArcSweep::Ccw,
                    target: ProgramTarget::Point(len2(bend)),
                },
                ProgramStep::Tangent,
                ProgramStep::Line(len(run)),
                ProgramStep::Tangent,
                ProgramStep::ArcTo(ProgramArcData::End {
                    target: ProgramTarget::Point(len2(end)),
                }),
            ],
        );
        if !sweeps {
            let refusal = refusal_of(&doc, sweep);
            assert!(
                matches!(refusal, PathSweepRefusal::EllipseLeg { leg: 1 }),
                "{what}: {refusal:?}"
            );
            continue;
        }
        let (ev, ok) = result_of(&doc, sweep);
        assert!(ok, "{what}: {:?}", ev.stand(sweep));
        // The path's x is the body's z and its y the body's x. The path ends
        // on its way to `left`, whose own left is `along` backward, so the
        // section's far side stands ahead of the end along `along`.
        let want = [end[0] + along.x * wide, end[1] + along.y * wide];
        let off = (corpus::body_of(&ev, sweep).vertex_points())
            .map(|(_, p)| (p.z - want[0]).hypot(p.x - want[1]).hypot(p.y.abs() - 0.5))
            .fold(f64::INFINITY, f64::min);
        assert!(off <= eps, "{what}: the far corner is {} ε off", off / eps);
    }
}

/// **A second radius is told where the arc is really turned at one, and it
/// is the fault**: an arc of radius 1 so short that half a tolerance at its
/// start turns the path by a tenth more than the arc does, so the section is
/// turned at a radius of 10/11. A section that reaches 0.95 would clear the
/// arc as drawn, so both radii are told; one that reaches 1.05 would not, so
/// the bend is too tight as it is drawn, and its one radius is told.
#[test]
fn a_short_arc_off_the_path_tells_both_its_radii_where_the_drawn_one_would_do() {
    let eps = Tol::witness().eps();
    // The turn that the path adds is half of ε over the arc's length, a
    // tenth of the arc's own.
    let sweep = (5.0 * eps).sqrt();
    let tilt = 0.5 * eps / sweep;
    for left in [1.0, -1.0] {
        let along = tilt + sweep / 2.0;
        let chord = 2.0 * (sweep / 2.0).sin();
        let arc = ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Point(len2([
                1.0 + chord * along.cos(),
                left * chord * along.sin(),
            ])),
            b: scl(left * (sweep / 4.0).tan()),
        });
        let said = |reach: f64| {
            let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
            let (doc, profile) = square(doc, if left > 0.0 { reach - 1.0 } else { -reach });
            let steps = vec![
                ProgramStep::Line(len(1.0)),
                ProgramStep::Tangent,
                arc.clone(),
            ];
            let (doc, sweep) = swept(doc, profile, steps);
            let refusal = refusal_of(&doc, sweep);
            assert!(
                matches!(refusal, PathSweepRefusal::Bend { leg: 1, .. }),
                "{refusal:?}"
            );
            refusal.to_string()
        };
        let both = said(0.95);
        assert!(
            both.contains("Its arc, drawn with a radius of 1 m,")
                && both.contains("turns the section at a radius of 0.909 m")
                && both.contains("That has to be greater than 0.95 m,")
                && both.contains("start the arc along the path,"),
            "{both}"
        );
        let one = said(1.05);
        assert!(
            one.contains("Its radius is 1 m and has to be greater than 1.05 m,")
                && !one.contains("0.909"),
            "{one}"
        );
    }
}

/// **A cusp refuses, naming the leg it turns back into**, in the
/// author's count from one: the path has no side for the section to
/// turn toward there.
#[test]
fn a_cusp_refuses_typed() {
    let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
    let (doc, profile) = square(doc, -0.5);
    let (doc, sweep) = swept(
        doc,
        profile,
        vec![
            ProgramStep::Line(len(1.0)),
            ProgramStep::Cusp,
            ProgramStep::ArcTo(ProgramArcData::End {
                target: ProgramTarget::Point(len2([-1.0, 2.0])),
            }),
        ],
    );
    let refusal = refusal_of(&doc, sweep);
    assert!(
        matches!(refusal, PathSweepRefusal::Cusp { leg: 1 }),
        "the cusp refuses into leg 1 from zero: {refusal:?}"
    );
    assert!(
        refusal.to_string().contains("into leg 2,"),
        "spelled from one: {refusal}"
    );
}
