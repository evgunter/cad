//! **A thin, far ellipse's level reads no definite verdict against the
//! truth** (`work/conic/the-windows-level-jet-is-read-exact-where-its-rounding-grows-with-the-aspect.md`).
//! The level `F` that the coplanar subdivision and the window read
//! ([`super::pose`]'s `Level`) divides by the squared semi-axes, so its
//! rounding read as a length through the larger semi-axis grows with the
//! aspect. Read through its gradient it is at most `5.8u·L`, which fits
//! the headroom for `L` within the run's rounding reach `R`
//! (`level_rows` holds that bound). These rows set a circle beside a thin
//! ellipse, and beside a far one up to `R`, apart from it or crossing it
//! by a known gap, and read the pair in both orders.

#![allow(clippy::unwrap_used)]

use geom::{Circle, Conic, Curve3, Ellipse, Frame};
use geom_core::tolerance::Tolerance;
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
    // Today's count, pinned: an answer that becomes a refusal, or one
    // that becomes an answer, is judged against the truth and re-pinned.
    // 928 since the one foot (PR 9203): the 62 reads it took are all of
    // the ellipse centred at the box's corner with `L = 400`, whose hull
    // passes the session box. A span reads its foot with the box standing
    // for `R` (`work/scalar/the-run-s-rounding-reach-reaches-the-band-only-foot-readers.md`),
    // so that foot poses shallow, its lever `L ÷ s` past the box (`L`
    // at least the hull's `‖·‖∞`, past `10³` m; `s` about 1 at a point a
    // few `Kε` off the carrier), and the reading escalates over its reach.
    assert_eq!(
        answered, 928,
        "of the 1024 reads, {answered} answered, not 928"
    );
}

/// **A far ellipse's level reads no definite verdict against the truth,
/// up to the run's rounding reach**: semi-axes `(L, L/3)` with `L` up to
/// `R` at each ε ([`Tolerance::rounding_reach`]), the major vertex in the
/// box, held at its far centre or on its arc there. A circle of radius 1
/// or 30 is set at the vertex or 50 m along the arc, coplanar or with its
/// axis tilted `0.3` rad toward the tangent (about the outward normal),
/// `3Kε` or `10³Kε` off either way, and read in both orders. Within `R`
/// the ellipse's own point stands off its stored curve by about `2u·L`,
/// at most `1.1ε`, so the placement's gap is the truth to well inside
/// `3Kε`. Red where the level's rounding reads a definite verdict across
/// the band.
#[test]
fn a_far_ellipses_level_reads_no_definite_verdict_against_the_truth() {
    let n = Vec3::new(0.0, 0.0, 1.0);
    let vertex = Point3::new(123.4, -56.7, 0.0);
    let toward = Vec3::new(0.6, 0.8, 0.0);
    let emin = geom_core::tolerance::EPS_MIN;
    let mut wrong = Vec::new();
    let mut answered = 0;
    for (eps, big) in [
        (emin, Tolerance::with_eps(emin).rounding_reach()),
        (1e-12, Tolerance::with_eps(1e-12).rounding_reach()),
        (1e-9, 1e6),
        (1e-9, Tolerance::with_eps(1e-9).rounding_reach()),
    ] {
        let band = Band::new(eps, K * eps).unwrap();
        for arc_held in [false, true] {
            let (a_size, b_size) = (Size::fixture(big), Size::fixture(big / 3.0));
            let b = if arc_held {
                Ellipse::anchored(vertex, n, toward, a_size, b_size)
            } else {
                Ellipse::new(Frame::new(vertex - toward * big, n, toward), a_size, b_size)
            };
            let carrier = Curve3::Ellipse(b);
            for along in [0.0, 50.0] {
                let theta = along / (big / 3.0);
                let (on, tangent) = b.jet_at(theta);
                let tangent = tangent.normalize();
                let out = tangent.cross(n).normalize();
                let half = 100.0 / (big / 3.0);
                for radius in [1.0, 30.0] {
                    for tilt in [0.0, 0.3] {
                        let axis = n * f64::cos(tilt) + tangent * f64::sin(tilt);
                        for g in [3.0, 1e3, -3.0, -1e3] {
                            let c = on + out * (radius + g * K * eps);
                            let a = Curve3::Circle(Circle::new(
                                Frame::new(c, axis, out * -1.0),
                                Size::fixture(radius),
                            ));
                            let (a, b) = (
                                Span::new(&a, (-0.5, 0.5)),
                                Span::new(&carrier, (theta - half, theta + half)),
                            );
                            for (order, got) in [
                                ("circle first", meet(&a, &b, band)),
                                ("ellipse first", meet(&b, &a, band)),
                            ] {
                                let Ok(m) = got else { continue };
                                answered += 1;
                                let points = m.points.len();
                                let right = m.shared.is_none()
                                    && if tilt == 0.0 && g < 0.0 {
                                        points == 1 || points == 2
                                    } else {
                                        points == 0
                                    };
                                if !right {
                                    wrong.push(format!(
                                        "ε {eps:e}, L {big:e}, arc-held {arc_held}, {along} m along, \
                                         radius {radius}, tilt {tilt}, gap {g}·Kε, {order}: \
                                         {points} points, shared {:?}",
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
    assert!(
        wrong.is_empty(),
        "{} wrong verdicts:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // Today's count, pinned as in the thin row. 384 since the one foot
    // (PR 9203): the 128 reads it took are 32 of each `L`'s 128, every
    // `L` here putting the ellipse's far centre, and so its hull, past
    // the session box. A span reads its foot with the box standing for `R`
    // (`work/scalar/the-run-s-rounding-reach-reaches-the-band-only-foot-readers.md`),
    // so that foot poses shallow, its lever `L ÷ s` past the box (`L`
    // at least the hull's `‖·‖∞`, past `10³` m; `s` about 1 at a point a
    // few `Kε` off the carrier), and the reading escalates over its reach;
    // the level's rounding up to `R` is read again once `R` reaches it.
    assert_eq!(
        answered, 384,
        "of the 512 reads, {answered} answered, not 384"
    );
}
