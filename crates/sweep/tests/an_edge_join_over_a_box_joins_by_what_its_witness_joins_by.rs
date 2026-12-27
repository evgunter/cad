//! **An edge join over a box joins by the fact that its witness joins by**:
//! two edges that are pieces of one stated curve ([`geom_brep::StatedCurve`])
//! are joined by that statement, and nothing about them is measured. So the
//! box joins where the witness does, and leaves an equal record.
//!
//! The cut touches a cylinder's rim: its section is one ellipse in two arcs
//! that meet at the touch, and on the sliver the finish joins them. Beside
//! it, a split edge joined back, and the same edge with one piece's curve
//! stated again, whose join has no fact to go by and walks.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::CurveKind;
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Decide, Interval, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, Tol};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::construction::Construct as _;
use topo::{AtRestPolicy, Body, EdgeKey};

/// The unit cylinder of height `h`, its rim two half circles that meet at
/// azimuths `0` and `π`.
fn cylinder<T: Decide + AtRestPolicy>(h: T, tol: Tol) -> Arc<T::Finished> {
    let at = |x: f64| Point2::new(T::from_f64(x), T::zero());
    let arc = Segment::Arc(geom_core::Arc2 {
        centre: at(0.0),
        radius: T::one(),
        sweep: T::pi(),
    });
    let rim = RawLoop::new([(at(1.0), arc), (at(-1.0), arc)]);
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![rim])
        .validate(tol)
        .unwrap();
    let extrusion = Extrusion::straight(h, ExtrudeSide::Along);
    let leaf = extrude(&profile, extrusion, tol).unwrap().body;
    topo::take::<T>(&Arc::new(leaf), tol).unwrap()
}

/// What the cylinder of height `h` leaves on the record when it is cut by
/// the plane that touches its bottom rim at azimuth `phi` and leans `psi`
/// off the wall's tangent plane there.
fn cut<T: Decide + AtRestPolicy + geom_brep::ScalarLanes>(
    h: T,
    (psi, phi): (f64, f64),
) -> Recorded {
    let tol = Tol::witness();
    let body = cylinder(h, tol);
    let ((sin, cos), (lean, level)) = (phi.sin_cos(), psi.sin_cos());
    let v = |x: f64, y: f64, z: f64| geom_core::Vec3::new(x, y, z).map(T::from_f64);
    let plane = topo::test_support::split_plane(
        Point3::origin() + v(cos, sin, 0.0),
        v(cos * level, sin * level, lean),
        tol,
    );
    let record = Bracket::open();
    let cut = topo::splitting::split(&*body, &plane, tol);
    let record = record.finish();
    assert!(cut.is_ok(), "psi {psi}, phi {phi} at {}: {cut:?}", T::NAME);
    record
}

/// The poses whose two arcs lie in one wall face: the touch at azimuth
/// `phi`, clear of the wall's seams.
const POSES: [(f64, f64); 4] = [(1e-3, 0.4), (1e-3, 2.2), (0.3, 2.2), (0.3, 1.0)];

/// Whether this run's ε is one the cut's own ends certify at over an
/// enclosure: their rounding there is some `5e-11` wide, which the
/// tightest ε reads as undecided before any join.
fn ends_certify_over_an_enclosure() -> bool {
    Tol::witness().eps() >= 1e-9
}

fn assert_one_record(what: &str, witness: &Recorded, boxed: &Recorded) {
    let parts = witness
        .verdicts
        .iter()
        .zip(&boxed.verdicts)
        .position(|(a, b)| a != b);
    assert_eq!(parts, None, "{what}: the records part at this verdict");
    assert_eq!(
        witness.verdicts.len(),
        boxed.verdicts.len(),
        "{what}: one record runs on past the other"
    );
    assert!(
        boxed.escalations.is_empty(),
        "{what}: undecided over the box"
    );
}

/// Red where the section's arcs are stated each on its own: `Interval` then
/// walks the join, and its record holds two `geom::CarrierRead::On` more.
#[test]
fn a_cut_that_touches_a_rim_leaves_one_record_at_an_enclosure() {
    if !ends_certify_over_an_enclosure() {
        return test_utils::vacuity::stood_down(
            "a cut that touches a rim, over an enclosure",
            "at this ε the cut's own ends are undecided there, before any join",
        );
    }
    let pose = POSES[0];
    let witness = cut::<f64>(1.0, pose);
    let boxed = cut::<Interval>(Interval::one(), pose);
    assert_one_record(&format!("{pose:?}"), &witness, &boxed);
}

/// The same with the cylinder's height a parameter over a box, where a walk
/// leaves the join undecided and the cut refuses.
fn over_a_box(pose: (f64, f64), half: f64) {
    let witness = cut::<f64>(1.0, pose);
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (boxed, _) = geom_core::sym::with_session(budget, || {
        let by = Interval::from_bounds(-half, half);
        let by = <Sym<Interval>>::param_over(ParamSymbol::new(1), by, -half, half);
        cut::<Sym<Interval>>(<Sym<Interval>>::one() + by, pose)
    });
    assert_one_record(&format!("{pose:?} over ±{half:e}"), &witness, &boxed);
}

#[test]
fn a_cut_that_touches_a_rim_leaves_one_record_over_a_box() {
    if !ends_certify_over_an_enclosure() {
        return test_utils::vacuity::stood_down(
            "a cut that touches a rim, over an enclosure",
            "at this ε the cut's own ends are undecided there, before any join",
        );
    }
    for pose in POSES {
        over_a_box(pose, 1e-6);
    }
    for pose in [POSES[2], POSES[3]] {
        over_a_box(pose, 1e-5);
    }
}

/// Touches whose section crosses the wall's seam, so its two arcs lie in two
/// faces of the one wall.
const ACROSS_THE_SEAM: [(f64, f64); 2] = [(0.7, 0.4), (0.1, 0.4)];

/// How many readings of a point on a carrier `record` holds: what a join
/// that walks one edge onto the other leaves.
fn walked(record: &Recorded) -> usize {
    record
        .verdicts
        .iter()
        .filter(|v| format!("{v:?}").contains("CarrierRead"))
        .count()
}

/// **Two arcs of one section in two faces of one wall join by its statement
/// too**: the split reads a wall's section once. Red where it reads the
/// section again for each face, when the join walks one arc onto the other.
#[test]
fn a_cut_that_crosses_the_walls_seam_joins_by_the_walls_one_section() {
    // The rim's two half circles are stated apart, and walked in every pose.
    let rim = walked(&cut::<f64>(1.0, POSES[3]));
    for pose in ACROSS_THE_SEAM {
        let walks = walked(&cut::<f64>(1.0, pose));
        assert_eq!(walks, rim, "{pose:?}: the rim's walk alone");
    }
}

/// The same over a box, where a walk leaves the join undecided.
#[test]
fn a_cut_that_crosses_the_walls_seam_leaves_one_record_over_a_box() {
    if !ends_certify_over_an_enclosure() {
        return test_utils::vacuity::stood_down(
            "a cut that crosses the wall's seam, over a box",
            "at this ε the cut's own ends are undecided there, before any join",
        );
    }
    over_a_box(ACROSS_THE_SEAM[0], 1e-6);
}

/// The first edge of `body` on a `kind`.
fn first_on<T: Decide>(body: &Body<T>, kind: CurveKind) -> EdgeKey {
    let on = |e: &EdgeKey| certified(body, *e).carrier().kind() == kind;
    body.edges().map(|(e, _)| e).find(on).unwrap()
}

fn certified<T: Decide>(body: &Body<T>, e: EdgeKey) -> &geom_brep::EdgeCurve<T> {
    body.get_curve_geom(body.get_edge(e).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap()
}

/// The cylinder, its first half rim restated on the rational cubic that
/// draws it.
fn spline_rimmed<T>(h: T, tol: Tol) -> (Body<T>, EdgeKey)
where
    T: AtRestPolicy<Finished = topo::AtRestBody<T>> + geom_brep::ScalarLanes,
{
    let mut body: Body<T> = (**cylinder(h, tol)).clone();
    let edge = first_on(&body, CurveKind::Circle);
    let rim = certified(&body, edge);
    let (t0, t1) = rim.params();
    let (from, to) = (rim.carrier().eval(t0), rim.carrier().eval(t1));
    // A half circle, exactly: the inner points stand its diameter off its
    // ends along their tangents, at a third of the ends' weight.
    let (out, home) = (rim.carrier().deriv(t0), rim.carrier().deriv(t1));
    let two = T::from_f64(2.0);
    let net = vec![from, from + out * two, to - home * two, to];
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
    // A weight is a point at every scalar.
    let third = T::from_f64(1.0 / 3.0);
    let weights = vec![T::one(), third, third, T::one()];
    let knots = geom_core::spline::Knots::from(knots).fixture_at(T::from_f64);
    let net = geom::NurbsCurve3::new(knots, net, weights).unwrap();
    let geom_brep::EdgeDescription::Intersection { pair, .. } = *rim.description() else {
        panic!("a cap's rim is its two faces' section")
    };
    let witness = net.eval(T::from_f64(0.5));
    let spec = geom_brep::EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Intersection {
            pair,
            selector: geom_brep::CurveSelector::Witness(witness),
        },
        carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(Arc::new(net))),
        param_start: T::zero(),
        param_end: T::one(),
    };
    body.set_edge_curve(edge, spec, tol).unwrap();
    (body, edge)
}

/// Splits an edge of the cylinder on a `kind` (a rim's, for a spline),
/// states the new piece's curve again on its own where `apart`, and joins:
/// how many readings of a point on a carrier the join left on the record.
fn readings_of_a_join<T>(lift: impl Fn(f64) -> T, kind: CurveKind, apart: bool) -> usize
where
    T: AtRestPolicy<Finished = topo::AtRestBody<T>> + geom_brep::ScalarLanes,
{
    let tol = Tol::witness();
    let (mut body, edge) = if kind == CurveKind::Nurbs {
        spline_rimmed(T::one(), tol)
    } else {
        let body: Body<T> = (**cylinder(lift(1.0), tol)).clone();
        let edge = first_on(&body, kind);
        (body, edge)
    };
    let (t0, t1) = certified(&body, edge).params();
    let t = t0 + lift(0.37) * (t1 - t0);
    let split = body.split_edge(edge, t, tol).unwrap();
    if apart {
        let mut spec = certified(&body, split.new_edge).restated_spec();
        spec.carrier = geom_brep::StatedCurve::new(spec.carrier.curve().clone());
        body.set_edge_curve(split.new_edge, spec, tol).unwrap();
    }
    let record = Bracket::open();
    let joins = body.join_edges(Band::linear(tol).unwrap(), tol).unwrap();
    let record = record.finish();
    assert_eq!(joins.len(), 1, "{kind:?} at {}: one join", T::NAME);
    assert!(record.escalations.is_empty(), "{kind:?} at {}", T::NAME);
    walked(&record)
}

/// **A split edge is joined back by its parent's statement, over a box as at
/// `f64`.** Red where a split's children state their curves apart, and the
/// second half is that case: over a box, two equal curves are no fact, so
/// the join walks one piece onto the other and reads it.
#[test]
fn a_split_edge_joins_back_unmeasured_and_one_stated_again_is_walked() {
    // Wider than a point, and narrow against the band, so the pieces certify.
    let half = 1e-4 * Tol::witness().eps();
    let narrow = |x: f64| Interval::from_bounds(x - half, x + half);
    for kind in [CurveKind::Circle, CurveKind::Line] {
        assert_eq!(readings_of_a_join(|x: f64| x, kind, false), 0, "{kind:?}");
        assert_eq!(readings_of_a_join(narrow, kind, false), 0, "{kind:?}");
        assert!(readings_of_a_join(narrow, kind, true) > 0, "{kind:?}");
    }
}

/// **A split spline edge joins back over an enclosure.** Its two children name
/// the vertex by one value, which is one place on the curve whatever the
/// scalar keeps of it. Red where the two are held to be one number, which a
/// box's difference of a value with itself is not.
#[test]
fn a_split_spline_edge_joins_back_over_an_enclosure() {
    let half = 1e-4 * Tol::witness().eps();
    let on = CurveKind::Nurbs;
    assert_eq!(readings_of_a_join(|x: f64| x, on, false), 0);
    assert_eq!(readings_of_a_join(Interval::from_f64, on, false), 0);
    let wide = |x: f64| Interval::from_bounds(x - half, x + half);
    assert_eq!(readings_of_a_join(wide, on, false), 0);
}

/// The same with the split's parameter a symbol, over a point and over a
/// box, where the difference of the two names cancels in its form.
#[test]
fn a_split_spline_edge_joins_back_over_a_box() {
    let half = 1e-4 * Tol::witness().eps();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for half in [0.0, half] {
        let (read, _) = geom_core::sym::with_session(budget, || {
            let by = Interval::from_bounds(-half, half);
            let by = <Sym<Interval>>::param_over(ParamSymbol::new(1), by, -half, half);
            readings_of_a_join(
                |x| <Sym<Interval>>::from_f64(x) + by,
                CurveKind::Nurbs,
                false,
            )
        });
        assert_eq!(read, 0, "over ±{half:e}");
    }
}

/// Review probe: a split edge at `f64`, its new piece's curve stated again with
/// equal numbers (and once reversed), joined back.
#[test]
fn rv_apart() {
    let tol = Tol::witness();
    for kind in [CurveKind::Line, CurveKind::Circle, CurveKind::Nurbs] {
        for turned in [false, true] {
            let (mut body, edge) = if kind == CurveKind::Nurbs {
                spline_rimmed(1.0_f64, tol)
            } else {
                let body: Body<f64> = (**cylinder(1.0_f64, tol)).clone();
                let edge = first_on(&body, kind);
                (body, edge)
            };
            let (t0, t1) = certified(&body, edge).params();
            let split = body.split_edge(edge, t0 + 0.37 * (t1 - t0), tol).unwrap();
            let mut spec = certified(&body, split.new_edge).restated_spec();
            if turned {
                spec.carrier = geom_brep::StatedCurve::new(spec.carrier.curve().reversed());
                (spec.param_start, spec.param_end) = (-spec.param_start, -spec.param_end);
            } else {
                spec.carrier = geom_brep::StatedCurve::new(spec.carrier.curve().clone());
            }
            let desc = format!("{:?}", spec.description).chars().take(12).collect::<String>();
            if let Err(e) = body.set_edge_curve(split.new_edge, spec, tol) {
                println!("APART {kind:?} turned={turned}: not set {}", format!("{e:?}").chars().take(160).collect::<String>());
                continue;
            }
            let record = Bracket::open();
            let joins = body.join_edges(Band::linear(tol).unwrap(), tol);
            let record = record.finish();
            let out = match &joins {
                Ok(j) => format!("joined {}", j.len()),
                Err(e) => format!("REFUSED {e:?}").chars().take(300).collect(),
            };
            println!("APART {kind:?} {desc} turned={turned}: {out}; {} readings", walked(&record));
        }
    }
}

/// Review probe: a spline rim described as lying on its pair, split, and its
/// new piece's curve stated again with equal numbers (`apart`), joined back.
#[test]
fn rv_apart_on_pair() {
    let tol = Tol::witness();
    for apart in [false, true] {
        let (mut body, edge) = spline_rimmed(1.0_f64, tol);
        let mut spec = certified(&body, edge).restated_spec();
        let geom_brep::EdgeDescriptionSpec::Intersection { pair, .. } = spec.description else {
            panic!()
        };
        spec.description = geom_brep::EdgeDescriptionSpec::OnPair { pair, declared: None };
        if let Err(e) = body.set_edge_curve(edge, spec, tol) {
            println!("ONPAIR not set {e:?}");
            return;
        }
        let (t0, t1) = certified(&body, edge).params();
        let split = body.split_edge(edge, t0 + 0.37 * (t1 - t0), tol).unwrap();
        if apart {
            let mut spec = certified(&body, split.new_edge).restated_spec();
            spec.carrier = geom_brep::StatedCurve::new(spec.carrier.curve().clone());
            body.set_edge_curve(split.new_edge, spec, tol).unwrap();
        }
        let how = [edge, split.new_edge]
            .map(|e| format!("{:?} {:?};", certified(&body, e).description(), certified(&body, e).carrier().kind()));
        let how = how.concat();
        let out = match body.join_edges(Band::linear(tol).unwrap(), tol) {
            Ok(j) => format!("joined {}", j.len()),
            Err(e) => format!("REFUSED {e:?}"),
        };
        println!("ONPAIR apart={apart}: {out} {how}");
    }
}
