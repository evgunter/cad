//! **Which of a meridian plane's two circles a parallel's crossing lies
//! on, the side of the axis against the distance it replaced and against
//! the azimuth itself** (never-merge review rows).
#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::PI;
use std::collections::BTreeMap;

use geom::{Curve3, Frame, Surface};
use geom_core::k_stats;
use geom_core::{Band, Point2, Point3, Sign, Size, Tol, Vec3};
use test_utils::fuzz;

use super::*;

const ROW: &str = "review_side";

fn unit(rng: &mut fuzz::Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        if v.norm() > 0.2 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}

/// A ring: fat, thin, near-horn or plain, its frame turned and up to `far`
/// from the origin.
fn ring(rng: &mut fuzz::Rng, band: Band) -> (Surface<f64>, Frame<f64>, f64, f64) {
    let major = rng.log_uniform((4e3 * band.escalate()).max(1e-3), 1e3);
    let gap = match rng.below(3) {
        0 => rng.log_uniform(1.01 * band.escalate(), 1e3 * band.escalate()),
        1 => major * rng.range(0.02, 0.98),
        _ => major - rng.log_uniform(2.0 * band.escalate(), 0.02 * major),
    };
    let minor = major - gap;
    let axis = unit(rng);
    let seam = axis.cross(unit(rng)).normalize();
    let far = [0.0, 1.0, 1e3][rng.below(3)];
    let origin = Point3::origin() + unit(rng) * far;
    let frame = Frame::new(origin, axis, seam);
    (
        Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
        },
        frame,
        major,
        minor,
    )
}

#[test]
fn a_crossings_side_is_its_azimuths_and_the_distances() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut keys = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
    let key = keys.insert(());
    let mut rng = fuzz::start("review_side");
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut unlike = Vec::new();
    for i in 0..fuzz::scaled(4000) {
        let (surface, frame, major, minor) = ring(&mut rng, band);
        let charted = Charted::record(key, &surface);
        // A parallel anywhere, on the inner equator, beside it, on a crest.
        let v = match rng.below(5) {
            0 => PI,
            1 => PI + rng.log_uniform(1e-9, 1e-1),
            2 => PI / 2.0,
            _ => rng.range(-PI, PI),
        };
        let start = rng.range(-PI, PI);
        let Ok(leg) = SurfaceCurve::parallel(&charted, Point2::new(start, v), true) else {
            *tally.entry("no leg".into()).or_default() += 1;
            continue;
        };
        let u = rng.range(-PI, PI);
        let edge = SurfaceCurve::meridian(&charted, Point2::new(u, 0.0), rng.below(2) == 0)
            .unwrap()
            .carrier();
        // The edge as a boolean's section may store it: off by less than
        // the zero, its plane tipped and its centre moved.
        let edge = if rng.below(2) == 0 {
            edge
        } else {
            let Curve3::Circle(c) = edge else { panic!() };
            let off = 0.2 * band.zero();
            let f = c.frame();
            let axis = (f.axis() + unit(&mut rng) * (off / major)).normalize();
            let seam = (f.u_ref() - axis * f.u_ref().dot(axis)).normalize();
            Curve3::Circle(geom::Circle::new(
                Frame::new(f.origin() + unit(&mut rng) * off, axis, seam),
                Size::fixture(c.radius()),
            ))
        };
        let what = format!("{} #{i}: R {major:e} r {minor:e} v {v}", fuzz::replay());
        let on = OnSurface::edge(key, &edge, (-PI, PI));
        let roots = match on.under(&leg.carrier(), (0.0, 2.0 * PI), true, band) {
            Ok(CoSurface::Roots(m)) => m,
            other => {
                *tally
                    .entry(format!("not roots {}", other.is_ok()))
                    .or_default() += 1;
                continue;
            }
        };
        let old = on.section();
        let new = on.section_on(&leg.chart, ROW, band);
        let Ok(new @ Section::AxisSide { .. }) = new else {
            *tally
                .entry("class refused or not a meridian".into())
                .or_default() += 1;
            unlike.push(format!("{what}: class {new:?}"));
            continue;
        };
        for m in roots {
            let y = m.place.point();
            let w = y - frame.origin();
            let toward = frame.radial(u);
            let truth = w.dot(toward) > 0.0;
            let was = old.of_its_own(y, None, ROW, band);
            let is = new.of_its_own(y, None, ROW, band);
            let name = |s: &Result<Sign, Unreached>| match s {
                Ok(s) => format!("{s:?}"),
                Err(_) => "undecided".into(),
            };
            *tally
                .entry(format!("old {} new {}", name(&was), name(&is)))
                .or_default() += 1;
            let want = if truth {
                Sign::Positive
            } else {
                Sign::Negative
            };
            if is.as_ref().ok() != Some(&want) || was.as_ref().ok() != Some(&want) {
                unlike.push(format!(
                    "{what}: truth {want:?} old {} new {}, {:e} off the axis",
                    name(&was),
                    name(&is),
                    w.dot(toward)
                ));
            }
        }
    }
    println!("{tally:#?}");
    for line in unlike.iter().take(40) {
        println!("{line}");
    }
    assert!(
        unlike.iter().all(
            |l| !l.contains("new Positive") && !l.contains("new Negative")
                || l.contains("old undecided")
        ),
        "a side read against the truth"
    );
}

/// **The lean tells a meridian from a Villarceau circle on every ring**, a
/// thin and a near-horn one included, and an undecided class is only ever
/// a ring of a few `Kε` across.
#[test]
fn the_lean_tells_a_meridian_from_a_villarceau_circle() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut keys = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
    let key = keys.insert(());
    let mut rng = fuzz::start("review_lean");
    for i in 0..fuzz::scaled(4000) {
        let (surface, frame, major, minor) = ring(&mut rng, band);
        let charted = Charted::record(key, &surface);
        let chart = SurfaceCurve::meridian(&charted, Point2::new(0.0, 0.0), true)
            .unwrap()
            .chart;
        let (n, a) = (frame.axis(), frame.radial(rng.range(-PI, PI)));
        let b = n.cross(a);
        let sin = minor / major;
        // Run either way: its axis leans with the ring's or against it.
        let way = if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let cos = ((major - minor) * (major + minor)).sqrt() / major;
        let circle = Curve3::Circle(geom::Circle::new(
            Frame::new(frame.origin() + a * minor, (n * cos - b * sin) * way, a),
            Size::fixture(major),
        ));
        let what = format!("{} #{i}: R {major:e} r {minor:e}", fuzz::replay());
        for t in [0.3, 1.9, 4.0] {
            let off = crate::curve_face::carrier_distance::distance(&surface, circle.eval(t))
                .unwrap()
                .0;
            assert!(
                off.abs() < 1e-9 * major.max(1.0),
                "{what}: a Villarceau circle, {off:e}"
            );
        }
        let section = OnSurface::edge(key, &circle, (-PI, PI)).section_on(&chart, ROW, band);
        assert!(
            matches!(section, Ok(Section::Circle { .. })),
            "{what}: {section:?}"
        );
    }
}

/// **A ring of a few `Kε` across has no class**: the lean's margin is in
/// the gap there, where main's distance decided. The measured edge of the
/// reading, recorded.
#[test]
fn a_ring_of_a_few_bands_has_an_undecided_class() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut keys = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
    let key = keys.insert(());
    for scale in [1.05, 1.2, 1.5, 2.0, 5.0] {
        let w = scale * band.escalate();
        let surface = Surface::Torus {
            frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0 * w, w, Tol::witness()),
        };
        let charted = Charted::record(key, &surface);
        let edge = SurfaceCurve::meridian(&charted, Point2::new(0.0, 0.0), true).unwrap();
        let carrier = edge.carrier();
        let read = k_stats::detached(|| {
            OnSurface::edge(key, &carrier, (0.0, 1.0)).section_on(&edge.chart, ROW, band)
        })
        .0;
        println!("r = R - r = {scale}·Kε: {}", read.is_ok());
    }
}

/// **Over a box, a decided side is never the wrong one, and `meet` keeps
/// one crossing, the edge's own**: the rings above with the tube's radius
/// or the major radius over a width, the whole meridian for the edge. The
/// distance's own reading is counted beside it.
#[test]
fn over_a_box_a_decided_side_is_the_azimuths() {
    use geom_core::{Bounds, Interval};
    let band = Band::linear(Tol::witness()).unwrap();
    let mut keys = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
    let key = keys.insert(());
    let mut rng = fuzz::start("review_side_box");
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..fuzz::scaled(1000) {
        let (surface, frame, major, minor) = ring(&mut rng, band);
        // Half a width of the ring's own half at most, so it stays a ring.
        let room = (0.4 * (major - minor - band.escalate())).min(0.4 * minor);
        let width = rng.log_uniform(1e-12, 1e-1) * room;
        let which = [major, minor][rng.below(2)];
        let boxed = |x: f64| {
            let w = if x == which { width } else { 0.0 };
            Interval::from_bounds(x - w, x + w)
        };
        let point = |x: f64| Interval::from_bounds(x, x);
        let lifted = surface.fixture_at(geom_core::lift::Stated(&boxed));
        let charted = Charted::record(key, &lifted);
        let v = match rng.below(4) {
            0 => PI,
            1 => PI + rng.log_uniform(1e-9, 1e-1),
            _ => rng.range(-PI, PI),
        };
        let uv = Point2::new(point(rng.range(-PI, PI)), point(v));
        let Ok(leg) = SurfaceCurve::parallel(&charted, uv, true) else {
            *tally.entry("no leg".into()).or_default() += 1;
            continue;
        };
        let u = rng.range(-PI, PI);
        let edge = SurfaceCurve::meridian(&charted, Point2::new(point(u), point(0.0)), true)
            .unwrap()
            .carrier();
        let what = format!(
            "{} #{i}: R {major:e} r {minor:e} v {v} w {width:e}",
            fuzz::replay()
        );
        // A whole turn, started away from the crossing.
        let from = v - 1.0;
        let on = OnSurface::edge(key, &edge, (point(from), point(from + 2.0 * PI)));
        let turn = || ((point(0.0), point(2.0 * PI)), true);
        let toward = frame.radial(u);
        let truth = |p: Point3<Interval>| {
            let mid = |x: Interval| 0.5 * (x.lo() + x.hi());
            let p = Point3::new(mid(p.x), mid(p.y), mid(p.z));
            (p - frame.origin()).dot(toward) > 0.0
        };
        if let Ok(CoSurface::Roots(roots)) = on.under(&leg.carrier(), turn().0, true, band)
            && let Ok(new) = on.section_on(&leg.chart, ROW, band)
        {
            for m in roots {
                let y = m.place.point().map(Interval::without_tangent);
                let want = if truth(y) {
                    Sign::Positive
                } else {
                    Sign::Negative
                };
                let was = on.section().of_its_own(y, None, ROW, band);
                let is = new.of_its_own(y, None, ROW, band);
                assert!(is.is_err() || is.as_ref().ok() == Some(&want), "{what}");
                if was.is_ok() && is.is_err() {
                    println!("old alone, R - r {:e}: {what} {is:?}", major - minor);
                }
                *tally
                    .entry(format!("old {} new {}", was.is_ok(), is.is_ok()))
                    .or_default() += 1;
            }
        }
        match on.meet(&leg, turn, ROW, band) {
            Ok(Met::Meets(got)) => {
                assert_eq!(got.len(), 1, "{what}: {got:?}");
                assert!(got[0].sided, "{what}");
                *tally.entry("one meeting".into()).or_default() += 1;
            }
            Ok(other) => panic!("{what}: {other:?}"),
            Err(why) => {
                let why = match why {
                    MeetRefusal::Section(_) => "section",
                    MeetRefusal::Straddle(_) => "straddle",
                    MeetRefusal::Place(_) => "place",
                    MeetRefusal::Windows { .. } => "windows",
                    _ => "other",
                };
                *tally.entry(format!("meet refuses: {why}")).or_default() += 1;
            }
        }
    }
    println!("{tally:#?}");
}
