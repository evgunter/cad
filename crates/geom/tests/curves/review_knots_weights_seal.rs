//! Held knots and weights cross scalars by the sealed record walk
//! (`geom_core::spline::knot_values`' module docs). These rows read
//! every NURBS family's walk number by number, a fitted net's entry
//! walk, and the bracket read `geom_brep::ssi::enclose` takes its knots
//! by, each against the per-number map the walk states.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::num::NonZeroUsize;
use std::sync::Arc;

use geom::surfaces::{ApproxSurface, ApproxWindow, SurfaceDescription, SurfaceSpec};
use geom::{NurbsCurve2, NurbsSurface, PeriodicNurbs3, Surface};
use geom_core::scalar_map::{Included, MapScalar, Reads, numbers};
use geom_core::solved::{NetLift, admit_net};
use geom_core::spline::{KnotVector, Knots, Weights};
use geom_core::test_support::RawEnds as _;
use geom_core::test_support::TestCertificate;
use geom_core::{Dual64, Interval, Point2, Point3, Real, SpanLocate, Sym};

fn m(n: usize) -> NonZeroUsize {
    NonZeroUsize::new(n).unwrap()
}

fn bits(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

fn point(a: f64, b: Interval) -> bool {
    bits(a, b.lo()) && bits(a, b.hi())
}

/// `got` is `want` number for number under `same`, and there are
/// `count` of them.
fn alike<A: core::fmt::Debug + Copy, B: core::fmt::Debug + Copy>(
    want: &[A],
    got: &[B],
    count: usize,
    same: impl Fn(A, B) -> bool,
    what: &str,
) {
    assert_eq!(want.len(), count, "{what}: the source's numbers");
    assert_eq!(got.len(), count, "{what}: the image's numbers");
    for (i, (&a, &b)) in want.iter().zip(got).enumerate() {
        assert!(same(a, b), "{what}: number {i}: {a:?} read as {b:?}");
    }
}

/// The shipped walks of an `f64` record, each against the source's own
/// numbers in the record's order: the inclusion, the projection, the
/// bracket read at `f64` and at `Interval`.
macro_rules! shipped_walks_alike {
    ($source:expr, $count:expr, $what:expr) => {{
        let source = &$source;
        let want = numbers(source);
        let included = source.included::<Interval>();
        alike(
            &want,
            &numbers(&included),
            $count,
            point,
            &format!("{}: inclusion", $what),
        );
        alike(
            &want,
            &numbers(&source.projected()),
            $count,
            bits,
            &format!("{}: projection", $what),
        );
        alike(
            &want,
            &numbers(&source.read_brackets()),
            $count,
            point,
            &format!("{}: brackets at f64", $what),
        );
        alike(
            &want,
            &numbers(&included.read_brackets()),
            $count,
            point,
            &format!("{}: brackets at Interval", $what),
        );
        included
    }};
}

/// A curve's carried `f64` weight channel, C6's interim: the one read of
/// it these rows make per family.
fn curve2_channel<T: geom_core::Real>(c: &NurbsCurve2<T>) -> Vec<f64> {
    c.weights_f64_interim().to_vec()
}

/// [`curve2_channel`]'s surface twin.
fn surface_channel<T: geom_core::Real>(s: &NurbsSurface<T>) -> Vec<f64> {
    s.weights_f64_interim().to_vec()
}

fn curve2() -> NurbsCurve2<f64> {
    NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0], 2).unwrap(),
        vec![
            Point2::new(0.0, 0.1),
            Point2::new(0.4, 1.1),
            Point2::new(1.3, 1.6),
            Point2::new(2.2, 0.7),
        ],
        vec![1.0, 0.7, 1.8, 0.9],
    )
    .unwrap()
}

fn surface() -> NurbsSurface<f64> {
    NurbsSurface::<f64>::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
        (0..6)
            .map(|i| Point3::new(f64::from(i % 2), f64::from(i / 2) * 0.5, 0.1 * f64::from(i)))
            .collect(),
        vec![1.0, 0.5, 2.0, 1.0, 0.75, 1.25],
    )
    .unwrap()
}

/// **The NURBS families `every_nurbs_walk_reads_each_held_number_as_its_walk_states`
/// does not hold read each number as the walk states too**: the plane
/// curve, the periodic curve, the surface under every shipped walk, and
/// an approximated surface's description and fit. Each also carries the
/// knot structure and the `f64` vectors beside the held values. Red
/// where one of these families' walks misreads, reorders or drops a
/// knot, a weight, a control coordinate, the period or the offset
/// distance, or where a carried `f64` vector is not the source's.
#[test]
fn the_plane_periodic_surface_and_approximated_walks_read_each_held_number() {
    let c2 = curve2();
    let c2i = shipped_walks_alike!(c2, 3 + 8 + 4, "NurbsCurve2");
    assert_eq!(c2.knot_values().structure(), c2i.knot_values().structure());
    // The knots once more by their own accessor: `numbers` lists a
    // record through its walk, so it cannot see a walk that reads every
    // knot as one of them.
    alike(
        c2.knot_values().values(),
        c2i.knot_values().values(),
        7,
        point,
        "NurbsCurve2: knots",
    );
    alike(
        c2.weights(),
        c2i.weights(),
        4,
        point,
        "NurbsCurve2: weights",
    );
    assert_eq!(c2.knot_values().structure(), c2i.knot_values().structure());
    assert!(
        c2i.knot_values().is_point(),
        "NurbsCurve2: the f64 knots carried"
    );
    assert_eq!(curve2_channel(&c2), curve2_channel(&c2i));
    alike(
        &numbers(&c2),
        &numbers(&c2i.point_values()),
        15,
        bits,
        "NurbsCurve2: the inclusion's point values",
    );

    let knots = vec![0.25, 0.5, 0.875, 1.125];
    let control = vec![
        Point3::new(1.0, 0.0, 0.25),
        Point3::new(0.0, 1.5, 0.5),
        Point3::new(-1.25, 0.0, 0.75),
        Point3::new(0.0, -2.0, 1.0),
    ];
    let periodic = PeriodicNurbs3::new(3, knots, control, 1.0).unwrap();
    let count = numbers(&periodic).len();
    assert!(
        count > 4 + 12 + 1,
        "the periodic curve lists its two openings too: {count}"
    );
    let pi = shipped_walks_alike!(periodic, count, "PeriodicNurbs3");
    assert!(point(periodic.period(), pi.period()), "the period");
    let (base, image) = (periodic.base_opening(), pi.base_opening());
    let knots = base.knot_values().values().len();
    assert!(knots >= 8, "a clamped cubic opening's knots: {knots}");
    alike(
        base.knot_values().values(),
        image.knot_values().values(),
        knots,
        point,
        "PeriodicNurbs3: the opening's knots",
    );
    alike(
        &numbers(&periodic),
        &numbers(&pi.point_values()),
        count,
        bits,
        "PeriodicNurbs3: the inclusion's point values",
    );

    let s = surface();
    let si = shipped_walks_alike!(s, 2 + 3 + 18 + 6, "NurbsSurface");
    for (a, b) in [
        (s.knot_values_u(), si.knot_values_u()),
        (s.knot_values_v(), si.knot_values_v()),
    ] {
        assert_eq!(a.structure(), b.structure());
        assert!(b.is_point(), "NurbsSurface: the f64 knots carried");
    }
    assert_eq!(surface_channel(&s), surface_channel(&si));
    alike(
        &numbers(&s),
        &numbers(&si.point_values()),
        29,
        bits,
        "NurbsSurface: the inclusion's point values",
    );

    let fit = Arc::new(s.clone());
    let approx = Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
        description: SurfaceDescription::Offset {
            base: Arc::clone(&fit),
            d: 0.375,
        },
        fit: s,
        window: ApproxWindow::of(&*fit),
    })));
    let ai = shipped_walks_alike!(approx, 29 + 1 + 29, "Surface::Approx");
    let Surface::Approx(a) = &ai else {
        panic!("the inclusion keeps the family")
    };
    let SurfaceDescription::Offset { d, .. } = a.description() else {
        panic!("the fixture describes an offset")
    };
    assert!(point(0.375, *d), "the offset distance: {d:?}");
}

/// **A surface at a dual projects to its value channel, number for
/// number**, a held breakpoint's and a held weight's tangent dropped.
/// Red where the surface's walk misreads a knot or a weight at a dual,
/// or the row's subject holds no tangent.
#[test]
fn a_surface_at_a_dual_projects_each_held_number_to_its_value() {
    let c = Dual64::constant;
    let s = surface();
    let mut weights: Vec<Dual64> = s.weights().iter().map(|w| c(*w)).collect();
    weights[2] = Dual64::new(2.0, -0.5);
    let held = NurbsSurface::new(
        Knots::new(vec![(c(0.0), m(2)), (c(1.0), m(2))], 1).unwrap(),
        Knots::new(
            vec![
                (c(0.0), m(2)),
                (Dual64::new(0.5, 1.0), m(1)),
                (c(1.0), m(2)),
            ],
            1,
        )
        .unwrap(),
        s.control().iter().map(|p| p.map(c)).collect(),
        weights,
    )
    .unwrap();
    let want = numbers(&held);
    assert_eq!(
        want.iter().filter(|x| x.deriv != 0.0).count(),
        2,
        "the subject holds a breakpoint and a weight with a tangent"
    );
    alike(
        &want,
        &numbers(&held.projected()),
        29,
        |a, b| bits(a.value, b),
        "projection at a dual",
    );
    alike(
        &numbers(&s),
        &numbers(&held.projected()),
        29,
        bits,
        "the projection is the f64 surface",
    );
    assert_eq!(surface_channel(&held.projected()), surface_channel(&s));
}

/// **A fitted net's entry reads each knot and weight as its `enter`
/// does** ([`NetLift::knots`], [`NetLift::weights`]), at every scalar the
/// entry admits, and keeps each a point with the structure carried. Red
/// where either door is not its `enter`, or moves a point.
#[test]
fn a_net_entry_reads_knots_and_weights_as_it_enters_each_number() {
    fn at<T: SpanLocate + geom_core::Certifies + geom_core::CertifiedEnclosure>(what: &str) {
        let knots = Knots::new(vec![(0.25, m(3)), (0.5, m(1)), (1.5, m(3))], 2).unwrap();
        let weights = Weights::new(vec![1.0, 0.7, 1.8, 0.9]).unwrap();
        let admitted = admit_net(
            &(knots.clone(), weights.clone()),
            |(k, w): &(Knots<f64>, Weights<f64>), lift: &NetLift<'_, T>| {
                let entered: Vec<T> = k
                    .breakpoints()
                    .chain(w.values().iter().copied())
                    .map(|x| lift.enter(x))
                    .collect();
                Ok::<_, ()>((lift.knots(k), lift.weights(w), entered))
            },
            |_| Ok(TestCertificate::bounding(0.0)),
        )
        .unwrap();
        // The entry holds what it admitted as `T::Admits` (DL5.3): read
        // as admitted.
        let (held, _) = admitted.into_parts();
        let (k, w, entered) = T::admitted(&held).clone();
        assert_eq!(k.structure(), knots.structure(), "{what}: structure");
        assert!(k.is_point(), "{what}: the f64 knots carried");
        assert_eq!(
            w.clone().into_parts().1,
            weights.clone().into_parts().1,
            "{what}: f64 weights"
        );
        let walked: Vec<T> = k.breakpoints().chain(w.values().iter().copied()).collect();
        let source: Vec<f64> = knots
            .breakpoints()
            .chain(weights.values().iter().copied())
            .collect();
        assert_eq!(
            walked.len(),
            7,
            "{what}: three breakpoints and four weights"
        );
        for ((a, b), x) in walked.iter().zip(&entered).zip(&source) {
            assert!(
                a.point_value().is_some_and(|v| bits(v, *x)),
                "{what}: {x} walked to {a:?}"
            );
            let (a, b) = (a.bracket_read(), b.bracket_read());
            assert!(
                bits(a.lo(), b.lo())
                    && bits(a.hi(), b.hi())
                    && a.is_certified() == b.is_certified(),
                "{what}: {x} walked to {a:?}, entered as {b:?}"
            );
        }
    }
    at::<f64>("f64");
    at::<Interval>("Interval");
    at::<Sym<f64>>("Sym<f64>");
    at::<Sym<Interval>>("Sym<Interval>");
}

/// **Knots read by `Reads::read_brackets` have the bounds and the
/// verdict of `Interval::from_certified` on each**, the read
/// `geom_brep::ssi::enclose` took its knots by before the walk was
/// sealed: at `f64`, at `Interval` (points and wide breakpoints), and
/// at `Sym` over each, a literal and an opaque unknown. Red where the
/// two reads part in a bound or in whether the bracket certifies.
#[test]
fn knots_read_by_their_brackets_are_from_certified_on_each_breakpoint() {
    fn at<T: SpanLocate + geom_core::CertifiedBounds>(knots: &Knots<T>, what: &str) {
        let read = knots.read_brackets();
        assert_eq!(read.structure(), knots.structure(), "{what}: structure");
        assert_eq!(read.values().len(), knots.values().len(), "{what}: count");
        assert!(read.values().len() >= 4, "{what}: a clamped vector's knots");
        for (i, (&x, &got)) in knots.values().iter().zip(read.values()).enumerate() {
            let want = Interval::from_certified(x);
            assert!(
                bits(want.lo(), got.lo())
                    && bits(want.hi(), got.hi())
                    && want.is_certified() == got.is_certified(),
                "{what}: knot {i}: from_certified {want:?}, read_brackets {got:?}"
            );
        }
    }
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0], 2).unwrap();
    let f = Knots::from(kv);
    at(&f, "f64");
    at(&f.included::<Interval>(), "Interval, points");
    let wide = Knots::new(
        vec![
            (Interval::from_bounds(0.0, 0.125), m(3)),
            (Interval::from_bounds(0.25, 0.5), m(1)),
            (Interval::from_bounds(1.0, 1.0), m(3)),
        ],
        2,
    )
    .unwrap();
    assert!(
        wide.first_wide_run().is_some(),
        "the subject holds a wide breakpoint"
    );
    at(&wide, "Interval, wide");
    at(
        &f.fixture_at(<Sym<f64> as Real>::from_f64),
        "Sym<f64>, literals",
    );
    at(
        &f.fixture_at(<Sym<f64> as Real>::from_computed),
        "Sym<f64>, unknowns",
    );
    at(
        &f.fixture_at(<Sym<Interval> as Real>::from_f64),
        "Sym<Interval>, literals",
    );
    at(
        &f.fixture_at(<Sym<Interval> as Real>::from_computed),
        "Sym<Interval>, unknowns",
    );
    at(
        &wide.fixture_at(Sym::<Interval>::opaque),
        "Sym<Interval>, wide unknowns",
    );
}
