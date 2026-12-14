//! Review rows (delta round) on the ring composite at `ad27299cd`.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Vec3};

use crate::curve_pair::Span;

/// **A shallow crossing beside an interior knot is found, or lies in a
/// window.** A cubic B-spline along a straight line at a sine of `10⁻³`
/// to the ground, its knot at `½`, the piece before the knot covering a
/// tenth of the line and the piece after nine tenths. The ground is
/// moved so that the crossing stands a fifth of a zero band before the
/// knot's point, in the piece before the knot: both pieces read within
/// the band at the knot, and the walk closes the crossing on the run
/// that spans it. The crossing is posed shallow (`L ÷ s` past the box at
/// `L ≈ 1.2 m`), so the run's ends are read against the band.
///
/// The table either finds the crossing or holds its root inside a
/// window: a meeting outside every window that is not reported is lost.
/// Red at `ad27299cd`: at ε `10⁻⁹` the run's end reads in the band's gap,
/// the walk's window is the piece after the knot alone, `(0.4999999633,
/// 1)` once placed, and the root at `0.4999997576` is in no window and
/// no meeting. The same at a sine of `10⁻⁵` and ε `10⁻¹²`.
#[test]
fn a_shallow_crossing_before_a_knot_is_found_or_held_in_a_window() {
    for (sin, delta, zero) in [(1e-3, -0.2, 1e-9), (1e-5, -0.3, 1e-12), (1e-3, -0.5, 1e-9)] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let d = Vec3::new((1.0f64 - sin * sin).sqrt(), 0.0, sin);
        let shares = [0.0, 0.05, 0.1, 0.6, 1.0];
        let control: Vec<Point3<f64>> = shares.iter().map(|&s| Point3::origin() + d * s).collect();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let net = NurbsCurve3::new(kv, control, vec![1.0; 5]).unwrap();
        let knot = net.eval(0.5);
        let height = knot.z + delta * zero;
        let ground = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(knot.x, knot.y, height),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
        };
        // The root, by bisecting the carrier's height above the ground.
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        for _ in 0..200 {
            let c = 0.5 * (lo + hi);
            if net.eval(c).z < height {
                lo = c;
            } else {
                hi = c;
            }
        }
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
        let span = Span::new(&carrier, (0.0, 1.0));
        let (found, windows): (Vec<f64>, Vec<(f64, f64)>) =
            match crate::curve_face::cross(&span, &ground, band) {
                Ok(c) => (c.meetings.iter().map(|m| m.place.value()).collect(), vec![]),
                Err(r) => (
                    r.found.iter().map(|m| m.place.value()).collect(),
                    r.windows.iter().map(|w| w.window).collect(),
                ),
            };
        let near = 2.0 * zero / sin;
        assert!(
            found.iter().any(|t| (t - lo).abs() < near)
                || windows.iter().any(|&(a, b)| a <= lo && lo <= b),
            "sine {sin:e}, ε {zero:e}: the root {lo:.17} is neither found {found:?} nor in a window {windows:?}"
        );
    }
}

/// **Review r1 (delta): a crossing within the band's run of a knot,
/// posed shallow, is placed.** A cubic B-spline with one interior knot at
/// `½`, its speed unequal on the two pieces, whose height over the ground
/// is `3·10⁻³·(t − ½ − δ)` in real arithmetic, `δ` three zero bands along
/// the carrier past the knot (about 2.4 m per unit parameter there).
/// Posed shallow, the knot arm hands `closed` the two pieces' runs,
/// whose ends are where the form first reads past the band; the residual
/// there reads a hair inside the escalation, and the bracket's ends step
/// out within the two pieces until each is decided. One crossing.
#[test]
fn r1_a_knot_crossing_posed_shallow_is_placed() {
    let zero = 1e-9;
    let slope = 3e-3;
    let delta = 3.0 * zero / 2.4;
    let greville = [0.0, 1.0 / 6.0, 0.5, 5.0 / 6.0, 1.0];
    let xs = [0.0, 0.1, 0.5, 2.0, 6.0];
    let ys = [0.0, 0.3, -0.2, 0.4, 0.0];
    let control = (0..5)
        .map(|i| Point3::new(xs[i], ys[i], slope * (greville[i] - 0.5 - delta)))
        .collect();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let net = NurbsCurve3::new(kv, control, vec![1.0; 5]).unwrap();
    let ground = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let span = Span::new(&carrier, (0.0, 1.0));
    let found = crate::curve_face::cross(&span, &ground, Band::new(zero, 10.0 * zero).unwrap());
    assert!(
        matches!(&found, Ok(found) if found.meetings.len() == 1),
        "one crossing three bands past the knot: {found:?}"
    );
}

/// **A part inside the box, beside its surface's chart origin, is
/// answered** (review r2, second delta read at `900679ed4`). A degree-five
/// line about 700 m from the world's origin, 610 m along `x`, crosses a plane, a 5 m cylinder and
/// a 5 m sphere whose chart origins stand beside it, at a sine of `10⁻²`.
/// Every coordinate of the part and of each origin is within the session
/// box, and no term of the residual's chain is larger than about 600 m:
/// each coordinate is the part's less the origin's, two numbers of about
/// 610 m whose difference is a few metres. Red at `900679ed4`, where `L`
/// sums `|Pᵢ| + |Oᵢ|` (about 1220 in `x`) and refuses the crossing
/// `Meter { spline_composite_posed }` as past the box. Read with `L` as
/// the largest of `|Pᵢ|`, `|Oᵢ|` and `|Pᵢ − Oᵢ|` per coordinate, an exact
/// rational oracle finds each band bracket holding the model's root.
#[test]
fn a_part_beside_its_chart_origin_inside_the_box_is_answered() {
    fn unit(v: Vec3<f64>) -> Vec3<f64> {
        v * (1.0 / v.norm())
    }
    let band = Band::new(1e-9, 1e-8).unwrap();
    let c = Point3::new(610.0, -300.0, 150.0);
    let n = unit(Vec3::new(0.3, -0.2, 0.93));
    let t1 = unit(n.cross(Vec3::new(0.1, 1.0, 0.2)));
    let sin = 1e-2;
    let d = unit(t1 * (1.0f64 - sin * sin).sqrt() + n * sin);
    let control: Vec<Point3<f64>> = (0..=5)
        .map(|i| c - d * 0.296 + d * (0.8 * f64::from(i) / 5.0))
        .collect();
    let mut knots = vec![0.0; 6];
    knots.extend(vec![1.0; 6]);
    let net = NurbsCurve3::new(
        KnotVector::clamped(knots, 5).unwrap(),
        control,
        vec![1.0; 6],
    )
    .unwrap();
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    let span = Span::new(&carrier, (0.0, 1.0));
    let r = 5.0;
    let axis = unit(n.cross(t1));
    let rr = if axis.x.abs() < 0.9 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    let u = unit(rr - axis * rr.dot(axis));
    let pu = unit(Vec3::unit_x() - n * Vec3::unit_x().dot(n));
    for (kind, surface) in [
        (
            "plane",
            Surface::Plane {
                frame: geom::Frame::new(c, n, pu),
            },
        ),
        (
            "cylinder",
            Surface::Cylinder {
                frame: geom::Frame::new(c - n * r, axis, u),
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            },
        ),
        (
            "sphere",
            Surface::Sphere {
                frame: geom::Frame::new(c - n * r, Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            },
        ),
    ] {
        let answer = crate::curve_face::cross(&span, &surface, band);
        assert!(
            matches!(&answer, Ok(found) if !found.meetings.is_empty()),
            "{kind}: a crossing inside the box is answered: {answer:?}"
        );
    }
}
