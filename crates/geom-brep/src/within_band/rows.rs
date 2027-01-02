//! Rows of the within-band reader ([`super::read`]) and of the pose's
//! `Lies`, which is the reader's.

#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use crate::within_band::WithinBandRead;
use geom::{Curve3, Surface};
use geom_core::{Band, Dual64, Interval, Point3, Real, Sign, Tol, Vec3};

use super::{BandReading, BandRefusal, read};
use crate::AnalyticRung3Refusal;
use crate::curve_face::{Pose, pose};
use crate::curve_pair::Span;
use crate::pcurve_cache::Limb2Locus;

const TAU: f64 = core::f64::consts::TAU;

fn fr(o: Point3<f64>, a: Vec3<f64>, u: Vec3<f64>) -> geom::Frame<f64> {
    geom::Frame::new(o, a, u)
}

fn torus_at(o: Point3<f64>, big: f64, small: f64) -> Surface<f64> {
    Surface::Torus {
        frame: fr(o, Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(big, small, Tol::witness()),
    }
}

/// A Villarceau circle of the ring `(big, small)` about `o`: radius
/// `big`, centred `small` along `y`, in the bitangent plane tilted
/// `asin(small/big)` off the midplane.
fn villarceau(o: Point3<f64>, big: f64, small: f64) -> Curve3<f64> {
    let tilt = (small / big).asin();
    let m = Vec3::new(-tilt.sin(), 0.0, tilt.cos());
    let u = Vec3::new(tilt.cos(), 0.0, tilt.sin());
    Curve3::circle(
        o + Vec3::new(0.0, small, 0.0),
        m,
        geom_core::Size::fixture(big),
        u,
    )
}

/// **A closed form and a line's two ends answer *within* by a pass, and the
/// enclosure by its bound** ([`BandReading::Within`]'s `off`). A circle, a line
/// and a cubic stand 0.6 of the band over a plane they are parallel to. The
/// first two are read by a closed form and by the line's ends, and would be
/// hidden from a sum by a number that is less; the cubic has neither, and its
/// bound is no less than where it stands. Red if a closed form hands on a
/// number, or if the enclosure's is dropped.
#[test]
fn a_closed_form_hands_on_no_distance() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let (o, z, x) = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let plane = Surface::Plane { frame: fr(o, z, x) };
    let over = o + z * (0.6 * eps);
    let off = |c: &Curve3<f64>| match read(c, (0.0, 1.0), &plane, Limb2Locus::Face, band) {
        Ok(BandReading::Within { off, .. }) => off,
        got => panic!("within: {got:?}"),
    };
    let circle = Curve3::circle(over, z, geom_core::Size::fixture(1.0), x);
    let line = Curve3::line(over, geom_core::UnitVec3::along(x));
    for (c, name) in [(&circle, "a circle"), (&line, "a line")] {
        assert_eq!(off(c), crate::OffBy::Pass, "{name}");
    }
    let net = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
            .unwrap(),
        [(0.0, 0.0), (0.3, 0.4), (0.7, 0.4), (1.0, 0.0)]
            .map(|(a, b)| over + Vec3::new(a, b, 0.0))
            .to_vec(),
        vec![1.0; 4],
    )
    .unwrap();
    let crate::OffBy::Bound(b) = off(&Curve3::Nurbs(std::sync::Arc::new(net))) else {
        panic!("the enclosure bounds a cubic")
    };
    assert!((0.6 * eps..=eps).contains(&b.metres()), "{b:?}");
}

/// **What *within* bounds is a distance** ([`super::distance_within`]). A
/// circle about the axis of a cylinder, a sphere's centre, or a torus's
/// axis through its tube, `d` inside a surface of radius `r = 12ε`, two
/// above the least the band mints. The residual there, `d(1 − d/2r)`, is
/// under `ε` at `d = 1.04ε`, so the reader answers *within* on the torus, and
/// every kind's bound is at least `d`. The cylinder's and the sphere's
/// closed forms read `d` itself. On a plane and a cone the residual is the distance,
/// and the bound is the band's zero. Red where the zero is taken for the
/// distance.
#[test]
fn what_within_bounds_is_a_distance() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let (r, d) = (12.0 * eps, 1.04 * eps);
    let o = Point3::origin();
    let frame = fr(o, Vec3::unit_z(), Vec3::unit_x());
    let radius = geom::Radius::fixture(r, Tol::witness());
    let lift = |s: &Surface<f64>| geom_core::scalar_map::Reads::read_brackets(s);
    for (what, surface, about) in [
        ("cylinder", Surface::Cylinder { frame, radius }, 0.0),
        ("sphere", Surface::Sphere { frame, radius }, 0.0),
        ("torus", torus_at(o, 1.0, r), 1.0),
    ] {
        let circle = Curve3::circle(
            o,
            Vec3::unit_z(),
            geom_core::Size::fixture(about + r - d),
            Vec3::unit_x(),
        );
        if what == "torus" {
            assert!(
                matches!(
                    super::edge_operand(&circle, (0.0, TAU), &surface, band),
                    Ok(BandReading::Within { .. })
                ),
                "{what}: the premise, read within"
            );
        } else {
            let closed = super::closed_form_lies(&Span::new(&circle, (0.0, TAU)), &surface, band);
            assert!(closed.is_none(), "{what}: {d:e} off is past the band");
        }
        let bound = super::distance_within(&lift(&surface), eps).unwrap();
        assert!(
            (d..=eps * 12.0 / 11.0 * (1.0 + 1e-12)).contains(&bound),
            "{what}: {bound} bounds {d}"
        );
    }
    let slope = geom::ConeSlope::fixture_half_angle(0.7);
    for surface in [
        Surface::Plane { frame },
        Surface::Cone(geom::Cone::at_apex(frame, slope)),
    ] {
        assert_eq!(super::distance_within(&lift(&surface), eps), Some(eps));
    }
}

/// What a run decided, in order: each verdict's predicate and sign.
fn trail<R>(work: impl FnOnce() -> R) -> (R, Vec<(geom_core::Predicate, Sign)>) {
    let (out, rec) = geom_core::k_stats::detached(work);
    let verdicts = rec
        .recorded()
        .verdicts
        .iter()
        .map(|v| (v.predicate, v.sign))
        .collect();
    (out, verdicts)
}

fn class<T: crate::ScalarLanes>(c: &Curve3<T>, p: (T, T), s: &Surface<T>, band: Band) -> String {
    match pose(&Span::new(c, p), s, band) {
        Ok(Pose::Lies(_)) => "Lies".into(),
        Ok(Pose::Apart) => "Apart".into(),
        Ok(Pose::Tangent(_)) => "Tangent".into(),
        Ok(Pose::Through(_)) => "Through".into(),
        Ok(Pose::Isolated(_)) => "Isolated".into(),
        Err(u) => format!("{:?}", u.why),
    }
}

/// **A Villarceau circle lies on its torus, at a dual as at its base**:
/// no closed form reads it, so the reader's enclosure does, and a
/// `Dual64` pose reaches the reader through its value view and takes its
/// base's answer, decided by the same verdicts in the same order. The
/// trail holds the reader's answer, *within*, so the reader was asked.
#[test]
fn a_villarceau_circle_lies_on_its_torus_at_a_dual_as_at_its_base() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (s, c) = (
        torus_at(Point3::origin(), 2.0, 0.7),
        villarceau(Point3::origin(), 2.0, 0.7),
    );
    let (base, base_trail) = trail(|| class(&c, (0.0, TAU), &s, band));
    let dual = <Dual64 as Real>::from_f64;
    let (cd, sd) = (
        c.fixture_at(geom_core::lift::Embed),
        s.fixture_at(geom_core::lift::Embed),
    );
    let (at_dual, dual_trail) = trail(|| class(&cd, (dual(0.0), dual(TAU)), &sd, band));
    assert_eq!(base, "Lies", "the base pose");
    assert_eq!(at_dual, base, "the dual's pose is its base's");
    assert_eq!(dual_trail, base_trail, "the dual decides as its base did");
    assert!(
        base_trail
            .iter()
            .any(|&(p, s)| p == WithinBandRead::Within.erased() && s == Sign::Zero),
        "the reader read the circle within the band: {base_trail:?}"
    );
    let iv = <Interval as Real>::from_f64;
    let at_interval = class(
        &c.fixture_at(geom_core::lift::Embed),
        (iv(0.0), iv(TAU)),
        &s.fixture_at(geom_core::lift::Embed),
        band,
    );
    assert_eq!(at_interval, "Lies", "at Interval");
}

/// **An ellipse is decided to lie on a surface**: an oblique section of
/// a wall, and an ellipse in a tilted plane, read `Lies`; the same
/// ellipses moved `100ε` off their surface do not.
#[test]
fn an_ellipse_is_decided_to_lie_on_a_surface() {
    let band = Band::linear(Tol::witness()).unwrap();
    let lift = 100.0 * Tol::witness().get().eps;
    let o = Point3::new(0.3, -0.2, 0.1);
    let cut = 0.5_f64;
    let n = Vec3::new(0.0, cut.sin(), cut.cos());
    let section = |radius: f64| {
        Curve3::Ellipse(geom::Ellipse::new(
            fr(o, n, Vec3::unit_y().cross(n).normalize()),
            geom_core::Size::fixture(radius),
            geom_core::Size::fixture(radius / cut.cos()),
        ))
    };
    let wall = Surface::Cylinder {
        frame: fr(o, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(0.4, Tol::witness()),
    };
    let tilt = Vec3::new(0.3, -0.4, 0.866).normalize();
    let side = Vec3::unit_x().cross(tilt).normalize();
    let planar = |height: f64| {
        Curve3::Ellipse(geom::Ellipse::new(
            fr(o + tilt * height, tilt, side),
            geom_core::Size::fixture(0.7),
            geom_core::Size::fixture(0.2),
        ))
    };
    let plane = Surface::Plane {
        frame: fr(o, tilt, side),
    };
    for (label, c, s, want) in [
        ("a wall's oblique section", section(0.4), &wall, true),
        (
            "that section off the wall",
            section(0.4 + lift),
            &wall,
            false,
        ),
        ("an ellipse in a plane", planar(0.0), &plane, true),
        ("that ellipse off the plane", planar(lift), &plane, false),
    ] {
        let got = class(&c, (0.0, TAU), s, band);
        assert_eq!(got == "Lies", want, "{label}: {got}");
    }
}

/// **A crossing conic is ruled out at the measured miss**: a circle
/// crossing a torus reads *off* at the reader's fixed points (its second
/// stage alone answers), and the reader's trail is its one answer, *off*.
/// The time is printed: microseconds, where the enclosure's miss on the
/// same circle took 10–20 ms.
#[test]
fn a_crossing_conic_is_ruled_out_at_the_measured_miss() {
    let band = Band::linear(Tol::witness()).unwrap();
    let s = torus_at(Point3::origin(), 2.0, 0.7);
    let tilt = 0.7_f64;
    let c = Curve3::circle(
        Point3::new(1.5, 0.2, 0.1),
        Vec3::new(tilt.sin(), 0.0, tilt.cos()),
        geom_core::Size::fixture(0.9),
        Vec3::unit_y(),
    );
    let start = std::time::Instant::now();
    let (got, decided) = trail(|| read(&c, (0.0, TAU), &s, Limb2Locus::Carrier, band));
    let took = start.elapsed();
    assert!(matches!(got, Ok(BandReading::Off { .. })), "{got:?}");
    let meter = super::MissMeter::of(&s).unwrap();
    assert!(
        meter
            .first_miss([0.5, 0.0, 1.0, 0.25, 0.75].map(|k| c.eval(k * TAU)), band)
            .is_some(),
        "the second stage reads the miss alone"
    );
    assert_eq!(
        decided,
        [(WithinBandRead::Within.erased(), Sign::Positive)],
        "the trail is the reader's answer"
    );
    println!("the measured miss ruled the crossing circle out in {took:?}");
}

/// **A thin ring's Villarceau circle lies on its torus at `ε` 1e-12**,
/// at `f64` and at `Interval`: no closed form reads it, so the reader's
/// enclosure does, limb 2's composite on a ring of tube 0.06 about 5
/// posed about the tube's core. Red under a composite posed about the
/// torus's centre.
#[test]
fn a_thin_rings_villarceau_circle_lies_on_its_torus() {
    let band = Band::linear_at(Tol::witness(), 1e-12).unwrap();
    let (s, c) = (
        torus_at(Point3::origin(), 5.0, 0.06),
        villarceau(Point3::origin(), 5.0, 0.06),
    );
    assert_eq!(class(&c, (0.0, TAU), &s, band), "Lies", "f64");
    let iv = <Interval as Real>::from_f64;
    let (ci, si) = (
        c.fixture_at(geom_core::lift::Embed),
        s.fixture_at(geom_core::lift::Embed),
    );
    assert_eq!(
        class(&ci, (iv(0.0), iv(TAU)), &si, band),
        "Lies",
        "Interval"
    );
}

/// A labelled lying carrier, its surface and its span.
type Lying = (&'static str, Curve3<f64>, Surface<f64>, (f64, f64));

/// A placement (origin, radius, tube ratio), the carriers there whose
/// closed form is needed at `f64`, and those needed at `Interval`.
type Needed = (
    (Vec3<f64>, f64, f64),
    [&'static [&'static str]; 2],
    [&'static [&'static str]; 2],
);

/// **Where a closed form reads `Lies` and the enclosure alone refuses**,
/// and where the enclosure alone reads it, at `ε` 1e-12: a ring placed
/// at `o` of radius `k` and tube `k·thin`, a sphere of radius `k` about
/// `o`, and a circle of radius `k` in a tilted plane through `o`.
fn needed(o: Vec3<f64>, k: f64, thin: f64) -> Vec<Lying> {
    let at = |x: f64, y: f64, z: f64| Point3::new(x, y, z) + o;
    let tilt = Vec3::new(0.3, -0.4, 0.866).normalize();
    let side = Vec3::unit_x().cross(tilt).normalize();
    let (big, small) = (k, k * thin);
    let ring = torus_at(at(0.0, 0.0, 0.0), big, small);
    let ball = Surface::Sphere {
        frame: fr(at(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(k, Tol::witness()),
    };
    let plane = Surface::Plane {
        frame: fr(at(0.1, 0.2, 0.3), tilt, side),
    };
    vec![
        (
            "torus × outer equator",
            Curve3::circle(
                at(0.0, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(big + small),
                Vec3::unit_x(),
            ),
            ring.clone(),
            (0.0, TAU),
        ),
        (
            "torus × inner equator",
            Curve3::circle(
                at(0.0, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(big - small),
                Vec3::unit_x(),
            ),
            ring.clone(),
            (0.0, TAU),
        ),
        (
            "torus × coaxial",
            Curve3::circle(
                at(0.0, 0.0, small),
                Vec3::unit_z(),
                geom_core::Size::fixture(big),
                Vec3::unit_x(),
            ),
            ring.clone(),
            (0.0, TAU),
        ),
        (
            "torus × meridian",
            Curve3::circle(
                at(big, 0.0, 0.0),
                Vec3::unit_y(),
                geom_core::Size::fixture(small),
                Vec3::unit_x(),
            ),
            ring,
            (0.0, TAU),
        ),
        (
            "sphere × small circle",
            Curve3::circle(
                at(0.0, 0.0, 0.6 * k),
                Vec3::unit_z(),
                geom_core::Size::fixture(0.8 * k),
                Vec3::unit_x(),
            ),
            ball.clone(),
            (0.0, TAU),
        ),
        (
            "sphere × tilted great circle",
            Curve3::circle(at(0.0, 0.0, 0.0), tilt, geom_core::Size::fixture(k), side),
            ball,
            (0.0, TAU),
        ),
        (
            "plane × circle",
            Curve3::circle(
                at(0.1, 0.2, 0.3) + side * k,
                tilt,
                geom_core::Size::fixture(k),
                side,
            ),
            plane,
            (0.0, TAU),
        ),
    ]
}

/// **The closed-form readings are needed exactly where the enclosure
/// alone refuses** (the retirement gate of the reader's first stage):
/// at `ε` 1e-12, on each placement, the lying carriers whose limb 2
/// enclosure alone refuses at the kernel's limit (`f64`) or stalls
/// (`Interval`) while the reader answers *within* through a closed form
/// are exactly those a row names as kept, and those neither reads are
/// exactly those it names as neither, at each scalar. A closed form
/// retires once no row keeps it; a row whose sets move goes red, either
/// way. The torus's composite is posed per span
/// (`geom_core::canonical_form::TorusPose`): its equators, read on
/// quarter-turn spans, stay the closed forms'
/// (`work/splice/the-torus-composite-on-a-long-span-is-anchored-far-from-its-points.md`).
#[test]
fn the_closed_forms_answer_where_the_enclosure_alone_refuses() {
    let band = Band::linear_at(Tol::witness(), 1e-12).unwrap();
    let origin = Vec3::new(0.0, 0.0, 0.0);
    const OUT: &str = "torus × outer equator";
    const IN: &str = "torus × inner equator";
    const SPHERE: &str = "sphere × tilted great circle";
    const SMALL: &str = "sphere × small circle";
    const PLANE: &str = "plane × circle";
    const MERIDIAN: &str = "torus × meridian";
    // (placement, [kept at f64, at Interval], [neither at f64, at Interval])
    let rows: [Needed; 9] = [
        ((origin, 5.0, 0.012), [&[], &[]], [&[], &[]]),
        // The outer equator's enclosure answers alone: the carrier net
        // expands the circle about each node from the polynomial along it.
        (
            (origin, 200.0, 0.3),
            [&[IN, SPHERE], &[IN, SPHERE]],
            [&[], &[]],
        ),
        (
            (Vec3::new(900.0, -900.0, 900.0), 90.0, 0.3),
            [&[], &[]],
            [&[], &[]],
        ),
        // Three kilometres out, the ring's meridian is under the
        // carrier's own width there and above the band, so its enclosure
        // alone refuses (below). The closed form keeps it, at `f64` and at
        // `Interval`, since ONEROUND PR 11570 took the meridian deviation's
        // hand rounding charge off (it holds the admission floor, at 2.3 of
        // its 32·u·D); at `Interval` neither stage reads the outer equator.
        (
            (Vec3::new(3000.0, -3000.0, 3000.0), 450.0, 0.3),
            [
                &[OUT, IN, MERIDIAN, SMALL, SPHERE],
                &[IN, MERIDIAN, SMALL, SPHERE],
            ],
            [&[], &[OUT]],
        ),
        (
            (Vec3::new(700.0, 700.0, -700.0), 200.0, 0.005),
            [&[SPHERE], &[SPHERE]],
            [&[], &[]],
        ),
        // At `Interval` the plane's circle answers by its enclosure alone,
        // here and at the placements `(3, −3, 3)` km and `(20, 20, 0)` km:
        // the plane's chart is read on its stored frame, the enclosure of
        // the rotation it holds.
        (
            (origin, 450.0, 1e-4),
            [&[OUT, IN, SMALL, SPHERE], &[OUT, IN, SMALL, SPHERE]],
            [&[], &[]],
        ),
        (
            (origin, 90.0, 0.9),
            [
                &["torus × coaxial", MERIDIAN],
                &["torus × coaxial", MERIDIAN],
            ],
            [&[], &[]],
        ),
        (
            (Vec3::new(5000.0, -5000.0, 5000.0), 1000.0, 1e-5),
            [&[OUT, IN, SMALL, SPHERE, PLANE], &[SMALL, SPHERE]],
            [&[], &[OUT, IN, PLANE]],
        ),
        // Twenty kilometres out the equators' enclosures answer alone, at
        // `Interval` too, where neither stage read them before the
        // carrier net expanded a circle from the polynomial along it.
        (
            (Vec3::new(2e4, 2e4, 0.0), 300.0, 1e-5),
            [&[SPHERE], &[SPHERE]],
            [&[], &[]],
        ),
    ];
    let iv = <Interval as Real>::from_f64;
    for ((o, k, thinness), kept, neither) in rows {
        let mut found: [[Vec<&str>; 2]; 2] = Default::default();
        for (label, c, s, p) in needed(o, k, thinness) {
            let (ci, si, pi) = (
                c.fixture_at(geom_core::lift::Embed),
                s.fixture_at(geom_core::lift::Embed),
                (iv(p.0), iv(p.1)),
            );
            let readings = [
                (
                    enclosure(&c, p, &s, band),
                    read(&c, p, &s, Limb2Locus::Carrier, band),
                ),
                (
                    enclosure(&ci, pi, &si, band),
                    read(&ci, pi, &si, Limb2Locus::Carrier, band),
                ),
            ];
            for (at, (alone, reader)) in readings.into_iter().enumerate() {
                let limit = match at {
                    0 => matches!(alone, Err(AnalyticRung3Refusal::KernelLimit { .. })),
                    _ => matches!(alone, Err(AnalyticRung3Refusal::Stalled { .. })),
                };
                assert!(
                    alone.is_ok() || limit,
                    "{label} at {o:?}, radius {k}, tube {thinness}, scalar {at}: the enclosure alone {alone:?}"
                );
                match (limit, reader) {
                    (false, got) => assert!(
                        matches!(got, Ok(BandReading::Within { .. })),
                        "{label} at {o:?}, radius {k}: the reader where the enclosure answers, \
                         {got:?}"
                    ),
                    (true, Ok(BandReading::Within { .. })) => found[0][at].push(label),
                    (true, _) => found[1][at].push(label),
                }
            }
        }
        for at in 0..2 {
            let tag = format!("at {o:?}, radius {k}, tube {thinness}, scalar {at}");
            assert_eq!(found[0][at], kept[at], "{tag}: kept by a closed form");
            assert_eq!(found[1][at], neither[at], "{tag}: read by neither");
        }
    }
    // The 450 m ring's meridian three kilometres out, which the enclosure
    // alone does not read: limb 2's bound there is under the carrier's own
    // width.
    let far = needed(Vec3::new(3000.0, -3000.0, 3000.0), 450.0, 0.3);
    let (_, c, s, p) = far.iter().find(|row| row.0 == "torus × meridian").unwrap();
    let alone = enclosure(c, *p, s, band);
    assert!(
        matches!(alone, Err(AnalyticRung3Refusal::KernelLimit { bound, width, .. }) if bound < width),
        "the far meridian's bound is under its width: {alone:?}"
    );
}

/// The reader's third stage alone: limb 2's enclosure on the carrier
/// locus, decided.
// bounds: within-band — PR 7898 (2026-11-30), the within-band reader: the rows reading limb 2 alone
// at the reader's bound
fn enclosure<T: geom_core::Decide + geom_core::Bounds + geom_core::CertifiedEnclosure>(
    c: &Curve3<T>,
    p: (T, T),
    s: &Surface<T>,
    band: Band,
) -> Result<geom_core::MarginDiag, AnalyticRung3Refusal> {
    crate::edge_nurbs::limb2(
        c,
        p,
        s,
        crate::pcurve_cache::limb2_offset_sup(c, p, s, Limb2Locus::Carrier, band),
        band,
    )
}

/// **A measured miss is asked one question at a point scalar and at an
/// enclosure**: whether the distance measured at a break shows a miss
/// (`SectionLimbRead::HullValue`), and nothing of the bound over the
/// span. Where the miss is shown the two records are one, so an `f64` witness
/// and its replay on the zero-width box at its point do not part here. In the
/// gap neither is a witness: both escalate on the value, and the point scalar's
/// record holds beside it that the floor showed no miss.
///
/// A polyline zigzags off the plane `z = 0`, on it at every eighth and
/// `h` off it halfway between, so that no fixed point of the reader's
/// second stage sees `h` and the reader reaches the enclosure too. `h`
/// lies past the band or in its gap. Red where either scalar states the
/// bound beside the value, or in its place.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, assertion: the row reads the log a reading leaves, held as a value"
)]
fn a_measured_miss_states_one_decision_at_both_scalars() {
    use crate::pcurve_cache::projected::Offset;
    use crate::ssi::certify::SectionLimbRead;

    /// Whether the rounds stopped on a break with the bound read, limb 2's
    /// ending there, what it logged, and the reader's own ending.
    // bounds: within-band — PR 7898 (2026-11-30), the within-band reader: the rows reading limb 2
    // alone at the reader's bound
    fn told<T: geom_core::Decide + geom_core::Bounds + geom_core::CertifiedEnclosure>(
        c: &Curve3<T>,
        p: (T, T),
        s: &Surface<T>,
        band: Band,
    ) -> (bool, &'static str, geom_core::k_stats::Recorded, bool) {
        let offset = crate::pcurve_cache::limb2_offset_sup(c, p, s, Limb2Locus::Carrier, band);
        let on_a_break = matches!(
            offset.as_ref().unwrap().offset,
            Offset::Miss { bound: Ok(_), .. }
        );
        let (ending, log) =
            geom_core::k_stats::detached(|| crate::edge_nurbs::limb2(c, p, s, offset, band));
        let ending = match ending {
            Err(AnalyticRung3Refusal::Limb { .. }) => "off",
            Err(AnalyticRung3Refusal::Escalated {
                limb: crate::Rung3Limb::HullValue,
                ..
            }) => "gap",
            _ => "other",
        };
        let reader = match read(c, p, s, Limb2Locus::Carrier, band) {
            Ok(BandReading::Off { .. }) => ending == "off",
            Err(BandRefusal::Gap(_)) => ending == "gap",
            _ => false,
        };
        (on_a_break, ending, log.recorded().clone(), reader)
    }

    let band = Band::linear(Tol::witness()).unwrap();
    let plane = Surface::Plane {
        frame: fr(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let iv = <Interval as Real>::from_f64;
    for (h, ending) in [
        (4.0 * band.escalate(), "off"),
        (0.5 * (band.zero() + band.escalate()), "gap"),
    ] {
        let at = |i: u32| f64::from(i) / 16.0;
        let mut knots = vec![0.0];
        knots.extend((0..=16).map(at));
        knots.push(1.0);
        let control = (0..=16)
            .map(|i| Point3::new(at(i), 0.0, if i % 2 == 1 { h } else { 0.0 }))
            .collect();
        let net = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 1).unwrap(),
            control,
            vec![1.0; 17],
        )
        .unwrap();
        let c = Curve3::Nurbs(std::sync::Arc::new(net));
        let point = told(&c, (0.0, 1.0), &plane, band);
        let enclosure = told(
            &c.fixture_at(geom_core::lift::Embed),
            (iv(0.0), iv(1.0)),
            &plane.fixture_at(geom_core::lift::Embed),
            band,
        );
        let value = SectionLimbRead::HullValue.erased();
        for (scalar, (on_a_break, told, log, reader)) in [("f64", &point), ("Interval", &enclosure)]
        {
            let tag = format!("{h:e} off at {scalar}: {log:?}");
            assert!(on_a_break, "{tag}: the rounds stop on a break");
            assert_eq!(*told, ending, "{tag}");
            assert!(
                reader,
                "{tag}: the reader reaches the limb and ends as it does"
            );
            let asked: Vec<_> = (log.verdicts.iter().map(|v| v.predicate))
                .chain(log.escalations.iter().map(|e| e.predicate()))
                .collect();
            // At a point the floor is asked whether it shows a miss, and one in
            // the gap that shows none escalates on itself: its answer and its
            // escalation. An enclosure is asked for one sign.
            let short = scalar == "f64" && ending == "gap";
            let want: &[_] = if short { &[value, value] } else { &[value] };
            assert_eq!(asked, want, "{tag}");
            if ending == "gap" {
                assert_eq!(log.escalations.len(), 1, "{tag}");
            }
        }
        if ending == "gap" {
            let read = crate::pcurve_cache::limb2_offset_sup(
                &c,
                (0.0, 1.0),
                &plane,
                Limb2Locus::Carrier,
                band,
            );
            let got = crate::edge_nurbs::limb2(&c, (0.0, 1.0), &plane, read, band);
            let Err(AnalyticRung3Refusal::Escalated { cause, .. }) = got else {
                unreachable!("told as the gap above: {got:?}");
            };
            assert!(cause.in_band() && !cause.may_be_zero(), "{cause:?}");
            assert!(
                matches!(
                    cause.margin.diagnostic_f64_for_error_text(),
                    geom_core::ErrorTextReading::Value(at) if (at - h).abs() <= 1e-6 * h
                ),
                "the escalation reads {h:e}: {cause:?}"
            );
        } else {
            assert_eq!(point.2.verdicts, enclosure.2.verdicts, "{h:e} off");
        }
    }
}

/// **A coaxial circle a gap off its torus is not read within**: its
/// constant residual sits in the band's gap, so stage (a) reads it
/// neither on nor off and hands on, and the reader does not answer
/// within (here a later stage reads the gap). Red under a stage (a)
/// that reads an in-band torus shape as within.
#[test]
fn a_coaxial_circle_a_gap_off_its_torus_is_not_read_within() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (big, small, h) = (2.0_f64, 0.7_f64, 0.3_f64);
    let s = torus_at(Point3::origin(), big, small);
    for d in [
        0.5 * (band.zero() + band.escalate()),
        -0.5 * (band.zero() + band.escalate()),
    ] {
        let rad = big + (small * small - h * h).sqrt() + d;
        let c = Curve3::circle(
            Point3::new(0.0, 0.0, h),
            Vec3::unit_z(),
            geom_core::Size::fixture(rad),
            Vec3::unit_x(),
        );
        assert!(
            super::closed_form_lies(&Span::new(&c, (0.0, TAU)), &s, band).is_none(),
            "stage (a) at {d:e}"
        );
        let got = read(&c, (0.0, TAU), &s, Limb2Locus::Carrier, band);
        assert!(
            !matches!(got, Ok(BandReading::Within { .. })),
            "the reader at {d:e}: {got:?}"
        );
    }
}

/// **A line above or below its plane over a box is not read within**: `h`
/// off it, `h` over a box that ends at 0. The bound on its distance and
/// its residual are readings of `|h|` and of `h`, which meet at 0 alone on
/// one side. Red where a margin's bound is met with its identity's
/// enclosure (`Decide::free_identity`).
#[test]
fn a_line_off_its_plane_over_a_box_ending_on_it_is_not_read_within() {
    use geom_core::{Interval, ParamSymbol, Sym, SymBudget, SymRules};
    type S = Sym<Interval>;
    let band = Band::linear(Tol::witness()).unwrap();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for (lo, hi) in [(-1.0e-4, 0.0), (0.0, 1.0e-4)] {
        let (got, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
            let k = S::from_f64;
            let h = S::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
            let plane = Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(k(0.0), k(0.0), k(0.0)),
                    Vec3::new(k(0.0), k(0.0), k(1.0)),
                    Vec3::new(k(1.0), k(0.0), k(0.0)),
                ),
            };
            let line = Curve3::Line(geom::Line {
                origin: Point3::new(k(0.0), k(0.0), h),
                dir: geom_core::UnitVec3::exact_x(),
            });
            let span = (k(0.0), k(1.0));
            crate::within_band::read(&line, span, &plane, Limb2Locus::Carrier, band)
        });
        assert!(
            matches!(
                got,
                Err(BandRefusal::Limit(AnalyticRung3Refusal::Stalled { .. }))
            ),
            "{lo}..{hi}: {got:?}"
        );
    }
}
