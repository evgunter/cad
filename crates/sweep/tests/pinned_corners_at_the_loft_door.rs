//! **A corner pinned between two loft sections is classified at the
//! loft door, and the sections are apart beyond it.** A pinned corner is
//! a profile vertex at one world point in two adjacent sections; a hinge
//! is two adjacent ones. Pinned throughout the span its wall covers, it
//! is a legal body (`pinned_corners_build`), refused as unsupported only
//! at a full turn's one vertex; pinned in some slabs and moving in others
//! under one wall, it
//! is a wall that retraces itself; in band, it escalates. Beyond the
//! pinned corners, two sections that meet refuse naming the two
//! segments. The coincident-section and strip-0 hinge rows are
//! `one_door_for_coincident_sections`'s.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::spline::KnotVector;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::{LoftError, LoopSegment, PinnedSite, loft_body, sweep_body};

/// The 2×2 square, corner 0 at (−1, −1), counterclockwise.
fn square() -> Vec<ProfileLoop<f64>> {
    vec![ProfileLoop::polygon(
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(x, y)| Point2::new(x, y)),
    )]
}

/// A lens on the chord from (1, 0) to (−1, 0): its upper arc rising
/// `ridge`, its lower one dropping `keel`, each as a bulge.
fn lens(ridge: f64, keel: f64) -> Vec<ProfileLoop<f64>> {
    vec![bulge_loop(vec![
        (Point2::new(1.0, 0.0), -ridge),
        (Point2::new(-1.0, 0.0), -keel),
    ])]
}

fn places(ms: &[Affine3<f64>], tol: Tol) -> Vec<SketchPlane<f64>> {
    ms.iter()
        .map(|m| SketchPlane::from_frame(geom_core::test_support::rigid(m, tol)))
        .collect()
}

fn turn(at: [f64; 3], about: [f64; 3], angle: f64) -> Affine3<f64> {
    Affine3::rotation_about_axis(
        Point3::new(at[0], at[1], at[2]),
        Vec3::new(about[0], about[1], about[2]),
        angle,
    )
}

/// Whether `out` is tier 3's refusal of an edge whose faces turn from a
/// crease to a smooth join, or from convex to concave, along it
/// (`MixedDihedral`), and of nothing else.
fn refused_mixed<B>(out: &Result<B, LoftError>) -> bool {
    matches!(out, Err(LoftError::NotFinished { findings })
    if findings.as_slice().iter().all(|f| {
        matches!(f, topo::ValidationError::MixedDihedral { .. })
    }))
}

/// `out` passes where `mixed` is false and refuses `MixedDihedral` where
/// it is true.
fn builds_unless_mixed<B>(out: &Result<B, LoftError>, mixed: bool, what: &str) {
    if mixed {
        assert!(
            refused_mixed(out),
            "{what}: refuses its mixed edge: {:?}",
            out.as_ref().err()
        );
    } else {
        assert!(out.is_ok(), "{what}: {:?}", out.as_ref().err());
    }
}

fn lift(z: f64) -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.0, 0.0, z))
}

/// **A full turn's pinned vertex builds.** Two one-segment circles, one
/// turned about the tangent at its vertex, pin that vertex. The loft cuts
/// the full turn at its sub-arc joints into four quarter walls, so the
/// vertex is a corner between two of them: one vertex, no strut, and the
/// walls beside it each a collapsed side there, as every other pinned
/// corner builds. The body is closed (tier 2), at rest (tier 3), a
/// pseudomanifold (tier 3′), and its volume holds the ruled solid's,
/// read off the sections alone.
#[test]
fn a_full_turns_pinned_vertex_builds() {
    let tol = Tol::witness();
    let circle = || {
        vec![<ProfileLoop<f64> as RawLoop<f64>>::new([(
            Point2::new(1.0, 0.0),
            profile::Segment::Arc(geom_core::Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: 1.0,
                sweep: core::f64::consts::TAU,
            }),
        )])]
    };
    let ms = [
        Affine3::identity(),
        turn([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.5),
    ];
    let ps = places(&ms, tol);
    let lofted = loft_body::<f64>(&vec![circle(); 2], &ps, 1, tol)
        .unwrap_or_else(|e| panic!("the full turn with a pinned vertex lofts: {e:?}"));
    assert!(
        lofted.side_faces[0][0]
            .iter()
            .all(|w| matches!(w[..], [Some(_)])),
        "four quarter walls: {:?}",
        lofted.side_faces
    );
    assert_eq!(lofted.side_faces[0][0].len(), 4, "four quarter walls");
    assert_eq!(
        lofted.seam_edges[0][0],
        [None],
        "no strut at the pinned vertex"
    );
    assert_eq!(topo::validate_closed(&lofted.body), Ok(()), "tier 2");
    assert_eq!(
        topo::validate_geometric(&lofted.body, tol),
        Ok(()),
        "the pinned full turn is at rest"
    );
    assert_eq!(
        topo::validate_pseudomanifold(&lofted.body, &topo::ContactRecords::default(), tol),
        Ok(()),
        "tier 3′"
    );
    let tau = core::f64::consts::TAU;
    let want = crate::pinned_corners_build::ruled_curve_volume(
        |u| ((tau * u).cos(), (tau * u).sin()),
        |u| (-tau * (tau * u).sin(), tau * (tau * u).cos()),
        core::f64::consts::PI,
        (&ms[0], &ms[1]),
        256,
    );
    let m = topo::mass_properties(
        &lofted.body,
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .unwrap()
    .enclosure;
    assert!(
        (m.volume - want).abs() <= m.volume_pad + 1e-9 * want,
        "volume {} ± {}, ruled {want}",
        m.volume,
        m.volume_pad
    );
}

/// **Class 2: one corner pinned in one slab and moving in the next**,
/// under a v-degree-2 wall through both. Named as the corner alone (its
/// neighbours move), with the pinning slab and the moving one.
#[test]
fn a_corner_pinned_in_one_slab_only_refuses_naming_it() {
    let tol = Tol::witness();
    let ps = places(
        &[
            Affine3::identity(),
            turn([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], 0.5),
            lift(3.0),
        ],
        tol,
    );
    match loft_body::<f64>(&vec![square(); 3], &ps, 2, tol) {
        Err(LoftError::PinnedCorner {
            loop_index: 0,
            at: PinnedSite::Corner(0),
            slab: 0,
            moving: 1,
        }) => {}
        other => panic!("expected PinnedCorner naming corner 0, got {other:?}"),
    }
}

/// **Class 2 at a sub-arc joint: a joint pinned in one slab and moving
/// in the next.** The half disc's semicircle (segment 1) is two quarter
/// walls joined at its apex `(0, 1)`. Turned about the line through the
/// apex along `x`, the apex is one point in the first slab; lifted
/// after, it moves in the second. Under a v-degree-2 wall through both
/// the door refuses naming the joint, with the pinning slab and the
/// moving one; at v-degree 1 each slab is its own wall, and it builds.
#[test]
fn a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one() {
    let tol = Tol::witness();
    let dee = || {
        vec![bulge_loop(vec![
            (Point2::new(-1.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), 1.0),
        ])]
    };
    let ps = places(
        &[
            Affine3::identity(),
            turn([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], -0.4),
            lift(2.0),
        ],
        tol,
    );
    match loft_body::<f64>(&vec![dee(); 3], &ps, 2, tol) {
        Err(LoftError::PinnedCorner {
            loop_index: 0,
            at:
                PinnedSite::Joint {
                    segment: 1,
                    joint: 0,
                },
            slab: 0,
            moving: 1,
        }) => {}
        other => panic!("expected PinnedCorner naming the semicircle's joint, got {other:?}"),
    }
    let lofted = loft_body::<f64>(&vec![dee(); 3], &ps, 1, tol)
        .unwrap_or_else(|e| panic!("at v-degree 1 each slab is its own wall: {e:?}"));
    assert_eq!(
        lofted.joint_edges[0][1][0],
        [None, lofted.joint_edges[0][1][0][1]],
        "no strut at the joint in the pinning slab"
    );
    assert!(
        lofted.joint_edges[0][1][0][1].is_some(),
        "and a strut in the moving one"
    );
    assert_eq!(topo::validate_closed(&lofted.body), Ok(()), "tier 2");
    assert_eq!(
        topo::validate_geometric(&lofted.body, tol),
        Ok(()),
        "tier 3"
    );
}

/// **Class 3: a corner the band cannot call escalates, naming it.**
/// Corner 0 of the middle section is 3ε from its place in the first;
/// the others are far, so only that corner is in band.
#[test]
fn a_corner_in_band_escalates_naming_it() {
    let tol = Tol::witness();
    let step = 3.0 * tol.eps();
    let ps = places(
        &[
            Affine3::identity(),
            turn([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], 0.5)
                * Affine3::translation(Vec3::new(0.0, 0.0, step)),
            lift(3.0),
        ],
        tol,
    );
    match loft_body::<f64>(&vec![square(); 3], &ps, 2, tol) {
        Err(
            e @ LoftError::CornerEscalated {
                loop_index: 0,
                corner: 0,
                slab: 0,
                source,
            },
        ) => {
            assert_eq!(source.predicate, Some("loft_corner_pinned"));
            let msg = e.render(geom_brep::recourse::Reading::Build);
            assert!(
                msg.contains("whether loft sections 0 and 1 hold corner 0 of loop 0 at one point"),
                "{msg}"
            );
        }
        other => panic!("expected CornerEscalated naming corner 0, got {other:?}"),
    }
}

/// **A hinge slid along its own edge pins no corner, and the sections
/// touch along that edge.** The middle square is turned about its edge
/// y = −1 and slid half a unit along it: every corner moves, and segment
/// 0 of both sections overlaps over x ∈ [−0.5, 1]. **Sections that
/// cross** — a square turned about its own x axis through its centre —
/// meet where segment 1 of each passes (1, 0, 0). Neither has a pinned
/// corner, so no corner reading sees either.
#[test]
fn sections_that_meet_beyond_their_pinned_corners_refuse_naming_the_segments() {
    let tol = Tol::witness();
    let seg = |segment| LoopSegment {
        loop_index: 0,
        segment,
    };
    let slid = places(
        &[
            Affine3::identity(),
            Affine3::translation(Vec3::new(0.5, 0.0, 0.0))
                * turn([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], 0.3),
            lift(2.0),
        ],
        tol,
    );
    let crossing = places(
        &[Affine3::identity(), turn([0.0; 3], [1.0, 0.0, 0.0], 0.5)],
        tol,
    );
    for (what, n, ps, v, want) in [
        ("slid hinge", 3, &slid, 2, [seg(0), seg(0)]),
        ("crossing sections", 2, &crossing, 1, [seg(1), seg(1)]),
    ] {
        match loft_body::<f64>(&vec![square(); n], ps, v, tol) {
            Err(
                e @ LoftError::SectionsTouch {
                    slab: 0,
                    segments,
                    shared: 0,
                },
            ) => {
                assert_eq!(segments, want, "{what}: the first pair that meets is named");
                let msg = e.render(geom_brep::recourse::Reading::Build);
                assert!(
                    msg.contains(&format!(
                        "loft section 0's {} meets section 1's {}, so the body's boundary",
                        want[0], want[1]
                    )),
                    "{what}: {msg}"
                );
            }
            other => panic!("{what}: expected SectionsTouch, got {other:?}"),
        }
    }
}

/// **A lens turned about its chord**: both corners pinned in every slab,
/// the arcs apart elsewhere, the curve-pair reader finding them meet
/// only at those corners. No corner moves, so each arc steps on its own,
/// and the two step to opposite sides of the lens's plane: the slab
/// stacks against itself, symmetric or not, and turned either way.
#[test]
fn a_lens_turned_about_its_chord_stacks_against_itself() {
    let tol = Tol::witness();
    for sense in [1.0, -1.0] {
        let about = |a: f64| turn([0.0; 3], [-sense, 0.0, 0.0], a);
        let three = places(&[Affine3::identity(), about(0.4), about(0.8)], tol);
        let two = places(&[Affine3::identity(), about(0.8)], tol);
        for (what, ps, v) in [("three sections", &three, 2), ("a wedge", &two, 1)] {
            for (ridge, keel) in [(0.8, 0.3), (0.5, 0.5)] {
                match loft_body::<f64>(&vec![lens(ridge, keel); ps.len()], ps, v, tol) {
                    Err(LoftError::ReversedStacking { slab: 0 }) => {}
                    other => panic!(
                        "lens ({ridge}, {keel}) turned {sense}, {what}: expected \
                         ReversedStacking, got {other:?}"
                    ),
                }
            }
        }
    }
}

/// A circle of radius `r`, two semicircles, its vertices at angle `a`
/// and `a + π`.
fn circle(r: f64, a: f64) -> Vec<ProfileLoop<f64>> {
    let p = |t: f64| Point2::new(r * t.cos(), r * t.sin());
    vec![bulge_loop(vec![
        (p(a), 1.0),
        (p(a + core::f64::consts::PI), 1.0),
    ])]
}

/// **An elbow builds whatever vertex its circle is authored from.** A
/// unit circle turned 0.4 rad about an axis in its plane at x = 1.2:
/// the two planes meet outside the circle, so the loft is a torus
/// wedge, embedded. The arc pairs are read by the curve-pair reader's
/// closed forms, which do not see the start vertex.
#[test]
fn an_elbow_whose_planes_meet_outside_the_circle_builds_from_any_start() {
    let tol = Tol::witness();
    for start in [0.0f64, 45.0, 90.0] {
        for (n, v) in [(2usize, 1usize), (3, 2)] {
            let ms: Vec<Affine3<f64>> = (0..n)
                .map(|i| {
                    #[allow(clippy::cast_precision_loss)]
                    let a = 0.4 * i as f64;
                    turn([1.2, 0.0, 0.0], [0.0, 1.0, 0.0], a)
                })
                .collect();
            let out = loft_body::<f64>(
                &vec![circle(1.0, start.to_radians()); n],
                &places(&ms, tol),
                v,
                tol,
            );
            assert!(out.is_ok(), "start {start}, {n} sections: {:?}", out.err());
        }
    }
}

/// **A tilted D whose arc rows step back builds unless its arc wall
/// turns through its cap.** A D (the line x = 0 from (0, −1) to (0, 1),
/// a semicircle through (±1, 0)) tilted about y with its arc side down,
/// then moved by (1.2, 0, h). Every ruling stays at its own y, and each
/// y-slice is a simple quad, so the body is embedded; the arc's mid
/// control points step back along the base normal, which the step does
/// not read. Where the arc side dips below the base plane the arc wall's
/// rulings cross it: along the base arc the wall leaves the cap convex
/// at the D's corners and concave where the rulings point down (probed
/// at θ 0.3, h 0.1: `(n_cap × n_wall)·τ̂` is +1 at the corner and −0.17
/// at the arc's crown), so tier 3 refuses the edge `MixedDihedral`.
#[test]
fn a_tilted_d_whose_arc_rows_step_back_builds_unless_its_wall_turns_through_its_cap() {
    let mixed = [
        (0.3, 0.1),
        (0.3, 0.2),
        (0.5, 0.1),
        (0.5, 0.2),
        (0.5, 0.3),
        (0.7, 0.2),
        (0.7, 0.3),
    ];
    let tol = Tol::witness();
    for bulge in [1.0, -1.0] {
        let d = vec![bulge_loop(vec![
            (Point2::new(0.0, -1.0), 0.0),
            (Point2::new(0.0, 1.0), -bulge),
        ])];
        for th in [0.3, 0.5, 0.7] {
            for h in [0.1, 0.2, 0.3] {
                let ps = places(
                    &[
                        Affine3::identity(),
                        Affine3::translation(Vec3::new(1.2, 0.0, h))
                            * turn([0.0; 3], [0.0, 1.0, 0.0], th),
                    ],
                    tol,
                );
                let out = loft_body::<f64>(&vec![d.clone(); 2], &ps, 1, tol);
                builds_unless_mixed(
                    &out,
                    bulge > 0.0 && mixed.contains(&(th, h)),
                    &format!("bulge {bulge}, θ {th}, h {h}"),
                );
            }
        }
    }
}

/// **A tilted D whose crease turns between a vertex and its first
/// station leaves that edge unmarked, and creases its straight base
/// edge.** The D of the row above at θ 0.7, h 0.1, arc side down. The
/// quarter of its base arc leaving the D's corner at `(0, −1)` reads one
/// crease at every one of its stations and the other turn at the
/// corner, so the edge is mixed between its vertex and its first
/// station, where no station sees it. The wall's normal bound over
/// that span does not carry the first station's reading back to the
/// vertex, so the edge escalates there (`WedgeRung::Span`, at its first
/// station) and the body builds with it `Unmarked`: no false `Crease`,
/// though tier 3 does not see the mix either. The other quarter, from
/// the crown to `(0, 1)`, hides the turn by the D's other corner, and
/// escalates at a span the same way. The straight base edge,
/// between the base and the flat wall the D's straight side lofts, has
/// one dihedral all along it, and the bound carries its stations' convex
/// crease over every span.
#[test]
fn a_tilted_d_with_a_crease_hidden_between_stations_leaves_that_edge_unmarked() {
    let tol = Tol::witness();
    let d = vec![bulge_loop(vec![
        (Point2::new(0.0, -1.0), 0.0),
        (Point2::new(0.0, 1.0), -1.0),
    ])];
    let ps = places(
        &[
            Affine3::identity(),
            Affine3::translation(Vec3::new(1.2, 0.0, 0.1)) * turn([0.0; 3], [0.0, 1.0, 0.0], 0.7),
        ],
        tol,
    );
    let built = loft_body::<f64>(&vec![d; 2], &ps, 1, tol).expect("the tilted D builds");
    let marks = topo::contact_marks(&built.body, tol).expect("valid");
    let rest = topo::geometric(&built.body, tol).expect("valid");
    let carrier = |edge| {
        built
            .body
            .edge(edge)
            .and_then(|e| e.certified())
            .map(|c| (c.carrier().clone(), c.params()))
            .expect("a certified edge")
    };
    let base: Vec<_> = built
        .body
        .edges()
        .map(|(edge, _)| edge)
        .filter(|&edge| topo::edge_faces(&built.body, edge).contains(&built.bottom))
        .collect();
    let (arc, straight): (Vec<_>, Vec<_>) = base
        .iter()
        .partition(|&&edge| !matches!(carrier(edge).0, geom::Curve3::Line(_)));
    assert_eq!((arc.len(), straight.len()), (2, 1), "the base: {base:?}");
    let corner = Point3::new(0.0, -1.0, 0.0);
    let hiding = arc
        .iter()
        .copied()
        .find(|&edge| {
            let (curve, (t0, t1)) = carrier(edge);
            (curve.eval(t0) - corner).norm() < 1e-9 || (curve.eval(t1) - corner).norm() < 1e-9
        })
        .expect("an arc quarter leaves the D's corner at (0, -1)");
    let band = geom_core::Band::linear(tol).expect("a band");
    match topo::edge_wedge(&built.body, hiding, band) {
        Some(geom_brep::WedgeVerdict::InBand(stop)) => {
            assert_eq!(stop.rung(), geom_brep::WedgeRung::Span, "{stop:?}");
            assert_eq!(stop.station(), Some(1), "the corner's span: {stop:?}");
        }
        other => panic!("the hiding quarter escalates at its corner's span: {other:?}"),
    }
    assert_eq!(
        marks.get(hiding),
        Some(&topo::ContactMark::Unmarked),
        "{hiding:?}"
    );
    assert_eq!(
        rest.facts().class(hiding),
        None,
        "{hiding:?} certifies no class"
    );
    let other = arc
        .iter()
        .copied()
        .find(|&edge| edge != hiding)
        .expect("the other arc quarter");
    match topo::edge_wedge(&built.body, other, band) {
        Some(geom_brep::WedgeVerdict::InBand(stop)) => {
            assert_eq!(stop.rung(), geom_brep::WedgeRung::Span, "{stop:?}");
        }
        verdict => panic!("the other quarter escalates at a span: {verdict:?}"),
    }
    assert_eq!(marks.get(other), Some(&topo::ContactMark::Unmarked));
    assert_eq!(
        rest.facts().class(other),
        None,
        "{other:?} certifies no class"
    );
    let straight = straight[0];
    assert_eq!(
        marks.get(straight),
        Some(&topo::ContactMark::Transverse),
        "{straight:?}"
    );
    assert_eq!(
        rest.facts().class(straight),
        Some(topo::EdgeClass::Crease(geom_brep::Convexity::Convex)),
        "{straight:?} is a convex crease"
    );
}

/// **A blend reads a spline-beside crease the walls' bound classes.**
/// The tilted D's straight base edge, between the base and the flat
/// lofted wall, earns its convex crease from the walls' normal bound
/// (the row above), so a fillet of it no longer stops at the wedge
/// (`BlendError::WedgeUnsettled`) and goes on into the blend's arms,
/// where it refuses on kind: no arm pairs a plane with a spline wall,
/// so the refusal names the edge and measures nothing. Should a
/// plane–spline arm land, this row is where its first edge reads.
#[test]
fn a_fillet_of_a_spline_beside_crease_reads_its_class() {
    let tol = Tol::witness();
    let d = vec![bulge_loop(vec![
        (Point2::new(0.0, -1.0), 0.0),
        (Point2::new(0.0, 1.0), -1.0),
    ])];
    let ps = places(
        &[
            Affine3::identity(),
            Affine3::translation(Vec3::new(1.2, 0.0, 0.1)) * turn([0.0; 3], [0.0, 1.0, 0.0], 0.7),
        ],
        tol,
    );
    let built = loft_body::<f64>(&vec![d; 2], &ps, 1, tol).expect("the tilted D builds");
    let straight = built
        .body
        .edges()
        .map(|(edge, _)| edge)
        .find(|&edge| {
            topo::edge_faces(&built.body, edge).contains(&built.bottom)
                && built
                    .body
                    .edge(edge)
                    .and_then(|e| e.certified())
                    .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Line(_)))
        })
        .expect("the straight base edge");
    let operand = sweep::test_support::at_rest(&built.body, tol);
    let filleted = sweep::blend::fillet_edges(&operand, &[straight], 0.05, tol);
    let err = filleted
        .map(|_| ())
        .expect_err("no arm pairs a plane with a spline wall");
    let sweep::blend::BlendError::SpineUnsupported { meet, miss, .. } = err.error else {
        panic!("refused at the arms, not the wedge: got {:?}", err.error)
    };
    assert_eq!(
        meet,
        sweep::blend::Meet::Edge(straight),
        "the refusal names the base edge"
    );
    assert_eq!(
        miss,
        sweep::blend::PairMiss::Kinds,
        "refused on kind, nothing measured"
    );
}

/// **A tight-bend tube sweeps whatever vertex its circle starts at,
/// unless a ruled bend's arc spans both sides of the bend.** A circle of
/// radius up to 0.9 swept along a radius-1 quarter circle, its vertices
/// toward the bend's axis or 45° off it. At v-degree 1 the wall is ruled
/// between stations and creases at the middle station: convex on the
/// bend's outside, concave inside, smooth where the circle crosses the
/// bend's binormal. Started 45° off, an arc there runs from the outside
/// to the inside (probed at r 0.3: `(n₁ × n₂)·τ̂` from −0.54 through 0 at
/// the arc's middle to +0.54), so tier 3 refuses it `MixedDihedral`.
#[test]
fn a_tight_bend_tube_sweeps_from_any_start_unless_a_ruled_crease_turns() {
    let tol = Tol::witness();
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let path = geom::NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        vec![
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ],
        vec![1.0, h, 1.0],
    )
    .unwrap();
    let place = crate::common::normal_start_place(&path);
    let frame = place.placement();
    let d = Point3::new(0.0, 0.0, 0.0) - place.origin();
    let toward = d.dot(frame.linear.c1).atan2(d.dot(frame.linear.c0));
    for r in [0.3, 0.6, 0.75, 0.8, 0.9] {
        for shift in [0.0f64, 45.0] {
            let profile = circle(r, toward - shift.to_radians());
            for (stations, v) in [(3usize, 2usize), (5, 2), (3, 1)] {
                let out = sweep_body::<f64>(&profile, place, &path, stations, v, tol);
                builds_unless_mixed(
                    &out,
                    shift > 0.0 && (stations, v) == (3, 1),
                    &format!("r {r}, shift {shift}, {stations} stations, v {v}"),
                );
            }
        }
    }
}

/// **The step's own escalation.** A square moved five units along its
/// plane and by the band's midpoint along its normal: every corner
/// moves, the two are apart, and only the mean step along the base
/// normal is in band.
#[test]
fn a_step_in_band_escalates_on_the_base_normal() {
    let tol = Tol::witness();
    let mid = 0.5 * (1.0 + tol.k()) * tol.eps();
    let ps = places(
        &[
            Affine3::identity(),
            Affine3::translation(Vec3::new(5.0, 0.0, mid)),
        ],
        tol,
    );
    match loft_body::<f64>(&vec![square(); 2], &ps, 1, tol) {
        Err(LoftError::StackingEscalated { slab: 0, source }) => {
            assert_eq!(source.predicate, Some("loft_stacking"));
        }
        other => panic!("expected StackingEscalated on slab 0, got {other:?}"),
    }
}

/// **Sections that hold their outer loop and move a hole.** The outer
/// square is pinned at every corner and the hole slides in the plane:
/// the outer loop gives no step, so the step reads every loop's moving
/// corners, whose mean along the normal is zero — no direction.
#[test]
fn an_outer_loop_held_with_a_hole_moving_in_its_plane_has_no_step() {
    let tol = Tol::witness();
    let ring = |cx: f64| -> Vec<ProfileLoop<f64>> {
        vec![
            ProfileLoop::polygon(
                [(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)]
                    .iter()
                    .map(|&(x, y)| Point2::new(x, y)),
            ),
            ProfileLoop::polygon(
                [(-0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0.5, -0.5)]
                    .iter()
                    .map(|&(x, y)| Point2::new(x + cx, y)),
            ),
        ]
    };
    let ps = places(&[Affine3::identity(), Affine3::identity()], tol);
    match loft_body::<f64>(&[ring(-2.0), ring(2.0)], &ps, 1, tol) {
        Err(LoftError::DegenerateStacking { slab: 0 }) => {}
        other => panic!("expected DegenerateStacking, got {other:?}"),
    }
}

/// **What a sweep reaches.** A sweep's stations are one profile moved
/// rigidly along a path, so a corner is pinned only where the motion
/// between two stations fixes it. A quarter circle of radius 1 turns
/// every station about the circle's axis, and a rectangle with one edge
/// on that axis (from the centre, along it) is hinged there in every
/// slab: class 1, as a partial revolve's on-axis segment is a legal
/// wedge. (Two stations that coincide are
/// `one_door_for_coincident_sections`'s.)
#[test]
fn a_sweep_turning_about_a_profile_edge_builds_its_wedge() {
    let tol = Tol::witness();
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let path = geom::NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        vec![
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ],
        vec![1.0, h, 1.0],
    )
    .unwrap();
    let place = crate::common::normal_start_place(&path);
    // The circle's centre, and the direction from it to the path's start,
    // in the start frame's sketch coordinates.
    let frame = place.placement();
    let to_sketch = |p: Point3<f64>| {
        let d = p - place.origin();
        Point2::new(d.dot(frame.linear.c0), d.dot(frame.linear.c1))
    };
    let c = to_sketch(Point3::new(0.0, 0.0, 0.0));
    let (u, w) = (Point2::new(0.0, 0.0) - c, Point2::new(c.y, -c.x));
    let at = |a: f64, b: f64| Point2::new(c.x + a * u.x + b * w.x, c.y + a * u.y + b * w.y);
    let profile = vec![ProfileLoop::polygon([
        at(0.0, 0.0),
        at(0.5, 0.0),
        at(0.5, 0.3),
        at(0.0, 0.3),
    ])];
    let swept = sweep_body::<f64>(&profile, place, &path, 3, 2, tol)
        .unwrap_or_else(|e| panic!("the swept wedge builds: {e}"));
    assert_eq!(
        swept.side_faces[0]
            .iter()
            .filter(|w| w[0][0].is_none())
            .count(),
        1,
        "the segment on the axis has no wall: the two caps hold it"
    );
}

/// A D on the line x = 0 from (0, 1) to (0, −1), its semicircle through
/// (1, 0).
fn d_east() -> Vec<ProfileLoop<f64>> {
    vec![bulge_loop(vec![
        (Point2::new(0.0, 1.0), 0.0),
        (Point2::new(0.0, -1.0), 1.0),
    ])]
}

/// **An arc pair the reader cannot settle decides nothing at the door.**
/// The D turned about an axis through (−1 − d, 0) in its plane, or
/// tilted out of it: the axis is tangent to (or just off) the arc's
/// circle on the half no section holds, so the sections are apart by
/// about the turn, yet the curve-pair reader, which poses the whole
/// carriers, reads the near-tangency off both spans in band or
/// unsettled. Only a meeting it verifies refuses, so each builds, as on
/// main.
#[test]
fn a_d_turned_about_its_carriers_tangent_off_the_arc_builds() {
    let tol = Tol::witness();
    for tilt in [0.0f64, 0.3, 0.6, 1.0] {
        for angle in [0.1, 0.4, 1.2] {
            for d in [0.0, 1e-8, 1e-7] {
                let axis = [0.0, tilt.cos(), tilt.sin()];
                let ps = places(
                    &[
                        Affine3::identity(),
                        turn([-1.0 - d, 0.0, 0.0], axis, -angle),
                    ],
                    tol,
                );
                let out = loft_body::<f64>(&vec![d_east(); 2], &ps, 1, tol);
                assert!(
                    out.is_ok(),
                    "tilt {tilt}, turn {angle}, d {d}: {:?}",
                    out.err()
                );
            }
        }
    }
}

/// **A circle elbow just clear of its own tangent builds**, monotone in
/// the clearance. The unit circle turned about an axis through
/// (1 + d, 0), tilted out of the plane, for d of 300, 1000 and 3000 ε:
/// the rims are apart by at least 16 ε (at the default ε, 1.6e-8 to
/// 4e-6, the review's triple), past the band, and the caps are apart.
/// The reader's in-band or unsettled readings near the touch decide
/// nothing, so no clearance in this range refuses at the door. Tilted
/// and turned far enough, the wall's rulings near the axis are short and
/// turn the wall through the cap: along a cap's rim arc the wall leaves
/// it convex, then concave (probed at tilt 0.3, turn 1.2, d 300 ε:
/// `(n_cap × n_wall)·τ̂` from +0.41 through −0.27), so tier 3 refuses the
/// rim `MixedDihedral` at every clearance there.
#[test]
fn a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns() {
    let mixed = [(0.3, 1.2), (0.6, 0.4), (0.6, 1.2), (1.0, 0.4), (1.0, 1.2)];
    let tol = Tol::witness();
    for tilt in [0.0f64, 0.3, 0.6, 1.0] {
        for angle in [0.1, 0.4, 1.2] {
            for d in [300.0, 1000.0, 3000.0].map(|m| m * tol.eps()) {
                let axis = [0.0, tilt.cos(), tilt.sin()];
                let ps = places(
                    &[Affine3::identity(), turn([1.0 + d, 0.0, 0.0], axis, angle)],
                    tol,
                );
                let out = loft_body::<f64>(&vec![circle(1.0, 45f64.to_radians()); 2], &ps, 1, tol);
                builds_unless_mixed(
                    &out,
                    mixed.contains(&(tilt, angle)),
                    &format!("tilt {tilt}, turn {angle}, d {d}"),
                );
            }
        }
    }
}

/// **A circle elbow's pinched wall is embedded.** Every elbow above
/// that builds, asked at the gate's budgets. Near (1, 0, 0) each wall's
/// rulings are about `d · angle` long, so the wall's speed along them is
/// many times under its speed across, yet never zero: the chart is
/// regular there, and only a cell cut along the rulings holds two of
/// their points chart-apart and within the band of each other, which
/// nothing parts. The touching split cuts such a cell by metres, across
/// the rulings, where it meets no point of the chart's singular set, and
/// the monotone arm reads the narrow strips across them. Red on
/// `Crosses`, a wrong answer on this valid body, and on `Budget(Pairs)`,
/// which the walk spends where the split halves the rulings: a cut read
/// off how far the speeds differ in the cell, not off a collapse.
///
/// The elbows asked are those the loft builds: one the loft refuses is
/// not a body, and which refuse is the row above's. At least the 21 that
/// build today are asked.
///
/// At ε `1e-12` a tilted elbow's cap against its wall refuses on the
/// departure arm across their rim edge
/// (`work/embedwalk/a-tilted-circle-elbows-cap-against-its-wall-refuses-departure-at-1e-12.md`):
/// below `1e-10` that refusal, `Uncertified { a: 1v1, b: 6v1, shared:
/// Edge(12v1), arm: Departure }`, and no other, passes on a tilted pose.
#[test]
fn a_circle_elbows_pinched_wall_is_embedded() {
    use topo::clearance::{
        Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, SharedCell,
        embedded,
    };
    // A key as the refusal prints it: `1v1`, or wrapped in its type.
    fn is(key: impl core::fmt::Debug, name: &str) -> bool {
        let key = format!("{key:?}");
        key == name || key.ends_with(&format!("({name})"))
    }
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).expect("the witness tolerance has a band");
    let mut wrong = Vec::new();
    let mut asked = 0;
    for tilt in [0.0f64, 0.3, 0.6, 1.0] {
        for angle in [0.1, 0.4, 1.2] {
            for m in [300.0, 1000.0, 3000.0] {
                let d = m * tol.eps();
                let axis = [0.0, tilt.cos(), tilt.sin()];
                let ps = places(
                    &[Affine3::identity(), turn([1.0 + d, 0.0, 0.0], axis, angle)],
                    tol,
                );
                let Ok(out) =
                    loft_body::<f64>(&vec![circle(1.0, 45f64.to_radians()); 2], &ps, 1, tol)
                else {
                    continue;
                };
                asked += 1;
                let of = out.body.geometric();
                let faces = of.body().faces().map(|(k, _)| k).collect();
                let report = embedded(
                    &of,
                    faces,
                    band,
                    Budgets {
                        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: 65_536,
                        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
                    },
                );
                println!(
                    "[pinched elbow] tilt {tilt}, turn {angle}, d {m} ε: {:?} {:?}",
                    report.verdict, report.receipt
                );
                let cap_against_wall = tilt > 0.0
                    && tol.eps() < 1e-10
                    && matches!(
                        report.verdict,
                        Embedding::Refused(EngineRefusal::Uncertified {
                            a,
                            b,
                            shared: SharedCell::Edge(ref e),
                            arm: CertificateArm::Departure,
                        }) if is(a, "1v1") && is(b, "6v1") && is(e, "12v1")
                    );
                if !(matches!(report.verdict, Embedding::Embedded) || cap_against_wall) {
                    wrong.push(format!(
                        "tilt {tilt}, turn {angle}, d {m} ε: {:?}",
                        report.verdict
                    ));
                }
            }
        }
    }
    assert!(asked >= 21, "the 21 elbows that build are asked: {asked}");
    assert!(
        wrong.is_empty(),
        "the valid elbows are embedded: {wrong:#?}"
    );
}

/// **An elbow's verdict does not depend on its spelling.** The unit
/// circle turned about an axis outside it, in its plane or tilted
/// 0.3 rad out of it, authored from every 45° and in both senses: every
/// spelling builds, or every spelling refuses. Tilted 0.3 and turned
/// 1.2 about an axis within 0.02 of the circle, the wall turns through
/// a cap along its rim (probed at 1.001: `(n_cap × n_wall)·τ̂` from +0.41
/// through −0.26), and every spelling refuses it `MixedDihedral`.
#[test]
fn an_elbow_reads_alike_from_every_spelling() {
    let tol = Tol::witness();
    for tilt in [0.0f64, 0.3] {
        for off in [1.001, 1.02, 1.05, 1.2] {
            for angle in [0.1, 0.4, 1.2] {
                let axis = [0.0, tilt.cos(), tilt.sin()];
                let ps = places(
                    &[Affine3::identity(), turn([off, 0.0, 0.0], axis, angle)],
                    tol,
                );
                for start in (0..360).step_by(45) {
                    for bulge in [1.0, -1.0] {
                        let p = |t: f64| Point2::new(t.cos(), t.sin());
                        let a = f64::from(start).to_radians();
                        let c = vec![bulge_loop(vec![
                            (p(a), bulge),
                            (p(a + core::f64::consts::PI), bulge),
                        ])];
                        let out = loft_body::<f64>(&vec![c; 2], &ps, 1, tol);
                        builds_unless_mixed(
                            &out,
                            tilt > 0.0 && off < 1.05 && angle > 1.0,
                            &format!(
                                "tilt {tilt}, axis at {off}, turn {angle}, start {start}, \
                                 bulge {bulge}"
                            ),
                        );
                    }
                }
            }
        }
    }
}

/// **Two lines leaving a shared pinned corner along one ray meet beyond
/// it.** A right triangle with legs 2 and 1, then one with legs 1 and 1
/// turned 0.5 rad about its first leg's line: the corner at the origin
/// is pinned, and the two first legs share the run from it to (1, 0, 0).
/// The census's collinear overlap reads that run, so the pair refuses,
/// naming the one corner they share.
#[test]
fn two_lines_leaving_a_shared_corner_along_one_ray_touch() {
    let tol = Tol::witness();
    let tri = |a: f64, b: f64| {
        vec![ProfileLoop::polygon(
            [(0.0, 0.0), (a, 0.0), (0.0, b)]
                .iter()
                .map(|&(x, y)| Point2::new(x, y)),
        )]
    };
    let ps = places(
        &[Affine3::identity(), turn([0.0; 3], [1.0, 0.0, 0.0], 0.5)],
        tol,
    );
    match loft_body::<f64>(&[tri(2.0, 1.0), tri(1.0, 1.0)], &ps, 1, tol) {
        Err(
            e @ LoftError::SectionsTouch {
                slab: 0,
                segments,
                shared: 1,
            },
        ) => {
            let seg = LoopSegment {
                loop_index: 0,
                segment: 0,
            };
            assert_eq!(segments, [seg, seg]);
            assert!(
                e.render(geom_brep::recourse::Reading::Build)
                    .contains("off the pinned corner they share"),
                "{e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            );
        }
        other => panic!("expected SectionsTouch sharing one corner, got {other:?}"),
    }
}

/// **The first refusal is the earliest slab's.** Three squares: the
/// second stacked against the first's normal, the third turned through
/// the second. Slab 0 reverses and slab 1's sections cross; the door
/// reads each slab whole before the next, so slab 0's reversal is the
/// one named.
#[test]
fn the_earliest_slab_names_the_refusal() {
    let tol = Tol::witness();
    let ps = places(
        &[
            Affine3::identity(),
            lift(-1.0),
            turn([0.0, 0.0, -1.0], [0.0, 1.0, 0.0], 0.5),
        ],
        tol,
    );
    for v in [1, 2] {
        match loft_body::<f64>(&vec![square(); 3], &ps, v, tol) {
            Err(LoftError::ReversedStacking { slab: 0 }) => {}
            other => panic!("v {v}: expected ReversedStacking at slab 0, got {other:?}"),
        }
    }
}

/// Two feet on the line `y = 0`, the first standing on it at the origin and
/// the second `clear` above it at `x = 3`: each foot the bottom quarter of
/// a unit circle, the first cut at the origin into two arcs.
fn two_feet(clear: f64) -> Vec<ProfileLoop<f64>> {
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let up = 1.0 - h;
    let arc = |x: f64, y: f64, sweep: f64| {
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(x, y),
            radius: 1.0,
            sweep,
        })
    };
    let eighth = core::f64::consts::FRAC_PI_4;
    let at = |x: f64, y: f64| Point2::new(x, y);
    vec![<ProfileLoop<f64> as RawLoop<f64>>::new([
        (at(0.0, 0.0), arc(0.0, 1.0, eighth)),
        (at(h, up), profile::Segment::Line),
        (at(3.0 - h, up + clear), arc(3.0, 1.0 + clear, 2.0 * eighth)),
        (at(3.0 + h, up + clear), profile::Segment::Line),
        (at(3.0 + h, 3.0), profile::Segment::Line),
        (at(-h, 3.0), profile::Segment::Line),
        (at(-h, up), arc(0.0, 1.0, eighth)),
    ])]
}

/// [`two_feet`] lofted to itself turned 0.4 rad about `y = 0`: the first foot's
/// corner is pinned, so the two caps share it alone, leaving it along one
/// line. The second cap's other foot stands `height` off the first cap's
/// plane.
fn on_two_feet(height: f64, tol: Tol) -> Result<(), LoftError> {
    let angle = 0.4f64;
    let ps = places(
        &[
            Affine3::identity(),
            turn([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], angle),
        ],
        tol,
    );
    loft_body::<f64>(&vec![two_feet(height / angle.sin()); 2], &ps, 1, tol).map(|_| ())
}

/// **Two caps that part beside their one shared vertex and come back
/// within the band far from it are a sliver.** At 0.3 ε and at 3 ε the loft
/// refuses naming the caps, the vertex they share and the edge of the
/// second foot. Red if a certificate beside the vertex answers for the
/// whole pair.
#[test]
#[ignore = "4 s, and its control does not build yet: \
            cargo nextest run -p sweep --test all --run-ignored all --ignore-default-filter -E 'test(second_foot)'"]
fn a_second_foot_within_the_band_of_the_other_cap_is_a_sliver() {
    use topo::clearance::{EngineRefusal, NearPart, SharedCell, StrangerPart};
    let tol = Tol::witness();
    for bands in [0.3, 3.0] {
        let height = bands * tol.eps();
        let out = on_two_feet(height, tol);
        let Err(LoftError::NotFinished { findings }) = &out else {
            panic!("{bands} ε: refuses at rest: {out:?}");
        };
        let [
            topo::ValidationError::EmbeddingUncertified {
                refusal:
                    EngineRefusal::Sliver {
                        near: Some(near), ..
                    },
                ..
            },
        ] = findings.as_slice()
        else {
            panic!("{bands} ε: refuses as a sliver at the second foot: {findings:?}");
        };
        let NearPart {
            shared: SharedCell::Vertex(_),
            stranger: StrangerPart::Edge(_),
            length: (lo, hi),
            ..
        } = **near
        else {
            panic!("{bands} ε: beside the shared vertex, at an edge: {near:?}");
        };
        assert!(
            0.9 * height < lo && hi < 1.1 * height,
            "{bands} ε: the feet's distance {lo:e}..{hi:e} is about {height:e}"
        );
    }
}

/// **The same caps with the second foot clear of the band build**, from
/// 30 ε to 0.2 m: what
/// [`a_second_foot_within_the_band_of_the_other_cap_is_a_sliver`] refuses is
/// the foot, not the pinned corner. Refused today at that corner, which no
/// reading parts
/// (`work/embedgate/the-pinned-joints-two-face-pair-at-its-moving-slab-spends-the-pair-budget.md`).
#[test]
#[ignore = "red until order two is read at a vertex two faces share alone: \
            cargo nextest run -p sweep --test all --run-ignored all --ignore-default-filter -E 'test(second_foot)'"]
fn a_second_foot_clear_of_the_band_builds() {
    let tol = Tol::witness();
    for height in [30.0 * tol.eps(), 1e3 * tol.eps(), 0.2] {
        let out = on_two_feet(height, tol);
        assert!(out.is_ok(), "{height:e}: {:?}", out.err());
    }
}
