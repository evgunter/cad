//! Second review: `nearer` over a box against its members, over both tries.

use super::nearer;
use geom::Curve3;
use geom_core::lift::Embed;
use geom_core::test_support::members::{Draw, Tally, band, trial};
use geom_core::{Interval, Point3, Sign, Tol, Vec3};

fn unit(d: &mut Draw) -> f64 {
    f64::from(u32::try_from(d.word() % 100_000).unwrap()) / 100_000.0
}

fn ellipse(a: f64, b: f64) -> Curve3<f64> {
    Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    ))
}

fn spline(knots: Vec<f64>, p: usize, pts: Vec<[f64; 3]>) -> Curve3<f64> {
    let n = pts.len();
    Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, p).unwrap(),
            pts.into_iter()
                .map(|[x, y, z]| Point3::new(x, y, z))
                .collect(),
            vec![1.0; n],
        )
        .unwrap(),
    ))
}

fn moved<T: geom::StoresFoot>(c: &Curve3<T>, by: Vec3<T>) -> Curve3<T> {
    match c {
        Curve3::Nurbs(n) => Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                n.knot_values().clone(),
                n.control().iter().map(|&q| q + by).collect(),
                n.weights().to_vec(),
            )
            .unwrap(),
        )),
        c => c.translated(by).unwrap(),
    }
}

/// Two branches about one point, each a carrier with a span whose far end
/// moves, with a bound on each that is the gap at a parameter of its own.
/// The nearer in truth may carry the worse bound, so that the second try
/// answers.
#[test]
fn the_nearer_branch_over_both_tries() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let kinds: Vec<(&str, Curve3<f64>, f64)> = vec![
        (
            "line",
            spline(
                vec![0.0, 0.0, 1.0, 1.0],
                1,
                vec![[0.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            ),
            0.4,
        ),
        (
            "two speeds",
            spline(
                vec![0.0, 0.0, 0.4, 1.0, 1.0],
                1,
                vec![[0.0, 0.0, 0.0], [0.0, 0.0, 0.4], [0.0, 0.0, 2.4]],
            ),
            0.4,
        ),
        ("ellipse", ellipse(2.0, 1.0), 0.7),
        (
            "cubic",
            spline(
                vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
                3,
                vec![
                    [0.0, 0.0, 0.0],
                    [0.3, 0.1, 0.0],
                    [0.5, 0.6, 0.1],
                    [0.9, 0.5, 0.3],
                    [1.2, 0.0, 0.2],
                ],
            ),
            0.45,
        ),
    ];
    let boxed: Vec<Curve3<Interval>> = kinds.iter().map(|k| k.1.fixture_at(Embed)).collect();
    let mut d = Draw(0x2_11_234);
    let mut total =
        std::collections::BTreeMap::<String, (usize, usize, usize, usize, usize, usize)>::new();
    let mut bad = vec![];
    for _ in 0..30000 {
        let (i, j) = (
            usize::try_from(d.word() % 4).unwrap(),
            usize::try_from(d.word() % 4).unwrap(),
        );
        // Each carrier is moved so that its point at its own middle parameter
        // stands `gap` from the origin, square to it.
        let base = d.pick(&[0.0, 0.0, 30.0 * eps, 0.05]);
        let apart = d.pick(&[
            0.0, 9.9, 10.01, 10.1, 10.2, 10.3, 10.4, 10.5, 10.6, 10.8, 11.0,
        ]) * eps;
        let worse = [
            d.pick(&[0.0, 0.0, 12.0, 50.0, 1e6]) * eps,
            d.pick(&[0.0, 0.0, 12.0, 50.0, 1e6]) * eps,
        ];
        let half = d.pick(&[0.02, 0.2, 1.0]) * eps;
        let mut long1 =
            || d.pick(&[1.0, 2.0, 4.0, 8.0, 16.0]) * (eps + half * d.pick(&[-0.3, 0.0, 0.3]));
        let long = [long1(), long1()];
        let k = [
            d.pick(&[8.0, 1.0, -4.0]),
            d.pick(&[8.0, 1.0, -4.0]),
            d.pick(&[0.0, 0.0, 1.0]),
            d.pick(&[0.0, 0.0, 1.0]),
        ];
        let swap = d.pick(&[true, false]);
        let shift = [d.pick(&[0.0, 0.3, 0.5]), d.pick(&[0.0, 0.3, 0.5])];
        let at: Vec<(Point3<f64>, Vec3<f64>, f64)> = [i, j]
            .iter()
            .map(|&i| {
                let (c, t) = (&kinds[i].1, kinds[i].2);
                let v = c.deriv(t);
                let n = v
                    .normalize()
                    .cross(Vec3::new(0.3, 0.5, 0.8).normalize())
                    .normalize();
                (c.eval(t), n, v.norm())
            })
            .collect();
        #[allow(clippy::too_many_arguments)]
        fn read<T: geom::StoresFoot>(
            c: [&Curve3<T>; 2],
            t: [f64; 2],
            at: &[(Point3<f64>, Vec3<f64>, f64)],
            (base, apart): (f64, f64),
            worse: [f64; 2],
            long: [f64; 2],
            shift: [f64; 2],
            k: [f64; 4],
            swap: bool,
            p: T,
        ) -> Option<Sign> {
            let f = T::from_f64;
            let gap = [f(base), f(base) + f(apart) + f(k[3]) * p];
            let mut branch = |n: usize| {
                let (q, dir, speed) = at[n];
                // The carrier moved, so that its point at `t` stands `gap` off the origin.
                let to = Vec3::new(
                    f(-q.x) + f(dir.x) * gap[n],
                    f(-q.y) + f(dir.y) * gap[n],
                    f(-q.z) + f(dir.z) * gap[n],
                );
                let c = moved(c[n], to);
                let w = f(long[n] / speed);
                let lo = f(t[n]) - w * f(shift[n]);
                let hi = lo + w + f(k[n]) * p / f(speed);
                ((c, Some((lo, hi))), gap[n] + f(worse[n]))
            };
            let (a, b) = (branch(0), branch(1));
            let o = Point3::new(f(k[2]) * p, T::zero(), T::zero());
            let b_ = band(Tol::witness());
            let got = if swap {
                nearer(o, (&b, &a), b_)
            } else {
                nearer(o, (&a, &b), b_)
            };
            got.ok()
        }
        let t = [kinds[i].2, kinds[j].2];
        let mut tally = Tally::default();
        trial(
            &mut tally,
            (half, tol),
            |p| {
                read(
                    [&boxed[i], &boxed[j]],
                    t,
                    &at,
                    (base, apart),
                    worse,
                    long,
                    shift,
                    k,
                    swap,
                    p,
                )
            },
            |p| {
                read(
                    [&kinds[i].1, &kinds[j].1],
                    t,
                    &at,
                    (base, apart),
                    worse,
                    long,
                    shift,
                    k,
                    swap,
                    p,
                )
            },
            || {
                format!(
                    "{} {} base {base:e} apart {} worse {worse:?} long {long:?} shift {shift:?} k {k:?} swap {swap} ±{half:e}",
                    kinds[i].0,
                    kinds[j].0,
                    apart / eps
                )
            },
        );
        let first_wrong = worse[1] - worse[0] < -apart;
        let e = total
            .entry(format!(
                "{} {}, second try {first_wrong}",
                kinds[i].0, kinds[j].0
            ))
            .or_default();
        e.0 += tally.answered;
        e.1 += tally.open;
        e.2 += tally.wrong;
        e.3 += tally.refused;
        e.4 += tally.parted;
        e.5 += tally.certified;
        if tally.wrong + tally.refused + tally.parted > 0 {
            bad.extend(tally.shown);
        }
    }
    println!(
        "answered open wrong refused parted certified\n{total:#?}\n{}\n{:#?}",
        bad.len(),
        &bad[..bad.len().min(8)]
    );
    assert!(bad.is_empty());
}
