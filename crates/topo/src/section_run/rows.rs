//! The run straight across an edge, against boundaries whose sections are
//! known: each is read at `f64` and at `Interval`, whose lower end is the
//! run that holds.

use geom::{Curve3, NurbsCurve3};
use geom_brep::Station;
use geom_core::{Bounds as _, Decide, Interval, Point3, Real, Size, UnitVec3, Vec3};
use slotmap::KeyData;

use super::Rim;
use crate::entity::EdgeKey;

fn key(k: u64) -> EdgeKey {
    EdgeKey::from(KeyData::from_ffi((1 << 32) | (k + 1)))
}

type Edge<T> = (Curve3<T>, (T, T));

/// A pose no axis lines up with.
fn placed<T: Real>([x, y]: [f64; 2]) -> Point3<T> {
    let (s, c) = 0.7_f64.sin_cos();
    let (st, ct) = 0.4_f64.sin_cos();
    let f = T::from_f64;
    Point3::new(
        f(0.3) + f(c) * f(x) - f(s * ct) * f(y),
        f(-0.2) + f(s) * f(x) + f(c * ct) * f(y),
        f(0.1) + f(st) * f(y),
    )
}

fn direction<T: Real>(v: [f64; 2]) -> Vec3<T> {
    placed(v) - placed([0.0, 0.0])
}

fn segment<T: Decide>(a: [f64; 2], b: [f64; 2]) -> Edge<T> {
    let (from, to) = (placed::<T>(a), placed::<T>(b));
    let (dir, length) = UnitVec3::chord(to - from);
    (Curve3::line(from, dir), (T::zero(), length))
}

fn polygon<T: Decide>(corners: &[[f64; 2]]) -> Vec<Edge<T>> {
    (0..corners.len())
        .map(|k| segment(corners[k], corners[(k + 1) % corners.len()]))
        .collect()
}

fn circle<T: Decide>(radius: f64) -> Edge<T> {
    let (u, v) = (direction::<T>([1.0, 0.0]), direction::<T>([0.0, 1.0]));
    (
        Curve3::circle(
            placed([0.0, 0.0]),
            u.cross(v),
            Size::new(T::from_f64(radius)).unwrap(),
            u,
        ),
        (T::zero(), T::tau()),
    )
}

/// A closed cubic spline with no crease, its ends one point.
fn spline_loop() -> Edge<f64> {
    let corners: Vec<Point3<f64>> = [
        [1.0, 0.0],
        [1.1, 0.8],
        [0.2, 1.3],
        [-0.9, 0.9],
        [-1.2, -0.1],
        [-0.8, -0.9],
        [0.3, -1.2],
        [1.0, -0.8],
        [1.0, 0.0],
    ]
    .into_iter()
    .map(placed)
    .collect();
    let knots = vec![
        0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 6.0, 6.0, 6.0,
    ];
    let weights = vec![1.0; corners.len()];
    let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
    let curve = NurbsCurve3::new(knots, corners, weights).unwrap();
    (Curve3::Nurbs(std::sync::Arc::new(curve)), (0.0, 6.0))
}

/// The run read from edge `own` of the boundary `edges`, at `part` of
/// its span.
fn run<T: Decide>(edges: &[Edge<T>], own: usize, part: f64) -> T {
    let (carrier, (t0, t1)) = &edges[own];
    let station = Station::on(carrier, *t0 + (*t1 - *t0) * T::from_f64(part));
    let rim = Rim::bounded_by(
        edges
            .iter()
            .enumerate()
            .map(|(k, (carrier, span))| (key(k as u64), carrier.clone(), *span))
            .collect(),
    );
    rim.run_across(key(own as u64), &station).unwrap().length()
}

/// The least distance from the station to a crossing of its plane by the
/// boundary, off the edge's own touch, by dense sampling: what the run is
/// never past.
fn sampled(edges: &[Edge<f64>], own: usize, part: f64) -> f64 {
    let (carrier, (t0, t1)) = &edges[own];
    let t = t0 + (t1 - t0) * part;
    let station = Station::on(carrier, t);
    let tau = station.tangent().normalize();
    let height = |p: Point3<f64>| (p - station.point()).dot(tau);
    let mut least = f64::MAX;
    for (k, (carrier, (a, b))) in edges.iter().enumerate() {
        const N: usize = 20_000;
        let at = |i: usize| a + (b - a) * (i as f64 / N as f64);
        for i in 0..N {
            let (p, q) = (carrier.eval(at(i)), carrier.eval(at(i + 1)));
            if k == own && at(i) <= t && t <= at(i + 1) {
                continue;
            }
            let (hp, hq) = (height(p), height(q));
            if hp * hq <= 0.0 {
                least = least.min(
                    (p - station.point())
                        .norm()
                        .max((q - station.point()).norm()),
                );
            }
        }
    }
    least
}

const STRIP: f64 = 1e-3;

/// Each boundary, the edge it is read across, where along it, and the
/// ends the run is held between.
fn cases<T: Decide>() -> Vec<(&'static str, T, [f64; 2])> {
    let slope = (0.5_f64).tan();
    let triangle = polygon::<T>(&[[0.0, 0.0], [1.0, 0.0], [1.0, slope]]);
    let strip = polygon::<T>(&[[0.0, 0.0], [1.0, 0.0], [1.0, STRIP], [0.0, STRIP]]);
    let widening = polygon::<T>(&[
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.9, 1.0],
        [0.9, STRIP],
        [0.0, STRIP],
    ]);
    let ring = vec![circle::<T>(1.0), circle::<T>(1.0 + STRIP)];
    let holed = vec![circle::<T>(1.0), circle::<T>(0.01)];
    vec![
        // The section goes to nothing at a corner narrower than a right
        // angle, where the face is a unit wide.
        (
            "a corner's edge at its foot",
            run(&triangle, 0, 1e-6),
            [0.4e-6, 0.55e-6],
        ),
        (
            "a corner's edge at its middle",
            run(&triangle, 0, 0.5),
            [0.2, 0.5 * slope],
        ),
        ("a strip", run(&strip, 0, 0.37), [0.999 * STRIP, STRIP]),
        // Only the strip's own width counts beside the strip.
        (
            "a strip that widens",
            run(&widening, 0, 0.37),
            [0.999 * STRIP, STRIP],
        ),
        ("the wide part of it", run(&widening, 0, 0.95), [0.99, 1.0]),
        ("a disc", run(&[circle::<T>(1.0)], 0, 0.3), [1.95, 2.0]),
        // Across a thin ring from its inner rim the section ends at the
        // outer one, and the hole's far side stands 2 away.
        (
            "a ring from its inner rim",
            run(&ring, 0, 0.3),
            [0.99 * STRIP, STRIP],
        ),
        (
            "a ring from its outer rim",
            run(&ring, 1, 0.3),
            [0.99 * STRIP, STRIP],
        ),
        // Beside a small hole the far side of the hole is nearer than the
        // face's own end: short of the truth, 0.99, and never past it.
        ("beside a small hole", run(&holed, 1, 0.3), [0.0195, 0.02]),
    ]
}

/// The sections' own lengths, held from below.
#[test]
fn a_faces_run_across_its_edge_is_its_sections() {
    for (what, run, [lo, hi]) in cases::<f64>() {
        assert!((lo..=hi * (1.0 + 1e-9)).contains(&run), "{what}: {run:e}");
    }
    for (what, run, [lo, hi]) in cases::<Interval>() {
        assert!(
            (lo..=hi * (1.0 + 1e-9)).contains(&run.lo()),
            "{what}: {run:?}"
        );
    }
}

/// A face whose whole boundary is one closed spline reads its own width
/// at every station, near the seam and off it, and never past the
/// nearest crossing.
#[test]
fn a_closed_splines_face_runs_across_it() {
    let edges = [spline_loop()];
    for k in 1..40 {
        let part = f64::from(k) / 40.0;
        let (read, truth) = (run(&edges, 0, part), sampled(&edges, 0, part));
        assert!(read <= truth, "{part}: {read:e} past {truth:e}");
        assert!(read >= 0.75 * truth, "{part}: {read:e} of {truth:e}");
    }
}

/// The run is never past the nearest crossing of any of the boundaries,
/// from any of their edges.
#[test]
fn no_run_is_past_the_boundarys_nearest_crossing() {
    let boundaries: [Vec<Edge<f64>>; 4] = [
        polygon(&[[0.0, 0.0], [1.0, 0.0], [1.3, 0.7], [0.4, 0.2], [0.1, 0.9]]),
        polygon(&[[0.0, 0.0], [2.0, 0.0], [2.0, 0.01], [0.0, 0.02]]),
        vec![circle(1.0), circle(0.3)],
        vec![spline_loop(), circle(0.25)],
    ];
    for (b, edges) in boundaries.iter().enumerate() {
        for own in 0..edges.len() {
            for part in [0.03, 0.21, 0.5, 0.77, 0.94] {
                let (read, truth) = (run(edges, own, part), sampled(edges, own, part));
                assert!(
                    read > 0.0 && read <= truth * (1.0 + 1e-3),
                    "boundary {b}, edge {own} at {part}: {read:e} against {truth:e}"
                );
            }
        }
    }
}

/// **An edge about to replace two reads the face as it will be**: a disc
/// and a square with a side in two, each boundary stored in two pieces
/// the edge joins, read the runs of the boundary stored whole, where the
/// stored piece's own reading stops at the other piece.
#[test]
fn a_joined_edge_reads_the_runs_of_the_edge_it_becomes() {
    let whole = circle::<f64>(1.0);
    let (disc, (t0, t1)) = (whole.0.clone(), whole.1);
    let cut = t0 + (t1 - t0) * 0.4;
    let square = polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    let (side, (a, b)) = square[0].clone();
    let halved = a + (b - a) * 0.4;
    let mut parted = square.clone();
    parted[0].1 = (a, halved);
    parted.push((side, (halved, b)));
    for (what, joined, stored, gone) in [
        (
            "disc",
            vec![whole],
            vec![(disc.clone(), (t0, cut)), (disc, (cut, t1))],
            1,
        ),
        ("square", square, parted, 4),
    ] {
        let (carrier, span) = &joined[0];
        let rim = Rim::bounded_by(
            stored
                .into_iter()
                .enumerate()
                .map(|(k, (carrier, span))| (key(k as u64), carrier, span))
                .collect(),
        );
        for part in [0.1, 0.5, 0.7] {
            let station = Station::on(carrier, span.0 + (span.1 - span.0) * part);
            let read = rim
                .run_across_joined(&[key(0), key(gone)], (carrier, *span), &station)
                .unwrap()
                .length();
            assert_eq!(read, run(&joined, 0, part), "{what} at {part}");
            assert!(read > 0.9, "{what} at {part}: {read:e}");
        }
    }
}

/// **At the vertex two pieces run through as one, the face runs what it
/// runs across the edge they make**, however the pieces are listed and
/// wherever the cut stands: never past the whole edge's nearest crossing,
/// and never much short of it. A closed edge cut in two meets itself at
/// both ends.
#[test]
fn a_cut_edges_run_at_its_vertex_is_the_whole_edges_run_there() {
    let boundaries = [
        ("disc", vec![circle::<f64>(1.0)]),
        ("ring", vec![circle(1.0), circle(0.7)]),
        (
            "kite",
            polygon(&[[0.0, 0.0], [1.0, 0.0], [1.3, 0.7], [0.4, 0.2], [0.1, 0.9]]),
        ),
        ("spline and hole", vec![spline_loop(), circle(0.25)]),
    ];
    for (what, edges) in boundaries {
        let (carrier, (t0, t1)) = edges[0].clone();
        for part in [0.05, 0.31, 0.47, 0.86] {
            let cut = t0 + (t1 - t0) * part;
            let gone = edges.len() as u64;
            let mut stored: Vec<_> = edges
                .iter()
                .enumerate()
                .map(|(k, (carrier, span))| (key(k as u64), carrier.clone(), *span))
                .collect();
            stored[0].2 = (t0, cut);
            stored.push((key(gone), carrier.clone(), (cut, t1)));
            let rim = Rim::bounded_by(stored);
            let truth = sampled(&edges, 0, part);
            for at in [
                [(key(0), cut), (key(gone), cut)],
                [(key(gone), cut), (key(0), cut)],
            ] {
                let read = rim.run_across_through(at).unwrap().length();
                assert!(
                    read <= truth * (1.0 + 1e-3),
                    "{what} at {part}: {read:e} past {truth:e}"
                );
                assert!(
                    read >= 0.7 * truth,
                    "{what} at {part}: {read:e} of {truth:e}"
                );
            }
        }
    }
}

/// **The run at a cut edge's vertex at `Interval` is a run the face has**,
/// no farther than the exact one and short of it by a rounding: the ring's
/// section is the chord between its circles, `1 − 0.7` straight in, and the
/// disc's its diameter.
#[test]
fn a_cut_edges_run_at_its_vertex_is_from_below_at_interval() {
    for (what, holes, exact) in [("disc", vec![], 2.0), ("ring", vec![circle(0.7)], 0.3)] {
        let (carrier, (t0, t1)) = circle::<Interval>(1.0);
        for part in [0.13, 0.47, 0.86] {
            let cut = t0 + (t1 - t0) * Interval::from_f64(part);
            let mut stored = vec![
                (key(0), carrier.clone(), (t0, cut)),
                (key(1), carrier.clone(), (cut, t1)),
            ];
            stored.extend(
                holes
                    .iter()
                    .map(|(c, span): &Edge<Interval>| (key(2), c.clone(), *span)),
            );
            let rim = Rim::bounded_by(stored);
            let read = rim
                .run_across_through([(key(0), cut), (key(1), cut)])
                .unwrap()
                .length();
            assert!(
                read.lo() <= exact && read.lo() > exact - 1e-6,
                "{what} at {part}: [{:e}, {:e}] of {exact}",
                read.lo(),
                read.hi()
            );
        }
    }
}

/// An edge that is not the face's own has no run across it.
#[test]
fn an_edge_the_face_does_not_use_reads_none() {
    let (carrier, span) = circle::<f64>(1.0);
    let station = Station::on(&carrier, 1.0);
    let rim = Rim::bounded_by(vec![(key(0), carrier, span)]);
    assert!(rim.run_across(key(7), &station).is_none());
}

/// **An ellipse however thin or large, against its normal chord**: the
/// boundary's other crossing of the plane across it stands at
/// `2(x·n/a², ..)/(n²/a² ..)` along the normal, computed apart at 60
/// digits. Among the stations are ones beside the tips, where the chord
/// is short beside the ellipse. The run is the chord to rounding, and so
/// is its low end over a box whose ends are a rounding apart.
#[test]
fn a_thin_ellipses_run_is_its_normal_chord() {
    const CHORDS: [([f64; 2], f64, f64); 24] = [
        ([1.0, 0.001], 0.01, 2.0300390108341046e-05),
        ([1.0, 0.001], 0.3, 0.0005910496783701739),
        ([1.0, 0.001], 1.5, 0.0019949899882570517),
        ([1.0, 0.001], core::f64::consts::FRAC_PI_2, 0.002),
        ([1.0, 0.001], 3.0, 0.0002822608515043482),
        ([1.0, 0.001], 4.4, 0.001903204445550869),
        ([1.0, 1e-06], 0.01, 1.9999666968308332e-08),
        ([1.0, 1e-06], 0.3, 5.910404133319442e-07),
        ([1.0, 1e-06], 1.5, 1.994989973208124e-06),
        ([1.0, 1e-06], core::f64::consts::FRAC_PI_2, 2e-06),
        ([1.0, 1e-06], 3.0, 2.822400161405696e-07),
        ([1.0, 1e-06], 4.4, 1.90320414777933e-06),
        ([1000.0, 1.0], 0.01, 0.020300390108341046),
        ([1000.0, 1.0], 0.3, 0.5910496783701739),
        ([1000.0, 1.0], 1.5, 1.9949899882570519),
        ([1000.0, 1.0], core::f64::consts::FRAC_PI_2, 2.0),
        ([1000.0, 1.0], 3.0, 0.2822608515043482),
        ([1000.0, 1.0], 4.4, 1.9032044455508688),
        ([1000.0, 0.0001], 0.01, 1.999966667133308e-06),
        ([1000.0, 0.0001], 0.3, 5.9104041332277175e-05),
        ([1000.0, 0.0001], 1.5, 0.0001994989973208109),
        ([1000.0, 0.0001], core::f64::consts::FRAC_PI_2, 0.0002),
        ([1000.0, 0.0001], 3.0, 2.822400161199428e-05),
        ([1000.0, 0.0001], 4.4, 0.00019032041477790352),
    ];
    fn ellipse<T: Decide>([a, b]: [f64; 2]) -> Edge<T> {
        let (u, v) = (direction::<T>([1.0, 0.0]), direction::<T>([0.0, 1.0]));
        let size = |x: f64| Size::new(T::from_f64(x)).unwrap();
        (
            Curve3::ellipse(placed([0.0, 0.0]), u.cross(v), size(a), size(b), u).unwrap(),
            (T::zero(), T::tau()),
        )
    }
    for (semi, t, chord) in CHORDS {
        let part = t / core::f64::consts::TAU;
        let read = [
            run(&[ellipse::<f64>(semi)], 0, part),
            run(&[ellipse::<Interval>(semi)], 0, part).lo(),
        ];
        for read in read {
            assert!(
                read <= chord * (1.0 + 1e-6),
                "{semi:?} at {t}: {read:e} past {chord:e}"
            );
            assert!(
                read >= chord * (1.0 - 1e-6),
                "{semi:?} at {t}: {read:e} of {chord:e}"
            );
        }
    }
}
