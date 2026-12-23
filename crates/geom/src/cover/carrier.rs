//! **What main's readings do not hold of a point's or an arc's distance
//! to a carrier**, for the part reading beside two faces' shared cells
//! (`topo::clearance`'s part distance). A point's signed distance and
//! normal off a plane, a sphere, a cylinder or a ring torus, and the
//! carrier's reach, are `geom_brep::curve_face::carrier_distance`'s
//! (`distance`, `reach`); a piece's range off a carrier at a level is
//! its cover's range about the level's sites ([`Surface::level_over`],
//! [`Cover::range_about`](crate::cover::Cover::range_about)); a piece's
//! height off a plane is its support along the normal
//! ([`Cover::range_along`](crate::cover::Cover::range_along)). What is
//! left lives here, in the cover's home (`[one-way.readings]`): the
//! cone's two lines, a surface of revolution's distance in its meridian
//! half-plane ([`off_meridian`]), and an arc read there. Each bounds the distance to the WHOLE carrier from below,
//! so a distance to any face on it from below.

use geom_core::{CertifiedEnclosure, Interval, Point3, Real as _, Vec3};

use crate::Surface;

/// **The low end of `x`, where its enclosure certifies**
/// ([`CertifiedEnclosure::certified_bracket`]): `−∞` where it does not, a
/// low end that decides nothing.
///
/// **When a clamped enclosure's ends are a reading.** A clamped (`Trv`)
/// enclosure brackets only the values its computation defined. Of an
/// expression whose true value may lie outside an operation's domain,
/// that is a different expression from the one asked, and its ends are
/// no reading of it: these helpers read none. Of an expression whose
/// true value lies in the domain of every operation that computes it (a
/// distance: a norm, a square root of a sum of squares, an affine form
/// of a point), the clamp says only that the enclosure's overestimate
/// crossed a domain's edge, and the defined values still bracket the
/// true one: a reader of such a value may read the clamped bracket's
/// ends (`structure_bracket`), saying so where it does. A bracket of a
/// place (a parameter, a point to read at), where any point serves, is
/// read off `structure_bracket` too.
pub(crate) fn low_end<T: CertifiedEnclosure>(x: T) -> f64 {
    x.certified_bracket().map_or(f64::NEG_INFINITY, |(l, _)| l)
}

/// **The high end of `x`, where its enclosure certifies** ([`low_end`]):
/// `+∞` where it does not, a high end that decides nothing.
pub(crate) fn high_end<T: CertifiedEnclosure>(x: T) -> f64 {
    x.certified_bracket().map_or(f64::INFINITY, |(_, h)| h)
}

/// **The least magnitude of `x`, from below** ([`low_end`],
/// [`high_end`]): zero where it straddles zero or does not certify.
pub fn least_magnitude<T: CertifiedEnclosure>(x: T) -> f64 {
    let (l, h) = (low_end(x), high_end(x));
    if l > 0.0 {
        l
    } else if h < 0.0 {
        -h
    } else {
        0.0
    }
}

/// **A cone's two signed forms at `p`, with their gradients**: in the
/// meridian plane through `p` the double cone is two whole lines through
/// the apex, `ρ cos α ∓ h sin α` (`ρ` the distance from the axis, `h`
/// along it from the apex), each a signed distance to its line; a cone
/// face's nappe is part of them, so the lesser magnitude is a distance to
/// the face's carrier from below. `None` for any other carrier.
pub fn cone_lines(
    surface: &Surface<Interval>,
    p: &Point3<Interval>,
) -> Option<[(Interval, Vec3<Interval>); 2]> {
    let Surface::Cone { frame, half_angle } = surface else {
        return None;
    };
    let (o, a) = (frame.origin(), frame.axis_unit().get());
    let w = *p - o;
    let h = w.dot(a);
    let across = w - a * h;
    let rho = across.norm();
    let out = across * (Interval::from_f64(1.0) / rho);
    let (sin, cos) = half_angle.sin_cos();
    Some([
        (rho * cos - h * sin, out * cos - a * sin),
        (rho * cos + h * sin, out * cos + a * sin),
    ])
}

/// **A surface of revolution's distance in its meridian half-plane, from
/// below**: how far every point `rho` off the surface's axis and `h` along
/// it from its frame's origin stands from the whole carrier. The distance
/// is a function of the two alone:
///
/// - a sphere, a ring torus and a spindle sheet: `|√((ρ − R)² + h²) − r|`,
///   `R` zero on a sphere and signed on a sheet, whose meridian is the
///   part of the circle about `(R, 0)` in `ρ ≥ 0`;
/// - a cylinder: `|ρ − r|`;
/// - a cone: the lesser of `|ρ cos α ∓ h sin α|` ([`cone_lines`]).
///
/// Zero for any other carrier.
#[must_use]
pub fn off_meridian(surface: &Surface<Interval>, rho: Interval, h: Interval) -> f64 {
    let m = probe_mutant();
    let least_magnitude = |x: Interval| {
        if m == "from-above" {
            let (l, h) = (low_end(x), high_end(x));
            l.abs().max(h.abs())
        } else {
            least_magnitude(x)
        }
    };
    let off_circle = |major: Interval, minor: Interval| {
        least_magnitude(((rho - major).powi(2) + h.powi(2)).sqrt() - minor)
    };
    match surface {
        Surface::Sphere { radius, .. } => off_circle(Interval::from_f64(0.0), radius.get()),
        Surface::Torus { ring, .. } => off_circle(ring.major_radius(), ring.minor_radius()),
        Surface::Spindle { sheet, .. } => {
            let major = sheet.major_radius();
            let major = match m {
                "unsigned-R" => major.abs(),
                "other-sheet" => Interval::from_f64(0.0) - major,
                _ => major,
            };
            off_circle(major, sheet.minor_radius())
        }
        Surface::Cylinder { radius, .. } => least_magnitude(rho - radius.get()),
        Surface::Cone { half_angle, .. } => {
            let (sin, cos) = half_angle.sin_cos();
            match m {
                "line-minus-only" => least_magnitude(rho * cos - h * sin),
                "line-plus-only" => least_magnitude(rho * cos + h * sin),
                _ => least_magnitude(rho * cos - h * sin).min(least_magnitude(rho * cos + h * sin)),
            }
        }
        Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_) => 0.0,
    }
}

/// Reviewer probe: the mutant named by `PROBE_MUTANT`, or none.
pub fn probe_mutant() -> &'static str {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("PROBE_MUTANT").unwrap_or_default())
}

/// **An arc's distance off a surface of revolution, from below**, read
/// jointly in `(ρ, h)` along the circle: zero for any other carrier or
/// piece ([`circle_off_round`]).
#[must_use]
pub fn arc_off_round(
    surface: &Surface<Interval>,
    carrier: &crate::Curve3<Interval>,
    span: (f64, f64),
) -> f64 {
    match carrier {
        crate::Curve3::Circle(circle) => circle_off_round(surface, circle, span),
        _ => 0.0,
    }
}

/// **An arc of a circle's distance off a surface of revolution, from
/// below, read along the circle**: with `o` and `a` the
/// surface's frame origin and axis, the arc's height `h = a·(c − o)` and
/// its squared offset `|c − o|²` are each `A + B cos θ + C sin θ` exactly
/// in the circle's angle, read over the span with the coefficients dotted
/// first; `ρ² = |c − o|² − h²`, and the distance is the carrier's own in
/// `(ρ, h)` ([`off_meridian`]): main's arc range about a torus's core reads
/// it through the axis line and the support apart, which a posed arc
/// over the tube does not clear. A circle about the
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
    let Some(frame) = round_frame(surface) else {
        return 0.0;
    };
    if probe_mutant() == "arc-new-carriers-unread"
        && !matches!(surface, Surface::Cone { .. } | Surface::Torus { .. })
    {
        return 0.0;
    }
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
    off_meridian(surface, rho, h)
}

/// The frame of a surface of revolution about its axis; `None` for any
/// other carrier.
pub fn round_frame(surface: &Surface<Interval>) -> Option<&crate::Frame<Interval>> {
    match surface {
        Surface::Sphere { frame, .. }
        | Surface::Cylinder { frame, .. }
        | Surface::Cone { frame, .. }
        | Surface::Torus { frame, .. }
        | Surface::Spindle { frame, .. } => Some(frame),
        Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_) => None,
    }
}
