//! Rows of the within-band reader ([`super::read`]) and of the pose's
//! `Lies`, which is the reader's.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

use geom::{Curve3, Surface};
use geom_core::{Band, Dual64, Interval, Point3, Real, Sign, Tol, Vec3};

use super::{BandReading, read};
use crate::AnalyticRung3Refusal;
use crate::curve_face::{Pose, PoseRefusal, pose};
use crate::curve_pair::Span;
use crate::pcurve_cache::Limb2Locus;

const TAU: f64 = core::f64::consts::TAU;

fn fr(o: Point3<f64>, a: Vec3<f64>, u: Vec3<f64>) -> geom::Frame<f64> {
    geom::Frame::new(o, a, u)
}

fn torus_at(o: Point3<f64>, big: f64, small: f64) -> Surface<f64> {
    Surface::Torus {
        frame: fr(o, Vec3::unit_z(), Vec3::unit_x()),
        major_radius: big,
        minor_radius: small,
    }
}

/// A Villarceau circle of the ring `(big, small)` about `o`: radius
/// `big`, centred `small` along `y`, in the bitangent plane tilted
/// `asin(small/big)` off the midplane.
fn villarceau(o: Point3<f64>, big: f64, small: f64) -> Curve3<f64> {
    let tilt = (small / big).asin();
    let m = Vec3::new(-tilt.sin(), 0.0, tilt.cos());
    let u = Vec3::new(tilt.cos(), 0.0, tilt.sin());
    Curve3::circle(o + Vec3::new(0.0, small, 0.0), m, big, u)
}

/// What a run decided, in order: each verdict's predicate and sign.
fn trail<R>(work: impl FnOnce() -> R) -> (R, Vec<(&'static str, Sign)>) {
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
        Ok(Pose::Lies) => "Lies".into(),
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
    let (cd, sd) = (c.map_scalar(dual), s.map_scalar(geom_core::lift::Embed));
    let (at_dual, dual_trail) = trail(|| class(&cd, (dual(0.0), dual(TAU)), &sd, band));
    assert_eq!(base, "Lies", "the base pose");
    assert_eq!(at_dual, base, "the dual's pose is its base's");
    assert_eq!(dual_trail, base_trail, "the dual decides as its base did");
    assert!(
        base_trail
            .iter()
            .any(|&(p, s)| p == "within_band" && s == Sign::Zero),
        "the reader read the circle within the band: {base_trail:?}"
    );
    let iv = <Interval as Real>::from_f64;
    let at_interval = class(
        &c.map_scalar(iv),
        (iv(0.0), iv(TAU)),
        &s.map_scalar(geom_core::lift::Embed),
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
            radius,
            radius / cut.cos(),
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
            0.7,
            0.2,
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
        0.9,
        Vec3::unit_y(),
    );
    let start = std::time::Instant::now();
    let (got, decided) = trail(|| read(&c, (0.0, TAU), &s, Limb2Locus::Carrier, band));
    let took = start.elapsed();
    assert!(matches!(got, Ok(BandReading::Off { .. })), "{got:?}");
    assert!(
        super::measured_miss(&c, (0.0, TAU), &s, band).is_some(),
        "the second stage reads the miss alone"
    );
    assert_eq!(
        decided,
        [("within_band", Sign::Positive)],
        "the trail is the reader's answer"
    );
    println!("the measured miss ruled the crossing circle out in {took:?}");
}

/// **A thin ring's Villarceau circle at `ε` 1e-12 refuses at the
/// kernel's limit**, as its own arm and never in band: no closed form
/// reads it, and limb 2's bound stops above the band (`f64`) or its
/// enclosure stalls (`Interval`) on a ring of tube 0.06 about 5.
#[test]
fn a_thin_rings_villarceau_circle_refuses_at_the_kernel_limit() {
    let band = Band::linear_at(Tol::witness(), 1e-12).unwrap();
    let (s, c) = (
        torus_at(Point3::origin(), 5.0, 0.06),
        villarceau(Point3::origin(), 5.0, 0.06),
    );
    let at_f64 = pose(&Span::new(&c, (0.0, TAU)), &s, band).map_err(|u| u.why);
    assert!(
        matches!(
            at_f64,
            Err(PoseRefusal::KernelLimit(
                AnalyticRung3Refusal::KernelLimit { .. }
            ))
        ),
        "f64: {at_f64:?}"
    );
    let iv = <Interval as Real>::from_f64;
    let (ci, si) = (c.map_scalar(iv), s.map_scalar(geom_core::lift::Embed));
    let at_interval = pose(&Span::new(&ci, (iv(0.0), iv(TAU))), &si, band).map_err(|u| u.why);
    assert!(
        matches!(
            at_interval,
            Err(PoseRefusal::KernelLimit(
                AnalyticRung3Refusal::Stalled { .. }
            ))
        ),
        "Interval: {at_interval:?}"
    );
}

/// A labelled lying carrier, its surface and its span.
type Lying = (&'static str, Curve3<f64>, Surface<f64>, (f64, f64));

/// A placement (origin, radius, tube ratio), the carriers there whose
/// closed form is needed at `f64`, and those needed at `Interval`.
type Needed = (
    (Vec3<f64>, f64, f64),
    &'static [&'static str],
    &'static [&'static str],
);

/// **Where a closed form reads `Lies` and the enclosure alone refuses**,
/// at `ε` 1e-12: the measured rows that keep each closed-form reading in
/// the reader's first stage. A ring placed at `o` of radius `k` and tube
/// `k·thin`, a sphere of radius `k` about `o`, and a circle of radius `k`
/// in a tilted plane through `o`.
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
            "torus × coaxial",
            Curve3::circle(at(0.0, 0.0, small), Vec3::unit_z(), big, Vec3::unit_x()),
            ring.clone(),
            (0.0, TAU),
        ),
        (
            "torus × meridian",
            Curve3::circle(at(big, 0.0, 0.0), Vec3::unit_y(), small, Vec3::unit_x()),
            ring,
            (0.0, TAU),
        ),
        (
            "sphere × small circle",
            Curve3::circle(
                at(0.0, 0.0, 0.6 * k),
                Vec3::unit_z(),
                0.8 * k,
                Vec3::unit_x(),
            ),
            ball.clone(),
            (0.0, TAU),
        ),
        (
            "sphere × tilted great circle",
            Curve3::circle(at(0.0, 0.0, 0.0), tilt, k, side),
            ball,
            (0.0, TAU),
        ),
        (
            "plane × circle",
            Curve3::circle(at(0.1, 0.2, 0.3) + side * k, tilt, k, side),
            plane,
            (0.0, TAU),
        ),
    ]
}

/// **The closed-form readings are needed where the enclosure alone
/// refuses** (the retirement gate of the reader's first stage,
/// `work/shell/the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding.md`):
/// at `ε` 1e-12, on each of these lying carriers, the first stage reads
/// the carrier on its surface while limb 2's enclosure alone refuses at
/// the kernel's limit (`f64`) or stalls (`Interval`), and the reader
/// answers *within*. A pair this row stops finding refused by the
/// enclosure is one whose closed form no measured row keeps.
#[test]
fn the_closed_forms_answer_where_the_enclosure_alone_refuses() {
    let band = Band::linear_at(Tol::witness(), 1e-12).unwrap();
    let thin = (Vec3::new(0.0, 0.0, 0.0), 5.0, 0.012);
    let big = (Vec3::new(0.0, 0.0, 0.0), 200.0, 0.3);
    let edge = (Vec3::new(900.0, -900.0, 900.0), 90.0, 0.3);
    // Three kilometres out: at 500 m limb 2's enclosure alone came to
    // certify the plane's circle at `Interval` with main at `ca6b6414cf`;
    // here it still stalls, as do the spheres' and the torus's at both
    // scalars, and the reader answers each within (measured).
    let edgeb = (Vec3::new(3000.0, -3000.0, 3000.0), 450.0, 0.3);
    let edget = (Vec3::new(700.0, 700.0, -700.0), 200.0, 0.005);
    // (placement, the carriers needed at f64, those needed at Interval)
    let rows: [Needed; 5] = [
        (
            thin,
            &["torus × coaxial", "torus × meridian"],
            &["torus × coaxial", "torus × meridian"],
        ),
        (
            big,
            &[
                "sphere × tilted great circle",
                "torus × coaxial",
                "torus × meridian",
            ],
            &[
                "sphere × tilted great circle",
                "torus × coaxial",
                "torus × meridian",
            ],
        ),
        (edge, &["torus × coaxial"], &["torus × coaxial"]),
        (
            edgeb,
            &[
                "sphere × small circle",
                "sphere × tilted great circle",
                "torus × coaxial",
            ],
            &[
                "sphere × small circle",
                "sphere × tilted great circle",
                "torus × coaxial",
                "plane × circle",
            ],
        ),
        (
            edget,
            &["sphere × tilted great circle", "torus × coaxial"],
            &["sphere × tilted great circle", "torus × coaxial"],
        ),
    ];
    let iv = <Interval as Real>::from_f64;
    for ((o, k, thinness), at_f64, at_interval) in rows {
        for (label, c, s, p) in needed(o, k, thinness) {
            let tag = format!("{label} at {o:?}, radius {k}, tube {thinness}");
            if at_f64.contains(&label) {
                let alone = enclosure(&c, p, &s, band);
                assert!(
                    matches!(alone, Err(AnalyticRung3Refusal::KernelLimit { .. })),
                    "f64 {tag}: the enclosure alone, {alone:?}"
                );
                let got = read(&c, p, &s, Limb2Locus::Carrier, band);
                assert_eq!(got, Ok(BandReading::Within), "f64 {tag}: the reader");
            }
            if at_interval.contains(&label) {
                let (ci, si, pi) = (
                    c.map_scalar(iv),
                    s.map_scalar(geom_core::lift::Embed),
                    (iv(p.0), iv(p.1)),
                );
                let alone = enclosure(&ci, pi, &si, band);
                assert!(
                    matches!(alone, Err(AnalyticRung3Refusal::Stalled { .. })),
                    "Interval {tag}: the enclosure alone, {alone:?}"
                );
                let got = read(&ci, pi, &si, Limb2Locus::Carrier, band);
                assert_eq!(got, Ok(BandReading::Within), "Interval {tag}: the reader");
            }
        }
    }
}

/// The reader's third stage alone: limb 2's enclosure on the carrier
/// locus, decided.
fn enclosure<T: geom_core::Decide + geom_core::Bounds + geom_core::CertifiedEnclosure>(
    c: &Curve3<T>,
    p: (T, T),
    s: &Surface<T>,
    band: Band,
) -> Result<(), AnalyticRung3Refusal> {
    crate::edge_nurbs::limb2(
        c,
        p,
        s,
        crate::pcurve_cache::limb2_offset_sup(c, p, s, Limb2Locus::Carrier, band),
        crate::edge_nurbs::line_plane_ends(c, p, s),
        band,
    )
}

/// REVIEW PROBE: stage (a) at f64 against stage (b)'s certified miss.
#[test]
#[ignore = "review probe"]
fn review_probe_stage_a_against_certified_miss() {
    let mut hits = 0;
    let mut tried = 0;
    let (mut na, mut nb) = (0, 0);
    for eps in [1e-12_f64, 1e-9] {
        let band = Band::linear_at(Tol::witness(), eps).unwrap();
        for x in [1e2_f64, 1e3, 1e4, 1e5, 1e6, 1e7, 3e7, 1e8] {
            for (big, small) in [(5.0_f64, 1.0_f64), (200.0, 60.0), (0.5, 0.1)] {
                for k in 0..400 {
                    let d = eps * (0.5 + 0.37 * f64::from(k)) * (x / 1e3).max(1.0) * 1e-1;
                    let h = small * 0.3;
                    let o = Point3::new(x, -0.7 * x, 0.3 * x);
                    let s = torus_at(o, big, small);
                    let rad = big + (small * small - h * h).sqrt() + d;
                    let c = Curve3::circle(o + Vec3::new(0.0, 0.0, h), Vec3::unit_z(), rad, Vec3::unit_x());
                    tried += 1;
                    let a = super::closed_form_lies(&Span::new(&c, (0.0, TAU)), &s, band);
                    let b = super::measured_miss(&c, (0.0, TAU), &s, band);
                    na += usize::from(a); nb += usize::from(b.is_some());
                    if a && b.is_some() {
                        hits += 1;
                        if hits <= 8 {
                            println!("CONTRADICTION eps {eps:e} x {x:e} R {big} r {small} d {d:e}: stage (a) within, stage (b) off {b:?}");
                        }
                    }
                }
            }
        }
    }
    println!("tried {tried}, stage a within {na}, stage b off {nb}, contradictions {hits}");
}

/// REVIEW: a coaxial circle a gap off its torus is never read within by
/// stage (a): its constant residual straddles the band, so the stage
/// hands on and a later stage answers (here, the gap). Kills a stage (a)
/// that reads an in-band torus shape as within.
#[test]
fn review_a_coaxial_circle_a_gap_off_its_torus_is_not_read_within() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (big, small, h) = (2.0_f64, 0.7_f64, 0.3_f64);
    let s = torus_at(Point3::origin(), big, small);
    for d in [
        0.5 * (band.zero() + band.escalate()),
        -0.5 * (band.zero() + band.escalate()),
    ] {
        let rad = big + (small * small - h * h).sqrt() + d;
        let c = Curve3::circle(Point3::new(0.0, 0.0, h), Vec3::unit_z(), rad, Vec3::unit_x());
        assert!(
            !super::closed_form_lies(&Span::new(&c, (0.0, TAU)), &s, band),
            "stage (a) at {d:e}"
        );
        let got = read(&c, (0.0, TAU), &s, Limb2Locus::Carrier, band);
        assert_ne!(got, Ok(BandReading::Within), "the reader at {d:e}");
        println!("offset {d:e}: {got:?}");
    }
}

/// REVIEW PROBE: a line lying in a plane, far out, at eps 1e-12.
#[test]
#[ignore = "review probe"]
fn review_probe_a_line_in_a_plane() {
    let band = Band::linear_at(Tol::witness(), 1e-12).unwrap();
    let tilt = Vec3::new(0.3, -0.4, 0.866).normalize();
    let side = Vec3::unit_x().cross(tilt).normalize();
    for x in [0.0_f64, 300.0, 1000.0] {
        for len in [1.0_f64, 100.0, 1000.0] {
            let o = Point3::new(x, -x, x);
            let plane = Surface::Plane { frame: fr(o, tilt, side) };
            let line = Curve3::line(o + side * 0.3, geom_core::UnitVec3::squared(side));
            let got = class(&line, (0.0, len), &plane, band);
            let iv = <Interval as Real>::from_f64;
            let gi = class(&line.map_scalar(iv), (iv(0.0), iv(len)), &plane.map_scalar(geom_core::lift::Embed), band);
            println!("line in plane at {x} len {len}: f64 {got}, Interval {gi}");
        }
    }
}
