//! **A line against any spline chart, held to Newton's method**
//! (`curve_face::line_patch`): free nets, rational or not, nets turned
//! about an axis with poles or none, offset fits and bands about a bent
//! spine. Every meeting that Newton's method finds from a grid, which
//! shares no code with the walk, is a crossing of the reading on the same
//! side, or lies in a stretch that it did not read.

#![allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]

use core::num::NonZeroUsize;

use geom::NurbsSurface;
use geom_brep::curve_face::line_patch::{
    Measure, PatchCrossing, PatchRefusal, Unread, read_measured,
};
use geom_core::spline::Knots;
use geom_core::{Band, Point3, Sign, UnitVec3, Vec3, WorkAllowance};
use test_utils::fuzz::{self, Rng};

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/",
    "crates/geom-brep/src/pcurve_cache/spline_incidence.rs",
    "crates/geom-brep/src/offset_fit.rs",
    "crates/geom-core/src/k_stats.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/spline/",
];

fn many(n: usize) -> NonZeroUsize {
    NonZeroUsize::new(n).unwrap()
}

/// `cells` uneven spans of degree `p`, each knot between of any
/// multiplicity, and how many poles they take.
fn any_knots(rng: &mut Rng, p: usize, cells: usize) -> (Knots<f64>, usize) {
    let mut at = vec![0.0];
    let mut last = 0.0;
    for _ in 0..cells {
        last += rng.log_uniform(0.05, 1.0);
        at.push(last);
    }
    let mut poles = p + 1;
    let runs = at
        .iter()
        .enumerate()
        .map(|(k, x)| {
            if k == 0 || k == cells {
                return (*x, many(p + 1));
            }
            let m = 1 + rng.below(p);
            poles += m;
            (*x, many(m))
        })
        .collect();
    (Knots::new(runs, p).unwrap(), poles)
}

fn share(k: usize, n: usize) -> f64 {
    f64::from(u32::try_from(k).unwrap()) / f64::from(u32::try_from(n - 1).unwrap())
}

/// A chart of one of five kinds, or `None` where the kind's fit declines
/// the draw.
fn any_chart(rng: &mut Rng, kind: usize) -> Option<(&'static str, NurbsSurface<f64>)> {
    let (pu, pv) = (1 + rng.below(4), 1 + rng.below(4));
    let (cu, cv) = (1 + rng.below(3), 1 + rng.below(3));
    let (ku, nu) = any_knots(rng, pu, cu);
    let (kv, nv) = any_knots(rng, pv, cv);
    let size = rng.log_uniform(1.0e-2, 1.0);
    let rough = rng.log_uniform(1.0e-3, 1.5);
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let square = || Knots::new(vec![(0.0, many(3)), (1.0, many(3))], 2).unwrap();
    let (mut c, mut w) = (Vec::new(), Vec::new());
    match kind {
        // A free net, sheared until it is almost flat.
        0 | 1 => {
            let shear = if rng.below(2) == 0 {
                1.0
            } else {
                rng.log_uniform(1.0e-3, 1.0)
            };
            for i in 0..nu {
                for j in 0..nv {
                    let (x, y) = (share(i, nu), share(j, nv));
                    let mut bump = || rough * rng.range(-0.3, 0.3);
                    let (p, q, r) = (bump(), bump(), bump());
                    c.push(Point3::new(
                        size * (x + y * (1.0 - shear) + p),
                        size * (y * shear + q * shear),
                        size * r,
                    ));
                }
            }
            for _ in &c {
                w.push(if kind == 0 {
                    1.0
                } else {
                    rng.log_uniform(0.3, 3.0)
                });
            }
            let name = if kind == 0 { "free" } else { "rational" };
            Some((name, NurbsSurface::new(ku, kv, c, w).ok()?))
        }
        // A meridian turned a whole turn, a pole at one end, both or none.
        2 => {
            let runs = [(0.0, 3), (0.25, 2), (0.5, 2), (0.75, 2), (1.0, 3)];
            let around = Knots::new(runs.map(|(x, m)| (x, many(m))).to_vec(), 2).unwrap();
            let ring = [
                (1.0, 0.0, 1.0),
                (1.0, 1.0, h),
                (0.0, 1.0, 1.0),
                (-1.0, 1.0, h),
                (-1.0, 0.0, 1.0),
                (-1.0, -1.0, h),
                (0.0, -1.0, 1.0),
                (1.0, -1.0, h),
                (1.0, 0.0, 1.0),
            ];
            let pole = rng.below(3);
            for i in 0..nu {
                let mut r = size * (0.4 + rough * rng.range(-0.2, 0.2));
                if (i == 0 && pole > 0) || (i == nu - 1 && pole > 1) {
                    r = 0.0;
                }
                let z = size * (share(i, nu) + 0.1 * rough * rng.range(-1.0, 1.0));
                for (x, y, a) in ring {
                    c.push(Point3::new(r * x, r * y, z));
                    w.push(a);
                }
            }
            Some(("revolved", NurbsSurface::new(ku, around, c, w).ok()?))
        }
        // The fit of a free patch moved off along its normals.
        3 => {
            for i in 0..3 {
                for j in 0..3 {
                    c.push(Point3::new(
                        0.5 * f64::from(i),
                        0.5 * f64::from(j),
                        rough.min(0.6) * rng.range(-0.5, 0.5),
                    ));
                }
            }
            let base = NurbsSurface::new(square(), square(), c, vec![1.0; 9]).ok()?;
            let band = Band::new(1.0e-9, 1.0e-8).unwrap();
            let off = rng.range(0.01, 0.05);
            let fit =
                geom_brep::offset_fit::fit_offset_at(&base, off, 1.0e-6, band, WorkAllowance::ONE);
            Some(("offset", fit.ok()?.0))
        }
        // An arc carried along a bent spine, its radius run down to nothing
        // or not.
        _ => {
            for (x, y, a) in [(1.0, 0.0, 1.0), (1.0, 1.0, h), (0.0, 1.0, 1.0)] {
                for j in 0..nv {
                    let t = share(j, nv);
                    let r = size * 0.2 * if rough < 0.05 { t } else { 1.0 };
                    let bend = 0.3 * size * rough * (t * 6.0).sin();
                    c.push(Point3::new(r * x + bend, r * y - bend * 0.5, size * t));
                    w.push(a);
                }
            }
            Some(("canal", NurbsSurface::new(square(), kv, c, w).ok()?))
        }
    }
}

fn any_way(rng: &mut Rng) -> Vec3<f64> {
    let z = rng.range(-1.0, 1.0);
    let turn = rng.range(0.0, core::f64::consts::TAU);
    let across = (1.0 - z * z).sqrt();
    Vec3::new(across * turn.cos(), across * turn.sin(), z)
}

/// Every meeting that Newton's method finds from a grid of each knot cell,
/// held to the cell: the line's parameter and the side it crosses to.
fn solved(chart: &NurbsSurface<f64>, line: &geom::Line<f64>) -> Vec<(f64, f64)> {
    const GRID: usize = 7;
    let (o, d) = (line.origin, line.dir.get());
    let bu = chart.knot_values_u().breakpoint_values().unwrap();
    let bv = chart.knot_values_v().breakpoint_values().unwrap();
    let mut met = Vec::new();
    for (us, vs) in bu
        .windows(2)
        .flat_map(|us| bv.windows(2).map(move |vs| (us, vs)))
    {
        let (u0, u1, v0, v1) = (us[0], us[1], vs[0], vs[1]);
        for k in 0..GRID * GRID {
            let at = |k: usize| share(2 * k + 1, 2 * GRID + 1);
            let (mut u, mut v) = (u0 + (u1 - u0) * at(k / GRID), v0 + (v1 - v0) * at(k % GRID));
            let mut still = false;
            for _ in 0..25 {
                let jet = chart.ders(u, v);
                let det = d.dot(jet.du.cross(jet.dv));
                let off = o - jet.point;
                let to = (
                    u + d.dot(off.cross(jet.dv)) / det,
                    v + d.dot(jet.du.cross(off)) / det,
                );
                if !(to.0.is_finite() && to.1.is_finite()) {
                    still = false;
                    break;
                }
                let to = (to.0.clamp(u0, u1), to.1.clamp(v0, v1));
                still = (to.0 - u).abs() <= 1.0e-13 * (u1 - u0)
                    && (to.1 - v).abs() <= 1.0e-13 * (v1 - v0);
                (u, v) = to;
                if still {
                    break;
                }
            }
            let jet = chart.ders(u, v);
            let off = jet.point - o;
            let t = off.dot(d);
            if still && (off - d * t).norm() <= 1.0e-13 {
                met.push((t, d.dot(jet.du.cross(jet.dv))));
            }
        }
    }
    met
}

/// What the lines of some cases came to.
#[derive(Debug, Default)]
struct Told {
    whole: usize,
    parted: usize,
    refused: usize,
    met: usize,
}

type Answer = (Vec<PatchCrossing<f64>>, Vec<Unread<f64>>);

/// The six lines of the case that `seed` draws, each held to Newton's
/// method, those that `asks` picks: some way through or along the chart,
/// a nanometre to a centimetre off a point of it.
fn case(seed: u64, asks: impl Fn(usize) -> bool, told: &mut Told) -> Vec<Answer> {
    let mut rng = Rng::from_seed(seed);
    let kind = rng.below(5);
    let mut answers = Vec::new();
    let Some((name, chart)) = any_chart(&mut rng, kind) else {
        return answers;
    };
    let ((a, b), (e, f)) = (
        chart.knot_values_u().domain(),
        chart.knot_values_v().domain(),
    );
    for l in 0..6 {
        let (u, v) = (rng.range(a, b), rng.range(e, f));
        let jet = chart.ders(u, v);
        let along = jet.du * rng.range(-1.0, 1.0) / jet.du.norm().max(1.0e-30)
            + jet.dv * rng.range(-1.0, 1.0) / jet.dv.norm().max(1.0e-30);
        let d = match rng.below(4) {
            0 => any_way(&mut rng),
            1 => jet.du.cross(jet.dv),
            _ => along.normalize() + any_way(&mut rng) * rng.log_uniform(1.0e-4, 1.0),
        };
        if d.norm() <= 1.0e-12 {
            continue;
        }
        let line = geom::Line {
            origin: jet.point + any_way(&mut rng) * rng.log_uniform(1.0e-10, 1.0e-2),
            dir: UnitVec3::squared(d),
        };
        let eps = [1.0e-6, 1.0e-9, 1.0e-12][rng.below(3)];
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let span = (-rng.log_uniform(1.0e-2, 4.0), rng.log_uniform(1.0e-2, 4.0));
        if !asks(l) {
            continue;
        }
        let (found, unread) =
            match read_measured(&line, span, &chart, band, &mut Measure::default()) {
                Ok(found) => {
                    told.whole += 1;
                    (found, Vec::new())
                }
                Err(PatchRefusal::Stretches { found, unread }) => {
                    told.parted += 1;
                    (found, unread)
                }
                Err(PatchRefusal::Whole(_)) => {
                    told.refused += 1;
                    continue;
                }
            };
        let gap = 3.0 * band.escalate();
        for (t, side) in solved(&chart, &line) {
            if !(span.0 + gap < t && t < span.1 - gap) {
                continue;
            }
            told.met += 1;
            let held = found.iter().any(|c| {
                let (lo, hi) = c.advance.ends();
                lo - gap <= t && t <= hi + gap && (side > 0.0) == (c.incidence == Sign::Positive)
            }) || unread
                .iter()
                .any(|s| s.window.0 - gap <= t && t <= s.window.1 + gap);
            assert!(
                held,
                "case {seed}, line {l} ({name}) at {eps:e}: the meeting at {t:e} is not read, \
                 of {found:?} and {unread:?}; {}",
                fuzz::replay()
            );
        }
        answers.push((found, unread));
    }
    answers
}

/// *Red where* a region is taken for one-to-one that is not, or read clear
/// of a line that meets it.
#[test]
fn a_line_meets_a_chart_where_newtons_method_does() {
    let mut rng = fuzz::start("a line against any spline chart");
    let mut told = Told::default();
    for _ in 0..fuzz::scaled(120) {
        case(rng.next_u64(), |_| true, &mut told);
    }
    println!("{told:?}");
    assert!(told.whole > 0 && told.met > 0, "{told:?}");
}

/// Two crossings of a canal band in one region that folds between them.
/// *Red where* the room that the turning test leaves for the partials to
/// lean toward each other is too wide: neither is told then.
#[test]
fn a_region_that_folds_between_two_crossings_tells_both() {
    let mut told = Told::default();
    let answers = case(1_000_041, |l| l == 0, &mut told);
    assert!(
        answers
            .iter()
            .all(|(found, unread)| found.len() == 2 && unread.is_empty()),
        "{answers:?}"
    );
    assert_eq!(answers.len(), 1);
}

/// A line that meets a rational patch twice, and passes it near by in a
/// region that is flat to the band by the region's own planes and not by
/// the line's: its parts are read. *Red where* such a region is refused as
/// within the band.
#[test]
fn a_region_flat_to_the_band_by_its_own_planes_is_halved() {
    let mut told = Told::default();
    let answers = case(1_000_752, |l| l == 0, &mut told);
    assert!(
        answers
            .iter()
            .all(|(found, unread)| found.len() == 2 && unread.is_empty()),
        "{answers:?}"
    );
    assert_eq!(answers.len(), 1);
}
