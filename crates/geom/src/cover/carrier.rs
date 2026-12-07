//! **A point's distance to a surface's whole carrier, in closed form**,
//! for the part reading beside two faces' shared cells
//! (`topo::clearance`'s part distance): the readings by carrier kind
//! live here, in the cover's home (`[one-way.readings]`), and the reader
//! takes them by name. Each is an enclosure or a bound from below of the
//! distance to the WHOLE carrier, so a distance to any face on it from
//! below.

use geom_core::spline::SpanLocate as _;
use geom_core::{Interval, Point3, Real as _, Vec3};

use crate::{Frame, Surface};

fn lo_signed(x: Interval) -> f64 {
    x.structure_bracket().map_or(f64::NEG_INFINITY, |(l, _)| l)
}

fn hi(x: Interval) -> f64 {
    x.structure_bracket().map_or(f64::INFINITY, |(_, h)| h)
}

/// The least magnitude of an enclosure: zero where it straddles zero.
fn magnitude(x: Interval) -> f64 {
    if lo_signed(x) > 0.0 {
        lo_signed(x)
    } else if hi(x) < 0.0 {
        -hi(x)
    } else {
        0.0
    }
}

/// **How far the box `b` stands off `surface`'s whole carrier, from
/// below**, in closed form where the carrier has one: off a plane its
/// height; off a sphere `| |p − c| − r |`; off a cylinder `|ρ − r|`, `ρ`
/// the distance from the axis; off a torus or a spindle sheet
/// `| √((ρ − R)² + h²) − r |`, the distance from the core circle less the
/// minor radius (a spindle sheet is a part of that self-crossing torus,
/// so the distance to the whole is one to the sheet from below); off a
/// cone of half-angle `α` the lesser of `|ρ cos α ∓ h sin α|`, `h` along
/// the axis from the apex (the double cone's two lines in the point's
/// meridian plane, so a distance to either nappe from below). Zero
/// where the box straddles the carrier, and for any other carrier. A
/// distance to the whole carrier is one to any part of it from below: it
/// may clear a part of a face, never refuse one.
pub fn carrier_floor(surface: &Surface<Interval>, b: &Point3<Interval>) -> f64 {
    let magnitude = |x: Interval| {
        if lo_signed(x) > 0.0 {
            lo_signed(x)
        } else if hi(x) < 0.0 {
            -hi(x)
        } else {
            0.0
        }
    };
    let around = |frame: &Frame<Interval>| {
        let (o, a) = (frame.origin(), frame.axis_unit().get());
        let w = *b - o;
        let along = w.dot(a);
        let across = w - a * along;
        (across.norm(), along)
    };
    match surface {
        Surface::Plane { frame } => magnitude((*b - frame.origin()).dot(frame.axis_unit().get())),
        Surface::Sphere { frame, radius } => magnitude((*b - frame.origin()).norm() - radius.get()),
        Surface::Cylinder { frame, radius } => magnitude(around(frame).0 - radius.get()),
        Surface::Torus { frame, ring } => {
            let (rho, h) = around(frame);
            let core = ((rho - ring.major_radius()).powi(2) + h.powi(2)).sqrt();
            magnitude(core - ring.minor_radius())
        }
        Surface::Spindle { frame, sheet } => {
            let (rho, h) = around(frame);
            let core = ((rho - sheet.major_radius().abs()).powi(2) + h.powi(2)).sqrt();
            magnitude(core - sheet.minor_radius())
        }
        Surface::Cone { frame, half_angle } => {
            // In the meridian plane through the point the double cone is
            // two whole lines through the apex; a cone face's nappe is
            // part of it, so the lesser distance to the two lines is one
            // to the face's carrier from below.
            let (rho, h) = around(frame);
            let (sin, cos) = half_angle.sin_cos();
            magnitude(rho * cos - h * sin).min(magnitude(rho * cos + h * sin))
        }
        _ => 0.0,
    }
}

/// **How far the points of the box `b` stand off the whole carrier**, an
/// enclosure of the distance from a point of `b` to the carrier: off a
/// plane `|height|`, off a sphere `| |p − c| − r |`, off a cylinder
/// `|ρ − r|`, off a ring torus `| √((ρ − R)² + h²) − r |`, each the exact
/// distance to that carrier. `None` for any other carrier.
pub fn carrier_distance(surface: &Surface<Interval>, b: &Point3<Interval>) -> Option<Interval> {
    let around = |frame: &Frame<Interval>| {
        let (o, a) = (frame.origin(), frame.axis_unit().get());
        let w = *b - o;
        let along = w.dot(a);
        let across = w - a * along;
        (across.norm(), along)
    };
    let d = match surface {
        Surface::Plane { frame } => (*b - frame.origin()).dot(frame.axis_unit().get()),
        Surface::Sphere { frame, radius } => (*b - frame.origin()).norm() - radius.get(),
        Surface::Cylinder { frame, radius } => around(frame).0 - radius.get(),
        Surface::Torus { frame, ring } => {
            let (rho, h) = around(frame);
            ((rho - ring.major_radius()).powi(2) + h.powi(2)).sqrt() - ring.minor_radius()
        }
        _ => return None,
    };
    Some(d.abs())
}

/// **The carrier's reach**, from below: no point nearer the carrier than
/// this has two nearest points on it. A plane's is unbounded, a sphere's
/// or a cylinder's its radius, a ring torus's the lesser of its minor
/// radius and the gap from its axis to its tube (`R − r`). `None` for any
/// other carrier (a spindle sheet or a cone reaches nothing at its apex;
/// a spline has no closed form here).
pub fn carrier_reach(surface: &Surface<Interval>) -> Option<f64> {
    let r = match surface {
        Surface::Plane { .. } => f64::INFINITY,
        Surface::Sphere { radius, .. } | Surface::Cylinder { radius, .. } => {
            lo_signed(radius.get())
        }
        Surface::Torus { ring, .. } => {
            let (big, small) = (ring.major_radius(), ring.minor_radius());
            lo_signed(small).min(lo_signed(big) - hi(small))
        }
        _ => return None,
    };
    (r > 0.0).then_some(r)
}

/// **The carrier's signed distances and their gradients at `p`**: a
/// carrier with a closed form is the zero set of one function `g` whose
/// magnitude is the distance to it (a cone: of either of two, the double
/// cone's two lines in the point's meridian plane, the distance the
/// lesser magnitude). `None` for any other carrier.
pub fn carrier_signed_forms(
    surface: &Surface<Interval>,
    p: &Point3<Interval>,
) -> Option<Vec<(Interval, Vec3<Interval>)>> {
    let around = |frame: &Frame<Interval>| {
        let (o, a) = (frame.origin(), frame.axis_unit().get());
        let w = *p - o;
        let along = w.dot(a);
        let across = w - a * along;
        let rho = across.norm();
        (rho, along, across * (Interval::from_f64(1.0) / rho), a)
    };
    Some(match surface {
        Surface::Plane { frame } => {
            let n = frame.axis_unit().get();
            vec![((*p - frame.origin()).dot(n), n)]
        }
        Surface::Sphere { frame, radius } => {
            let w = *p - frame.origin();
            let r = w.norm();
            vec![(r - radius.get(), w * (Interval::from_f64(1.0) / r))]
        }
        Surface::Cylinder { frame, radius } => {
            let (rho, _, out, _) = around(frame);
            vec![(rho - radius.get(), out)]
        }
        Surface::Torus { frame, ring } => {
            let (rho, h, out, a) = around(frame);
            let off = rho - ring.major_radius();
            let core = (off.powi(2) + h.powi(2)).sqrt();
            vec![(
                core - ring.minor_radius(),
                (out * off + a * h) * (Interval::from_f64(1.0) / core),
            )]
        }
        Surface::Spindle { frame, sheet } => {
            let (rho, h, out, a) = around(frame);
            let off = rho - sheet.major_radius().abs();
            let core = (off.powi(2) + h.powi(2)).sqrt();
            vec![(
                core - sheet.minor_radius(),
                (out * off + a * h) * (Interval::from_f64(1.0) / core),
            )]
        }
        Surface::Cone { frame, half_angle } => {
            let (rho, h, out, a) = around(frame);
            let (sin, cos) = half_angle.sin_cos();
            vec![
                (rho * cos - h * sin, out * cos - a * sin),
                (rho * cos + h * sin, out * cos + a * sin),
            ]
        }
        _ => return None,
    })
}

/// **How far the points `ends` (or the segment between two of them, or
/// the boxes they enclose) stand off the plane of `frame`, from below**:
/// the least magnitude of their signed heights where every one is
/// certainly on one side, else zero. A segment's height is affine along
/// it, so its least is at an end. A distance to the whole plane is a
/// distance to any part of it from below: it may clear a part of a plane
/// face, never refuse one.
fn off_plane(frame: &Frame<Interval>, ends: &[Point3<Interval>]) -> f64 {
    let (o, n) = (frame.origin(), frame.axis_unit().get());
    let heights: Vec<Interval> = ends.iter().map(|p| (*p - o).dot(n)).collect();
    if heights.iter().all(|h| lo_signed(*h) > 0.0) {
        heights
            .iter()
            .map(|h| lo_signed(*h))
            .fold(f64::INFINITY, f64::min)
    } else if heights.iter().all(|h| hi(*h) < 0.0) {
        heights
            .iter()
            .map(|h| -hi(*h))
            .fold(f64::INFINITY, f64::min)
    } else {
        0.0
    }
}

/// **A piece's height off a plane, exactly, where the piece is a line or
/// an arc of a circle**: a line's height is affine along it, so its least
/// is at an end; a circle's is `A + B cos θ + C sin θ` exactly (its
/// radial is `u_ref cos θ + v_ref sin θ`), read over the span with the
/// coefficients dotted first, so an arc parallel to the plane reads its
/// height however long it is and in any pose. The coefficients are read
/// off the circle at `θ = 0`: the height there is `A + B`, its first
/// derivative `C`, its second `−B`. A distance to the whole plane from
/// below; zero for any other carrier or piece.
#[must_use]
pub fn carrier_piece_floor(
    surface: &Surface<Interval>,
    carrier: &crate::Curve3<Interval>,
    (t0, t1): (f64, f64),
) -> f64 {
    use crate::Conic as _;
    let Surface::Plane { frame } = surface else {
        return match carrier {
            crate::Curve3::Circle(circle) => circle_off_round(surface, circle, (t0, t1)),
            _ => 0.0,
        };
    };
    match carrier {
        crate::Curve3::Line(_) => {
            let ends = [t0, t1].map(|t| carrier.eval(Interval::from_f64(t)));
            off_plane(frame, &ends)
        }
        crate::Curve3::Circle(circle) => {
            let n = frame.axis_unit().get();
            let zero = Interval::from_f64(0.0);
            let b = zero - circle.second_derivative_at(zero).dot(n);
            let c = circle.derivative_at(zero).dot(n);
            let a = (circle.point_at(zero) - frame.origin()).dot(n) - b;
            let theta = Interval::from_bounds(t0, t1);
            let height = a + b * theta.cos() + c * theta.sin();
            if lo_signed(height) > 0.0 {
                lo_signed(height)
            } else if hi(height) < 0.0 {
                -hi(height)
            } else {
                0.0
            }
        }
        _ => 0.0,
    }
}

/// **An arc of a circle's distance off a sphere, a cylinder, a cone or a
/// ring torus, from below, read along the circle**: with `o` and `a` the
/// surface's frame origin and axis, the arc's height `h = a·(c − o)` and
/// its squared offset `|c − o|²` are each `A + B cos θ + C sin θ` exactly
/// in the circle's angle, read over the span with the coefficients dotted
/// first; `ρ² = |c − o|² − h²`, and the distance is the carrier's own in
/// `(ρ, h)` (`|√(ρ² + h²) − R|`, `|ρ − R|`, the lesser of
/// `|ρ cos α ∓ h sin α|`, `|√((ρ − R)² + h²) − r|`). A circle about the
/// surface's own axis reads its distance however long the arc is, in any
/// pose, where a box of it reads none. The coefficients are read off the
/// circle at `θ = 0`: its centre is the point there plus its second
/// derivative, `r·u` the second derivative negated, `r·v` the first
/// derivative. Zero for any other carrier.
fn circle_off_round(
    surface: &Surface<Interval>,
    circle: &crate::Circle<Interval>,
    (t0, t1): (f64, f64),
) -> f64 {
    use crate::Conic as _;
    let frame = match surface {
        Surface::Sphere { frame, .. }
        | Surface::Cylinder { frame, .. }
        | Surface::Cone { frame, .. }
        | Surface::Torus { frame, .. } => frame,
        _ => return 0.0,
    };
    let zero = Interval::from_f64(0.0);
    let (p0, d1, d2) = (
        circle.point_at(zero),
        circle.derivative_at(zero),
        circle.second_derivative_at(zero),
    );
    let ru = Vec3::new(zero - d2.x, zero - d2.y, zero - d2.z);
    let rv = d1;
    let m = p0 + d2;
    let (o, a) = (frame.origin(), frame.axis_unit().get());
    let mo = m - o;
    let theta = Interval::from_bounds(t0, t1);
    let (cos, sin) = (theta.cos(), theta.sin());
    let h = a.dot(mo) + a.dot(ru) * cos + a.dot(rv) * sin;
    let r2 = ru.dot(ru);
    let w2 = mo.dot(mo) + r2 + Interval::from_f64(2.0) * (mo.dot(ru) * cos + mo.dot(rv) * sin);
    let rho = (w2 - h.powi(2)).max(zero).sqrt();
    let d = match surface {
        Surface::Sphere { radius, .. } => w2.max(zero).sqrt() - radius.get(),
        Surface::Cylinder { radius, .. } => rho - radius.get(),
        Surface::Cone { half_angle, .. } => {
            let (s, c) = half_angle.sin_cos();
            let (p, q) = (rho * c - h * s, rho * c + h * s);
            return magnitude(p).min(magnitude(q));
        }
        Surface::Torus { ring, .. } => {
            ((rho - ring.major_radius()).powi(2) + h.powi(2)).sqrt() - ring.minor_radius()
        }
        _ => return 0.0,
    };
    magnitude(d)
}
