//! **`NurbsSurface::reversed_v` is total and exact.**
//!
//! The door reflects through 0: the net's columns reversed onto
//! `knots_v` negated, on `[−hi, −lo]`. Negation does not round, so no
//! knot vector is refused, and these rows run it over the two
//! populations where a reflection about the chart's own domain is not
//! an `f64` map: interior pairs a user types as mirrored, and the knot
//! vectors the kernel's own loft producer mints for `k` equally spaced
//! sections.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Bounds as _, Interval, Point3, Real as _, Tol};
use profile::SketchPlane;

/// A `3 × nv` net with no symmetry of its own, on a given `knots_v`.
fn surface_on(knots_v: Vec<f64>, pv: usize) -> NurbsSurface<f64> {
    let kv = KnotVector::clamped(knots_v, pv).unwrap();
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let nv = kv.control_count();
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for iu in 0..3usize {
        for iv in 0..nv {
            control.push(Point3::new(
                iu as f64 + 0.37 * iv as f64,
                (iv * iv) as f64 * 0.11 - iu as f64,
                ((iu * 7 + iv * 3) % 5) as f64 * 0.5,
            ));
            weights.push(1.0 + ((iu * 3 + iv * 5) % 7) as f64 * 0.25);
        }
    }
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

/// Whether a surface's `knots_v` is its own reflection about its
/// domain.
fn v_knots_mirror(s: &NurbsSurface<f64>) -> bool {
    let knots = s.knot_values_v();
    let kv = KnotVector::clamped(knots.values().to_vec(), knots.degree()).unwrap();
    kv.is_reflection_of(&kv)
}

/// The whole claim on one surface.
///
/// - The structure is exact: `knots_v` is the source's negated and
///   reversed bit for bit, the net and weights are the source's with
///   each column run back, and `knots_u` is untouched. Twice is the
///   source.
/// - The point at `(u, −v)` is the source's at `(u, v)`. Both sides are
///   one real evaluation, since `−v` is exact; an `f64` evaluation sums
///   its window in the opposite order on the two charts, so the `f64`
///   readings agree to rounding at the net's scale, and the `Interval`
///   enclosures, which each hold the real point, meet.
fn reverses_exactly(s: &NurbsSurface<f64>, what: &str) {
    let r = s.reversed_v();
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let knots = s.knot_values_v().values();
    let reflected: Vec<f64> = knots.iter().rev().map(|k| 0.0 - k).collect();
    assert_eq!(
        bits(r.knot_values_v().values()),
        bits(&reflected),
        "{what}: knots_v is the source's reflected through 0, bit for bit"
    );
    assert_eq!(
        bits(r.knot_values_u().values()),
        bits(s.knot_values_u().values()),
        "{what}: knots_u is carried verbatim"
    );
    let net = |n: &NurbsSurface<f64>| -> Vec<[u64; 4]> {
        n.control()
            .iter()
            .zip(n.weights())
            .map(|(p, w)| [p.x, p.y, p.z, *w].map(f64::to_bits))
            .collect()
    };
    let (got_net, want_net) = (net(&r), net(s));
    let (nu, nv) = s.control_counts();
    for iu in 0..nu {
        for iv in 0..nv {
            let (got, want) = (iu * nv + iv, iu * nv + (nv - 1 - iv));
            assert_eq!(
                got_net[got],
                want_net[want],
                "{what}: net entry ({iu}, {iv}) is the source's ({iu}, {})",
                nv - 1 - iv
            );
        }
    }
    let back = r.reversed_v();
    assert!(
        bits(back.knot_values_v().values()) == bits(knots) && net(&back) == want_net,
        "{what}: reversed twice is the source"
    );

    let scale = s.control().iter().fold(1.0f64, |m, p| {
        m.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    });
    let tol = 8.0 * f64::EPSILON * scale;
    let (ri, si) = (
        r.map_scalar(Interval::from_f64),
        s.map_scalar(Interval::from_f64),
    );
    let ((u0, u1), (v0, v1)) = (s.knot_values_u().domain(), s.knot_values_v().domain());
    // The grid, and every knot: a knot is where the two charts locate
    // their spans from opposite sides.
    let mut vs: Vec<f64> = (0..=16)
        .map(|i| v0 + (v1 - v0) * (i as f64 / 16.0))
        .collect();
    vs.extend_from_slice(knots);
    for iu in 0..=8 {
        let u = u0 + (u1 - u0) * (iu as f64 / 8.0);
        for &v in &vs {
            let (got, want) = (r.eval(u, -v), s.eval(u, v));
            let gap = (got - want).norm();
            assert!(
                gap <= tol,
                "{what}: S′({u}, {}) = {got:?} against S({u}, {v}) = {want:?} (gap {gap:e})",
                -v
            );
            let ui = Interval::from_f64(u);
            let (got, want) = (
                ri.eval(ui, Interval::from_f64(-v)),
                si.eval(ui, Interval::from_f64(v)),
            );
            for (a, b) in [(got.x, want.x), (got.y, want.y), (got.z, want.z)] {
                assert!(
                    a.lo() <= b.hi() && b.lo() <= a.hi(),
                    "{what}: at ({u}, {v}) the Interval enclosures {a:?} and {b:?} \
                     hold one real coordinate, so they meet"
                );
            }
        }
    }
}

/// An interior pair a user WRITES as mirrored is usually not mirrored
/// once it is `f64`: every pair here has rounded sum exactly 1, and the
/// first five miss 1 in ℝ by one 2Sum residual, so no reflection about
/// `[0, 1]` reproduces them. The reflection through 0 takes all eight,
/// and a vector with no symmetry at all.
#[test]
fn decimal_and_asymmetric_interiors_all_reverse_exactly() {
    let pairs: [(&str, f64, f64, bool); 8] = [
        ("thirds", 1.0 / 3.0, 2.0 / 3.0, false),
        ("0.1/0.9", 0.1, 0.9, false),
        ("0.2/0.8", 0.2, 0.8, false),
        ("0.3/0.7", 0.3, 0.7, false),
        ("0.45/0.55", 0.45, 0.55, false),
        ("0.4/0.6", 0.4, 0.6, true),
        ("0.125/0.875", 0.125, 0.875, true),
        ("0.25/0.75", 0.25, 0.75, true),
    ];
    for (name, a, b, mirrored) in pairs {
        assert_eq!(a + b, 1.0, "{name}: the ROUNDED sum IS lo + hi");
        let s = surface_on(vec![0.0, 0.0, 0.0, a, b, 1.0, 1.0, 1.0], 2);
        assert_eq!(
            v_knots_mirror(&s),
            mirrored,
            "{name}: ({a:?}, {b:?}) is its own reflection about [0, 1] only where \
             the REAL sum is 1"
        );
        reverses_exactly(&s, name);
    }
    reverses_exactly(
        &surface_on(vec![0.5, 0.5, 0.5, 0.5, 0.7, 1.1, 3.0, 3.0, 3.0, 3.0], 3),
        "an asymmetric cubic off the origin",
    );
}

/// The unit square, through the crate's own section helper.
fn square() -> sweep::Section {
    crate::common::quad([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)])
}

/// A wall of a `k`-section loft of equally spaced squares.
fn lofted_wall(k: usize) -> NurbsSurface<f64> {
    let sections: Vec<_> = (0..k).map(|_| square()).collect();
    let places: Vec<_> = (0..k)
        .map(|j| SketchPlane::xy_at(Point3::new(0.0, 0.0, j as f64)))
        .collect();
    let lofted =
        sweep::loft_body::<f64>(&sections, &places, 2, Tol::witness()).expect("the loft builds");
    let fk = lofted.side_faces[0][0][0][0].unwrap();
    let sk = lofted.body.get_face(fk).unwrap().surface;
    match lofted.body.get_surface(sk) {
        Ok(Surface::Nurbs(n)) => (**n).clone(),
        other => panic!("a lofted wall is a NURBS chart: {other:?}"),
    }
}

/// On the kernel's OWN producer: `skin::interpolate_columns` averages
/// chord parameters that are symmetric only to rounding, so the `k = 7`
/// and `k = 8` walls' `knots_v` are not their own reflection about
/// `[0, 1]`. Every wall reverses exactly all the same.
#[test]
fn a_lofted_wall_reverses_exactly_at_every_section_count() {
    for k in 3..=8usize {
        let wall = lofted_wall(k);
        if k >= 7 {
            assert!(
                !v_knots_mirror(&wall),
                "k = {k}: knots_v = {:?} is not its own reflection, so this wall is \
                 one a domain-keeping reversal has no exact answer for",
                wall.knot_values_v().values()
            );
        }
        reverses_exactly(&wall, &format!("k = {k}"));
    }
}
