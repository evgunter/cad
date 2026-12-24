//! **A spline net's distance from a plane** ([`super::plane_net_reach`]): the
//! sampled incidence test ([`super::net_sampled_incidence`]) at `Interval`,
//! on nets written down in a plane oblique to every axis and moved off it by
//! multiples of ε. Read at the run's ε, so at each of the three.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real as _, Tol, Vec3};

use super::{
    Incidence, Limb2Locus, PcurveCertifyError, chart_distance, limb2_offset_sup,
    net_sampled_incidence, plane_net_reach, read_net_bound, sample_schedule,
};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn at(x: f64) -> Interval {
    Interval::from_f64(x)
}

/// The plane's origin, its normal, and two directions in it.
fn axes() -> (Point3<f64>, [Vec3<f64>; 3]) {
    let n = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let u = Vec3::new(3.0, -2.0, 0.0) * (1.0 / 13.0_f64.sqrt());
    (Point3::new(1.0, -0.7, 0.4), [n, u, n.cross(u)])
}

fn plane() -> Surface<Interval> {
    let (o, [n, u, _]) = axes();
    Surface::Plane {
        frame: geom::Frame::new(o.map(at), n.map(at), u.map(at)),
    }
}

/// The cubic of `heights.len()` control points along the plane's arc
/// `(x, x²)`, the `i`-th `heights[i]` ε off it, on even knots over
/// `domain`; `rational`, on weights from 1 to 3.
fn net(heights: &[f64], domain: (f64, f64), rational: bool) -> NurbsCurve3<Interval> {
    let (o, [n, u, v]) = axes();
    let count = heights.len();
    let spans = count - 3;
    let (lo, hi) = domain;
    let mut knots = vec![lo; 4];
    knots.extend((1..spans).map(|i| lo + (hi - lo) * (i as f64 / spans as f64)));
    knots.extend([hi; 4]);
    let eps = Tol::witness().eps();
    let points = heights.iter().enumerate().map(|(i, h)| {
        let x = i as f64 / (count - 1) as f64;
        (o + u * x + v * (x * x) + n * (h * eps)).map(at)
    });
    let weights = (0..count).map(|i| at(if rational { 1.0 + (i % 3) as f64 } else { 1.0 }));
    NurbsCurve3::new(
        Knots::from(KnotVector::clamped(knots, 3).unwrap()).fixture_at(Interval::from_f64),
        points.collect(),
        weights.collect(),
    )
    .unwrap()
}

/// What the sampled test says of `net` over its whole domain.
fn read(net: &NurbsCurve3<Interval>) -> &'static str {
    match net_sampled_incidence(net, None, &plane(), band()) {
        Ok(Incidence::On) => "on",
        Ok(Incidence::Off(_)) => "off",
        Err(PcurveCertifyError::Incidence(_)) => "in band",
        Err(e) => panic!("{e:?}"),
    }
}

/// The greatest distance the samples' points alone enclose, at its upper end.
fn by_the_points(net: &NurbsCurve3<Interval>) -> f64 {
    sample_schedule(net.knot_values().domain())
        .map(|t| chart_distance(&plane(), net.eval(t)).hi())
        .fold(0.0, f64::max)
}

/// As fine as a section fitted at ε 1e-12.
const FINE: usize = 1_818;

/// A domain whose samples are exact numbers.
const UNIT: (f64, f64) = (0.0, 1.0);

/// A domain whose samples are not: each is an enclosure a rounding wide.
const ROUNDED: (f64, f64) = (-1.0, 0.1);

/// **A finely knotted net in its plane is read on it at every ε**, plain and
/// rational. Its control points stand within some `10⁻¹⁵` of the plane, and
/// where its samples are no exact numbers their points are enclosed only past
/// `10⁻¹²` of it, so at ε 1e-12 this is red where the points alone are read.
#[test]
fn a_finely_knotted_net_in_its_plane_is_read_on_it() {
    for rational in [false, true] {
        let exact = net(&[0.0; FINE], UNIT, rational);
        assert!(by_the_points(&exact) < 1e-13, "at exact samples");
        let net = net(&[0.0; FINE], ROUNDED, rational);
        assert!(plane_net_reach(&net, &plane()).hi() < 1e-14);
        let points = by_the_points(&net);
        assert!(points > 1e-12, "the points alone decide: {points:e}");
        assert_eq!(read(&net), "on", "rational {rational}");
    }
}

/// **A net off its plane is not read on it**: every control point 2 ε off is
/// in band, and 20 ε off is off, fine and coarse. Red if the net's own bound
/// is taken for zero, or its distances lose their size.
#[test]
fn a_net_off_its_plane_is_not_read_on_it() {
    for count in [4, 40, FINE] {
        for (off, want) in [(0.5, "on"), (2.0, "in band"), (20.0, "off"), (-20.0, "off")] {
            assert_eq!(
                read(&net(&vec![off; count], ROUNDED, false)),
                want,
                "{count} at {off} ε"
            );
        }
    }
}

/// **A net 2 ε off between two samples is not newly read on**: one bump of a
/// fine net, whose points at every sample stay in the plane. Its own bound
/// holds the bump, so where the samples' points do not decide (ε 1e-12) it
/// does not either. Where they do, the sampled test says what it says of
/// samples, and the bound over a span that holds the bump refuses. Red if the net's bound skips
/// a control point.
#[test]
fn a_net_off_its_plane_between_samples_is_not_newly_read_on() {
    // Samples lie 1/64 apart: some 28 knot spans of this net, so a bump of
    // four spans about the middle of two of them meets neither.
    let mut heights = vec![0.0; FINE];
    let middle = ((FINE - 3) as f64 * (10.5 / 64.0)) as usize + 1;
    for h in &mut heights[middle - 1..=middle + 1] {
        *h = 2.5;
    }
    let net = net(&heights, ROUNDED, false);
    let (lo, hi) = ROUNDED;
    let t = at(lo + (hi - lo) * ((middle as f64 - 1.0) / (FINE - 3) as f64));
    let bump = chart_distance(&plane(), net.eval(t)).lo();
    assert!(bump > 1.9 * Tol::witness().eps(), "the bump: {bump:e}");
    let eps = Tol::witness().eps();
    let decided = by_the_points(&net) < eps;
    assert_eq!(read(&net), if decided { "on" } else { "in band" });
    let window = (t - at(0.005), t + at(0.005));
    let bounded = read_net_bound(
        &Curve3::Nurbs(Arc::new(net)),
        window,
        &plane(),
        band(),
        |c, w, s, b| limb2_offset_sup(c, w, s, Limb2Locus::Carrier, b),
    );
    assert!(bounded.is_err(), "bounded over the span");
}

/// **A control point off the plane with the curve back inside is no miss**:
/// heights `0, a, −a, 0` with `a` of 3 and of 30 ε, whose curve stays within
/// `0.29 a`. The points say it: on at 3 ε, and in band at 30 ε. Red if the
/// net's bound is read in place of the points'.
#[test]
fn a_control_point_off_with_the_curve_inside_is_read_by_the_points() {
    for (a, want) in [(3.0, "on"), (30.0, "in band")] {
        assert_eq!(
            read(&net(&[0.0, a, -a, 0.0], ROUNDED, false)),
            want,
            "at {a} ε"
        );
    }
}

/// **A net carried with its plane over a box of a parameter is read on it**, at
/// `Sym<Interval>`: the plane and every control point moved half a metre
/// either way along the normal together. The distance is zero as a form, at
/// the samples and at the control points. Red if the net's bound loses the
/// form, which leaves the box's width.
#[test]
fn a_net_carried_with_its_plane_is_read_on_it_over_a_box() {
    type S = geom_core::Sym<Interval>;
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 64,
    };
    for count in [4, 16] {
        geom_core::sym::with_session(budget, || {
            let lit = S::from_f64;
            let shift = S::param_over(
                geom_core::ParamSymbol::new(test_utils::symbol_id("plane_net_shift")),
                Interval::from_bounds(-0.5, 0.5),
                -0.5,
                0.5,
            );
            let (o, [n, u, _]) = axes();
            let along = n.map(lit) * shift;
            let plane = Surface::Plane {
                frame: geom::Frame::new(o.map(lit) + along, n.map(lit), u.map(lit)),
            };
            let spans = count - 3;
            let mut knots = vec![-1.0; 4];
            knots.extend((1..spans).map(|i| -1.0 + 1.1 * (i as f64 / spans as f64)));
            knots.extend([0.1; 4]);
            let points = (0..count)
                .map(|i| (o + u * (i as f64 / (count - 1) as f64)).map(lit) + along)
                .collect();
            let net = NurbsCurve3::new(
                Knots::from(KnotVector::clamped(knots, 3).unwrap()).fixture_at(lit),
                points,
                vec![lit(1.0); count],
            )
            .unwrap();
            let read = net_sampled_incidence(&net, None, &plane, band());
            assert!(matches!(read, Ok(Incidence::On)), "{count}: {read:?}");
        });
    }
}

/// **No net has a weight that is not positive**, which the bound rests on
/// ([`super::plane_net_reach`]): with one, a point of the curve may stand past
/// every control point. Red if a net is ever built with one.
#[test]
fn no_net_has_a_weight_that_is_not_positive() {
    for weight in [0.0, -1.0, f64::NAN] {
        let good = net(&[0.0; 4], UNIT, false);
        let mut weights = good.weights().to_vec();
        weights[1] = at(weight);
        let built = NurbsCurve3::new(good.knot_values().clone(), good.control().to_vec(), weights);
        assert!(built.is_err(), "a weight of {weight}");
    }
}
