//! **The offset door reads a far spline pair about its own point**
//! (`topo::section_near`, `offset_derive`'s plane × wall and wall × wall
//! sections): the pair moved by `d` along `y` and `z`, at ε `1.4e-12` at
//! 300, 520, 700 and 900 m and at `2e-12` at 520, 700 and 900 m. Each
//! section is read about the pair's own point and written back
//! (`geom_brep::ImplicitSection::read_about`, `geom_brep::Section::branch_about`),
//! so each derives. Read in world coordinates the wall × wall section
//! refuses from 520 m at `1.4e-12` (`TubeNotOneArc`, undecided), red under
//! `SSI_MARCH_MUTANT=world-coordinates`. The plane × wall section derives
//! in world coordinates too at these rows; the hazard its re-posing
//! answers is measured on other poses at the same ε, in geom-brep's rows:
//! a plane grazing a far wall, tilted toward the wall's normal, and a
//! plane across the far folded strip refuse their tubes when read in
//! world coordinates. These rows are geom-brep's far rows
//! (`tests/shared/tol.rs`, `FAR_ROWS`), copied here: a test of another
//! crate cannot reach that module.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};
use std::sync::Arc;

const COLS: [(f64, f64); 4] = [(0.0, 0.0), (0.35, 0.14), (0.70, 0.24), (1.05, 0.30)];
fn wall(d: f64) -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let mut c = Vec::new();
    for (x, y) in COLS {
        c.push(Point3::new(x, y + d, d));
        c.push(Point3::new(x, y + d, 0.8 + d));
    }
    NurbsSurface::new(ku, kv, c, vec![1.0; 8]).unwrap()
}
fn plane(d: f64) -> Surface<f64> {
    let n = Vec3::new(0.0, 0.25, 1.0);
    let n = n / n.norm();
    let u = Vec3::new(1.0, 0.0, 0.0);
    let u = (u - n * u.dot(n)) / (u - n * u.dot(n)).norm();
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, d, 0.4 + d), n, u),
    }
}
fn plane_seed(d: f64) -> Curve3<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let c = COLS
        .iter()
        .map(|&(x, y)| Point3::new(x, y + d, 0.4 - 0.25 * y + d))
        .collect();
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(k, c, vec![1.0; 4]).unwrap()))
}
fn bilinear(corners: [[f64; 3]; 4], u: (f64, f64), v: (f64, f64), d: f64) -> NurbsSurface<f64> {
    let k = |(a, b): (f64, f64)| KnotVector::clamped(vec![a, a, b, b], 1).unwrap();
    let [p00, p10, p01, p11] = corners.map(|c| Point3::new(c[0], c[1] + d, c[2] + d));
    NurbsSurface::new(k(u), k(v), vec![p00, p01, p10, p11], vec![1.0; 4]).unwrap()
}
const C: f64 = 0.4;
const E: f64 = 0.3;
fn saddle(d: f64) -> NurbsSurface<f64> {
    bilinear(
        [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, C],
        ],
        (0.0, 1.0),
        (0.0, 1.0),
        d,
    )
}
fn upright(d: f64) -> NurbsSurface<f64> {
    let x = |y: f64, z: f64| 0.5 + E * y * z;
    let (y0, y1, z0, z1) = (-0.2, 1.2, -0.5, 1.5);
    bilinear(
        [
            [x(y0, z0), y0, z0],
            [x(y1, z0), y1, z0],
            [x(y0, z1), y0, z1],
            [x(y1, z1), y1, z1],
        ],
        (y0, y1),
        (z0, z1),
        d,
    )
}
fn crease_seed(d: f64) -> Curve3<f64> {
    let n = 9usize;
    let pts: Vec<_> = (0..n)
        .map(|i| {
            let y = 0.1 + 0.8 * i as f64 / (n - 1) as f64;
            let x = 0.5 / (1.0 - C * E * y * y);
            Point3::new(x, y + d, C * x * y + d)
        })
        .collect();
    let mut kn = vec![0.0, 0.0];
    for i in 1..n - 1 {
        kn.push(i as f64 / (n - 1) as f64);
    }
    kn.extend([1.0, 1.0]);
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(KnotVector::clamped(kn, 1).unwrap(), pts, vec![1.0; n]).unwrap(),
    ))
}
/// The section `topo::section_near` derives of `a` and `b` from `seed`
/// at ε `e`, or the test's failure.
fn derived(
    a: &Surface<f64>,
    b: &Surface<f64>,
    seed: &Curve3<f64>,
    e: f64,
    at: &str,
) -> Curve3<f64> {
    let base = Band::linear(Tol::witness()).expect("the run's band forms");
    let band = Band::new(e, e * base.escalate() / base.zero()).expect("a band at ε");
    let span = (0.0, 1.0);
    let region = geom_brep::Reach::of_span(seed, span).expect("the seed has a region");
    match topo::section_near(
        Some(topo::SectionLane::f64()),
        (a, b),
        (seed, span),
        &region,
        geom_core::test_support::fixture_lever(1.0),
        band,
    ) {
        Ok(Ok(c)) => c,
        other => panic!("{at}: the pair derives its section, got {other:?}"),
    }
}

/// `c`'s point at the share `t` of its knot span: a derived section is a
/// spline.
fn along(c: &Curve3<f64>, t: f64) -> Point3<f64> {
    let Curve3::Nurbs(n) = c else {
        panic!("a spline pair's section is a spline: {c:?}")
    };
    let (lo, hi) = n.domain();
    n.eval(lo + (hi - lo) * t)
}

const ROWS: [(f64, f64); 7] = [
    (1.4e-12, 300.0),
    (1.4e-12, 520.0),
    (1.4e-12, 700.0),
    (1.4e-12, 900.0),
    (2.0e-12, 520.0),
    (2.0e-12, 700.0),
    (2.0e-12, 900.0),
];

#[test]
fn a_far_plane_and_wall_derive_their_section_about_their_own_point() {
    for (e, d) in ROWS {
        let at = format!("plane × wall, ε {e:e} at {d} m");
        let p = plane(d);
        let c = derived(
            &p,
            &Surface::Nurbs(Arc::new(wall(d))),
            &plane_seed(d),
            e,
            &at,
        );
        for t in [0.1, 0.5, 0.9] {
            let q = along(&c, t);
            let r = geom_brep::implicit_residual(&p, q).abs();
            assert!(
                r <= 2.0 * e,
                "{at}: the section lies on the plane, {r:e} m off at {q:?}"
            );
            assert!(
                (q.y - d).abs() < 1.0 && (q.z - d).abs() < 1.0,
                "{at}: where the pair is: {q:?}"
            );
        }
    }
}

#[test]
fn a_far_wall_pair_derives_its_section_about_its_own_point() {
    for (e, d) in ROWS {
        let at = format!("wall × wall, ε {e:e} at {d} m");
        let (a, b) = (
            Surface::Nurbs(Arc::new(saddle(d))),
            Surface::Nurbs(Arc::new(upright(d))),
        );
        let c = derived(&a, &b, &crease_seed(d), e, &at);
        for t in [0.1, 0.5, 0.9] {
            let q = along(&c, t);
            let y = q.y - d;
            let x = 0.5 / (1.0 - C * E * y * y);
            let on = Point3::new(x, y + d, C * x * y + d);
            assert!(
                q.distance(on) <= 2.0 * e,
                "{at}: the section is the moved crease, {:e} m off",
                q.distance(on)
            );
        }
    }
}
