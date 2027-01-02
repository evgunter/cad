//! **The analytic rung-3 edge certificate** ([`geom_brep::analytic_rung3`]):
//! a spline carrier between two analytic faces states C2's limbs in the
//! edge's own certificate — its distance from EACH operand over the
//! whole span, whatever faces store pcurve rows, and the uniqueness
//! tube — through [`EdgeCurve::certify`] at construction and
//! [`EdgeCurve::recertify`], the call tier 3 makes at rest.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::scalar_map::Included as _;
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_brep::recourse::Reading;
use geom_brep::{
    AnalyticRung3Refusal, CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, Kept,
    NurbsLane, SurfaceKey, SurfacePair, chart_pcurve_over,
};
use geom_core::spline::KnotVector;
use geom_core::{
    Band, DAMAGED_FILE_ENDING, FileCoincidence, Interval, KERNEL_OR_FILE_DEFECT_ENDING, Point3,
    Real, Vec3,
};
use slotmap::SlotMap;

use crate::shared::tol::band;
use geom_core::test_support::{lower, upper};

/// The unit quarter circle in `z = 0`, as `n` rational quadratic
/// sub-arcs joined at double knots `j/n`, each sub-arc's middle control
/// lifted to `z = h`: exactly on the cylinder `ρ = 1`, on the plane
/// `z = 0` at every knot `j/n` (every schedule parameter `k/8` when `n`
/// is a multiple of 8), and about `h/2` off it between.
fn bulged(n: usize, h: f64) -> NurbsCurve3<f64> {
    bulged_at(n, h, 0.0)
}

/// [`bulged`], every control point raised `z` up the cylinder's axis.
fn bulged_at(n: usize, h: f64, z: f64) -> NurbsCurve3<f64> {
    #[allow(clippy::cast_precision_loss)]
    let span = FRAC_PI_2 / n as f64;
    let half = 0.5 * span;
    let mut ctl = Vec::new();
    let mut w = Vec::new();
    let mut knots = vec![0.0, 0.0, 0.0];
    for j in 0..n {
        #[allow(clippy::cast_precision_loss)]
        let a = span * j as f64;
        if j == 0 {
            ctl.push(Point3::new(a.cos(), a.sin(), z));
            w.push(1.0);
        }
        let m = a + half;
        ctl.push(Point3::new(
            m.cos() / half.cos(),
            m.sin() / half.cos(),
            h + z,
        ));
        w.push(half.cos());
        let b = a + span;
        ctl.push(Point3::new(b.cos(), b.sin(), z));
        w.push(1.0);
        if j + 1 < n {
            #[allow(clippy::cast_precision_loss)]
            let k = (j + 1) as f64 / n as f64;
            knots.extend([k, k]);
        }
    }
    knots.extend([1.0, 1.0, 1.0]);
    NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), ctl, w).unwrap()
}

fn plane<T: Real>() -> Surface<T> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

fn cylinder_z<T: Real>() -> Surface<T> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
    }
}

/// `EdgeCurve::certify` of an `Intersection` of `s1`, `s2` over
/// `carrier`, at the scalar of its arguments.
fn certify<T: geom_core::Certifies + geom_core::CertifiedBounds>(
    carrier: &NurbsCurve3<T>,
    s1: Surface<T>,
    s2: Surface<T>,
) -> Result<EdgeCurve<T>, CertifyError> {
    let (d0, d1) = carrier.domain();
    let at = carrier.eval(T::from_f64(0.5 * (d0 + d1)));
    certify_as(carrier, [s1, s2], |[k1, k2]| {
        EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(k1, k2),
            selector: geom_brep::CurveSelector::Witness(at),
        }
    })
}

/// `EdgeCurve::certify` of `carrier` under the description `describe`
/// makes of the keys of `surfaces`.
fn certify_as<T: geom_core::Certifies + geom_core::CertifiedBounds>(
    carrier: &NurbsCurve3<T>,
    surfaces: [Surface<T>; 2],
    describe: impl FnOnce([SurfaceKey; 2]) -> EdgeDescriptionSpec<T>,
) -> Result<EdgeCurve<T>, CertifyError> {
    let c = Curve3::Nurbs(Arc::new(carrier.clone()));
    let (d0, d1) = carrier.domain();
    let (t0, t1) = (T::from_f64(d0), T::from_f64(d1));
    let mut arena: SlotMap<SurfaceKey, Surface<T>> = SlotMap::with_key();
    let keys = surfaces.map(|s| arena.insert(s));
    let spec = EdgeCurveSpec {
        description: describe(keys),
        carrier: geom_brep::StatedCurve::new(c.clone()),
        param_start: t0,
        param_end: t1,
    };
    EdgeCurve::certify(
        spec,
        c.eval(t0),
        c.eval(t1),
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(T::from_f64(1.0))),
        band(),
        NurbsLane::certified(),
    )
}

/// [`bulged`] in its plane, each sub-arc's middle control moved out from
/// the axis by the factor `1 + h`: on the plane `z = 0` throughout, on the
/// cylinder at every knot, and about `h/2` off it between.
fn bulged_outward(n: usize, h: f64) -> NurbsCurve3<f64> {
    // A sub-arc's ends are on the unit circle and its middle control is
    // outside it.
    bulged(n, 0.0).map_points(|p| {
        let middle = p.x.hypot(p.y) > 1.0 + 1e-6;
        let k = if middle { 1.0 + h } else { 1.0 };
        Point3::new(p.x * k, p.y * k, p.z)
    })
}

/// **A spline carrier on two analytic surfaces certifies as their pair
/// ([`EdgeDescriptionSpec::OnPair`]), bounded on each between the
/// samples.** On both surfaces at every sample, a carrier that leaves
/// either of them between two refuses, on the surface it leaves; at `f64`
/// and at `Interval`.
#[test]
fn a_spline_is_on_a_pair_where_it_is_on_both_surfaces_over_the_span() {
    use geom::SurfaceKind::{Cylinder, Plane};
    fn on_pair<T: Real>([k1, k2]: [SurfaceKey; 2]) -> EdgeDescriptionSpec<T> {
        EdgeDescriptionSpec::on_pair(SurfacePair::new(k1, k2))
    }
    let h = 2e-3;
    for (what, carrier, leaves) in [
        ("on both", bulged(16, 0.0), None),
        ("off the plane", bulged(16, h), Some(Plane)),
        ("off the cylinder", bulged_outward(16, h), Some(Cylinder)),
    ] {
        for k in 0..=8 {
            let p = carrier.eval(f64::from(k) / 8.0);
            assert!(
                p.z.abs() < 1e-15 && (p.x.hypot(p.y) - 1.0).abs() < 1e-14,
                "{what}: sample {k} is on both"
            );
        }
        let at_f64 = certify_as(&carrier, [plane(), cylinder_z()], on_pair).map(|_| ());
        let at_iv = certify_as(&lift(&carrier), [plane(), cylinder_z()], on_pair).map(|_| ());
        for (scalar, got) in [("f64", at_f64), ("Interval", at_iv)] {
            let refused = match &got {
                Ok(()) => None,
                Err(CertifyError::Incidence(off)) => off.kinds().map(|(surface, _)| surface),
                Err(e) => panic!("{what} at {scalar}: {e:?}"),
            };
            assert_eq!(refused, leaves, "{what} at {scalar}: {got:?}");
        }
    }
}

/// **A spline lying in a face's plane certifies on that plane's chart
/// alone, no image stated, run either way**: how a fate cut and a merge
/// restate an edge.
#[test]
fn a_spline_certifies_on_a_planes_chart_with_no_stated_image_run_either_way() {
    let forward = bulged(16, 0.0);
    for (what, carrier) in [("run back", forward.reversed()), ("forward", forward)] {
        let on_chart = certify_as(&carrier, [plane(), cylinder_z()], |[k, _]| {
            EdgeDescriptionSpec::chart(k)
        });
        assert!(on_chart.is_ok(), "{what}: {on_chart:?}");
    }
}

/// **The certificate records how far a spline may stand from the surfaces
/// its description names** (`Certificate::limb_sup`): one bulging off the
/// plane, or off the cylinder, within the zero band between the samples has
/// at least its greatest distance recorded, as a pair of the two and as the
/// one chart it leaves.
#[test]
fn a_splines_distance_between_the_samples_is_the_certificates_limb() {
    let h = 0.8 * band().zero();
    let over_the_span = |far: &dyn Fn(Point3<f64>) -> f64, c: &NurbsCurve3<f64>| {
        (0..=512)
            .map(|k| far(c.eval(f64::from(k) / 512.0)).abs())
            .fold(0.0, f64::max)
    };
    let off_plane = |p: Point3<f64>| p.z;
    let off_wall = |p: Point3<f64>| p.x.hypot(p.y) - 1.0;
    let recorded = |c: &NurbsCurve3<f64>, chart: Option<usize>| {
        let certified = certify_as(c, [plane(), cylinder_z()], |keys| match chart {
            Some(k) => EdgeDescriptionSpec::chart(keys[k]),
            None => EdgeDescriptionSpec::on_pair(SurfacePair::new(keys[0], keys[1])),
        });
        certified.unwrap().certificate().limb_sup
    };
    let (up, out) = (bulged(16, h), bulged_outward(16, h));
    for (carrier, leaves, dense) in [
        (&up, 0, over_the_span(&off_plane, &up)),
        (&out, 1, over_the_span(&off_wall, &out)),
    ] {
        assert!(dense > 0.25 * h, "{leaves}: it leaves by {dense:e}");
        for chart in [None, Some(leaves)] {
            let limb = recorded(carrier, chart);
            assert!(
                limb >= dense && limb <= band().zero(),
                "off {leaves}, on {chart:?}: {limb:e} against {dense:e}"
            );
        }
    }
}

/// The import door's words on a measured miss of a fitted carrier that
/// lies within the file's `eps_in`.
fn in_file_words(eps_in: f64) -> String {
    let eps_in = geom_core::Readable(eps_in);
    format!(
        "This miss lies beyond the tolerance and within the file's declared coincidence \
         distance ε_in = {eps_in} m, and may be the kernel's own approximation. Recourse: \
         loosen the tolerance, as a last resort; this refusal may indicate a kernel bug worth \
         reporting"
    )
}

fn lift(c: &NurbsCurve3<f64>) -> NurbsCurve3<Interval> {
    c.included::<geom_core::Interval>()
}

/// **The plane side of a plane × cylinder rung-3 edge is stated by the
/// edge.** The carrier is on the cylinder exactly and on the plane at
/// every schedule sample, and leaves the plane by about `h/2` between
/// them. The planar face stores no pcurve row, so no row's incidence
/// term reads that distance: the edge certificate's limb 2 against the
/// plane does. A uniform part break lands on the bulge's peak at `1/32`,
/// where the carrier's certified distance from the plane is past the
/// band, so it refuses on that measured miss, at `f64` and at
/// `Interval`, which the import door reads. The same carrier without its
/// bulge certifies.
#[test]
fn a_carrier_off_the_plane_between_samples_refuses_on_the_plane_limb() {
    let h = 2e-3;
    let carrier = bulged(16, h);
    for k in 0..=8 {
        let t = f64::from(k) / 8.0;
        assert!(
            carrier.eval(t).z.abs() < 1e-15,
            "sample {k} is on the plane"
        );
    }
    let off = carrier.eval(1.0 / 32.0).z;
    assert!(off > 5e-4, "the bulge is real between samples: {off:e}");
    // A lower bound on the distance at a break: at most the peak's, and
    // close to it, since a break lands on the peak.
    let plane_limb = |e: &CertifyError| {
        matches!(
            e,
            CertifyError::AnalyticRung3(AnalyticRung3Refusal::Limb {
                operand: geom::SurfaceKind::Plane,
                margin,
                ..
            }) if lower(*margin) <= off && lower(*margin) >= 0.99 * off
        )
    };
    let at_f64 = certify(&carrier, plane(), cylinder_z()).map(|_| ());
    assert!(at_f64.as_ref().is_err_and(plane_limb), "f64: {at_f64:?}");
    let at_iv = certify(&lift(&carrier), plane(), cylinder_z()).map(|_| ());
    assert!(at_iv.as_ref().is_err_and(plane_limb), "Interval: {at_iv:?}");
    // The limb refuses on the miss itself, measured: at rest a stored
    // edge off its face is a contradiction, and the import door names
    // the fit's approximation where ε_in holds the miss and the
    // contradiction where it does not.
    for refused in [&at_f64, &at_iv] {
        let Err(e @ CertifyError::AnalyticRung3(AnalyticRung3Refusal::Limb { margin, .. })) =
            refused
        else {
            panic!("the plane limb refused above: {refused:?}")
        };
        let value = lower(*margin);
        assert_eq!(
            e.ending(Reading::AtRest).as_deref(),
            Some(KERNEL_OR_FILE_DEFECT_ENDING),
            "{e:?}"
        );
        assert_eq!(
            e.ending(FileCoincidence::new(2.0 * value)),
            Some(in_file_words(2.0 * value)),
            "{e:?}"
        );
        assert_eq!(
            e.ending(FileCoincidence::new(0.5 * value)).as_deref(),
            Some(DAMAGED_FILE_ENDING),
            "{e:?}"
        );
    }
    let direct =
        geom_brep::analytic_rung3(&carrier, carrier.domain(), &plane(), &cylinder_z(), band());
    assert!(
        matches!(
            direct,
            Err(AnalyticRung3Refusal::Limb {
                operand: geom::SurfaceKind::Plane,
                ..
            })
        ),
        "{direct:?}"
    );
    // The cylinder's own row is clean: the carrier is on the cylinder.
    let row = chart_pcurve_over(
        &Curve3::Nurbs(Arc::new(carrier.clone())),
        0.0,
        1.0,
        &cylinder_z(),
        band(),
    );
    assert!(row.is_ok(), "{row:?}");
    // Without the bulge the edge certifies at both scalars.
    let flat = bulged(16, 0.0);
    certify(&flat, plane(), cylinder_z()).expect("f64: the flat quarter certifies");
    certify(&lift(&flat), plane(), cylinder_z()).expect("Interval: the flat quarter certifies");
}

/// **A schedule defect refuses as itself.** A rung-3 edge with a
/// backward interval, then an endpoint off the carrier, refuses on the
/// defect: the door holds the lane, so nothing stands before the
/// schedule's own checks.
#[test]
fn a_schedule_defect_refuses_as_itself() {
    let c = Curve3::Nurbs(Arc::new(bulged(16, 0.0)));
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let (k1, k2) = (arena.insert(plane()), arena.insert(cylinder_z()));
    let spec = |t0: f64, t1: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(k1, k2),
            selector: geom_brep::CurveSelector::Witness(c.eval(0.5)),
        },
        carrier: geom_brep::StatedCurve::new(c.clone()),
        param_start: t0,
        param_end: t1,
    };
    let off = Vec3::new(0.0, 0.0, 0.25);
    for (defect, spec, start, end) in [
        ("backward", spec(1.0, 0.0), c.eval(1.0), c.eval(0.0)),
        (
            "endpoint off",
            spec(0.0, 1.0),
            c.eval(0.0) + off,
            c.eval(1.0),
        ),
    ] {
        let surfaces = |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale);
        let refused = EdgeCurve::certify(
            spec,
            start,
            end,
            surfaces,
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .map(|_| ());
        let on_the_defect = match defect {
            "backward" => matches!(
                refused,
                Err(CertifyError::StatedInterval {
                    refused: geom_brep::StatedSpan::Forward(_),
                })
            ),
            _ => matches!(refused, Err(CertifyError::ResidualExceeded { .. })),
        };
        assert!(on_the_defect, "{defect}: {refused:?}");
    }
}

/// **Rest re-derives the door's certificate.** The edge the door
/// certifies re-certifies through the same lane to the same record.
#[test]
fn rest_re_derives_an_analytic_rung3_edges_certificate() {
    let carrier = bulged(16, 0.0);
    let c = Curve3::Nurbs(Arc::new(carrier.clone()));
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let (k1, k2) = (arena.insert(plane()), arena.insert(cylinder_z()));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(k1, k2),
            selector: geom_brep::CurveSelector::Witness(c.eval(0.5)),
        },
        carrier: geom_brep::StatedCurve::new(c.clone()),
        param_start: 0.0,
        param_end: 1.0,
    };
    let (start, end) = (c.eval(0.0), c.eval(1.0));
    let surfaces = |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale);
    let certified = EdgeCurve::certify(
        spec,
        start,
        end,
        surfaces,
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        NurbsLane::certified(),
    )
    .expect("the lane certifies the flat quarter");
    let at_rest = certified
        .recertify(
            start,
            end,
            surfaces,
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .expect("rest re-derives the certificate");
    assert_eq!(
        format!("{at_rest:?}"),
        format!("{:?}", certified.certificate()),
        "the record rest derives is the door's"
    );
}

/// One branch of the Steinmetz pair `x² + z² = 1`, `y² + z² = 1`: the
/// ellipse `(cos θ, cos θ, sin θ)` in the plane `x = y`, over
/// `[π/2 − a, π/2 + b]`, as the affine image of a rational quadratic
/// unit-circle arc. It passes through `(0, 0, 1)`, where the other
/// branch crosses it and the two cylinders share their normal.
fn steinmetz_arc(a: f64, b: f64) -> NurbsCurve3<f64> {
    let (lo, hi) = (FRAC_PI_2 - a, FRAC_PI_2 + b);
    let (m, half) = (0.5 * (lo + hi), 0.5 * (hi - lo));
    let map = |c: f64, s: f64| Point3::new(c, c, s);
    NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        vec![
            map(lo.cos(), lo.sin()),
            map(m.cos() / half.cos(), m.sin() / half.cos()),
            map(hi.cos(), hi.sin()),
        ],
        vec![1.0, half.cos(), 1.0],
    )
    .unwrap()
}

fn cylinder_about(axis: Vec3<f64>, u_ref: Vec3<f64>) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), axis, u_ref),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// **The uniqueness tube is the edge's, at construction and at rest.**
/// A carrier along one Steinmetz branch through the point where the
/// other branch crosses it: on both cylinders exactly, transverse at
/// every schedule sample, and two arcs of the pair's crossing inside
/// any tube around it. The door refuses on the tube: the box at the
/// crossing holds zero in its enclosure, so the tube escalates, or a rung
/// that is a graph is not one arc.
#[test]
fn a_carrier_through_a_crossing_of_two_branches_refuses_on_the_tube() {
    let carrier = steinmetz_arc(0.4, 0.3);
    let (s1, s2) = (
        cylinder_about(Vec3::unit_y(), Vec3::unit_x()),
        cylinder_about(Vec3::unit_x(), Vec3::unit_y()),
    );
    for k in 0..=64 {
        let p = carrier.eval(f64::from(k) / 64.0);
        let on = |r: f64| (r - 1.0).abs() < 1e-14;
        assert!(on(p.x.hypot(p.z)) && on(p.y.hypot(p.z)), "on both: {p:?}");
    }
    let tube = |e: &CertifyError| match e {
        CertifyError::AnalyticRung3(r) => {
            r.tube_straddled() || matches!(r, AnalyticRung3Refusal::TubeNotOneArc { .. })
        }
        _ => false,
    };
    let at_construction = certify(&carrier, s1, s2).map(|_| ());
    assert!(
        at_construction.as_ref().is_err_and(tube),
        "{at_construction:?}"
    );
}

/// **The refusal speaks of the analytic pair.** Its words name the
/// tube's verdict on the two surfaces, not another lane's pair.
#[test]
fn the_analytic_refusal_names_its_own_pair() {
    let carrier = steinmetz_arc(0.4, 0.3);
    let err = geom_brep::analytic_rung3(
        &carrier,
        carrier.domain(),
        &cylinder_about(Vec3::unit_y(), Vec3::unit_x()),
        &cylinder_about(Vec3::unit_x(), Vec3::unit_y()),
        band(),
    )
    .expect_err("two branches in the tube");
    let words = CertifyError::AnalyticRung3(err).to_string();
    assert!(
        words.contains("analytic") && !words.contains("NURBS") && !words.contains("plane"),
        "{words}"
    );
    let _: Band = band();
}

/// `EdgeCurve::certify` of an `Intersection` of `s1`, `s2` over
/// `carrier` restricted to `[t0, t1]`.
fn certify_over(
    carrier: &NurbsCurve3<f64>,
    (t0, t1): (f64, f64),
    s1: Surface<f64>,
    s2: Surface<f64>,
) -> Result<(), CertifyError> {
    let c = Curve3::Nurbs(Arc::new(carrier.clone()));
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let (k1, k2) = (arena.insert(s1), arena.insert(s2));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(k1, k2),
            selector: geom_brep::CurveSelector::Witness(c.eval(0.5 * (t0 + t1))),
        },
        carrier: geom_brep::StatedCurve::new(c.clone()),
        param_start: t0,
        param_end: t1,
    };
    EdgeCurve::certify(
        spec,
        c.eval(t0),
        c.eval(t1),
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        NurbsLane::certified(),
    )
    .map(|_| ())
}

/// **The edge's limbs read the edge's own interval.** A carrier flat on
/// the plane over `[0, ½]` and bulged off it over `(½, 1]`: the edge
/// over `[0, ½]` certifies (the net past its end is not the edge's — a
/// split edge keeps its parent's carrier), and the edge over `[½, 1]`
/// refuses on the plane limb's measured miss. (Ported from PR 4304's
/// confirming review.)
#[test]
fn an_edges_limbs_read_only_its_own_interval_of_the_carrier() {
    let bumped = bulged(16, 2e-3);
    let flat = bulged(16, 0.0);
    // Sub-arcs 0..8 (controls 0..=16) from the flat quarter, the rest
    // from the bulged one: they share the knot vector and weights.
    let ctl: Vec<_> = flat.control()[..17]
        .iter()
        .chain(&bumped.control()[17..])
        .copied()
        .collect();
    let carrier = NurbsCurve3::new(
        flat.knots_f64_interim().clone(),
        ctl,
        flat.weights().to_vec(),
    )
    .unwrap();
    for k in 0..=64 {
        let t = 0.5 * f64::from(k) / 64.0;
        assert!(carrier.eval(t).z.abs() < 1e-15, "flat on [0, ½] at {t}");
    }
    let off = carrier.eval(0.5 + 1.0 / 32.0).z;
    assert!(off > 5e-4, "bulged past ½: {off:e}");
    certify_over(&carrier, (0.0, 0.5), plane(), cylinder_z())
        .expect("the edge's own interval is on both surfaces");
    let past = certify_over(&carrier, (0.5, 1.0), plane(), cylinder_z());
    assert!(
        matches!(
            past,
            Err(CertifyError::AnalyticRung3(AnalyticRung3Refusal::Limb {
                operand: geom::SurfaceKind::Plane,
                margin,
            })) if upper(margin) <= off && upper(margin) >= 0.99 * off
        ),
        "{past:?}"
    );
}

/// **A rational carrier's tube reads its whole net.** The Steinmetz arc
/// is rational with unequal weights, and no piece of it has `f64`
/// weights at an enclosure scalar, so the tube reads the whole carrier
/// (`edge_nurbs`'s `edge_piece`): an edge over a stretch clear of the
/// crossing still reads it, and escalates on the crossing's straddle —
/// sound, conservative, and filed
/// (`work/pcert/the-tube-reads-a-rational-carriers-whole-net.md`).
#[test]
fn a_rational_carriers_tube_reads_its_whole_net() {
    let carrier = steinmetz_arc(0.4, 0.3);
    let (s1, s2) = (
        cylinder_about(Vec3::unit_y(), Vec3::unit_x()),
        cylinder_about(Vec3::unit_x(), Vec3::unit_y()),
    );
    for stretch in [(0.0, 1.0), (0.0, 0.3), (0.7, 1.0)] {
        let got = certify_over(&carrier, stretch, s1.clone(), s2.clone());
        assert!(
            matches!(&got, Err(CertifyError::AnalyticRung3(r)) if r.tube_straddled()),
            "{stretch:?}: {got:?}"
        );
    }
}

/// The `x` axis as one degree-6 span, `x = t`, `y = 0`, its `z`
/// controls zero at the ends and alternating `∓a` between, so that
/// `z(t) = a·((1 − 2t)⁶ − (1 − t)⁶ − t⁶)`, whose largest magnitude is
/// `0.27204…·a`: a net much wider than its curve.
fn oscillating(a: f64) -> NurbsCurve3<f64> {
    let ctl: Vec<_> = (0..=6)
        .map(|i| {
            let z = match i {
                0 | 6 => 0.0,
                i if i % 2 == 0 => a,
                _ => -a,
            };
            Point3::new(f64::from(i) / 6.0, 0.0, z)
        })
        .collect();
    let knots = [[0.0; 7], [1.0; 7]].concat();
    NurbsCurve3::new(KnotVector::clamped(knots, 6).unwrap(), ctl, vec![1.0; 7]).unwrap()
}

/// **Limb 2 halves the parts it cannot clear.** The oscillating span's
/// fixed parts bound its distance from `z = 0` about 1.3 % above its
/// peak, so a peak 0.3 % inside the band is past the band on those
/// parts, and the edge certifies only on the halved ones. A peak twenty
/// times the band's zero refuses on the plane, on a break's measured
/// distance.
#[test]
fn limb_two_halves_the_parts_whose_bound_does_not_clear() {
    let zero = band().zero();
    let side = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_z()),
    };
    let peak = |c: &NurbsCurve3<f64>| {
        (0..=100_000)
            .map(|k| c.eval(f64::from(k) / 1e5).z.abs())
            .fold(0.0, f64::max)
    };
    let inside = oscillating(3.665 * zero);
    assert!(peak(&inside) < 0.998 * zero, "{:e}", peak(&inside));
    let got = geom_brep::analytic_rung3(&inside, inside.domain(), &plane(), &side, band());
    assert!(got.is_ok(), "f64: {got:?}");
    let lifted = lift(&inside);
    let (d0, d1) = lifted.domain();
    let got = geom_brep::analytic_rung3(
        &lifted,
        (Interval::from_f64(d0), Interval::from_f64(d1)),
        &plane(),
        &side.fixture_at(geom_core::lift::Embed),
        band(),
    );
    assert!(got.is_ok(), "Interval: {got:?}");
    let past = oscillating(20.0 / 0.272_044 * zero);
    let got = geom_brep::analytic_rung3(&past, past.domain(), &plane(), &side, band());
    assert!(
        matches!(
            got,
            Err(AnalyticRung3Refusal::Limb {
                operand: geom::SurfaceKind::Plane,
                margin,
            }) if upper(margin) > 10.0 * zero && upper(margin) <= 20.0 * zero
        ),
        "{got:?}"
    );
}

/// The `x` axis as one degree-9 span, `x = t`, `y = 0`, with
/// `z(t) = a·∏ⱼ (t − j/8)` over `j = 0..=8`: zero at every uniform part
/// break `j/8`, and off the plane between them, its peak in `(0, 1/8)`.
fn waved_between_the_breaks(a: f64) -> NurbsCurve3<f64> {
    // Power coefficients of the product, then its Bernstein ones,
    // `bᵢ = Σ_{k ≤ i} C(i, k)/C(9, k)·cₖ`.
    let mut c = vec![a];
    for j in 0..=8 {
        let root = f64::from(j) / 8.0;
        let mut next = vec![0.0; c.len() + 1];
        for (k, ck) in c.iter().enumerate() {
            next[k + 1] += ck;
            next[k] -= root * ck;
        }
        c = next;
    }
    let choose =
        |n: u32, k: u32| geom_core::spline::pieces::binomial_rounded(n as usize, k as usize);
    let ctl: Vec<_> = (0..=9u32)
        .map(|i| {
            let z = (0..=i)
                .map(|k| choose(i, k) / choose(9, k) * c[k as usize])
                .sum();
            Point3::new(f64::from(i) / 9.0, 0.0, z)
        })
        .collect();
    let knots = [[0.0; 10], [1.0; 10]].concat();
    NurbsCurve3::new(KnotVector::clamped(knots, 9).unwrap(), ctl, vec![1.0; 10]).unwrap()
}

/// **Limb 2 halves, then stops on a break's measured miss.** The carrier
/// is on the plane at every uniform part break and well past the band's
/// escalation between them, so the first hull neither clears nor names
/// a miss. The halved parts' breaks `(2j + 1)/16` are past it, so the
/// limb refuses on the plane there, on `HullValue`, at `f64` and at
/// `Interval`.
#[test]
fn limb_two_halves_then_stops_on_a_breaks_miss() {
    let band = band();
    let side = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_z()),
    };
    // `∏ⱼ |1/16 − j/8|`, the product at the first halved break.
    let at_a_sixteenth = (1..=8).fold(1.0 / 16.0, |m, j| m * f64::from(2 * j - 1) / 16.0);
    let carrier = waved_between_the_breaks(50.0 * band.zero() / at_a_sixteenth);
    let z = |t: f64| carrier.eval(t).z.abs();
    for j in 0..=8 {
        let t = f64::from(j) / 8.0;
        assert!(
            z(t) < 1e-3 * band.zero(),
            "on the plane at the break {t}: {:e}",
            z(t)
        );
    }
    let halved = (0..8)
        .map(|j| z(f64::from(2 * j + 1) / 16.0))
        .fold(0.0, f64::max);
    let peak = (0..=100_000)
        .map(|k| z(f64::from(k) / 1e5))
        .fold(0.0, f64::max);
    assert!(
        halved > 2.0 * band.escalate(),
        "past the band at a halved break: {halved:e}"
    );
    let refused = |got: &Result<geom_brep::CarrierOff, AnalyticRung3Refusal>| {
        matches!(
            got,
            Err(AnalyticRung3Refusal::Limb {
                operand: geom::SurfaceKind::Plane,
                margin,
            }) if lower(*margin) > band.escalate() && lower(*margin) <= peak
        )
    };
    let got = geom_brep::analytic_rung3(&carrier, carrier.domain(), &plane(), &side, band);
    assert!(refused(&got), "f64: {got:?}");
    let lifted = lift(&carrier);
    let (d0, d1) = lifted.domain();
    let got = geom_brep::analytic_rung3(
        &lifted,
        (Interval::from_f64(d0), Interval::from_f64(d1)),
        &plane(),
        &side.fixture_at(geom_core::lift::Embed),
        band,
    );
    assert!(refused(&got), "Interval: {got:?}");
}

/// **A cone's section retires the tube, and a torus operand certifies
/// on it.** The unit circle in `z = 0` lies on the plane exactly, on the
/// torus `R = 5/4, r = 1/4` as its inner equator, and on the cone with
/// apex `(0, 0, −1)` and half-angle `π/4`; its limbs hold against both
/// operands of each pair. The tube's ℝ³ enclosure has no cone arm, but
/// the plane×cone section states its crossing angle's floor
/// (`sin θ = 1/√2` on this circle) and the tube's clearance, so the edge
/// certifies with no tube. Against the torus the tube certifies over
/// boxes as wide as the carrier's eight spans: a torus gradient enclosed
/// as the componentwise difference of its two `O(1)` terms straddles
/// there (`TubeStraddles`).
#[test]
fn a_cones_section_retires_the_tube_and_a_torus_operand_certifies() {
    let carrier = bulged(8, 0.0);
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(1.25, 0.25, geom_core::Tol::witness()),
    };
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::new(0.0, 0.0, -1.0), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    ));
    let got = certify(&carrier, plane(), cone).map(|_| ());
    assert_eq!(got, Ok(()), "the plane×cone section retires the tube");
    let got = certify(&carrier, plane(), torus).map(|_| ());
    assert_eq!(got, Ok(()), "torus");
}

/// **A dense export-shaped spline certifies where the tube has an
/// enclosure.** The STEP writer's stand-in for a spiric is a cubic
/// interpolant through 513 points of the section, 510 spans, which the
/// tube reads as a chain of 510 boxes at a ladder whose widest rung is
/// an eighth of the control net's diameter. The same construction on a
/// plane × cylinder section at the vessel's scale (radius `9/128` m,
/// the arc `θ ∈ [−0.89, 0.89]`) certifies, limbs and tube: neither the
/// chain's length nor the ladder's scale refuses such a carrier.
#[test]
fn a_dense_interpolant_of_a_section_certifies_its_tube() {
    let r = 9.0 / 128.0;
    let n = Vec3::new(0.0, 0.6, 0.8);
    let oblique = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), n, Vec3::unit_x()),
    };
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let nodes = 512;
    #[allow(clippy::cast_precision_loss)]
    let params: Vec<f64> = (0..=nodes).map(|i| i as f64 / nodes as f64).collect();
    let points: Vec<Point3<f64>> = params
        .iter()
        .map(|f| {
            let a = -0.89 + 1.78 * f;
            let (x, y) = (r * a.cos(), r * a.sin());
            Point3::new(x, y, -n.y * y / n.z)
        })
        .collect();
    let spline = NurbsCurve3::interpolate_with_params(&points, 3, &params).unwrap();
    assert_eq!(spline.control().len(), nodes + 1, "the export's net size");
    let got = certify(&spline, oblique, wall).map(|_| ());
    assert_eq!(got, Ok(()));
}

/// [`certify`] through [`EdgeCurve::attach`] with `kept`, on
/// `f64`, the plane and the cylinder.
fn certify_kept(
    carrier: &NurbsCurve3<f64>,
    kept: &[Kept<f64>],
) -> Result<EdgeCurve<f64>, CertifyError> {
    let c = Curve3::Nurbs(Arc::new(carrier.clone()));
    let (t0, t1) = carrier.domain();
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let (k1, k2) = (arena.insert(cylinder_z()), arena.insert(plane()));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(k1, k2),
            selector: geom_brep::CurveSelector::Witness(c.eval(0.5 * (t0 + t1))),
        },
        carrier: geom_brep::StatedCurve::new(c.clone()),
        param_start: t0,
        param_end: t1,
    };
    EdgeCurve::attach(
        spec,
        c.eval(t0),
        c.eval(t1),
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        None,
        kept,
    )
}

/// **A kept locus certificate is read only by its own support**: the
/// flat quarter's certificate, handed to a door certifying the same
/// quarter as another allocation of the same net, reads (the edge
/// certifies); handed to a door certifying the quarter bulged off the
/// plane between its samples, it is not read, and the bulge refuses on
/// limb 2 as it does with nothing kept. Red under a door that takes the
/// kept certificate on its word, which would admit the bulge, and under
/// one that drops what it was handed, which derives where it reads.
#[test]
fn a_kept_locus_is_read_by_its_own_support_and_not_by_a_moved_carrier() {
    use geom_brep::Certified;
    use geom_brep::locus_certificate::counts;
    let flat = certify(&bulged(8, 0.0), cylinder_z(), plane()).expect("the flat quarter");
    let locus = flat.certificate();
    locus.locus().expect("an intersection's locus");
    let before = counts::of(Certified::Locus);
    certify_kept(&bulged(8, 0.0), &[Kept::Edge(locus.clone())])
        .expect("the same net, another allocation, reads");
    let after = counts::of(Certified::Locus);
    assert_eq!(
        (after.0 - before.0, after.1 - before.1),
        (1, 0),
        "the same net reads the kept locus once and derives none"
    );
    let moved = certify_kept(&bulged(8, 1e-3), &[Kept::Edge(locus.clone())]);
    assert!(
        matches!(moved, Err(CertifyError::AnalyticRung3(_))),
        "the bulged quarter with the flat one's locus: {moved:?}"
    );
    assert_eq!(
        format!("{moved:?}"),
        format!("{:?}", certify_kept(&bulged(8, 1e-3), &[])),
        "the kept certificate changes nothing about a moved carrier's refusal"
    );
}

/// **The rest door reads an edge's locus at the band and surfaces it was
/// derived at, and derives it at any other**: re-certifying the flat
/// quarter at its own band reads (one read, no derivation); at another
/// band, and against the cylinder an ulp wider, each derives once. Red
/// under a support compare that leaves the band or a surface out, which
/// the agreement pin cannot see (the limbs return no number to compare).
#[test]
fn rest_reads_a_locus_only_at_its_own_band_and_surfaces() {
    use geom_brep::Certified;
    use geom_brep::locus_certificate::counts;
    let carrier = bulged(8, 0.0);
    let edge = certify(&carrier, cylinder_z(), plane()).expect("the flat quarter");
    let at = |s1: Surface<f64>, b: Band| {
        let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
        let _ = (arena.insert(s1), arena.insert(plane()));
        let (t0, t1) = carrier.domain();
        let c = Curve3::Nurbs(Arc::new(carrier.clone()));
        let before = counts::of(Certified::Locus);
        edge.recertify(
            c.eval(t0),
            c.eval(t1),
            |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            b,
            NurbsLane::certified(),
        )
        .expect("the flat quarter certifies");
        let after = counts::of(Certified::Locus);
        (after.0 - before.0, after.1 - before.1)
    };
    assert_eq!(
        at(cylinder_z(), band()),
        (1, 0),
        "its own band and surfaces read"
    );
    let other = Band::new(band().zero(), 2.0 * band().escalate()).unwrap();
    assert_eq!(at(cylinder_z(), other), (0, 1), "another band derives");
    let wider = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(
            f64::from_bits(1.0_f64.to_bits() + 1),
            geom_core::Tol::witness(),
        ),
    };
    assert_eq!(at(wider, band()), (0, 1), "a surface an ulp off derives");
}

/// **A mapped edge's locus is not read where the map moved it**: the
/// flat quarter, carried a quarter metre up its cylinder
/// ([`EdgeCurve::carried`]), keeps its certificate and the locus inside
/// it, whose support is the unmoved quarter's. Re-certified against the
/// moved plane, check 6 derives the moved quarter's locus (no read); the
/// unmoved edge at its own surfaces reads its own (the control). Red
/// under a check 6 that reads a kept locus without its support compare.
#[test]
fn a_mapped_edges_locus_is_derived_again_where_the_map_moved_it() {
    use geom_brep::Certified;
    use geom_brep::locus_certificate::counts;
    let carrier = bulged(8, 0.0);
    let edge = certify(&carrier, cylinder_z(), plane()).expect("the flat quarter");
    let up = 0.25;
    let moved_net = bulged_at(8, 0.0, up);
    let moved_carrier = Curve3::Nurbs(Arc::new(moved_net.clone()));
    let (d0, d1) = moved_net.domain();
    let moved = edge.carried(
        geom_brep::StatedCurve::new(moved_carrier.clone()),
        geom_brep::EdgeDescription::Intersection {
            pair: edge.description().pair().expect("an intersection's pair"),
            selector: geom_brep::CurveSelector::Witness(moved_carrier.eval(0.5 * (d0 + d1))),
        },
        edge.authority(),
    );
    assert!(
        moved.certificate().locus().is_some(),
        "the map carries the certificate's locus"
    );
    let raised = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, up), Vec3::unit_z(), Vec3::unit_x()),
    };
    let rest = |curve: &EdgeCurve<f64>, net: &NurbsCurve3<f64>, flat: Surface<f64>| {
        let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
        let _ = (arena.insert(cylinder_z()), arena.insert(flat));
        let (t0, t1) = net.domain();
        let c = Curve3::Nurbs(Arc::new(net.clone()));
        let before = counts::of(Certified::Locus);
        curve
            .recertify(
                c.eval(t0),
                c.eval(t1),
                |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
                geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified(),
            )
            .expect("the quarter certifies at rest");
        let after = counts::of(Certified::Locus);
        (after.0 - before.0, after.1 - before.1)
    };
    assert_eq!(
        rest(&edge, &carrier, plane()),
        (1, 0),
        "the control: its own support reads"
    );
    assert_eq!(
        rest(&moved, &moved_net, raised),
        (0, 1),
        "the moved quarter derives its locus; the carried one is not read"
    );
}

/// **A read records what a derivation records**: under a decision frame,
/// certifying the flat quarter with its own locus kept (a read, its
/// record replayed) leaves exactly the verdicts and escalations that
/// certifying it with nothing kept (a derivation) leaves, and the frame
/// is not empty, so the comparison has decisions to compare. Red under a
/// read that records nothing, which breaks the subdivision driver's
/// lane parity (`a_sweeps_finish_is_logged_alike_by_a_drives_two_lanes_interval`), or one that records
/// its derivation twice.
#[test]
fn a_read_records_what_a_derivation_records() {
    use geom_brep::Certified;
    use geom_brep::locus_certificate::counts;
    use geom_core::k_stats::Bracket;
    let carrier = bulged(8, 0.0);
    let flat = certify(&carrier, cylinder_z(), plane()).expect("the flat quarter");
    let locus = flat.certificate();
    locus.locus().expect("an intersection's locus");
    let frame = |kept: &[Kept<f64>]| {
        let bracket = Bracket::open();
        let before = counts::of(Certified::Locus);
        certify_kept(&carrier, kept).expect("the flat quarter certifies");
        let after = counts::of(Certified::Locus);
        (bracket.finish(), after.0 - before.0)
    };
    let (derived, derived_reads) = frame(&[]);
    let (read, reads) = frame(&[Kept::Edge(locus.clone())]);
    assert_eq!(
        (derived_reads, reads),
        (0, 1),
        "one derives, the other reads"
    );
    assert!(
        !derived.verdicts.is_empty(),
        "the derivation records decisions"
    );
    assert_eq!(read, derived, "a read's frame is a derivation's");
}

/// [`EdgeCurve::attach`] at `T` of the piece `params` of `carrier`
/// between `s1` and `s2`, `kept` in hand, at a reach of a metre.
fn attach_piece<T: geom_core::Certifies + geom_core::CertifiedBounds>(
    carrier: &Curve3<T>,
    params: (T, T),
    on: (Surface<T>, Surface<T>),
    kept: &[Kept<T>],
) -> Result<EdgeCurve<T>, CertifyError> {
    attach_reaching(carrier, params, on, T::one(), kept)
}

/// [`attach_piece`] at a reach of `reach` metres.
fn attach_reaching<T: geom_core::Certifies + geom_core::CertifiedBounds>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    (s1, s2): (Surface<T>, Surface<T>),
    reach: T,
    kept: &[Kept<T>],
) -> Result<EdgeCurve<T>, CertifyError> {
    let mut arena: SlotMap<SurfaceKey, Surface<T>> = SlotMap::with_key();
    let (k1, k2) = (arena.insert(s1), arena.insert(s2));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(k1, k2),
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
        },
        carrier: geom_brep::StatedCurve::new(carrier.clone()),
        param_start: t0,
        param_end: t1,
    };
    EdgeCurve::attach(
        spec,
        carrier.eval(t0),
        carrier.eval(t1),
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(reach)),
        band(),
        None,
        kept,
    )
}

/// **A split child reads its parent's certificate, and the two scalars
/// record it alike**: the flat quarter split beside a joint, and a
/// millionth of its span from its end, or `20 ε` of it where that is
/// more, so that the short child is an edge at every ε. Each child is
/// attached with its parent's certificate, reads it once and derives
/// nothing, at `f64` and over a box, and holds the proof of the whole. Its
/// frame holds, in one run, every decision the limbs record over the
/// whole's span, and at the two scalars it is one list. Red under a
/// child that derives, under one that holds a proof of its own piece, and
/// under a read that replays nothing.
#[test]
fn a_split_child_reads_its_parents_proof_and_records_alike_at_both_scalars() {
    use geom_brep::Certified;
    use geom_brep::locus_certificate::counts;
    use geom_core::k_stats::{Bracket, Recorded};
    // The quarter is 1.57 m long, so the piece is over 30 ε.
    let short_share = (20.0 * geom_core::Tol::witness().eps()).max(1e-6);
    fn children<T: geom_core::Certifies + geom_core::CertifiedBounds>(
        short_share: f64,
    ) -> Vec<Recorded> {
        let t = T::from_f64;
        let carrier = Curve3::Nurbs(Arc::new(bulged(8, 0.0).fixture_at(t)));
        let on = || (cylinder_z::<T>(), plane::<T>());
        let whole = attach_piece(&carrier, (t(0.0), t(1.0)), on(), &[]).expect("the flat quarter");
        let bracket = Bracket::open();
        // The pair as the door reads it, by kind.
        let (c, p) = on();
        geom_brep::analytic_edge_limbs(&carrier, (t(0.0), t(1.0)), &p, &c, band())
            .expect("the whole's limbs");
        let proof = bracket.finish();
        assert!(!proof.verdicts.is_empty(), "the limbs record decisions");
        let mut frames = Vec::new();
        for at in [0.3751, 1.0 - short_share] {
            for piece in [(0.0, at), (at, 1.0)] {
                let bracket = Bracket::open();
                let before = counts::of(Certified::Locus);
                let child = attach_piece(
                    &carrier,
                    (t(piece.0), t(piece.1)),
                    on(),
                    &[Kept::of_edge(&whole)],
                )
                .unwrap_or_else(|e| panic!("the child over {piece:?}: {e:?}"));
                let after = counts::of(Certified::Locus);
                let frame = bracket.finish();
                assert_eq!(
                    (after.0 - before.0, after.1 - before.1),
                    (1, 0),
                    "the child over {piece:?} reads"
                );
                assert!(
                    frame
                        .verdicts
                        .windows(proof.verdicts.len())
                        .any(|run| run == proof.verdicts),
                    "the child over {piece:?} records the whole's proof"
                );
                frames.push(frame);
                let held = T::held(child.certificate()).locus().expect("its locus");
                assert_eq!(
                    ends(held.span()),
                    (0.0, 1.0),
                    "the child over {piece:?} holds the proof of the whole"
                );
            }
        }
        frames
    }
    let (value, boxed) = (
        children::<f64>(short_share),
        children::<Interval>(short_share),
    );
    for (k, (v, b)) in value.iter().zip(&boxed).enumerate() {
        assert_eq!(v, b, "child {k} records alike at the two scalars");
    }
}

/// A span's outer ends.
fn ends<T: geom_core::Bounds>((t0, t1): (T, T)) -> (f64, f64) {
    let of = |t: T| t.ends().expect("a span's end certifies");
    (of(t0).lo(), of(t1).hi())
}

/// **The partner's copy, run back, reads the proof**: the flat quarter
/// reflected through 0 over the negated interval, naming the pair the
/// other way round, reads the forward edge's certificate. Red under a
/// comparison of the carrier in one sense, or of the pair in one order.
#[test]
fn an_edge_run_back_reads_the_forward_edges_proof() {
    use geom_brep::Certified;
    use geom_brep::locus_certificate::counts;
    let net = bulged(8, 0.0);
    let forward = Curve3::Nurbs(Arc::new(net.clone()));
    let back = Curve3::Nurbs(Arc::new(net.reversed()));
    let whole =
        attach_piece(&forward, (0.0, 1.0), (cylinder_z(), plane()), &[]).expect("the flat quarter");
    let before = counts::of(Certified::Locus);
    attach_piece(
        &back,
        (-0.75, -0.25),
        (plane(), cylinder_z()),
        &[Kept::of_edge(&whole)],
    )
    .expect("a piece run back");
    let after = counts::of(Certified::Locus);
    assert_eq!((after.0 - before.0, after.1 - before.1), (1, 0));
}

/// **A short, shallow chord reads the proof of its curve, and its own
/// crossing angle still refuses it**: a plane cuts a torus's tube just
/// under its crown, at `sin θ = 0.02` all along, and an arc of that circle
/// certifies whole. A piece of it a hundred tolerances long has its
/// crossing in the band over that length. At a generous reach the piece's
/// own proof stops at the tube, whose margin is levered by the piece's
/// extent, and with the arc's certificate the piece reads and attaches. At
/// the piece's own reach check 4 refuses it on the crossing angle,
/// certificate or none. Red under a read that stands for the checks of the
/// edge itself.
#[test]
fn a_short_shallow_chord_reads_its_curves_proof_and_check_4_still_refuses_it() {
    use geom_brep::Certified;
    use geom_brep::locus_certificate::counts;
    let (ring, tube, sin) = (1.25_f64, 0.25_f64, 0.02_f64);
    let (rho, z) = (ring + tube * sin, tube * (1.0 - sin * sin).sqrt());
    let nodes = 12;
    let params: Vec<f64> = (0..=nodes)
        .map(|i| f64::from(i) / f64::from(nodes))
        .collect();
    let points: Vec<Point3<f64>> = params
        .iter()
        .map(|f| Point3::new(rho * (0.02 * f).cos(), rho * (0.02 * f).sin(), z))
        .collect();
    let arc = NurbsCurve3::interpolate_with_params(&points, 3, &params).unwrap();
    let arc = Curve3::Nurbs(Arc::new(arc));
    let on = || {
        (
            Surface::Plane {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
            },
            Surface::Torus {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                ring: geom::RingTorus::fixture(ring, tube, geom_core::Tol::witness()),
            },
        )
    };
    let whole = attach_piece(&arc, (0.0, 1.0), on(), &[]).expect("the whole arc");
    let kept = [Kept::of_edge(&whole)];
    let length = 100.0 * band().zero();
    let piece = (0.0, length / arc.ders1(0.0).1.norm());

    let own = attach_piece(&arc, piece, on(), &[]);
    assert!(
        matches!(own, Err(CertifyError::AnalyticRung3(_))),
        "the piece's own proof stops at the tube: {own:?}"
    );
    let before = counts::of(Certified::Locus);
    attach_piece(&arc, piece, on(), &kept).expect("the piece reads the arc's proof");
    let after = counts::of(Certified::Locus);
    assert_eq!((after.0 - before.0, after.1 - before.1), (1, 0), "a read");

    for kept in [&kept[..], &[]] {
        let refused = attach_reaching(&arc, piece, on(), length, kept);
        assert!(
            matches!(
                refused,
                Err(CertifyError::NotTransverse { .. }
                    | CertifyError::Escalated {
                        check: geom_brep::CertCheck::Transversality,
                        ..
                    })
            ),
            "check 4 asks the crossing over the piece's own reach: {refused:?}"
        );
    }
}

/// The edge door at `T` on the flat quarter (the unit cylinder and the
/// plane `z = 0`): [`EdgeCurve::attach`] with the stated start `shift`
/// metres off the carrier's, then, where it attached, the edge at rest
/// ([`EdgeCurve::reattach`]) with every surface gone stale.
fn door_then_rest<T: geom_core::Decide>(
    shift: f64,
) -> Result<Result<(), CertifyError>, CertifyError> {
    let carrier = bulged(8, 0.0).fixture_at(T::from_f64);
    let c = Curve3::Nurbs(Arc::new(carrier.clone()));
    let (d0, d1) = carrier.domain();
    let (t0, t1) = (T::from_f64(d0), T::from_f64(d1));
    let mut arena: SlotMap<SurfaceKey, Surface<T>> = SlotMap::with_key();
    let (k1, k2) = (arena.insert(cylinder_z()), arena.insert(plane()));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(k1, k2),
            selector: geom_brep::CurveSelector::Witness(c.eval(T::from_f64(0.5 * (d0 + d1)))),
        },
        carrier: geom_brep::StatedCurve::new(c.clone()),
        param_start: t0,
        param_end: t1,
    };
    let lever = || geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(T::one()));
    let on = c.eval(t0);
    let start = Point3::new(on.x, on.y, on.z + T::from_f64(shift));
    let end = c.eval(t1);
    let edge = EdgeCurve::attach(
        spec,
        start,
        end,
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        lever(),
        band(),
        None,
        &[],
    )?;
    Ok(edge
        .reattach(
            start,
            end,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            lever(),
            band(),
            None,
        )
        .map(drop))
}

/// **A dual runs nothing past the mint, at the door or at rest**
/// (geom-core DL5.3; the crate README's edge-door paragraph). A stated
/// start a metre off the carrier is check 3's refusal at a certifying
/// scalar and attaches at a dual, which holds no certificate; an edge at
/// rest whose surfaces no longer resolve is the mint's refusal at a
/// certifying scalar, and at a dual nothing is minted again or checked.
///
/// The dual's half pins today's shape (geom-core DL5.3: a dual runs no
/// certify half). Whether a dual's edge door runs checks 3–6 on its value
/// channel, or a finish repeats them, is BOXFINISH's design row
/// (`work/dualfinish/a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six.md`);
/// a ruling there that the dual refuses inverts the dual's assertions,
/// and that inversion is the ruling's, not a regression.
#[test]
fn the_edge_door_checks_only_where_the_scalar_certifies() {
    use geom_core::{Dual64, Interval};
    assert!(
        matches!(
            door_then_rest::<f64>(1.0),
            Err(CertifyError::ResidualExceeded {
                check: geom_brep::CertCheck::EndpointStart,
                ..
            })
        ),
        "f64: a start a metre off is check 3's refusal"
    );
    assert!(
        matches!(
            door_then_rest::<Interval>(1.0),
            Err(CertifyError::ResidualExceeded {
                check: geom_brep::CertCheck::EndpointStart,
                ..
            })
        ),
        "interval: a start a metre off is check 3's refusal"
    );
    assert!(
        matches!(
            door_then_rest::<f64>(0.0),
            Ok(Err(CertifyError::UnresolvedSurface { .. }))
        ),
        "f64: at rest the mint runs again, and a stale surface is its refusal"
    );
    for shift in [0.0, 1.0] {
        let got = door_then_rest::<Dual64>(shift);
        assert!(
            matches!(got, Ok(Ok(()))),
            "a dual attaches on the mint alone and runs nothing at rest (start {shift} m off): {got:?}"
        );
    }
}
