//! Reviewer probes for BLEND unit 1 (PR 2123): the coaxiality arm in
//! `BlendError::Escalated`'s recourse dispatch, and the fixture the
//! trio row reaches it through.
//!
//! Each row states what it measures about the tree; none proposes a
//! fix.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use crate::common::three_arc;
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::blend::{BlendError, BlendRequest, BlendSite, run_battery};
use sweep::test_support::{disc_of_arcs, extruded, finished, sketch_from_axes};
use sweep::{Extrusion, extrude};
use topo::construction::Construct;
use topo::construction::FaceSurface;
use topo::{Body, EdgeKey};

fn tol() -> Tol {
    Tol::witness()
}

fn in_band() -> f64 {
    5.0 * tol().eps()
}

/// The three-arc cylinder `m5_pr12_refusals` builds too: the homed
/// `disc_of_arcs` at three arcs, radius 0.5, height 1.
fn cylinder() -> Body<f64> {
    disc_of_arcs(3, 0.5, 1.0, tol())
}

/// A cylinder whose rim is TWO semicircles — the shape every closed-rim
/// suite in the tree builds — the same builder at two arcs.
fn two_arc_cylinder() -> Body<f64> {
    disc_of_arcs(2, 0.5, 1.0, tol())
}

/// The unit's fixture, restated here so the probes read the same
/// body the trio row does. Returns the rim, the cap face, and the
/// rim circle's (axis, radius) as stored.
fn tilted_cap(departure: f64) -> (Body<f64>, EdgeKey, topo::FaceKey, Vec3<f64>, f64) {
    tilt_raised_cap(cylinder(), departure)
}

/// The unit's tilt, on any extruded body whose raised rim is circular.
fn tilt_raised_cap(
    mut body: Body<f64>,
    departure: f64,
) -> (Body<f64>, EdgeKey, topo::FaceKey, Vec3<f64>, f64) {
    let (rim, axis, lever) = body
        .edges()
        .find_map(|(k, e)| {
            let c = body.get_curve_geom(e.curve)?.certified()?;
            match c.carrier() {
                geom::Curve3::Circle(circle) if circle.frame().origin().z > 0.5 => {
                    let (_, axis) = (circle.frame().origin(), circle.frame().axis());
                    Some((k, axis, circle.radius()))
                }
                _ => None,
            }
        })
        .expect("the raised rim of an extruded circle");
    let sides = {
        let e = body.get_edge(rim).expect("the rim resolves");
        [e.he_plus, e.he_minus]
    };
    let cap = sides
        .into_iter()
        .find_map(|he| {
            let h = body.get_half_edge(he)?;
            let f = body.get_loop(h.parent_loop)?.face;
            matches!(body.face_surface(f).ok()?, geom::Surface::Plane { .. }).then_some(f)
        })
        .expect("the cap side of the rim");
    let geom::Surface::Plane {
        frame: carrier_frame,
    } = *body.face_surface(cap).expect("the cap's plane")
    else {
        panic!("the cap side is a plane")
    };
    let (origin, normal, u_ref) = (
        carrier_frame.origin(),
        carrier_frame.axis(),
        carrier_frame.u_ref(),
    );
    let theta = (departure / lever).asin();
    let tilted = geom::Surface::Plane {
        frame: geom::Frame::new(
            origin,
            normal * theta.cos() + u_ref.cross(normal) * theta.sin(),
            u_ref,
        ),
    };
    // Lifts RechartStrandsDescriptions: the tilted cap plane is the unit's tilt.
    body.set_face_surface_unvouched_for_tests(
        cap,
        FaceSurface::New {
            surface: tilted,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .expect("a plane for a planar cap");
    (body, rim, cap, axis, lever)
}

fn verdict(body: &Body<f64>, rim: EdgeKey) -> Result<(), BlendError> {
    run_battery(
        &BlendRequest {
            body,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(vec![rim]),
            size: geom_core::Size::fixture(0.05),
        },
        band(),
    )
    .map(|_| ())
}

/// **The fixture's departure IS the meridian reading.** The cap's new
/// normal parts from the rim circle's stored axis by exactly
/// `departure` at the rim's lever, in the same arithmetic
/// `arms::Meridian::trace` uses for a plane (`|n × k| · lever`), so
/// the trio row's `5ε` lands where the row says it does and not
/// somewhere a nearby number happens to be classified the same way.
#[test]
fn r1_tilted_cap_departure_is_the_meridian_reading() {
    for departure in [1e-3, in_band(), 2.0 * tol().eps(), 0.5 * tol().eps()] {
        let (body, _, cap, axis, lever) = tilted_cap(departure);
        let geom::Surface::Plane { frame, .. } = *body.face_surface(cap).unwrap() else {
            panic!("a plane")
        };
        let normal = frame.axis();
        let read = normal.cross(axis).norm() * lever;
        assert!(
            (read - departure).abs() <= 1e-9 * departure.max(1e-300),
            "departure {departure:e} reads back as {read:e}"
        );
        assert!(
            (normal.norm() - 1.0).abs() < 1e-15,
            "the tilted normal stays unit"
        );
    }
}

/// **What the certified door certifies, measured.** `set_face_surface`
/// runs tier 1 only; the tilted body still passes tier 2 (closed
/// solid) at every departure, and tier 3 — the planar-face residual
/// and the rim's own certification — is the layer that sees the
/// tilt. The row records which tier-3 checks fire at the definite
/// tilt and at the in-band one, so "a real body reached through a
/// public door" is stated with its exact validity.
#[test]
fn r1_tilted_cap_is_tier2_valid_and_tier3_names_the_tilt() {
    for departure in [0.0, in_band(), 1e-3] {
        let (body, _, _, _, _) = tilted_cap(departure);
        assert_eq!(
            topo::validate_closed(&body),
            Ok(()),
            "tier 2 at departure {departure:e}"
        );
        let errs = topo::validate_geometric(&body, tol())
            .expect_err("a re-minted cap surface key is what tier 3 sees, at every departure");
        let names: Vec<String> = errs
            .iter()
            .map(|e| format!("{e:?}").split(' ').next().unwrap().to_string())
            .collect();
        eprintln!("departure {departure:e}: tier 3 names {names:?}");
        // FaceSurface::New mints a fresh key and the three rim arcs'
        // Intersection descriptions still name the old one — so even
        // the ZERO leg is not the untouched extrusion.
        assert!(
            names
                .iter()
                .filter(|n| n.contains("DescriptionNotAdjacent"))
                .count()
                == 3,
            "{names:?}"
        );
        // The tilt itself is what the planar checks see: in band they
        // ESCALATE (PlanarFaceEscalated / PlanarBoundaryEscalated), at
        // the definite tilt they refuse.
        let planar: Vec<&String> = names.iter().filter(|n| n.contains("Planar")).collect();
        assert_eq!(planar.is_empty(), departure == 0.0, "{names:?}");
        if departure > 0.0 {
            let escalated = planar.iter().all(|n| n.contains("Escalated"));
            assert_eq!(escalated, departure < 1e-3, "{names:?}");
        }
    }
}

/// **The battery reaches the coaxiality question before tier 3
/// would refuse the body**, which is the premise the trio row rests
/// on: the departure the fixture writes is read by
/// `sweep::blend::BlendDecision::SupportCoaxiality`, not swallowed by an earlier
/// predicate. Both non-zero legs classify on that predicate; the
/// zero leg builds.
#[test]
fn r1_the_coaxiality_predicate_is_the_first_to_speak_on_the_tilted_cap() {
    // ONE arc of the rim at departure 0: the pair is coaxial, and the
    // refusal that follows is the open chain's termination at the
    // rim's seam vertices — not a build. The trio row's zero leg is
    // satisfied by this refusal.
    let (body, rim, _, _, _) = tilted_cap(0.0);
    let zero = verdict(&body, rim).unwrap_err();
    eprintln!("one arc at departure 0: {zero:?}");
    assert!(matches!(zero, BlendError::UnbuiltEnd(_)), "{zero:?}");
    let (body, rim, _, _, _) = tilted_cap(in_band());
    match verdict(&body, rim) {
        Err(BlendError::Escalated {
            site: BlendSite::Chain,
            decision: sweep::blend::BlendDecision::SupportCoaxiality,
            source,
        }) => {
            assert_eq!(
                source.predicate,
                Some(sweep::blend::BlendDecision::SupportCoaxiality.erased())
            );
            let geom_core::ErrorTextReading::Value(v) =
                source.margin.diagnostic_f64_for_error_text()
            else {
                panic!("an f64 reading")
            };
            assert!(
                (v - in_band()).abs() < 1e-24,
                "the margin is the departure: {v:e}"
            );
        }
        other => panic!("{other:?}"),
    }
    // Just under the zero threshold: Sign::Zero, coaxial, and the
    // same corner refusal as the zero leg.
    let (body, rim, _, _, _) = tilted_cap(0.5 * tol().eps());
    let sub = verdict(&body, rim).unwrap_err();
    assert!(matches!(sub, BlendError::UnbuiltEnd(_)), "{sub:?}");
}

/// **A THREE-arc rim carves where a two-arc rim does.** The whole
/// raised rim of a cylinder authored as three 120° arcs passes the
/// battery and carves through the public door, exactly as the same
/// rim built from two semicircles does: `walk_chains` records each
/// junction WITH the two links it found incident there
/// (`blend::Junction`), so the G1 check reads the two tangents that
/// actually meet at the vertex. A pairing by list position — the
/// closing vertex listed first against links `[0, 1, 2]` — reads one
/// FAR-end tangent per junction and refuses `ChainNotG1` at 120°
/// (margin 0.75 at arm 0.866); a two-arc rim cannot tell the two
/// pairings apart because both links touch both vertices, which is
/// why every other closed-rim suite's fixture is blind to it. The
/// N-arc rims carve at their closed forms in `closed_chain_junctions`.
#[test]
fn r1_a_three_arc_rim_carves_where_a_two_arc_rim_does() {
    // The raised rim, named by its first arc and handed back whole by
    // the rim door.
    let raised_arcs = |body: &Body<f64>| -> Vec<EdgeKey> {
        let seed = body
            .edges()
            .find(|(_, e)| {
                matches!(
                    body.get_curve_geom(e.curve)
                        .and_then(|g| g.certified())
                        .map(|c| c.carrier()),
                    Some(geom::Curve3::Circle(circle @ geom::Circle { .. })) if circle.frame().origin().z > 0.5
                )
            })
            .expect("a raised arc")
            .0;
        topo::query::rim_of(body, seed).unwrap_or_else(|e| panic!("the raised rim, got {e}"))
    };
    let whole = |body: &Body<f64>, arcs: Vec<EdgeKey>| -> Result<(), BlendError> {
        run_battery(
            &BlendRequest {
                body,
                records: &topo::ContactRecords::default(),
                meets: sweep::blend::Meet::edges(arcs),
                size: geom_core::Size::fixture(0.05),
            },
            band(),
        )
        .map(|_| ())
    };
    // Control: a TWO-semicircle cylinder's raised rim, both arcs. It
    // passes the battery and carves through the public door.
    let two = two_arc_cylinder();
    let arcs2 = raised_arcs(&two);
    assert_eq!(arcs2.len(), 2, "the raised rim is two arcs by authoring");
    whole(&two, arcs2.clone()).expect("the two-arc rim resolves");
    assert!(
        sweep::blend::fillet_edges(
            &sweep::test_support::at_rest(&two, tol()),
            &arcs2,
            0.05,
            tol()
        )
        .is_ok(),
        "the two-arc rim carves"
    );
    // The PRISTINE three-arc extrusion, whole rim: three junctions at
    // 120° of arc each, every one of them tangent-continuous between
    // the two arcs that meet there.
    let pristine = cylinder();
    let arcs3 = raised_arcs(&pristine);
    assert_eq!(arcs3.len(), 3, "the raised rim is three arcs by authoring");
    whole(&pristine, arcs3.clone())
        .unwrap_or_else(|e| panic!("the three-arc rim resolves at every junction, got {e:?}"));
    assert!(
        sweep::blend::fillet_edges(
            &sweep::test_support::at_rest(&pristine, tol()),
            &arcs3,
            0.05,
            tol()
        )
        .is_ok(),
        "the three-arc rim carves through the public door"
    );
    // The unit's re-keyed body resolves the same way at departure 0:
    // the coaxiality legs read Zero, and the junction check that runs
    // after them judges the pair that meets at each vertex.
    let (body, _, _, _, _) = tilted_cap(0.0);
    whole(&body, raised_arcs(&body))
        .unwrap_or_else(|e| panic!("the re-keyed three-arc rim resolves, got {e:?}"));
}

/// **The in-band convexity-sign escalation renders the TANGENTIAL
/// sentence, not the chain-flip one.** A 5ε wedge at a 1 m arm
/// escalates the edge's wedge fold, an edge neither at a definite angle
/// nor definitely tangent, and the sentence names both ways out (D4 ¶1
/// addendum). "Split the chain at the convexity flip" belongs to
/// `ConvexitySignFlip` — a chain whose links all resolved definitely and
/// disagree — and is advice about a flip no escalation here decided;
/// this row pins its absence.
#[test]
fn r1_in_band_convexity_sign_renders_the_tangential_sentence() {
    let body = cylinder();
    let e = body.edges().next().unwrap().0;
    let o = Point3::new(0.0, 0.0, 0.0);
    let plane = |normal: Vec3<f64>| geom::Surface::Plane {
        frame: geom::Frame::new(
            o,
            normal,
            Vec3::new(0.0, 0.0, 1.0).cross(normal).normalize(),
        ),
    };
    let x = plane(Vec3::new(1.0, 0.0, 0.0));
    let tilted = plane(Vec3::new(1.0, in_band(), 0.0).normalize());
    let axis = geom::Curve3::line(o, geom_core::UnitVec3::exact_z());
    let side = |surface| geom_brep::SideFace {
        surface,
        sense: geom_brep::FaceSense::ALONG,
    };
    let walk = geom_brep::WedgeWalk::along_edge(side(&x), side(&tilted), &axis, 0.0, 1.0);
    let geom_brep::WedgeVerdict::InBand(escalation) = geom_brep::edge_wedge_over(
        &walk,
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
    ) else {
        panic!("a 5ε wedge escalates");
    };
    let escalated = BlendError::WedgeUnsettled {
        edge: e,
        wedge: sweep::blend::UnsettledWedge::InBand(escalation),
    };
    let text = escalated.render(geom_brep::recourse::Reading::Build);
    assert_eq!(
        escalation.diag().predicate,
        Some(geom_brep::WedgeRead::Wedge.erased()),
        "{escalation:?}"
    );
    assert!(
        text.contains(sweep::blend::FILLET3_WEDGE_RECOURSE),
        "the decided-Zero sibling's sentence: {text}"
    );
    assert!(
        !text.contains(sweep::blend::FILLET3_CONVEXITY_RECOURSE),
        "no flip was decided, so the flip sentence is absent: {text}"
    );
}

/// **Can a BODY reach the in-band convexity arm?** A profile whose
/// vertex turns by an in-band angle is the natural fixture; this row
/// records what the profile validator, the sweep's cosurface verdict
/// and the battery say about it. Which of them answers depends on ε:
/// at a wide enough band the turn decides zero and the vertex is a
/// station of one run wall.
#[test]
fn r1_a_near_collinear_profile_vertex_and_the_convexity_arm() {
    // Two levers. The profile's `profile::Gate::ChordSide` meters the vertex's
    // perpendicular miss from the previous chord (d), the battery's
    // wedge fold meters sin(turn) · the faces' extent arm. Separating them by L and h puts the
    // first definitely off zero and the second in band.
    for (d, l, h) in [(in_band(), 1.0, 1.0), (1e-6, 10.0, 0.05), (1e-6, 10.0, 0.5)] {
        let lp = bulge_loop(
            [
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0 + l, d),
                (1.0 + l, 1.0),
                (0.0, 1.0),
            ]
            .into_iter()
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
        );
        let profile = match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("(d={d:e}, L={l}, h={h}) the profile door refuses: {e}");
                continue;
            }
        };
        let built = match extrude(
            &profile,
            Extrusion::Distance {
                depth: h,
                side: ExtrudeSide::Along,
            },
            tol(),
        ) {
            Ok(b) => b,
            Err(e) => {
                eprintln!(
                    "(d={d:e}, L={l}, h={h}) the extrude door refuses: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                );
                continue;
            }
        };
        // Where the sweep's cosurface verdict DECIDES the turn zero at
        // this ε (the wide band, eps = 1e-6, reads d = 1e-6 as zero),
        // the vertex is a station of one run: the two segments sweep
        // ONE wall and there is no strut edge there for the battery to
        // meet (crate README, "Walls: one per run"). That is the decided
        // verdict, not a silent pick — an in-band reading escalates at
        // the extrude door above — so the row records it and moves on.
        if built.walls[0].iter().any(|w| w.segments.len() == 2) {
            let wall = built.walls[0]
                .iter()
                .find(|w| w.segments.len() == 2)
                .expect("the two-segment run");
            let mut segs = wall.segments.clone();
            segs.sort_unstable();
            assert_eq!(
                segs,
                vec![0, 1],
                "(d={d:e}, L={l}, h={h}) the run is the near-collinear vertex's two segments"
            );
            eprintln!(
                "(d={d:e}, L={l}, h={h}) the turn decides zero at this tolerance: one run \
                 wall over segments 0 and 1, no strut at the vertex"
            );
            continue;
        }
        let body = built.body;
        let edge = body
            .edges()
            .find_map(|(k, e)| {
                let c = body.get_curve_geom(e.curve)?.certified()?;
                match c.carrier() {
                    geom::Curve3::Line(geom::Line { origin, dir }) => ((origin.x - 1.0).abs()
                        < 1e-12
                        && origin.y.abs() < 1e-6
                        && dir.get().z.abs() > 0.5)
                        .then_some(k),
                    _ => None,
                }
            })
            .expect("the vertical edge at the near-collinear vertex");
        let r = verdict(&body, edge);
        eprintln!("(d={d:e}, L={l}, h={h}) battery on the wedge: {r:?}");
        if let Err(e @ (BlendError::Escalated { .. } | BlendError::WedgeUnsettled { .. })) = &r {
            eprintln!(
                "  renders: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            );
        }
    }
}

/// **The trio on a rim whose zero leg BUILDS.** On the two-semicircle
/// cylinder the whole raised rim is a two-link closed chain the
/// battery admits, so the exact leg is a pass rather than a
/// downstream refusal, and the three legs read build / escalate /
/// grow on one body: off the axis by more than the band, the pair has no
/// arm, and the closed rim is a run that grows into a fillet.
#[test]
fn r1_two_arc_tilted_rim_builds_at_zero_escalates_in_band_and_grows_definitely() {
    let arcs_of = |body: &Body<f64>| -> Vec<EdgeKey> {
        body.edges()
            .filter_map(|(k, e)| {
                let c = body.get_curve_geom(e.curve)?.certified()?;
                match c.carrier() {
                    geom::Curve3::Circle(circle @ geom::Circle { .. })
                        if circle.frame().origin().z > 0.5 =>
                    {
                        Some(k)
                    }
                    _ => None,
                }
            })
            .collect()
    };
    let armed = |departure: f64| -> Result<bool, BlendError> {
        let (body, _, _, _, _) = tilt_raised_cap(two_arc_cylinder(), departure);
        let arcs = arcs_of(&body);
        assert_eq!(arcs.len(), 2, "the raised rim is two arcs by authoring");
        run_battery(
            &BlendRequest {
                body: &body,
                records: &topo::ContactRecords::default(),
                meets: sweep::blend::Meet::edges(arcs),
                size: geom_core::Size::fixture(0.05),
            },
            band(),
        )
        .map(|verdict| !verdict.chains.is_empty())
    };
    assert!(armed(0.0).expect("the exactly coaxial rim resolves"));
    let escalated = armed(in_band()).unwrap_err();
    assert!(
        matches!(&escalated, BlendError::Escalated { site: BlendSite::Chain, decision: sweep::blend::BlendDecision::SupportCoaxiality, source }
            if source.predicate == Some(sweep::blend::BlendDecision::SupportCoaxiality.erased())),
        "{escalated:?}"
    );
    assert!(!armed(1e-3).expect("the closed rim off the axis grows"));
    // What it builds is `r1_a_three_arc_rim_off_its_axis_is_filleted`'s.
    let e = escalated.render(geom_brep::recourse::Reading::Build);
    assert!(e.contains(sweep::blend::FILLET3_SPINE_KIND_RECOURSE), "{e}");
}

/// **What a rim off its axis builds**, on a rod of three arcs really cut
/// so: a tilted cap that is not its rim's plane is at rest under no tier.
#[test]
fn r1_a_three_arc_rim_off_its_axis_is_filleted() {
    crate::common::rolling::assert_a_cut_out_of_square_is_filleted(3, 1e-3);
}

/// **A tilted sketch plane through the boolean.** The one public
/// route to a cylinder whose stored axis is NOT the world normal is a
/// tilted `SketchPlane`; a boss extruded from a plane tilted by an
/// in-band angle and unioned onto a flat cap would mint a
/// cylinder–plane rim with an in-band coaxiality departure — if the
/// boolean admits it. This row records which door answers first.
#[test]
fn r1_a_boss_on_an_in_band_tilted_sketch_plane_through_the_union() {
    let base = {
        let lp = bulge_loop(
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .into_iter()
                .map(|(x, y)| (Point2::new(x, y), 0.0))
                .collect(),
        );
        let profile = Profile::new(SketchPlane::xy(), vec![lp])
            .validate(tol())
            .unwrap();
        let base = extrude(
            &profile,
            Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Along,
            },
            tol(),
        )
        .unwrap()
        .body;
        finished("the base", base, tol())
    };
    // The boss: a 0.5-radius cylinder standing on z = 1, its sketch
    // plane turned about x by an angle whose departure at the rim's
    // lever (0.25 m) is in band.
    for (departure, z0) in [
        (0.0, 1.0),
        (0.0, 0.5),
        (in_band(), 1.0),
        (1e-3, 1.0),
        (5e-2, 1.0),
        (5e-2, 0.5),
    ] {
        eprintln!("-- departure {departure:e}, boss sketch plane at z = {z0}");
        let theta = (departure / 0.25).asin();
        let u = Vec3::new(1.0, 0.0, 0.0);
        let v = Vec3::new(0.0, theta.cos(), theta.sin());
        let plane = sketch_from_axes(geom_core::Point3::new(0.0, 0.0, z0), u, v, Tol::witness());
        let boss = finished(
            "the boss",
            extruded(
                plane,
                vec![three_arc(Point2::new(0.0, 0.0), 0.25, 0.0)],
                1.0,
                tol(),
            ),
            tol(),
        );
        let r = topo::boolean::union(&base, &boss, tol());
        match r {
            Ok(out) => {
                eprintln!("the union built; walking its cylinder–plane rims");
                let body = &out.body().expect("a non-empty union").body;
                let mut seen = 0;
                for (k, e) in body.edges() {
                    let Some(c) = body.get_curve_geom(e.curve).and_then(|c| c.certified()) else {
                        continue;
                    };
                    if !matches!(c.carrier(), geom::Curve3::Circle(..)) {
                        continue;
                    }
                    seen += 1;
                    let v = verdict(body, k);
                    eprintln!("rim {k:?}: {v:?}");
                }
                assert!(seen > 0, "the union has a circular rim");
            }
            Err(e) => {
                eprintln!(
                    "departure {departure:e}: the boolean answers first: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                );
            }
        }
    }
}
