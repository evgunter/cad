//! **A thin, far ellipse's level reads no definite verdict against the
//! truth** (`work/conic/the-windows-level-jet-is-read-exact-where-its-rounding-grows-with-the-aspect.md`).
//! The level `F` that the coplanar subdivision and the window read
//! ([`super::pose`]'s `Level`) divides by the squared semi-axes, so its
//! rounding read as a length through the larger semi-axis grows with the
//! aspect. Read through its gradient it is the in-plane coordinates' own,
//! a short chain's. These rows set a circle beside such an ellipse at a
//! vertex, apart from it or crossing it by a known gap, and read the pair
//! at the finest admitted ε and at 1e-12, in both orders.

#![allow(clippy::unwrap_used)]

use geom::{Circle, Conic, Curve3, Ellipse, Frame};
use geom_core::{Band, Point3, Size, Vec3};

use super::{Span, meet};

/// The headroom factor the rows read at.
const K: f64 = 10.0;

/// A thin ellipse `(L, L/aspect)` about `centre` in the `z = 0` plane,
/// held at its centre or on its arc at its major vertex.
fn thin(centre: Point3<f64>, big: f64, aspect: f64, arc_held: bool) -> Ellipse<f64> {
    let (n, u) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.6, 0.8, 0.0));
    let (a, b) = (Size::fixture(big), Size::fixture(big / aspect));
    if arc_held {
        Ellipse::anchored(centre + u * big, n, u, a, b)
    } else {
        Ellipse::new(Frame::new(centre, n, u), a, b)
    }
}

/// **Every definite verdict is the truth**: a circle of radius `0.3·L`
/// at the minor and at the major vertex of a thin ellipse (aspect 10² and
/// 10⁶) at the origin and at the session box's corner, held at its
/// centre and on its arc.
/// - In its plane, `3Kε` and `10³Kε` past the vertex along the outward
///   normal (apart: no meeting), or as far inside (crossing: one or two
///   meetings, two within the escalation reading as one).
/// - Tilted `0.3` rad about that normal, so it crosses the plane at the
///   same in-plane offsets: apart on either side (no meeting).
///
/// A refusal is allowed; an answer is held to the truth. Red where a
/// level's rounding reads a definite off, receding or on across the band.
#[test]
fn a_thin_far_ellipses_level_reads_no_definite_verdict_against_the_truth() {
    let n = Vec3::new(0.0, 0.0, 1.0);
    let mut wrong = Vec::new();
    let mut answered = 0;
    for eps in [geom_core::tolerance::EPS_MIN, 1e-12] {
        let band = Band::new(eps, K * eps).unwrap();
        for centre in [Point3::new(0.0, 0.0, 0.0), Point3::new(999.0, 999.0, 0.0)] {
            for big in [1.0, 400.0] {
                for aspect in [1e2, 1e6] {
                    for arc_held in [false, true] {
                        let b = thin(centre, big, aspect, arc_held);
                        let carrier = Curve3::Ellipse(b);
                        let (u, v) = (Vec3::new(0.6, 0.8, 0.0), Vec3::new(-0.8, 0.6, 0.0));
                        for (theta, out) in [(core::f64::consts::FRAC_PI_2, v), (0.0, u)] {
                            let vertex = b.point_at(theta);
                            let radius = 0.3 * big;
                            for (tilt, gaps) in
                                [(0.0, [3.0, 1e3, -3.0, -1e3]), (0.3, [3.0, 1e3, -3.0, -1e3])]
                            {
                                let axis = n * f64::cos(tilt) + n.cross(out) * f64::sin(tilt);
                                for g in gaps {
                                    let c = vertex + out * (radius + g * K * eps);
                                    let a = Curve3::Circle(Circle::new(
                                        Frame::new(c, axis, out * -1.0),
                                        Size::fixture(radius),
                                    ));
                                    let (sa, sb) = ((-0.5, 0.5), (theta - 0.5, theta + 0.5));
                                    let (a, b) = (Span::new(&a, sa), Span::new(&carrier, sb));
                                    for (order, got) in [
                                        ("circle first", meet(&a, &b, band)),
                                        ("ellipse first", meet(&b, &a, band)),
                                    ] {
                                        let Ok(m) = got else { continue };
                                        answered += 1;
                                        let points = m.points.len();
                                        let right = if tilt == 0.0 && g < 0.0 {
                                            m.shared.is_none() && (points == 1 || points == 2)
                                        } else {
                                            m.shared.is_none() && points == 0
                                        };
                                        if !right {
                                            wrong.push(format!(
                                                "ε {eps:e}, centre {centre:?}, L {big}, aspect {aspect:e}, \
                                                 arc-held {arc_held}, vertex θ {theta}, tilt {tilt}, gap {g}·Kε, \
                                                 {order}: {points} points, shared {:?}",
                                                m.shared
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong verdicts:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // Not vacuous: 990 of the 2048 reads answer today.
    assert!(answered >= 900, "only {answered} of 2048 reads answered");
}
