//! **The spline chart's floor is a lower bound, and the door ends by
//! it.** A counterexample search compares each sample's floor with a
//! chart point's distance, enclosed at `Interval` (an upper bound on the
//! sample's distance from the chart), over rational and polynomial
//! patches of degree one to four with up to four interior knots of any
//! multiplicity, and near-degenerate nets: a row collapsed to a pole, a
//! net flattened to a micron, coincident neighbours, weights four
//! decades apart. Built with `PCERT_RADIAL_PAIR_MUTANT=spline-floor-net`
//! (the floor read as the nearest control point's distance, no hull) it
//! is red. The fixed rows read the door on a rational ring wall: a
//! circle on it, off it, and at a band-scale distance from it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to!["crates/geom-brep/src/pcurve_cache/spline_incidence.rs"];

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Tol, Vec3};
use std::sync::Arc;

use super::{Net, Read};
use crate::PcurveCertifyError;

fn knots(rng: &mut test_utils::fuzz::Rng, p: usize) -> KnotVector {
    let mut interior: Vec<f64> = (0..rng.below(5)).map(|_| rng.range(0.05, 0.95)).collect();
    interior.sort_by(f64::total_cmp);
    let mut v = vec![0.0; p + 1];
    for x in interior {
        v.extend(core::iter::repeat_n(x, 1 + rng.below(p)));
    }
    v.extend(core::iter::repeat_n(1.0, p + 1));
    KnotVector::clamped(v, p).unwrap()
}

/// A random patch (module docs), its mode named for the message.
fn patch(rng: &mut test_utils::fuzz::Rng) -> (NurbsSurface<f64>, &'static str) {
    let (pu, pv) = (1 + rng.below(4), 1 + rng.below(4));
    let (ku, kv) = (knots(rng, pu), knots(rng, pv));
    let (nu, nv) = (ku.control_count(), kv.control_count());
    let scale = 10f64.powf(rng.range(-2.0, 3.0));
    let offset = Vec3::new(
        rng.range(-5.0, 5.0),
        rng.range(-5.0, 5.0),
        rng.range(-5.0, 5.0),
    ) * scale;
    let mode = ["smooth", "folded", "pole", "flat", "coincident"][rng.below(5)];
    let mut control = Vec::with_capacity(nu * nv);
    for i in 0..nu {
        for j in 0..nv {
            let (x, y) = (i as f64 / nu as f64, j as f64 / nv as f64);
            let z = match mode {
                "folded" => rng.range(-1.0, 1.0),
                "flat" => rng.range(-1.0, 1.0) * 1e-6,
                _ => 0.3 * (3.0 * x).sin() * (2.0 * y).cos() + rng.range(-0.05, 0.05),
            };
            let (x, y) = match mode {
                "folded" => (x + rng.range(-0.5, 0.5), y + rng.range(-0.5, 0.5)),
                "pole" if i == 0 => (0.0, 0.5),
                _ => (x, y),
            };
            control.push(Point3::new(x * scale, y * scale, z * scale) + offset);
        }
    }
    if mode == "coincident" {
        for i in (1..nu).step_by(2) {
            for j in 0..nv {
                control[i * nv + j] = control[(i - 1) * nv + j];
            }
        }
    }
    let weights = match rng.below(3) {
        0 => vec![1.0; nu * nv],
        1 => (0..nu * nv)
            .map(|_| 10f64.powf(rng.range(-1.0, 1.0)))
            .collect(),
        _ => (0..nu * nv)
            .map(|_| 10f64.powf(rng.range(-2.0, 2.0)))
            .collect(),
    };
    (NurbsSurface::new(ku, kv, control, weights).unwrap(), mode)
}

/// The run's band: the search reads where the kernel does.
fn run_band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn lift(x: f64) -> Interval {
    <Interval as geom_core::Real>::from_f64(x)
}

/// A unit normal of `chart` at `(u, v)` by central differences, the
/// direction a sample is moved off a chart point along.
fn normal(chart: &NurbsSurface<f64>, u: f64, v: f64) -> Vec3<f64> {
    let ((u0, u1), (v0, v1)) = (
        chart.knot_values_u().domain(),
        chart.knot_values_v().domain(),
    );
    let h = 1e-6;
    let du = chart.eval((u + h).min(u1), v) - chart.eval((u - h).max(u0), v);
    let dv = chart.eval(u, (v + h).min(v1)) - chart.eval(u, (v - h).max(v0));
    let n = du.cross(dv);
    if n.norm() > 0.0 && n.norm().is_finite() {
        n.normalize()
    } else {
        Vec3::new(0.0, 0.0, 1.0)
    }
}

/// What one family's samples read, and how far the worst `Off` floor
/// passed the sample's enclosed distance from a chart point (an upper
/// bound on its distance from the chart): a counterexample where past.
#[derive(Debug, Default)]
struct Tally {
    off: usize,
    on: usize,
    unsettled: usize,
    bad: usize,
}

impl Tally {
    fn read(&mut self, net: &Net<'_, f64>, q: Point3<f64>, upper: f64, band: Band) -> Read<f64> {
        let read = net.read(q, band);
        match read {
            Read::Off(floor) => {
                self.off += 1;
                if floor > upper {
                    self.bad += 1;
                }
            }
            Read::On => self.on += 1,
            Read::InBand(_) | Read::Unsettled(_) => self.unsettled += 1,
        }
        read
    }
}

/// **No sample is read off by more than a chart point's distance from
/// it** (module docs), at `f64` and at `Interval`, at the run's band. A
/// sample is a chart point at a random parameter, moved by `0`, along
/// the normal by one to a thousand escalations, or by `1e-10` to `10`
/// times the patch's reach in a random direction.
#[test]
fn a_samples_floor_is_below_a_chart_points_distance() {
    let mut rng = test_utils::fuzz::start("spline-chart-floor");
    let band = run_band();
    let (mut f64s, mut intervals) = (Tally::default(), Tally::default());
    for case in 0..test_utils::fuzz::scaled(400) {
        let (chart, mode) = patch(&mut rng);
        let lifted = chart.fixture_at(lift);
        let ((u0, u1), (v0, v1)) = (
            chart.knot_values_u().domain(),
            chart.knot_values_v().domain(),
        );
        let (u, v) = (rng.range(u0, u1), rng.range(v0, v1));
        let foot = chart.eval(u, v);
        let reach = (foot - Point3::origin()).norm().max(1.0);
        let q = match case % 4 {
            0 => foot,
            1 => foot + normal(&chart, u, v) * (band.escalate() * 10f64.powf(rng.range(0.0, 3.0))),
            _ => {
                let dir = Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                );
                foot + dir.normalize() * (10f64.powf(rng.range(-10.0, 1.0)) * reach)
            }
        };
        let qi = q.map(lift);
        let upper = (qi - lifted.eval(lift(u), lift(v))).norm().hi();
        let read = f64s.read(
            &Net::of(&chart, band).expect("the patch cuts"),
            q,
            upper,
            band,
        );
        let lifted_read = Net::of(&lifted, band)
            .expect("the patch cuts")
            .read(qi, band);
        if let Read::Off(floor) = lifted_read {
            intervals.off += 1;
            if floor.lo() > upper {
                intervals.bad += 1;
            }
        }
        assert!(
            f64s.bad == 0 && intervals.bad == 0,
            "case {case} ({mode}): q {q:?} at most {upper:e} from the chart reads off past it \
             at f64 {:?} or Interval: {}",
            matches!(read, Read::Off(_)),
            test_utils::fuzz::replay()
        );
    }
    eprintln!("[spline-chart-floor] f64 {f64s:?}, Interval {intervals:?}");
}

/// **A sample on the chart reads on it**: every sample that is a chart
/// point of a patch near the origin reads `On` at the run's band, the
/// walk's dive reaching a point within the zero band. Red where the walk
/// gives up its search for that point too soon, or drops the cell that
/// holds it.
#[test]
fn a_sample_on_the_chart_reads_on_it() {
    let mut rng = test_utils::fuzz::start("spline-chart-on");
    let band = run_band();
    for case in 0..test_utils::fuzz::scaled(200) {
        let (chart, mode) = near_patch(&mut rng);
        let ((u0, u1), (v0, v1)) = (
            chart.knot_values_u().domain(),
            chart.knot_values_v().domain(),
        );
        let q = chart.eval(rng.range(u0, u1), rng.range(v0, v1));
        let read = Net::of(&chart, band).expect("the patch cuts").read(q, band);
        assert!(
            matches!(read, Read::On),
            "case {case} ({mode}): a chart point does not read on the chart but {read:?}: {}",
            test_utils::fuzz::replay()
        );
    }
}

/// Asserts the walk reads `q` on `chart` at `T`.
fn reads_on<T: geom_core::Decide<Value = T>>(
    chart: &NurbsSurface<f64>,
    q: Point3<f64>,
    label: &str,
) {
    let band = run_band();
    let lifted = chart.fixture_at(T::from_f64);
    let read = Net::of(&lifted, band)
        .expect("the patch cuts")
        .read(q.map(T::from_f64), band);
    assert!(
        matches!(read, Read::On),
        "{label}, at {}: {read:?}",
        T::NAME
    );
}

/// A folded chart whose parameter directions meet at a sine of `2.0e-3` at
/// `(0.123, 0.746)`: case 14 of [`a_sample_on_the_chart_reads_on_it`]'s
/// sweep at seed `0x9e88337b65624e3f`, to three decimals.
fn folded_chart() -> NurbsSurface<f64> {
    let ku = vec![
        0.0, 0.0, 0.0, 0.0, 0.431, 0.431, 0.627, 0.722, 1.0, 1.0, 1.0, 1.0,
    ];
    let kv = vec![0.0, 0.0, 0.0, 0.447, 0.9, 0.9, 1.0, 1.0, 1.0];
    #[rustfmt::skip]
    let net = [
        (-7.581, -0.633, -5.354, 1.414),
        (-7.799, -1.236, -4.544, 1.241),
        (-7.008, 0.051, -4.752, 0.704),
        (-7.187, -0.589, -3.818, 1.804),
        (-7.21, 0.471, -3.91, 0.685),
        (-6.559, 0.81, -3.761, 1.837),
        (-6.586, -1.112, -4.425, 2.847),
        (-7.426, -0.556, -3.547, 0.688),
        (-6.603, 0.191, -5.294, 1.603),
        (-7.608, 0.455, -5.544, 0.317),
        (-6.962, 0.119, -4.333, 0.388),
        (-7.309, -0.341, -4.348, 0.535),
        (-6.474, -0.276, -5.047, 0.695),
        (-6.196, -0.377, -4.206, 1.965),
        (-6.858, 0.159, -2.866, 0.444),
        (-7.337, -0.824, -4.888, 0.841),
        (-6.414, 0.455, -3.409, 2.079),
        (-6.861, 0.932, -3.49, 0.488),
        (-7.166, -1.115, -5.53, 2.232),
        (-6.435, -1.22, -3.53, 2.619),
        (-6.519, -0.031, -3.739, 2.566),
        (-6.269, 0.439, -5.533, 2.903),
        (-6.093, -0.38, -4.527, 1.281),
        (-6.54, -0.409, -5.408, 0.852),
        (-6.64, -0.361, -3.947, 1.058),
        (-5.89, -1.277, -3.253, 0.548),
        (-6.187, 0.134, -4.569, 0.846),
        (-7.144, -0.591, -5.658, 1.819),
        (-6.878, 0.512, -4.078, 2.281),
        (-7.01, 0.629, -5.311, 1.802),
        (-6.812, -0.664, -4.871, 0.803),
        (-5.932, -0.252, -3.887, 0.393),
        (-6.186, 0.091, -4.804, 0.703),
        (-6.933, 0.034, -3.669, 0.341),
        (-6.667, -0.233, -5.001, 0.338),
        (-6.895, 0.451, -4.504, 0.517),
        (-6.348, -0.99, -4.456, 1.903),
        (-6.713, -0.731, -3.909, 2.915),
        (-5.706, -0.945, -3.708, 0.403),
        (-6.234, 0.029, -2.947, 1.814),
        (-6.32, -0.113, -3.728, 2.079),
        (-5.924, -0.321, -3.765, 0.624),
        (-5.862, -0.67, -3.121, 0.697),
        (-6.595, -0.945, -4.531, 0.435),
        (-5.369, 0.124, -3.701, 0.977),
        (-5.846, 0.095, -4.556, 1.168),
        (-5.383, -0.361, -4.849, 1.36),
        (-5.605, 0.502, -3.417, 2.932),
    ];
    NurbsSurface::new(
        KnotVector::clamped(ku, 3).unwrap(),
        KnotVector::clamped(kv, 2).unwrap(),
        net.iter()
            .map(|&(x, y, z, _)| Point3::new(x, y, z))
            .collect(),
        net.iter().map(|h| h.3).collect(),
    )
    .unwrap()
}

/// Two unit directions square to each other, in a tilted plane.
const SHEET_ALONG: Vec3<f64> = Vec3::new(2.0 / 3.0, 1.0 / 3.0, -2.0 / 3.0);
const SHEET_ACROSS: Vec3<f64> = Vec3::new(1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0);

/// A tilted parallelogram whose sides, 2.5 and 1.8 long, meet at `sine`.
fn sheared_sheet(sine: f64) -> NurbsSurface<f64> {
    let line = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let (du, dv) = (
        SHEET_ALONG * 2.5,
        (SHEET_ALONG + SHEET_ACROSS * sine) * -1.8,
    );
    let o = Point3::new(-7.0, 0.3, -4.6);
    NurbsSurface::new(
        line(),
        line(),
        vec![o, o + dv, o + du, o + du + dv],
        vec![1.0; 4],
    )
    .unwrap()
}

/// **A sample on a sheared chart reads on it**: where the two parameter
/// directions run nearly parallel a cell is a needle, and the walk reaches
/// the sample's only by a floor as thin as the needle. Read on a tilted
/// parallelogram, its sides at a sine of `1e-2` down to `1e-4`, and on
/// [`folded_chart`], whose sample's foot misses it, so the door reads it by
/// the walk too. Built with `PCERT_RADIAL_PAIR_MUTANT=spline-one-slab` (no
/// slab across a cell's longer diagonal) it is red at every ε; with
/// `spline-heights-from-origin` (the slab's heights taken from the net's
/// origin), at `Interval`, at ε = 1e-9 and 1e-12. At `Interval` the
/// sheet is read down to `3e-3`: past that the enclosure of the slab's
/// normal is wider than the needle
/// (`work/pcert/the-spline-incidence-read-dives-where-its-floors-already-decide.md`).
#[test]
fn a_sample_on_a_sheared_chart_reads_on_it() {
    for sine in [1e-2, 3e-3, 1e-3, 1e-4] {
        let sheet = sheared_sheet(sine);
        for (u, v) in [(0.123_276, 0.745_554), (0.61, 0.37), (0.873, 0.219)] {
            let label = format!("sides at a sine of {sine:e}, at ({u}, {v})");
            reads_on::<f64>(&sheet, sheet.eval(u, v), &label);
            if sine >= 3e-3 {
                reads_on::<Interval>(&sheet, sheet.eval(u, v), &label);
            }
        }
    }

    let chart = folded_chart();
    let q = chart.eval(0.123, 0.746);
    reads_on::<f64>(&chart, q, "the folded chart");
    reads_on::<Interval>(&chart, q, "the folded chart");
    let door = super::spline_point_incidence_as(
        geom_core::test_support::StandIn::Reading,
        &chart,
        q,
        run_band(),
    );
    assert!(
        matches!(door, Ok(super::Incidence::On)),
        "the folded chart, at the door: {door:?}"
    );
}

/// **A slab's gap is no more than the distance it bounds, however short
/// its normal** ([`super::slab_gap`]): one point at a distance of 1 along
/// a tilted normal scaled from 1 down to `1e-200`, through the lengths
/// whose square is subnormal at `f64`.
#[test]
fn a_slab_with_a_short_normal_bounds_no_more_than_the_distance() {
    let unit = Vec3::new(1.0, 2.0, 2.0) / 3.0;
    let mut read = 0;
    for step in 0..=2000 {
        let scale = 10f64.powf(-0.1 * f64::from(step));
        let points = [Point3::origin() + unit];
        if let Some(gap) = super::slab_gap(&points, unit * scale, Point3::origin()) {
            read += 1;
            assert!(
                gap <= 1.0 + 1e-15,
                "a normal {scale:e} long reads a gap of {gap}"
            );
        }
    }
    assert!(read > 1500, "only {read} of the lengths were read");
}

/// The point of a cell's net at the fractions `(s, t)` of its ranges.
fn cell_point<T: geom_core::Decide>(cell: &super::Cell<T>, pv: usize, s: T, t: T) -> Point3<T> {
    let along = |mut row: Vec<[T; 4]>, t: T| {
        while row.len() > 1 {
            row = row
                .windows(2)
                .map(|w| super::blend(w[0], w[1], t))
                .collect();
        }
        row[0]
    };
    let column = cell
        .net
        .chunks(pv + 1)
        .map(|row| along(row.to_vec(), t))
        .collect();
    super::point(along(column, s))
}

/// **A cell's floor is below its every point's distance**, cell by cell
/// down a dive, where [`a_samples_floor_is_below_a_chart_points_distance`]
/// sees only the least floor of a walk that ends off. The sample stands off
/// a point of the cell along one of the cell's slab normals, where a slab's
/// floor is tight. At `Interval` the floor's lower end is never past the
/// enclosed distance; at `f64` it is by no more than a hundredth of the
/// zero band, on patches near the origin.
#[test]
fn a_dived_cells_floor_is_below_its_points() {
    let mut rng = test_utils::fuzz::start("spline-cell-floor");
    let band = run_band();
    for case in 0..test_utils::fuzz::scaled(20) {
        let (chart, mode) = near_patch(&mut rng);
        let lifted = chart.fixture_at(lift);
        let net = Net::of(&chart, band).expect("the patch cuts");
        let enclosed = Net::of(&lifted, band).expect("the patch cuts");
        let (pu, pv) = (net.pu, net.pv);
        let k = rng.below(net.cells.len());
        let (mut cell, mut twin) = (net.cells[k].clone(), enclosed.cells[k].clone());
        for level in 0..60 {
            let mut fraction = || [0.0, 1.0, rng.range(0.0, 1.0)][rng.below(3)];
            let (s, t) = (fraction(), fraction());
            let on = cell_point(&twin, pv, lift(s), lift(t));
            let points: Vec<_> = cell.net.iter().map(|h| super::point(*h)).collect();
            let n = super::slab_normals(&points, pu, pv)[rng.below(2)];
            let off = band.zero() * 10f64.powf(rng.range(-1.0, 4.0));
            let q = if n.norm() > 0.0 {
                on.map(super::middle) + n * (off * [1.0, -1.0][rng.below(2)] / n.norm())
            } else {
                on.map(super::middle)
            };
            let upper = (q.map(lift) - on).norm().hi();
            let (floor, low) = (net.floor(&cell, q), enclosed.floor(&twin, q.map(lift)).lo());
            assert!(
                low <= upper && floor <= upper + 0.01 * band.zero(),
                "case {case} ({mode}), level {level}: a point {upper:e} away under a floor of \
                 {floor:e} at f64, {low:e} at Interval: {}",
                test_utils::fuzz::replay()
            );
            let along_u = cell.longer_along_u(pu, pv);
            let (a, b) = (cell.split(pu, pv, along_u), twin.split(pu, pv, along_u));
            (cell, twin) = if rng.below(2) == 0 {
                (a.0, b.0)
            } else {
                (a.1, b.1)
            };
        }
    }
}

/// **The edge door on a needle-celled sheet**: a segment across a sheet
/// whose sides meet at a sine of `1e-3` reads on it, and lifted off its
/// plane by a hundred escalations reads off.
fn the_edge_door_reads_a_segment_on_a_sheared_sheet<T: geom_core::Decide>() {
    let band = run_band();
    let line = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let sheet = sheared_sheet(1e-3);
    let chart = Surface::Nurbs(Arc::new(sheet.fixture_at(T::from_f64)));
    let read = |lift: f64| {
        let up = SHEET_ALONG.cross(SHEET_ACROSS) * lift;
        let ends = vec![
            (sheet.eval(0.1, 0.8) + up).map(T::from_f64),
            (sheet.eval(0.9, 0.3) + up).map(T::from_f64),
        ];
        let segment = Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::Knots::from(line.clone()).fixture_at(T::from_f64),
                ends,
                vec![T::one(); 2],
            )
            .unwrap(),
        ));
        crate::read_edge_incidence(&segment, T::zero(), T::one(), &chart, band)
    };
    let on = read(0.0);
    assert_eq!(on, Ok(()), "on the sheet, at {}", T::NAME);
    let off = read(100.0 * band.escalate());
    assert!(
        matches!(
            off.as_ref().err().and_then(crate::IncidenceRead::of),
            Some(crate::IncidenceRead::Off(_))
        ),
        "off the sheet, at {}: {off:?}",
        T::NAME
    );
}

#[test]
fn the_edge_door_reads_a_segment_on_a_sheared_sheet_at_both_scalars() {
    the_edge_door_reads_a_segment_on_a_sheared_sheet::<f64>();
    the_edge_door_reads_a_segment_on_a_sheared_sheet::<Interval>();
}

/// **A point is shown in band of a chart only where the walk settles it
/// there** ([`crate::IncidenceRefusal::shown_in_band`]): in the band of the
/// ring at each scalar, and not where the walk stops with a cell kept, on a
/// point whose box reaches from the band to past it.
#[test]
fn a_point_is_shown_in_band_only_where_the_walk_settles_it() {
    fn shown<T: geom_core::Decide>(x: T) -> bool {
        let y = x * T::from_f64(0.0);
        let read = crate::read_point_incidence(
            Point3::new(x, y, T::from_f64(0.5)),
            &ring::<T>(),
            run_band(),
        );
        match read {
            Err(PcurveCertifyError::Incidence(refused)) => {
                assert!(!refused.read().is_definite(), "{refused:?}");
                refused.shown_in_band()
            }
            other => panic!("the point is not decided: {other:?}"),
        }
    }
    let band = run_band();
    let middle = 0.5 * (band.zero() + band.escalate());
    assert!(shown(1.0 + middle));
    assert!(shown(Interval::from_bounds(1.0 + middle, 1.0 + middle)));
    assert!(!shown(Interval::from_bounds(
        1.0 + middle,
        1.0 + 4.0 * band.escalate()
    )));
}

/// [`patch`] at a scale of a tenth to ten, placed within ten of the
/// origin, its weights within a decade of one another: a chart whose own
/// evaluation rounds far inside the zero band. Not the coincident mode:
/// two equal rows of unequal weights make a sheet a band thin over a
/// width, which the walk's visit cap stops on unsettled
/// (`work/pcert/the-spline-incidence-read-dives-where-its-floors-already-decide.md`).
fn near_patch(rng: &mut test_utils::fuzz::Rng) -> (NurbsSurface<f64>, &'static str) {
    let (chart, mode) = loop {
        let (chart, mode) = patch(rng);
        if mode != "coincident" {
            break (chart, mode);
        }
    };
    let (lo, hi) = super::shadow_box(chart.control());
    let size = (0..3)
        .map(|k| (hi[k] - lo[k]).powi(2))
        .sum::<f64>()
        .sqrt()
        .max(1e-300);
    let f = 10f64.powf(rng.range(-1.0, 1.0)) / size;
    let o = Vec3::new(
        rng.range(-10.0, 10.0),
        rng.range(-10.0, 10.0),
        rng.range(-10.0, 10.0),
    );
    let control = chart
        .control()
        .iter()
        .map(|p| Point3::new((p.x - lo[0]) * f, (p.y - lo[1]) * f, (p.z - lo[2]) * f) + o)
        .collect();
    let weights = chart
        .weights()
        .iter()
        .map(|_| 10f64.powf(rng.range(-0.5, 0.5)))
        .collect();
    let chart = NurbsSurface::new(
        chart.knot_values_u().clone(),
        chart.knot_values_v().clone(),
        control,
        weights,
    )
    .unwrap();
    (chart, mode)
}

/// The unit cylinder `z ∈ [0, 1]` over `[0, 1.2]` rad from `x̂`, in two
/// rational quadratic sub-arcs.
fn ring<T: geom_core::Real>() -> Surface<T> {
    let h = 1.2 / 2.0;
    let mut ku = vec![0.0; 3];
    ku.extend([0.5; 2]);
    ku.extend([1.0; 3]);
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for j in 0..=4 {
        let theta = j as f64 * h / 2.0;
        let (r, w) = if j % 2 == 1 {
            (1.0 / (h / 2.0).cos(), (h / 2.0).cos())
        } else {
            (1.0, 1.0)
        };
        for z in [0.0, 1.0] {
            control.push(Point3::new(r * theta.cos(), r * theta.sin(), z));
            weights.push(w);
        }
    }
    let net = NurbsSurface::new(
        KnotVector::clamped(ku, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        weights,
    )
    .unwrap();
    Surface::Nurbs(Arc::new(net.fixture_at(T::from_f64)))
}

/// A circle about the ring's axis at `z = 0.5`, of radius `r`, over the
/// wall's turn less a tenth at each end.
fn read<T: geom_core::Decide>(r: f64) -> Result<(), PcurveCertifyError> {
    let band = Band::linear(Tol::witness()).unwrap();
    let c = |x: f64| T::from_f64(x);
    let circle = Curve3::circle(
        Point3::new(c(0.0), c(0.0), c(0.5)),
        Vec3::new(c(0.0), c(0.0), c(1.0)),
        geom_core::Size::fixture(c(r)),
        Vec3::new(c(1.0), c(0.0), c(0.0)),
    );
    crate::read_edge_incidence(&circle, c(0.1), c(1.1), &ring::<T>(), band)
}

fn the_door_reads_a_circle_against_a_ring_wall<T: geom_core::Decide>() {
    let band = Band::linear(Tol::witness()).unwrap();
    assert_eq!(
        read::<T>(1.0),
        Ok(()),
        "a circle on the wall, at {}",
        T::NAME
    );
    let off = read::<T>(1.0 + 1e-3);
    assert!(
        matches!(
            off.as_ref().err().and_then(crate::IncidenceRead::of),
            Some(crate::IncidenceRead::Off(_))
        ) && off.as_ref().err().and_then(|e| e.chart_carrier_kinds())
            == Some((geom::SurfaceKind::Nurbs, geom::CurveKind::Circle)),
        "a circle a millimetre off the wall, at {}: {off:?}",
        T::NAME
    );
    let near = read::<T>(1.0 + 0.5 * (band.zero() + band.escalate()));
    assert!(
        matches!(
            near.as_ref().err().and_then(crate::IncidenceRead::of),
            Some(crate::IncidenceRead::Undecided(_))
        ),
        "a circle at a band-scale distance from the wall, at {}: {near:?}",
        T::NAME
    );
}

#[test]
fn the_door_reads_a_circle_against_a_ring_wall_at_f64() {
    the_door_reads_a_circle_against_a_ring_wall::<f64>();
}

#[test]
fn the_door_reads_a_circle_against_a_ring_wall_at_interval() {
    the_door_reads_a_circle_against_a_ring_wall::<Interval>();
}

/// A biquadratic-by-linear patch with an interior `u` knot, its every
/// stored scalar lifted by `lift` (a dual's with a unit tangent).
fn knotted_patch<T: geom_core::SpanLocate>(lift: impl Fn(f64) -> T) -> NurbsSurface<T> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for i in 0..4 {
        for j in 0..2 {
            let (x, y) = (f64::from(i) * 0.7, f64::from(j));
            control.push(Point3::new(x, y, 0.2 * x * y + 0.1).map(&lift));
            weights.push(lift(1.0 + 0.25 * f64::from(i % 2)));
        }
    }
    NurbsSurface::new(
        geom_core::spline::Knots::from(ku).fixture_at(&lift),
        geom_core::spline::Knots::from(kv).fixture_at(&lift),
        control,
        weights,
    )
    .unwrap()
}

/// **At a dual the read is the `f64` read**: a chart and a sample whose
/// every coordinate carries a tangent read, on the value channel, what
/// the same chart and sample read at `f64`: `On`, `Off` with the same
/// margin, or the same refusal. Read across the band: on the chart,
/// inside the zero band, through the gap between the zero and the
/// escalation width, and past it. Red where the view keeps the tangent in
/// what it decides or folds it into the value.
#[test]
fn at_a_dual_a_point_reads_what_it_reads_at_f64_across_the_band() {
    use geom_core::Dual64;
    let band = Band::new(1e-9, 1e-8).unwrap();
    let plain = knotted_patch(|x| x);
    let dual = knotted_patch(Dual64::variable);
    let (mut on, mut off, mut refused) = (0, 0, 0);
    for (u, v) in [(0.3, 0.6), (0.5, 0.25), (0.875, 0.9)] {
        let foot = plain.eval(u, v);
        let up = normal(&plain, u, v);
        for lift in [0.0, 2e-10, 5e-9, 2e-8, 1e-3] {
            let q = foot + up * lift;
            let at_f64 = super::spline_point_incidence_as(
                geom_core::test_support::StandIn::Reading,
                &plain,
                q,
                band,
            );
            let at_dual = super::spline_point_incidence_as(
                geom_core::test_support::StandIn::Reading,
                &dual,
                q.map(Dual64::variable),
                band,
            );
            let (f, d) = (format!("{at_f64:?}"), format!("{at_dual:?}"));
            assert_eq!(
                f, d,
                "({u}, {v}) lifted {lift}: the dual reads what f64 reads"
            );
            match at_f64 {
                Ok(super::Incidence::On) => on += 1,
                Ok(super::Incidence::Off(_)) => off += 1,
                Err(_) => refused += 1,
            }
        }
    }
    assert!(
        on > 0 && off > 0 && refused > 0,
        "the fixtures read on {on}, off {off}, refused {refused}"
    );
}

/// One homogeneous row of `n` controls, lifted to `T`: polynomial (unit
/// weights) or rational, with weights over a decade.
fn refine_row<T: geom_core::Decide>(
    rng: &mut test_utils::fuzz::Rng,
    n: usize,
    rational: bool,
    lift: &impl Fn(f64) -> T,
) -> Vec<[T; 4]> {
    (0..n)
        .map(|_| {
            let w = if rational { rng.range(0.3, 3.0) } else { 1.0 };
            [
                lift(w * rng.range(-2.0, 2.0)),
                lift(w * rng.range(-2.0, 2.0)),
                lift(w * rng.range(-2.0, 2.0)),
                lift(w),
            ]
        })
        .collect()
}

/// Whether [`super::refined`] and [`super::refined_by_scan`] answer one
/// row alike, every channel's bracket bit for bit; `true` where the
/// answer is a row.
fn refine_agrees<T: geom_core::Decide>(
    knots: &geom_core::spline::Knots<T>,
    row: &[[T; 4]],
    label: &str,
) -> bool {
    use super::{refined, refined_by_scan};
    // `Debug` spells every channel to its last bit and a zero's sign, a
    // `Dual`'s derivative included.
    let bits = |x: T| format!("{x:?}");
    let plain = (
        refined::<T>(knots, row.to_vec()),
        refined_by_scan::<T>(knots, row.to_vec()),
    );
    assert_eq!(
        plain
            .0
            .as_ref()
            .map(|r| r.iter().map(|c| c.map(bits)).collect::<Vec<_>>()),
        plain
            .1
            .as_ref()
            .map(|r| r.iter().map(|c| c.map(bits)).collect::<Vec<_>>()),
        "{label}: the value-only row"
    );
    plain.0.is_some()
}

/// [`refine_agrees`] at `Dual<f64>` and `Dual<Interval>` on `runs`, each
/// knot and control carrying a derivative; `true` where both refine.
fn refine_agrees_at_duals(
    rng: &mut test_utils::fuzz::Rng,
    runs: &[(f64, core::num::NonZeroUsize)],
    p: usize,
    rational: bool,
    label: &str,
) -> bool {
    use geom_core::dual::Dual;
    use geom_core::spline::Knots;
    let n = runs.iter().map(|r| r.1.get()).sum::<usize>() - p - 1;
    let knot = |x: f64| Dual::new(x, 0.25 * x + 0.5);
    let control = |x: f64| Dual::new(x, 0.5 * x - 0.25);
    let lifted: Vec<_> = runs.iter().map(|&(v, k)| (knot(v), k)).collect();
    let row = refine_row(rng, n, rational, &control);
    let at_dual = refine_agrees(
        &Knots::new(lifted, p).unwrap(),
        &row,
        &format!("{label}, Dual<f64>"),
    );
    let point = <Interval as geom_core::Real>::from_f64;
    let lifted: Vec<_> = runs
        .iter()
        .map(|&(v, k)| (Dual::new(point(v), point(0.25 * v + 0.5)), k))
        .collect();
    let row = refine_row(rng, n, rational, &|x| {
        Dual::new(point(x), point(0.5 * x - 0.25))
    });
    let at_both = refine_agrees(
        &Knots::new(lifted, p).unwrap(),
        &row,
        &format!("{label}, Dual<Interval>"),
    );
    at_dual && at_both
}

/// **A refined row is the scanned row's, bit for bit**
/// ([`super::refined`] against [`super::refined_by_scan`]), at `f64`, at
/// `Interval` and at the duals. The table is the knots a
/// lookup can misread: simple and repeated interior knots, one of full
/// multiplicity, breakpoints a rounding apart, a zero breakpoint entered
/// with either sign, a clamp and an interior knot wider than a point, a
/// poisoned weight, a rational row. The search draws nets of degree one
/// to four with up to twenty-four interior breakpoints.
///
/// Point knots take the in-place cut
/// (`geom_core::spline::plan_inputs::refine_in_place`, whose own row
/// holds it to the plans) and wide ones the plans here, so the rows hold
/// both to the scan, at `Dual<f64>` and `Dual<Interval>` as well.
///
/// *Breaks if* a knot's held value is read from another run than the
/// first whose value channel equals it, a value carried from one plan
/// to the next is not the lookup's, or the in-place cut answers other
/// than the plans. Built with
/// `PCERT_RADIAL_PAIR_MUTANT=spline-refine-neighbour-run` (the run after
/// a knot's own) it is red; the carry has no mutant site of its own.
#[test]
fn a_refined_row_is_the_scanned_rows_bit_for_bit() {
    use core::num::NonZeroUsize;
    use geom_core::spline::Knots;
    let m = |n: usize| NonZeroUsize::new(n).unwrap();
    let point = <Interval as geom_core::Real>::from_f64;
    let mut rng = test_utils::fuzz::start("spline-refine-lookup");
    let replay = test_utils::fuzz::replay();

    // The table. Each entry: degree and interior runs; every one refines.
    let next = |x: f64| f64::from_bits(x.to_bits() + 1);
    let table = [
        (
            "simple interior knots",
            3,
            vec![(0.25, 1), (0.5, 1), (0.75, 1)],
        ),
        (
            "repeated interior knots",
            3,
            vec![(0.2, 2), (0.6, 1), (0.8, 2)],
        ),
        ("a knot of full multiplicity", 2, vec![(0.3, 2), (0.7, 1)]),
        (
            "breakpoints a rounding apart",
            3,
            vec![(0.5, 1), (next(0.5), 1), (next(next(0.5)), 2)],
        ),
        ("a zero breakpoint", 2, vec![(-0.5, 1), (0.0, 1), (0.5, 1)]),
        (
            "a negative-zero breakpoint",
            2,
            vec![(-0.5, 1), (-0.0, 1), (0.5, 1)],
        ),
    ];
    for (label, p, interior) in &table {
        let runs = |lo: f64| -> Vec<(f64, NonZeroUsize)> {
            core::iter::once((lo, m(p + 1)))
                .chain(interior.iter().map(|&(v, k)| (v, m(k))))
                .chain(core::iter::once((1.0, m(p + 1))))
                .collect()
        };
        let runs = runs(-1.0);
        let n = runs.iter().map(|r| r.1.get()).sum::<usize>() - p - 1;
        for rational in [false, true] {
            let at_f64 = Knots::new(runs.clone(), *p).unwrap();
            let row = refine_row(&mut rng, n, rational, &|x| x);
            assert!(
                refine_agrees(&at_f64, &row, &format!("{label}, f64, {replay}")),
                "{label}, f64: the row refines"
            );
            let lifted: Vec<_> = runs.iter().map(|&(v, k)| (point(v), k)).collect();
            let at_interval = Knots::new(lifted, *p).unwrap();
            let row = refine_row(&mut rng, n, rational, &point);
            assert!(
                refine_agrees(&at_interval, &row, &format!("{label}, Interval, {replay}")),
                "{label}, Interval: the row refines"
            );
            assert!(
                refine_agrees_at_duals(
                    &mut rng,
                    &runs,
                    *p,
                    rational,
                    &format!("{label}, {replay}")
                ),
                "{label}, Dual: the row refines"
            );
        }
    }

    // Knots wider than a point, and a poisoned weight: the refusals.
    let wide = Interval::from_bounds;
    let clamp_wide = Knots::new(
        vec![
            (wide(0.0, 1e-9), m(4)),
            (point(0.4), m(1)),
            (point(0.6), m(2)),
            (point(1.0), m(4)),
        ],
        3,
    )
    .unwrap();
    let interior_wide = Knots::new(
        vec![
            (point(0.0), m(4)),
            (point(0.4), m(1)),
            (wide(0.6, 0.6 + 1e-9), m(1)),
            (point(1.0), m(4)),
        ],
        3,
    )
    .unwrap();
    let row = refine_row(&mut rng, 7, true, &point);
    refine_agrees(&clamp_wide, &row, &format!("a wide clamp, {replay}"));
    let row = refine_row(&mut rng, 6, true, &point);
    assert!(
        !refine_agrees(
            &interior_wide,
            &row,
            &format!("a wide interior knot, {replay}")
        ),
        "a wide interior knot refuses"
    );
    let simple = Knots::new(vec![(0.0, m(4)), (0.3, m(1)), (0.7, m(1)), (1.0, m(4))], 3).unwrap();
    let mut row = refine_row(&mut rng, 6, true, &|x| x);
    row[2][3] = f64::NAN;
    assert!(
        !refine_agrees(&simple, &row, &format!("a poisoned weight, {replay}")),
        "a poisoned weight refuses"
    );

    // The search.
    for case in 0..test_utils::fuzz::scaled(24) {
        let p = 1 + rng.below(4);
        let mut breaks: Vec<f64> = (0..rng.below(25)).map(|_| rng.range(0.01, 0.99)).collect();
        breaks.sort_by(f64::total_cmp);
        breaks.dedup();
        let runs: Vec<(f64, NonZeroUsize)> = core::iter::once((0.0, m(p + 1)))
            .chain(breaks.iter().map(|&v| (v, m(1 + rng.below(p)))))
            .chain(core::iter::once((1.0, m(p + 1))))
            .collect();
        let n = runs.iter().map(|r| r.1.get()).sum::<usize>() - p - 1;
        let rational = case % 2 == 1;
        let label = format!(
            "case {case}, degree {p}, {} breakpoints, {replay}",
            breaks.len()
        );
        let row = refine_row(&mut rng, n, rational, &|x| x);
        refine_agrees(&Knots::new(runs.clone(), p).unwrap(), &row, &label);
        let lifted: Vec<_> = runs.iter().map(|&(v, k)| (point(v), k)).collect();
        let row = refine_row(&mut rng, n, rational, &point);
        refine_agrees(&Knots::new(lifted, p).unwrap(), &row, &label);
        refine_agrees_at_duals(&mut rng, &runs, p, rational, &label);
    }
}

/// **A cell with a weight not shown positive has no floor**
/// ([`super::Net::floor`]): the hull holds the cell only where every
/// weight is positive. A bilinear cell's floor against a sample 9 off it
/// is a distance past the band; with one weight's bracket reaching zero,
/// or at `f64` one weight below zero, it is the poison.
#[test]
fn a_cell_with_a_weight_not_shown_positive_has_no_floor() {
    let chart = NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.25),
        ],
        vec![1.0; 4],
    )
    .unwrap()
    .fixture_at(lift);
    let net = Net::of(&chart, run_band()).expect("the patch cuts");
    let moved = Point3::new(0.5, 0.5, 9.0).map(lift) - net.centre;
    let mut cell = net.cells[0].clone();
    let floor = net.floor(&cell, moved);
    assert!(
        floor.lo() > run_band().escalate(),
        "a cell of positive weights floors a sample 9 off it past the band: {floor:?}"
    );
    cell.net[1][3] = Interval::from_bounds(-1e-3, 1.0);
    assert!(
        <Interval as geom_core::Real>::is_poison(net.floor(&cell, moved)),
        "a cell whose weight reaches zero has no floor"
    );
    // At `f64` a weight below zero divides cleanly, so only the check
    // keeps its cell's floor the poison.
    let plain =
        chart.fixture_at(<geom_core::Interval as geom_core::spline::SpanLocate>::value_channel);
    let net = Net::of(&plain, run_band()).expect("the patch cuts");
    let mut cell = net.cells[0].clone();
    cell.net[1][3] = -1.0;
    let moved = Point3::new(0.5, 0.5, 9.0) - net.centre;
    assert!(
        net.floor(&cell, moved).is_nan(),
        "an f64 cell whose weight is below zero has no floor"
    );
}

/// A bilinear wall from the side `[−1, 1]` at height 0 to a turned side of
/// half length `h` at height 1, and a point at `(u, v)` of it, moved `off`
/// along its middle's normal.
fn turned_wall<T: geom_core::Decide<Value = T>>(
    h: T,
    (turn, off): (f64, f64),
    (u, v): (f64, f64),
) -> (NurbsSurface<T>, Point3<T>) {
    let (zero, one, k) = (T::zero(), T::one(), T::from_f64);
    let (s, c) = (k(turn.sin()), k(turn.cos()));
    let [a, b] = [-one, one].map(|x| Point3::new(x, -one, zero));
    let [p, q] = [-h, h].map(|x| Point3::new(x * c + h * s, x * s - h * c, one));
    let line = |x: Point3<T>, y: Point3<T>, t: T| x + (y - x) * t;
    let at = |u: f64, v: f64| line(line(a, b, k(u)), line(p, q, k(u)), k(v));
    let n = {
        let mid = |x: Point3<T>| x.map(super::middle);
        let (du, dv) = (
            mid(at(1.0, v)) - mid(at(0.0, v)),
            mid(at(u, 1.0)) - mid(at(u, 0.0)),
        );
        du.cross(dv).normalize() * off
    };
    let sample = at(u, v) + Vec3::new(k(n.x), k(n.y), k(n.z));
    let knots = || {
        geom_core::spline::Knots::from(KnotVector::bezier(1, (0.0, 1.0)).unwrap())
            .fixture_at(T::from_f64)
    };
    // Row-major in `u`: each side's foot and top.
    let net = vec![a, p, b, q];
    (
        NurbsSurface::new(knots(), knots(), net, vec![one; 4]).unwrap(),
        sample,
    )
}

/// **A foot that the middles stand on ends the read of its sample**: over a
/// box that moves the wall by thousands of times the band, a sample of it is
/// unsettled by one reading and no cell is walked, at a symbolic scalar and at
/// a bare enclosure. At one point the same samples read on, and a sample that
/// no member has on the wall is shown off. Red with
/// `PCERT_RADIAL_PAIR_MUTANT=spline-walk-past-a-met-foot`, which walks
/// thousands of cells for each.
#[test]
fn a_foot_the_middles_stand_on_ends_the_read() {
    use geom_core::k_stats::Bracket;
    use geom_core::{ParamSymbol, Sym, SymBudget, SymRules};
    fn read<T: geom_core::Decide<Value = T>>(h: T, off: f64, at: (f64, f64)) -> (Read<T>, usize) {
        let (wall, sample) = turned_wall(h, (0.3, off), at);
        let net = Net::of(&wall, run_band()).unwrap();
        let bracket = Bracket::open();
        let read = net.read_from(sample, run_band(), Some(&mut None));
        let log = bracket.finish();
        (read, log.verdicts.len() + log.escalations.len())
    }
    let (lo, hi) = (0.599, 0.601);
    let boxed = || Interval::from_bounds(lo, hi);
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for at in [(0.37, 0.81), (0.9, 1.0)] {
        let met = |what: &str, unsettled: bool, asked: usize| {
            assert!(unsettled, "{at:?}, {what}: unsettled");
            assert_eq!(asked, 1, "{at:?}, {what}: the foot alone is read");
        };
        let (got, asked) = read(boxed(), 0.0, at);
        met("an enclosure", matches!(got, Read::Unsettled(_)), asked);
        geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
            let h = Sym::param_over(ParamSymbol::new(1), boxed(), lo, hi);
            let (got, asked) = read(h, 0.0, at);
            met("symbolic", matches!(got, Read::Unsettled(_)), asked);
        });
        assert!(matches!(read(0.6, 0.0, at).0, Read::On), "{at:?} at f64");
        assert!(matches!(read(boxed(), 0.05, at).0, Read::Off(_)), "{at:?}");
    }
}
