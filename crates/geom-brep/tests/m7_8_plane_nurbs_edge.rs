//! **M7-8 — the plane × NURBS edge lane** (`geom_brep::edge_nurbs`).
//!
//! The declare-and-check contract, exercised on the smallest honest
//! fixture of the class: a rational quarter-cylinder wall extruded in
//! `z`, and the PLANE that meets it along the wall's `u = 0` ruling.
//! The wall's own boundary column is the carrier the file would state.
//!
//! Three lane rows, one per acceptance clause: the true carrier
//! certifies with its measured residuals; a carrier displaced off the
//! locus refuses with the measured bound; a plane made TANGENT to the
//! wall along the same ruling refuses with the transversality
//! vocabulary.
//!
//! SU3 adds the same three rows driven through the CERTIFICATION DOOR
//! (`EdgeCurve::certify` with the certified lane) — the call the
//! importer's attach door makes at `f64`, so these pin that the lane's verdicts arrive
//! in `certify`'s own vocabulary rather than as a private dialect.
//!
//! The R1 fix pass adds the WALL-SIDE falsifier — a carrier that stays
//! exactly on the plane and leaves only the wall, so the NURBS side
//! alone can refuse it. The between-samples envelope, which no row
//! here observes, is pinned next door in `r1_pxn_probes.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::fixture::segment;
use crate::shared::fixture::{quarter_cylinder_wall, transverse_plane};
use crate::shared::limb::assert_records;
use crate::shared::tol::band;
use geom::{Curve3, NurbsCurve3};
use geom::{NurbsSurface, Surface};
use geom_brep::keys::SurfaceKey;
use geom_brep::ssi::PointLever;
use geom_brep::{
    CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, PlaneNurbsRefusal, SsiLimb,
    SurfacePair, plane_nurbs_limbs,
};
use geom_core::test_support::fixture_lever;
use geom_core::test_support::upper;
use geom_core::{FileCoincidence, Tol};
use geom_core::{Point3, Vec3};
use slotmap::SlotMap;

/// **The certifying row.** The file's carrier IS the locus, and every
/// limb passes: the plane residual is closed-form zero, the NURBS
/// residual is a certified foot distance, the between-samples bound is
/// the composite sup, and the uniqueness tube reports its margin.
#[test]
fn the_stated_carrier_certifies_against_both_surfaces() {
    let wall = quarter_cylinder_wall();
    let plane = transverse_plane();
    let carrier = segment(Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0));
    let limbs = plane_nurbs_limbs::<f64>(
        &geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
        carrier.knot_values().domain(),
        &plane,
        &wall,
        fixture_lever(1.0),
        band(),
    )
    .expect("the true locus certifies");
    println!(
        "M7-8 quarter-cylinder ruling: on_locus_max = {:e} m, hull_sup = {:e} m, \
         tube = {:?}, tube_transversality = {:e} m over {} boxes, \
         min sin θ = {:e}",
        limbs.on_locus_max,
        limbs.hull_sup,
        limbs.tube,
        limbs.tube_transversality,
        limbs.tube_boxes,
        limbs.min_sin_theta,
    );
    let eps = Tol::witness().get().eps;
    assert!(
        limbs.hull_sup <= eps,
        "the certified sup bound must be within ε: {:e} > {eps:e}",
        limbs.hull_sup
    );
    assert!(
        limbs.min_sin_theta > 0.5,
        "the ruling meets the y = 0 plane at 90°: sin θ = {:e}",
        limbs.min_sin_theta
    );
}

/// **The planted falsifier.** A carrier displaced off the locus is
/// never trusted: it refuses with the limb that caught it and the
/// measured bound in the payload.
#[test]
fn a_displaced_carrier_refuses_with_the_measured_residual() {
    let wall = quarter_cylinder_wall();
    let plane = transverse_plane();
    // Off the ruling along +y: off the plane AND off the wall. The
    // displacement SCALES with the run's ε — a fixed 1e-6 m is not a
    // falsifier at the 1e-6 matrix row, where it sits inside the
    // budget and the honest verdict is acceptance.
    let off = 1e3 * Tol::witness().get().eps;
    let carrier = segment(Point3::new(1.0, off, 0.0), Point3::new(1.0, off, 1.0));
    match plane_nurbs_limbs::<f64>(
        &geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
        carrier.knot_values().domain(),
        &plane,
        &wall,
        fixture_lever(1.0),
        band(),
    ) {
        Err(PlaneNurbsRefusal::Limb { limb, margin }) => {
            let value = upper(margin);
            println!(
                "M7-8 displaced carrier: {} measured {value:e} m",
                limb.name()
            );
            assert!(
                value >= off * 0.5,
                "the refusal must carry the real displacement: {value:e}"
            );
        }
        other => panic!("a carrier {off:e} m off the locus must refuse typed: {other:?}"),
    }
}

/// **The WALL-SIDE falsifier** (R1 MINOR-2). The row above displaces
/// along `+y`, which leaves the plane as well as the wall — so the
/// analytic operand's closed-form residual alone is enough to catch
/// it, and the NURBS-side certification is never load-bearing. This
/// row removes that escape: the carrier is displaced RADIALLY, to
/// `x = 1 + off`, `y = 0`, which lies EXACTLY on the `y = 0` plane
/// (its residual is zero in closed form at every sample) and exactly
/// `off` metres off the cylinder `x² + y² = 1`. Nothing but the
/// foot-point residual against the NURBS wall can refuse it, so a
/// wall-side certification that silently stopped working would turn
/// this row red at the lane rather than only cross-crate.
#[test]
fn an_on_plane_off_wall_carrier_is_refused_by_the_nurbs_side() {
    let wall = quarter_cylinder_wall();
    let plane = transverse_plane();
    // Scales with the run's ε, like its sibling: a fixed displacement
    // is not a falsifier at the coarse matrix row.
    let off = 1e3 * Tol::witness().get().eps;
    let carrier = segment(
        Point3::new(1.0 + off, 0.0, 0.0),
        Point3::new(1.0 + off, 0.0, 1.0),
    );
    // The premise, asserted rather than assumed: the plane side is
    // blind to this displacement, so the refusal below is the wall's.
    for i in 0..=8 {
        let p = carrier.eval(f64::from(i) / 8.0);
        assert_eq!(p.y, 0.0, "the carrier stays exactly on the y = 0 plane");
    }
    match plane_nurbs_limbs::<f64>(
        &geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
        carrier.knot_values().domain(),
        &plane,
        &wall,
        fixture_lever(1.0),
        band(),
    ) {
        // The wall has no image of a carrier past its band: the refusal
        // is the image's, with the wall's distance.
        Err(PlaneNurbsRefusal::WallImage(geom_brep::WallImageStop::OffWall {
            distance, ..
        })) => {
            println!("M7-8 wall-side falsifier: the wall {distance:e} m off (planted {off:e} m)");
            assert!(
                distance >= off * 0.5 && distance <= off * 1.01,
                "the refusal carries the radial displacement the wall alone saw: {distance:e}"
            );
        }
        other => panic!("a carrier {off:e} m off the WALL must refuse typed: {other:?}"),
    }
}

/// **The planted tangential case.** The `x = 1` plane touches the wall
/// along the same ruling with PARALLEL normals — the `Intersection`
/// precondition fails, and the lane says so in the transversality
/// vocabulary rather than accepting silently.
#[test]
fn a_tangential_plane_refuses_with_the_transversality_vocabulary() {
    let wall = quarter_cylinder_wall();
    let tangent = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ),
    };
    let carrier = segment(Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0));
    match plane_nurbs_limbs::<f64>(
        &geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
        carrier.knot_values().domain(),
        &tangent,
        &wall,
        fixture_lever(1.0),
        band(),
    ) {
        Err(PlaneNurbsRefusal::NotTransverse { sample, .. }) => {
            println!("M7-8 tangential plane: refused at interior sample {sample}");
        }
        other => panic!("a tangential plane must refuse the Intersection precondition: {other:?}"),
    }
}

/// **A plane near tangent to a tightly curved wall refuses at the
/// wall's curvature radius.** The quarter cylinder scaled to radius
/// `ρ` = 1 mm, cut along its `u = 0` ruling by a plane turned from the
/// tangent plane there by `sin θ = ε/(2ρ)`: the second line it cuts lies
/// `2ρ·sin θ = ε` away. The per-sample transversality reads
/// `sin θ · min(ρ, E)` = ε/2, inside the band, so the stated ruling
/// refuses `NotTransverse`; levered by the edge's extent of 1 m alone it
/// would read 500ε and clear.
#[test]
fn a_plane_near_tangent_to_a_tight_wall_refuses_at_its_curvature_radius() {
    let rho = 1e-3;
    let eps = band().zero();
    let unit = quarter_cylinder_wall();
    let control = unit
        .control()
        .iter()
        .map(|p| Point3::new(rho * p.x, rho * p.y, p.z))
        .collect();
    let wall = NurbsSurface::new(
        unit.knots_u_f64_interim().clone(),
        unit.knots_v_f64_interim().clone(),
        control,
        unit.weights().to_vec(),
    )
    .unwrap();
    let sin = eps / (2.0 * rho);
    let cos = (1.0 - sin * sin).sqrt();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(rho, 0.0, 0.0),
            Vec3::new(cos, sin, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
    };
    let carrier = segment(Point3::new(rho, 0.0, 0.0), Point3::new(rho, 0.0, 1.0));
    match plane_nurbs_limbs::<f64>(
        &geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
        carrier.knot_values().domain(),
        &plane,
        &wall,
        fixture_lever(1.0),
        band(),
    ) {
        Err(PlaneNurbsRefusal::NotTransverse { verdict, lever, .. }) => {
            assert_eq!(
                lever,
                PointLever::CurvatureRadius,
                "the lever the refusal names"
            );
            let m = verdict.margin().diagnostic_f64_for_error_text().value();
            assert!(
                m.is_some_and(|m| m <= eps),
                "the margin is sin θ times the wall's radius, ε/2, not the extent's: {m:?}"
            );
        }
        other => panic!("a plane ε from tangent to a 1 mm wall must refuse: {other:?}"),
    }
}

/// **A plane near tangent to a flat wall refuses at the edge's
/// extent.** The flat wall `x = 0` over `y, z ∈ [0, 1]`, cut along its
/// `y = 0` side by a plane turned from it by `sin θ = ε/2`: the wall's
/// curvature is zero, so the per-sample transversality reads
/// `sin θ · E` with `E` the edge's extent of 1 m, ε/2, inside the band,
/// and the refusal names the extent.
#[test]
fn a_plane_near_tangent_to_a_flat_wall_refuses_at_the_edges_extent() {
    let eps = band().zero();
    let k = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let wall = NurbsSurface::new(
        k.clone(),
        k,
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 0.0, 1.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 1.0),
        ],
        vec![1.0; 4],
    )
    .unwrap();
    let sin = eps / 2.0;
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new((1.0 - sin * sin).sqrt(), sin, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
    };
    let carrier = segment(Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, 0.0, 1.0));
    match plane_nurbs_limbs::<f64>(
        &geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
        carrier.knot_values().domain(),
        &plane,
        &wall,
        fixture_lever(1.0),
        band(),
    ) {
        Err(PlaneNurbsRefusal::NotTransverse { verdict, lever, .. }) => {
            assert_eq!(lever, PointLever::Extent, "the lever the refusal names");
            let m = verdict.margin().diagnostic_f64_for_error_text().value();
            assert!(
                m.is_some_and(|m| m <= eps && m > 0.0),
                "the margin is sin θ times the extent, ε/2: {m:?}"
            );
        }
        other => panic!("a plane ε/2 from tangent to a flat wall must refuse: {other:?}"),
    }
}

// ---------------------------------------------------------------
// The certification DOOR (M7-8 SU3): the same three rows driven
// through `EdgeCurve::certify` with the certified lane, which is
// what the importer's attach door calls at `f64`. These pin the MAPPING —
// that the lane's verdicts arrive in `certify`'s own vocabulary
// rather than as a private dialect.
// ---------------------------------------------------------------

/// A two-surface arena and the spec that names its pair, for the
/// door rows: the wall is `s2`, the plane `s1`, and the witness is
/// the carrier's midpoint (the witness contract, unchanged here).
fn door_spec(
    plane: Surface<f64>,
    wall: NurbsSurface<f64>,
    carrier: NurbsCurve3<f64>,
) -> (
    impl Fn(SurfaceKey) -> Result<Surface<f64>, geom_brep::SurfaceMiss>,
    EdgeCurveSpec<f64>,
) {
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let s1 = arena.insert(plane);
    let s2 = arena.insert(Surface::Nurbs(std::sync::Arc::new(wall)));
    let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier));
    let witness = carrier.eval(0.5);
    (
        move |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(witness),
            },
            carrier,
            param_start: 0.0,
            param_end: 1.0,
        },
    )
}

/// **The door's certifying row.** The true carrier goes in through
/// the attach door and comes out a certified `EdgeCurve` whose
/// `limb_sup` is the lane's own certified sup — the number the
/// importer records.
#[test]
fn the_door_certifies_the_true_carrier_and_records_the_lane_sup() {
    let carrier = segment(Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0));
    let ends = (carrier.eval(0.0), carrier.eval(1.0));
    let (arena, spec) = door_spec(transverse_plane(), quarter_cylinder_wall(), carrier);
    let lane = plane_nurbs_limbs::<f64>(
        &spec.carrier,
        (spec.param_start, spec.param_end),
        &transverse_plane(),
        &quarter_cylinder_wall(),
        fixture_lever(1.0),
        band(),
    )
    .expect("the lane alone certifies");
    let edge = EdgeCurve::certify(
        spec,
        ends.0,
        ends.1,
        arena,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
    .expect("the stated carrier certifies through the attach door");
    println!(
        "M7-8 door: certified limb_sup {:e} m over {} samples",
        edge.certificate().limb_sup,
        edge.certificate().samples
    );
    assert_records(
        edge.certificate(),
        &[lane.on_locus_max, lane.hull_sup],
        "the plane × NURBS lane",
    );
}

/// **The door's falsifier row.** The displaced carrier's refusal
/// arrives as `CertifyError::PlaneNurbs`, limb 1 still carrying its
/// measured miss — the declare-and-check payload survives the mapping,
/// and the import door reads that miss.
#[test]
fn the_door_refuses_a_displaced_carrier_with_limb_1s_measured_miss() {
    // Scaled with ε, exactly as the lane row above (same reason).
    let off = 1e3 * Tol::witness().get().eps;
    let carrier = segment(Point3::new(1.0, off, 0.0), Point3::new(1.0, off, 1.0));
    let ends = (carrier.eval(0.0), carrier.eval(1.0));
    let (arena, spec) = door_spec(transverse_plane(), quarter_cylinder_wall(), carrier);
    match EdgeCurve::certify(
        spec,
        ends.0,
        ends.1,
        arena,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    ) {
        Err(e @ CertifyError::PlaneNurbs(PlaneNurbsRefusal::Limb { limb, margin })) => {
            let value = upper(margin);
            println!("M7-8 door falsifier: {} measured {value:e} m", limb.name());
            assert_eq!(limb, SsiLimb::OnLocus, "limb 1 measures the miss: {e:?}");
            assert!(value >= off * 0.5, "the measured bound: {value:e}");
            // The import door reads the miss the limb carries: an ε_in
            // past it holds the miss, so the sentence says it lies
            // within, not that it may.
            let eps_in = 2.0 * value;
            let shown = geom_core::Readable(eps_in);
            assert_eq!(
                e.ending(FileCoincidence::new(eps_in)),
                Some(format!(
                    "This miss lies beyond the tolerance and within the file's declared \
                     coincidence distance ε_in = {shown} m, and may be the kernel's own \
                     approximation. Recourse: loosen the tolerance, as a last resort; this \
                     refusal may indicate a kernel bug worth reporting"
                )),
                "{e:?}"
            );
        }
        other => panic!("the door must refuse a displaced carrier typed: {other:?}"),
    }
}

/// **The door's tangential row.** A tangential contact is NOT this
/// lane's to adopt (D2 sends it to `TangentIntersection`), and the
/// door says so in `certify`'s OWN transversality vocabulary —
/// `CertifyError::NotTransverse`, the same variant the analytic
/// `Intersection` arm raises — so the caller reads one refusal, not
/// two dialects. No `TangentIntersection` rung is invented here.
#[test]
fn the_door_refuses_a_tangential_plane_in_the_certify_vocabulary() {
    let tangent = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ),
    };
    let carrier = segment(Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0));
    let ends = (carrier.eval(0.0), carrier.eval(1.0));
    let (arena, spec) = door_spec(tangent, quarter_cylinder_wall(), carrier);
    match EdgeCurve::certify(
        spec,
        ends.0,
        ends.1,
        arena,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    ) {
        Err(e @ CertifyError::NotTransverse { .. }) => {
            let msg = e.to_string();
            println!("M7-8 door tangential: {msg}");
            assert!(
                msg.contains("the faces are not shown to cross"),
                "the tangency vocabulary, verbatim: {msg}"
            );
        }
        other => panic!("a tangential plane must refuse the precondition: {other:?}"),
    }
}

/// **Rest re-derives this class through the lane.** The M7-8
/// certificate exists only through the lane, and the re-certification
/// door takes one, so the edge the attach door certified re-derives.
#[test]
fn the_at_rest_re_derivation_of_this_class_runs_through_the_lane() {
    let carrier = segment(Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0));
    let ends = (carrier.eval(0.0), carrier.eval(1.0));
    let (arena, spec) = door_spec(transverse_plane(), quarter_cylinder_wall(), carrier);
    let edge = EdgeCurve::certify(
        spec,
        ends.0,
        ends.1,
        &arena,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
    .expect("the stated carrier certifies through the attach door");
    let at_rest = edge.recertify(
        ends.0,
        ends.1,
        &arena,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    );
    assert!(
        at_rest.is_ok(),
        "the at-rest pass re-derives the certificate: {at_rest:?}"
    );
}

/// **The rest door reads the limbs an edge holds, for their own question
/// alone.** The edge certified at the door is read at rest once and derives
/// nothing, against its own wall and against the same net at another
/// address. Each part of the question changed by itself derives: the band,
/// a control point of the wall and the plane an ulp off, and the carrier
/// and the interval of an edge that is handed the limbs at the door. An
/// interval inside the one proved derives too, since the crossing is
/// decided at the edge's own extent. Red where the rest door drops what the
/// edge holds, and under a compare that leaves any one part out.
#[test]
fn rest_reads_a_walls_limbs_for_their_own_question_alone() {
    use geom_brep::Certified;
    use geom_brep::locus_certificate::counts;
    let counted = |run: &dyn Fn()| {
        let before = counts::of(Certified::Wall);
        run();
        let after = counts::of(Certified::Wall);
        (after.0 - before.0, after.1 - before.1)
    };
    let ulp = |x: f64| if x == 0.0 { 1e-17 } else { x.next_up() };
    let ruling = |x: f64| segment(Point3::new(x, 0.0, 0.0), Point3::new(x, 0.0, 1.0));
    let reach = || geom_brep::ReachBounds::exact(fixture_lever(1.0));
    let certified = geom_brep::NurbsLane::certified;
    let ends = (Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0));
    let (arena, spec) = door_spec(transverse_plane(), quarter_cylinder_wall(), ruling(1.0));
    let edge = &EdgeCurve::certify(spec, ends.0, ends.1, &arena, reach(), band(), certified())
        .expect("the ruling certifies");

    let at_rest = |plane: Surface<f64>, wall: NurbsSurface<f64>, b: geom_core::Band| {
        let (arena, _) = door_spec(plane, wall, ruling(1.0));
        counted(&|| {
            edge.recertify(ends.0, ends.1, &arena, reach(), b, certified())
                .expect("the ruling certifies at rest");
        })
    };
    let own = counted(&|| {
        edge.recertify(ends.0, ends.1, &arena, reach(), band(), certified())
            .expect("the ruling certifies at rest");
    });
    assert_eq!(own, (1, 0), "its own wall");
    let (plane, wall) = (transverse_plane, quarter_cylinder_wall);
    assert_eq!(at_rest(plane(), wall(), band()), (1, 0), "the same net");
    let other = geom_core::Band::new(band().zero(), 2.0 * band().escalate()).unwrap();
    assert_eq!(at_rest(plane(), wall(), other), (0, 1), "another band");
    let moved = {
        let w = wall();
        let mut control = w.control().to_vec();
        let last = control.len() - 1;
        control[last].y = ulp(control[last].y);
        NurbsSurface::new(
            w.knot_values_u().clone(),
            w.knot_values_v().clone(),
            control,
            w.weights().to_vec(),
        )
        .unwrap()
    };
    assert_eq!(at_rest(plane(), moved, band()), (0, 1), "a wall an ulp off");
    let Surface::Plane { frame } = plane() else {
        unreachable!("the partner is a plane")
    };
    let o = frame.origin();
    let shifted = Surface::Plane {
        frame: geom::Frame::new(Point3::new(o.x, ulp(o.y), o.z), frame.axis(), frame.u_ref()),
    };
    assert_eq!(
        at_rest(shifted, wall(), band()),
        (0, 1),
        "a plane an ulp off"
    );

    let handed = |x: f64, (t0, t1): (f64, f64)| {
        let (arena, mut spec) = door_spec(plane(), wall(), ruling(x));
        (spec.param_start, spec.param_end) = (t0, t1);
        let at = |t: f64| spec.carrier.eval(t);
        spec.description = match spec.description {
            EdgeDescriptionSpec::Intersection { pair, .. } => EdgeDescriptionSpec::Intersection {
                pair,
                selector: geom_brep::CurveSelector::Witness(at(0.5 * (t0 + t1))),
            },
            other => other,
        };
        let ends = (at(t0), at(t1));
        counted(&|| {
            EdgeCurve::attach(
                spec.clone(),
                ends.0,
                ends.1,
                &arena,
                reach(),
                band(),
                None,
                &[geom_brep::Kept::of_edge(edge)],
            )
            .expect("the ruling certifies");
        })
    };
    assert_eq!(handed(1.0, (0.0, 1.0)), (1, 0), "handed at the door");
    assert_eq!(handed(ulp(1.0), (0.0, 1.0)), (0, 1), "a carrier an ulp off");
    assert_eq!(handed(1.0, (0.0, 0.5)), (0, 1), "a piece of the interval");
}

/// **A defect beside the lane's limbs is reported on this class.** A
/// drifted endpoint, a finding the plane × NURBS limbs have nothing to
/// do with, refuses the re-certification as itself.
#[test]
fn a_non_lane_defect_on_this_class_is_reported() {
    let carrier = segment(Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0));
    let ends = (carrier.eval(0.0), carrier.eval(1.0));
    let (arena, spec) = door_spec(transverse_plane(), quarter_cylinder_wall(), carrier);
    let edge = EdgeCurve::certify(
        spec,
        ends.0,
        ends.1,
        &arena,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
    .expect("the stated carrier certifies through the attach door");
    let drifted = Point3::new(1.0, 0.0, -0.25);
    let refused = edge.recertify(
        drifted,
        ends.1,
        &arena,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    );
    assert!(
        matches!(
            refused,
            Err(CertifyError::ResidualExceeded {
                check: geom_brep::CertCheck::EndpointStart,
                ..
            })
        ),
        "the endpoint drift is the start pin's finding: {refused:?}"
    );
}

/// **The domain door's refusal is its own, at both consumers of the
/// one producer, in both of its shapes.** The true locus, on two
/// carrier domains:
///
/// - `[1e6, 1e6 + 3e-10]`, three ulps of its ends wide: narrower than
///   an ulp times a line's chain of 8 spans, whose knots collapse there
///   under `f64` rounding, and too narrow for the feet of a spline's
///   one-span chain to be read at their own parameters, so its image
///   takes knots until they collapse too;
/// - `[−f64::MAX, f64::MAX]`, whose width overflows: no knot vector
///   admits it, and a line's image over it is refused at the door with
///   the interval's fault (`DomainInvalid`, the span check), before the
///   schedule, rather than as a foot that did not converge at a NaN
///   parameter;
/// - `[6e307, 1.7e308]`, of finite width with an end past half the
///   largest finite number: no knot vector admits it either, and a
///   line's image over it is refused with the same fault, from the
///   knots' magnitude rule (`PastHalfMax`).
///
/// The plane × NURBS lane and the pcurve mint both refuse with the
/// door's fault and the carrier's exact domain, never the
/// interpolation's or the projection's refusal.
#[test]
fn a_carrier_domain_the_door_refuses_refuses_as_the_domain_door() {
    use geom_brep::{CarrierDomainFault, CarrierDomainRefusal, FittedLane, PcurveCertifyError};
    use geom_core::spline::KnotVector;
    let wall = quarter_cylinder_wall();
    // (lo, hi, whether the fault is the knot collapse, what it says)
    let rows = [
        (1.0e6, 1.0e6 + 3.0e-10, true, "collapsed"),
        (
            -f64::MAX,
            f64::MAX,
            false,
            "not a finite increasing interval",
        ),
        (
            6.0e307,
            1.7e308,
            false,
            "within half the largest finite number",
        ),
    ];
    for (lo, hi, collapse, says) in rows {
        let fault = |f: &CarrierDomainFault| match f {
            CarrierDomainFault::Merge => collapse,
            CarrierDomainFault::Interval => !collapse,
        };
        let refused = |r: &CarrierDomainRefusal| {
            r.lo.to_bits() == lo.to_bits() && r.hi.to_bits() == hi.to_bits() && fault(&r.fault)
        };
        let line = Curve3::line(
            Point3::new(1.0, 0.0, 0.0),
            geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        );
        let mint_refuses = |name: &str, carrier: &Curve3<f64>| {
            let chart = geom::Surface::Nurbs(std::sync::Arc::new(wall.clone()));
            let mint =
                FittedLane::<f64>::certified().general_image(carrier, (lo, hi), &chart, band());
            let Err(PcurveCertifyError::CarrierDomain(r)) = mint else {
                panic!(
                    "[{lo:e}, {hi:e}] {name}: the mint must refuse as the domain door: {mint:?}"
                );
            };
            assert!(
                refused(&r),
                "[{lo:e}, {hi:e}] {name} mint: domain and fault: {r:?}"
            );
            let text = r.to_string();
            assert!(
                text.contains(says),
                "[{lo:e}, {hi:e}] {name} mint: the door's own condition: {text}"
            );
        };
        let knots = match KnotVector::clamped(vec![lo, lo, hi, hi], 1) {
            Ok(knots) => knots,
            Err(e) => {
                assert!(
                    !collapse
                        && matches!(
                            e,
                            geom_core::spline::SplineError::KnotVectorInvalid {
                                reason: geom_core::spline::KnotVectorIssue::PastHalfMax { .. }
                            }
                        ),
                    "[{lo:e}, {hi:e}] only an end past f64::MAX / 2 refuses the knots: {e:?}"
                );
                mint_refuses("line", &line);
                continue;
            }
        };
        let carrier = NurbsCurve3::new(
            knots,
            vec![Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0)],
            vec![1.0, 1.0],
        )
        .unwrap();

        let lane = plane_nurbs_limbs::<f64>(
            &geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
            carrier.knot_values().domain(),
            &transverse_plane(),
            &wall,
            fixture_lever(1.0),
            band(),
        );
        let Err(PlaneNurbsRefusal::CarrierDomain(r)) = lane else {
            panic!("[{lo:e}, {hi:e}] the lane must refuse as the domain door: {lane:?}");
        };
        assert!(
            refused(&r),
            "[{lo:e}, {hi:e}] lane: domain and fault: {r:?}"
        );
        // The payload states the condition; the door ends it in the
        // carrier's own lever, once.
        let refusal = PlaneNurbsRefusal::CarrierDomain(r);
        let payload = refusal.to_string();
        assert!(
            payload.contains(says) && payload.matches("Recourse:").count() == 0,
            "[{lo:e}, {hi:e}] lane: its own condition, no recourse: {payload}"
        );
        let msg = refusal.render(geom_brep::recourse::Reading::Build);
        assert!(
            msg.contains(says) && msg.matches("Recourse:").count() == 1,
            "[{lo:e}, {hi:e}] lane: its own condition and one recourse: {msg}"
        );
        assert!(
            msg.ends_with(geom_brep::CARRIER_DOMAIN_RECOURSE),
            "[{lo:e}, {hi:e}] lane: the carrier's parameterization is the lever: {msg}"
        );

        // The mint's image of the spline over its own domain, and of a
        // line over the same interval: one domain door for both.
        mint_refuses(
            "spline",
            &Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
        );
        mint_refuses("line", &line);
    }
}
