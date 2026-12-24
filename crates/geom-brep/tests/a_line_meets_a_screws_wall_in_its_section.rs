//! **A line against a screw's wall, read by its flat section and whole**
//! (`super::line_patch`): the crossings that the section's parts give are
//! the ones that the walk of every turn gives, and what the section drops
//! stands off the line.

#![allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use geom::surfaces::screw::general_routes_of;
use geom::surfaces::screw_fit::{fit_section, turn_spans, wall};
use geom::{Curve3, Frame, Screw, Surface, SweptByScrew};
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};
use test_utils::fuzz::{self, Rng};

test_utils::gated_to![
    "crates/geom/src/surfaces/screw.rs",
    "crates/geom/src/surfaces/screw_fit.rs",
    "crates/geom/src/surfaces/screw_fit/",
    "crates/geom-brep/src/curve_face/",
    "crates/geom-brep/src/pcurve_cache/spline_incidence.rs",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/k_stats.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/spline/",
];

use geom_brep::curve_face::line_patch::{
    Measure, PatchCrossing, PatchRefusal, read_measured, read_on_measured,
};

/// A unit vector, evenly over the sphere.
fn any_way(rng: &mut Rng) -> Vec3<f64> {
    let z = rng.range(-1.0, 1.0);
    let turn = rng.range(0.0, core::f64::consts::TAU);
    let across = (1.0 - z * z).sqrt();
    Vec3::new(across * turn.cos(), across * turn.sin(), z)
}

/// A wall of `turns` turns of a screw of either hand about any axis: a
/// flank or a crest beside the axis' plane, an arc of a wire, or a segment
/// square to the axis that may cross it.
fn any_wall(rng: &mut Rng, turns: f64) -> (Surface<f64>, SweptByScrew<f64>) {
    let axis = any_way(rng);
    let (out, _) = axis.orthonormal_basis();
    let place = Point3::origin() + any_way(rng) * rng.range(0.0, 0.05);
    let frame = Frame::new(place, axis, out);
    let hand = if rng.below(2) == 0 { 1.0 } else { -1.0 };
    let climb = hand * rng.log_uniform(5.0e-4, 5.0e-3);
    let screw = Screw { frame, climb };
    let far = rng.log_uniform(1.0e-3, 1.0e-2);
    let line = |a: (f64, f64, f64), b: (f64, f64, f64)| {
        let (a, b) = (frame.at_local(a), frame.at_local(b));
        let d = b - a;
        (Curve3::line(a, UnitVec3::squared(d)), (0.0, d.norm()))
    };
    let size = climb.abs() * rng.range(0.1, 0.45);
    let (curve, span) = match rng.below(5) {
        0 => line((far, 0.0, 0.0), (far - size, 0.0, size * 0.6)),
        1 => line((far, 0.0, 0.0), (far, 0.0, size)),
        2 => line((-0.3 * far, 0.2 * far, 0.0), (far, 0.2 * far, 0.0)),
        kind => {
            let at = Point3::origin() + (frame.at_local((far, 0.0, 0.0)) - Point3::origin());
            let across = if kind == 3 { frame.v_ref() } else { axis };
            let from = rng.range(0.0, 3.0);
            (
                Curve3::circle(
                    at,
                    across,
                    geom_core::Size::fixture(size.min(0.4 * far)),
                    frame.u_ref(),
                ),
                (from, from + rng.range(0.5, 3.0)),
            )
        }
    };
    walled(screw, curve, span, turns)
}

/// The wall that `curve` leaves over `turns` turns of `screw`.
fn walled(
    screw: Screw<f64>,
    curve: Curve3<f64>,
    span: (f64, f64),
    turns: f64,
) -> (Surface<f64>, SweptByScrew<f64>) {
    let s = SweptByScrew {
        screw,
        curve,
        span,
        rise: screw.climb.abs() * turns,
    };
    let tol = Tol::witness();
    let section = fit_section(&s, tol).expect("the section fits");
    let spans = turn_spans(&s.screw, s.rise, section.reach(), tol).expect("the turn fits");
    let spec = wall(&s, &section, spans).expect("the net stands");
    let surface = Surface::Approx(Arc::new(geom::ApproxSurface::new(spec)));
    (surface, s)
}

/// A line of any way, or aimed at the wall across it, along its flank, or
/// nearly along the axis.
fn any_line(rng: &mut Rng, surface: &Surface<f64>, s: &SweptByScrew<f64>) -> geom::Line<f64> {
    let chart = surface.spline_chart().unwrap();
    let (_, end) = chart.knot_values_v().domain();
    let (u, v) = (rng.range(0.0, 1.0), rng.range(0.0, end));
    let jet = chart.ders(u, v);
    let mix = |a: Vec3<f64>, by: f64, rng: &mut Rng| a.normalize() + any_way(rng) * by;
    let axis = s.screw.frame.axis();
    let dir = match rng.below(6) {
        0 | 1 => any_way(rng),
        2 => jet.du.cross(jet.dv),
        3 => mix(axis, 0.2, rng),
        4 => mix(axis, 1.0e-3, rng),
        _ => {
            let along = jet.du.normalize() * rng.range(-1.0, 1.0)
                + jet.dv.normalize() * rng.range(-1.0, 1.0);
            let by = rng.log_uniform(1.0e-3, 1.0);
            mix(along, by, rng)
        }
    };
    geom::Line {
        origin: jet.point + any_way(rng) * rng.log_uniform(1.0e-9, 1.0e-3),
        dir: UnitVec3::squared(dir),
    }
}

fn found(read: &Result<Vec<PatchCrossing<f64>>, PatchRefusal<f64>>) -> Vec<(f64, geom_core::Sign)> {
    let all = match read {
        Ok(found) | Err(PatchRefusal::Stretches { found, .. }) => found.as_slice(),
        Err(PatchRefusal::Whole(_)) => &[],
    };
    let mut out: Vec<_> = all
        .iter()
        .map(|c| {
            let (lo, hi) = c.advance.ends();
            (0.5 * (lo + hi), c.incidence)
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// *Red where* the section drops a part that the line crosses or runs
/// beside, or a part's own cell is not the chart's.
#[test]
fn the_section_reads_what_the_walk_of_every_turn_does() {
    let mut rng = fuzz::start("a line against a screw's wall");
    let (mut crossed, mut whole, mut near) = (0, Measure::default(), Measure::default());
    for _ in 0..fuzz::scaled(24) {
        let turns = rng.range(0.4, 5.0);
        let (surface, s) = any_wall(&mut rng, turns);
        let chart = surface.spline_chart().unwrap();
        for _ in 0..12 {
            let line = any_line(&mut rng, &surface, &s);
            let eps = [1.0e-6, 1.0e-9, 1.37e-12][rng.below(3)];
            let band = Band::linear_at(Tol::witness(), eps).unwrap();
            let span = (rng.range(-0.03, 0.0), rng.range(0.0, 0.03));
            let every = read_measured(&line, span, chart, band, &mut whole);
            let (own, general) =
                general_routes_of(|| read_on_measured(&line, span, &surface, band, &mut near));
            assert!(general.is_empty(), "the section answers: {general:?}");
            let what = || {
                format!("{line:?} over {span:?} at {eps:e} against {s:?}: {every:?} for {own:?}")
            };
            match (&every, &own) {
                (Ok(_), Ok(_)) => {}
                (
                    Err(PatchRefusal::Stretches { unread: a, .. }),
                    Err(PatchRefusal::Stretches { unread: b, .. }),
                ) => assert_eq!(a.len(), b.len(), "{}", what()),
                (Err(PatchRefusal::Whole(_)), _) => continue,
                _ => panic!("{}", what()),
            }
            let (a, b) = (found(&every), found(&own));
            crossed += a.len();
            assert!(
                a.len() == b.len()
                    && a.iter()
                        .zip(&b)
                        .all(|(a, b)| a.1 == b.1 && (a.0 - b.0).abs() <= band.escalate()),
                "{}",
                what()
            );
        }
    }
    assert!(crossed > 0, "no line crossed a wall");
    eprintln!("{crossed} crossings; {whole:?} whole, {near:?} by the section");
}

/// A line that runs along a flank within the band of it for a while is read
/// in a few regions and not in thousands: the wall's two directions meet at
/// about the angle that it climbs at, so regions are told clear of the line
/// by their own planes through it, and one-to-one by their partials turning
/// together. *Red where* either test goes.
#[test]
fn a_line_along_a_flank_is_read_in_few_regions() {
    let mut rng = fuzz::pinned("a line along a flank", 7);
    let frame = Frame::new(
        Point3::origin(),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let screw = Screw {
        frame,
        climb: 1.0e-3,
    };
    let (a, b) = (
        frame.at_local((3.0e-3, 0.0, 1.25e-4)),
        frame.at_local((2.458_734_123e-3, 0.0, 4.375e-4)),
    );
    let (surface, _) = walled(
        screw,
        Curve3::line(a, UnitVec3::squared(b - a)),
        (0.0, (b - a).norm()),
        40.0,
    );
    let chart = surface.spline_chart().unwrap();
    let (_, end) = chart.knot_values_v().domain();
    let band = Band::linear_at(Tol::witness(), 1.0e-6).unwrap();
    let mut most = 0;
    for _ in 0..12 {
        let jet = chart.ders(rng.range(0.2, 0.8), rng.range(0.1, 0.9) * end);
        let line = geom::Line {
            origin: jet.point,
            dir: UnitVec3::squared(jet.dv.normalize() + any_way(&mut rng) * 0.02),
        };
        let mut cost = Measure::default();
        let _ = read_on_measured(&line, (-0.05, 0.05), &surface, band, &mut cost);
        most = most.max(cost.visits);
    }
    assert!(most <= 1500, "{most} regions");
}

/// *Red where* a wall read whole does not say so.
#[test]
fn a_wall_whose_section_does_not_answer_is_read_whole_and_says_so() {
    let mut rng = fuzz::pinned("a line with no end", 3);
    let (surface, s) = any_wall(&mut rng, 2.0);
    let chart = surface.spline_chart().unwrap();
    let line = any_line(&mut rng, &surface, &s);
    let band = Band::linear_at(Tol::witness(), 1.0e-9).unwrap();
    let span = (-0.03, f64::INFINITY);
    let (own, general) = general_routes_of(|| {
        read_on_measured(&line, span, &surface, band, &mut Measure::default())
    });
    assert_eq!(general, ["a line across a face"]);
    let every = read_measured(&line, span, chart, band, &mut Measure::default());
    assert_eq!(found(&own), found(&every));
}

/// *Red where* a part that the section drops comes within what it was
/// asked for of the line, on the stored net.
#[test]
fn what_the_section_drops_stands_off_the_line() {
    let mut rng = fuzz::start("the parts a line is dropped from");
    let point = |x: f64| Interval::from_bounds(x, x);
    for _ in 0..fuzz::scaled(24) {
        let turns = rng.range(0.4, 5.0);
        let (surface, s) = any_wall(&mut rng, turns);
        let chart = surface.spline_chart().unwrap();
        let net = surface.approx().unwrap().screw_net().unwrap();
        let (ku, kv) = (
            chart.knot_values_u().breakpoint_values().unwrap(),
            chart.knot_values_v().breakpoint_values().unwrap(),
        );
        for _ in 0..8 {
            let line = any_line(&mut rng, &surface, &s);
            let (o, d) = (line.origin, line.dir.get());
            let over = (rng.range(-0.03, 0.0), rng.range(0.0, 0.03));
            let within = rng.log_uniform(1.0e-9, 1.0e-3);
            let near = net
                .near_line((o.map(point), d.map(point)), over, within)
                .expect("finite");
            for i in 0..ku.len() - 1 {
                for j in 0..kv.len() - 1 {
                    if near.binary_search(&(i, j)).is_ok() {
                        continue;
                    }
                    for _ in 0..3 {
                        let p =
                            chart.eval(rng.range(ku[i], ku[i + 1]), rng.range(kv[j], kv[j + 1]));
                        let t = (p - o).dot(d).clamp(over.0, over.1);
                        let off = (p - (o + d * t)).norm();
                        assert!(
                            off > within,
                            "part ({i}, {j}) at {off:e} of {line:?} over {over:?}, {within:e} asked, on {s:?}"
                        );
                    }
                }
            }
        }
    }
}
