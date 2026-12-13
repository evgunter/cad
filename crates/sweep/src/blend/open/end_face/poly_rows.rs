//! **The end face's readings of a conic, against closed forms** at
//! semi-axes up to the edge certificate's size limit: the distance of a
//! point from an ellipse's arc ([`piece_distance`]), the section's
//! scaled radius over it ([`SectionFrame::scaled_over`]) and a
//! segment's clearance of it ([`conic_off_segment`]).
//!
//! Each row reads an arc about the ellipse's vertex `V` (its point at
//! `θ = 0`, where its normal is its seam `u`) against a point `c` on
//! that normal at `δ` outside or inside it. `δ` is formed from the
//! stored numbers with no rounding (Sterbenz), so the nearest distance
//! is `δ` exactly; the window `(f₀·w, f₁·w)` holds `V`, symmetric or not,
//! so the nearest point lies on an expansion point of the reading or
//! off every one; the window's farther end is the farthest point, at
//! `(−2a·sin²(θ/2) ∓ δ, b·sin θ)` from `c`, each term read to its own
//! digits. The ellipse is held on its arc at `V` near the origin (its
//! centre `a` away), or at its centre near the origin (`V` `a` away).

#![allow(
    clippy::expect_used,
    reason = "each row's fixture is a stated ellipse and segment, which build"
)]

use super::{SectionFrame, SectionShape, conic_off_segment};
use crate::blend::surgery::piece_distance;
use geom::{Curve3, Frame};
use geom_core::{Point3, Size, UnitVec3, Vec3};

/// The semi-axes read, `b = 0.6·a`, up to the edge certificate's size
/// limit at ε 1e-9 (about `1.7e6` m).
const SIZES: [f64; 5] = [1.0e2, 1.0e4, 1.0e5, 1.0e6, 1.7e6];

/// The stored point near the origin: the anchor, or the centre.
const NEAR: Point3<f64> = Point3::new(0.25, -0.5, 0.125);

/// The ellipse of semi-axes `(a, 0.6·a)` in the plane `z = 0.125`, seam
/// along `x`: held on its arc at its vertex `NEAR`, or at its centre
/// `NEAR`. Its vertex `V`, and `V − NEAR` exactly (`a` or zero).
fn ellipse(a: f64, arc: bool) -> (Curve3<f64>, f64) {
    let (z, x) = (Vec3::unit_z(), Vec3::unit_x());
    let semi = (Size::fixture(a), Size::fixture(0.6 * a));
    if arc {
        let e = Curve3::ellipse_anchored(NEAR, z, x, semi).expect("an anchored ellipse");
        (e, 0.0)
    } else {
        let e = Curve3::ellipse(NEAR, z, semi.0, semi.1, x).expect("an ellipse");
        (e, a)
    }
}

/// The windows read, as fractions `(f₀, f₁)` of `w`: symmetric, and the
/// review's three asymmetric ones (the nearest point off the middle, at
/// a hundredth of the window from an end, and the window cut short on
/// one side).
const WINDOWS: [(f64, f64); 4] = [(-1.0, 1.0), (-0.3, 1.0), (-0.011, 1.0), (-1.0, 0.37)];

/// The arc lengths `b·w` read, in metres.
const ARCS: [f64; 2] = [1.0, 10.0];

/// One row: the ellipse, the point `c` at `δ` along the outward normal
/// (`out`) or inward, the window, and the exact `(near, far)` of
/// `‖P − c‖` over it, with the farther end's offset `(along u, along v)`
/// from `c`.
struct Row {
    label: String,
    a: f64,
    arc_length: f64,
    arc: bool,
    out: bool,
    curve: Curve3<f64>,
    c: Point3<f64>,
    window: (f64, f64),
    near: f64,
    far: (f64, f64),
}

/// **The slack a reading is held to**: its first-order rounding bound
/// over the piece its extreme falls in, a few operations at the terms'
/// magnitudes ([`geom::ConicPoly::extent_rounded`]). Held on its arc
/// those terms are the window's offsets from the anchor, so the bound
/// grows with the arc read, `4e-15` m per metre of it; held at its
/// centre they are the semi-axes, `1.6e-14·a`.
impl Row {
    fn slack(&self) -> f64 {
        if self.arc {
            4.0e-15 * (self.arc_length + 1.0)
        } else {
            1.6e-14 * (self.a + 1.0)
        }
    }
}

fn rows() -> Vec<Row> {
    let mut rows = Vec::new();
    for a in SIZES {
        for arc in [true, false] {
            for out in [true, false] {
                for arc_length in ARCS {
                    for (f0, f1) in WINDOWS {
                        let (curve, vertex) = ellipse(a, arc);
                        let b = 0.6 * a;
                        let delta = if out { 1.0e-3 } else { -1.0e-3 };
                        let c = Point3::new(NEAR.x + vertex + delta, NEAR.y, NEAR.z);
                        // Exact: `c.x − NEAR.x` loses nothing beside `c.x`,
                        // and less the vertex's offset nothing by Sterbenz.
                        let d = (c.x - NEAR.x) - vertex;
                        let w = arc_length / b;
                        let end = |t: f64| {
                            let s = (0.5 * t).sin();
                            (-2.0 * a * s * s - d, b * t.sin())
                        };
                        let (e0, e1) = (end(f0 * w), end(f1 * w));
                        let far = if e0.0.hypot(e0.1) >= e1.0.hypot(e1.1) {
                            e0
                        } else {
                            e1
                        };
                        rows.push(Row {
                            label: format!(
                                "a = {a:e}, held {}, {} at {d:e}, {arc_length} m of arc over ({f0}, {f1})",
                                if arc { "on its arc" } else { "at its centre" },
                                if out { "outside" } else { "inside" }
                            ),
                            a,
                            arc_length,
                            arc,
                            out,
                            curve,
                            c,
                            window: (f0 * w, f1 * w),
                            near: d.abs(),
                            far,
                        });
                    }
                }
            }
        }
    }
    rows
}

/// **The distance from a point to an ellipse's arc**, on every window,
/// holds its closed form at every size, to the row's slack.
#[test]
fn an_ellipses_distance_from_a_point_holds_its_closed_form_to_the_size_limit() {
    for row in &rows() {
        let (near, far) = piece_distance(&row.curve, row.window, row.c).expect("an ellipse");
        let far_truth = row.far.0.hypot(row.far.1);
        eprintln!(
            "ORACLE {}: near err {:e}, far err {:e}",
            row.label,
            row.near - near,
            far - far_truth,
        );
        assert!(
            near <= row.near,
            "{}: near {near:e} past {:e}",
            row.label,
            row.near
        );
        assert!(
            far >= far_truth,
            "{}: far {far:e} short of {far_truth:e}",
            row.label
        );
        let slack = row.slack();
        assert!(
            row.near - near <= slack,
            "{}: near {near:e} of {:e}, past {slack:e}",
            row.label,
            row.near
        );
        assert!(
            far - far_truth <= slack + far_truth * 1.0e-15,
            "{}: far {far:e} of {far_truth:e}, past {slack:e}",
            row.label
        );
    }
}

/// **The section's scaled radius over an ellipse's arc**: a circular
/// section of radius `1` reads the distance itself, and an elliptic one
/// of semi-axes `(2, 1)` along `(u, v)` reads `|δ|/2` at the vertex and
/// `√((2a·sin²(θ/2) ± δ)²/4 + (b·sin θ)²)` at the window's farther end,
/// each to the row's slack.
#[test]
fn the_sections_scaled_radius_over_an_ellipse_holds_its_closed_form_to_the_size_limit() {
    let origin = Point3::new(0.0, 0.0, 0.0);
    let frame = Frame::new(origin, Vec3::unit_z(), Vec3::unit_x());
    let sections = [
        (
            SectionShape::Circle(geom::Circle::new(frame, Size::fixture(1.0))),
            (1.0, 1.0),
        ),
        (
            SectionShape::Ellipse(geom::Ellipse::new(
                frame,
                Size::fixture(2.0),
                Size::fixture(1.0),
            )),
            (2.0, 1.0),
        ),
    ];
    for row in &rows() {
        let k = row.curve.conic().expect("an ellipse");
        for (shape, (sa, sb)) in sections {
            let section = SectionFrame { shape };
            let (lo, hi) = section.scaled_over(k, row.window, row.c);
            let lo_truth = row.near / sa;
            let hi_truth = ((row.far.0 / sa).powi(2) + (row.far.1 / sb).powi(2)).sqrt();
            eprintln!(
                "ORACLE scaled ({sa}, {sb}) {}: lo err {:e}, hi err {:e}",
                row.label,
                lo_truth - lo,
                hi - hi_truth
            );
            let what = format!("{} in the section ({sa}, {sb})", row.label);
            assert!(lo <= lo_truth, "{what}: least {lo:e} past {lo_truth:e}");
            assert!(
                hi >= hi_truth,
                "{what}: greatest {hi:e} short of {hi_truth:e}"
            );
            let slack = row.slack();
            assert!(
                lo_truth - lo <= slack,
                "{what}: least {lo:e} of {lo_truth:e}, past {slack:e}"
            );
            assert!(
                hi - hi_truth <= slack + hi_truth * 1.0e-15,
                "{what}: greatest {hi:e} of {hi_truth:e}, past {slack:e}"
            );
        }
    }
}

/// **A segment's clearance of an ellipse's arc**: a segment through `c`
/// along the tangent at the vertex, a metre long, clears the arc by
/// `δ` outside (the arc curves away from it); one along the normal from
/// `c` away from the arc, outside or toward the centre, clears it by
/// `|δ|` at its near end, each to the row's slack.
#[test]
fn a_segments_clearance_of_an_ellipse_holds_its_closed_form_to_the_size_limit() {
    for row in &rows() {
        let k = row.curve.conic().expect("an ellipse");
        let away = UnitVec3::exact_x();
        let away = if row.out { away } else { -away };
        let tangent = (
            "along the tangent",
            geom::Line {
                origin: row.c,
                dir: UnitVec3::exact_y(),
            },
            (-0.5, 0.5),
        );
        let normal = (
            "along the normal",
            geom::Line {
                origin: row.c,
                dir: away,
            },
            (0.0, 1.0),
        );
        // Inside, the arc crosses the tangent line within the window.
        let cases = if row.out {
            vec![tangent, normal]
        } else {
            vec![normal]
        };
        for (what, line, span) in cases {
            let got =
                conic_off_segment(k, row.window, (&Curve3::Line(line), span)).expect("a segment");
            eprintln!(
                "ORACLE segment {what} {}: err {:e}",
                row.label,
                row.near - got
            );
            let what = format!("{}: the segment {what}", row.label);
            assert!(got <= row.near, "{what}: {got:e} past {:e}", row.near);
            let slack = row.slack();
            assert!(
                row.near - got <= slack,
                "{what}: {got:e} of {:e}, past {slack:e}",
                row.near
            );
        }
    }
}

/// The circle of radius `r` about the origin in the plane `z = 0`, seam
/// along `x`, held at its centre.
fn circle(r: f64) -> Curve3<f64> {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    Curve3::Circle(geom::Circle::new(frame, Size::fixture(r)))
}

/// **A conic held at its centre in the box keeps the answers its centre's
/// disc gave**, to the reading's rounding (`1.6e-14·(a + 1)`): a small
/// distance is read as a distance, never from a square about the centre,
/// which loses `δ` below `√u·a`. Each row's truth is closed form, `δ`
/// formed by Sterbenz:
/// - a segment from `(a + δ, 0, 0)` along `x`, and one through it along
///   `y`, clear a circle or an ellipse (`b = 0.6a`) about the origin by
///   `δ`, as does the point itself the ellipse;
/// - a circle of radius `a` whose nearest point stands `δ` outside a
///   section of radius `minor` reads `δ` outside it.
#[test]
fn a_centre_held_conic_in_the_box_keeps_its_small_distances() {
    let slack = |a: f64| 1.6e-14 * (a + 1.0);
    for a in [0.5, 1.0, 10.0, 100.0, 500.0] {
        for delta in [1.0e-5, 1.0e-6, 1.0e-7, 3.0e-8, 1.0e-8, 1.0e-9, 1.0e-10] {
            let ellipse = Curve3::ellipse(
                Point3::origin(),
                Vec3::unit_z(),
                Size::fixture(a),
                Size::fixture(0.6 * a),
                Vec3::unit_x(),
            )
            .expect("an ellipse");
            let c = Point3::new(a + delta, 0.0, 0.0);
            let d = c.x - a;
            for (name, curve) in [("circle", circle(a)), ("ellipse", ellipse)] {
                let k = curve.conic().expect("a conic");
                let window = (-0.5, 0.5);
                let segments = [
                    ("end-on", UnitVec3::exact_x(), (0.0, 0.25)),
                    ("beside", UnitVec3::exact_y(), (-0.1, 0.1)),
                ];
                for (how, dir, span) in segments {
                    let line = Curve3::Line(geom::Line { origin: c, dir });
                    let got = conic_off_segment(k, window, (&line, span)).expect("a segment");
                    let what = format!("{name} a = {a}, a segment {how} at {d:e}");
                    assert!(got <= d, "{what}: {got:e} past the truth");
                    assert!(d - got <= slack(a), "{what}: {got:e} short of {d:e}");
                }
                if name == "ellipse" {
                    let (near, _) = piece_distance(&curve, window, c).expect("an ellipse");
                    let what = format!("ellipse a = {a}, the point at {d:e}");
                    assert!(near <= d, "{what}: {near:e} past the truth");
                    assert!(d - near <= slack(a), "{what}: {near:e} short of {d:e}");
                }
            }
        }
    }
    let pi = core::f64::consts::PI;
    for (minor, a) in [
        (2.0e-3, 0.5),
        (2.0e-3, 10.0),
        (2.0e-3, 500.0),
        (0.5, 500.0),
        (1.0e-2, 100.0),
    ] {
        for delta in [1.0e-6, 1.0e-8, 1.0e-10] {
            let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
            let section = SectionFrame {
                shape: SectionShape::Circle(geom::Circle::new(frame, Size::fixture(minor))),
            };
            let centre = minor + delta + a;
            let carrier = Curve3::Circle(geom::Circle::new(
                Frame::new(
                    Point3::new(centre, 0.0, 0.0),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                Size::fixture(a),
            ));
            let truth = (centre - a) - minor;
            let got = section
                .outside(&carrier, (pi - 0.3, pi + 0.3), Point3::origin())
                .expect("a circle");
            let what = format!("a circle a = {a} outside a section {minor} by {truth:e}");
            assert!(got <= truth + slack(a), "{what}: {got:e} past the truth");
            assert!(
                truth - got <= slack(a),
                "{what}: {got:e} short of {truth:e}"
            );
        }
    }
    let at = Point3::new(0.25, -0.5, 0.125);
    for a in [
        1.0e-2, 1.0e-1, 1.0, 1.0e1, 1.0e2, 1.0e3, 1.0e4, 1.0e5, 1.0e6, 1.7e6,
    ] {
        for delta in [1.0e-3, 1.0e-5, 1.0e-7] {
            let curve = Curve3::ellipse(
                at,
                Vec3::unit_z(),
                Size::fixture(a),
                Size::fixture(0.6 * a),
                Vec3::unit_x(),
            )
            .expect("an ellipse");
            let c = Point3::new(at.x + a + delta, at.y, at.z);
            let d = (c.x - at.x) - a;
            let w = (1.0 / (0.6 * a)).min(0.5);
            let (near, _) = piece_distance(&curve, (-w, w), c).expect("an ellipse");
            let what = format!("an ellipse a = {a:e} about a point in the box, the point at {d:e}");
            assert!(near <= d, "{what}: {near:e} past the truth");
            assert!(d - near <= slack(a), "{what}: {near:e} short of {d:e}");
        }
    }
}

/// **The arc-held distance at `Interval`** encloses its closed form and
/// keeps its digits to the same slack as at `f64` (`4e-15` m per metre
/// of arc), on a symmetric and an asymmetric window.
#[test]
fn an_arc_held_ellipses_distance_at_interval_keeps_its_digits() {
    use geom_core::{Bounds, Interval, Real};
    let f = Interval::from_f64;
    for a in [1.0, 1.0e2, 1.0e4, 1.0e6, 1.7e6] {
        let semi = (Size::fixture(f(a)), Size::fixture(f(0.6 * a)));
        let near = Point3::new(f(NEAR.x), f(NEAR.y), f(NEAR.z));
        let curve = Curve3::ellipse_anchored(near, Vec3::unit_z(), Vec3::unit_x(), semi)
            .expect("an anchored ellipse");
        let cx = NEAR.x + 1.0e-3;
        let d = cx - NEAR.x;
        let c = Point3::new(f(cx), f(NEAR.y), f(NEAR.z));
        let w = (1.0 / (0.6 * a)).min(0.4);
        for (f0, f1) in [(-1.0, 1.0), (-0.3, 1.0)] {
            let (got, _) = piece_distance(&curve, (f(f0 * w), f(f1 * w)), c).expect("an ellipse");
            let what = format!("a = {a:e} over ({f0}, {f1})");
            assert!(
                got.lo() <= d,
                "{what}: [{:e}, {:e}] past {d:e}",
                got.lo(),
                got.hi()
            );
            let slack = 4.0e-15 * (0.6 * a * w * (f1 - f0) + 1.0);
            assert!(
                d - got.lo() <= slack,
                "{what}: [{:e}, {:e}] short of {d:e}",
                got.lo(),
                got.hi()
            );
        }
    }
}

/// **A window or a point that is not a number reads as not a number**,
/// as a poisoned point does, and nothing panics.
#[test]
fn a_poisoned_window_or_point_reads_as_poison() {
    let curve = Curve3::ellipse(
        Point3::origin(),
        Vec3::unit_z(),
        Size::fixture(2.0),
        Size::fixture(1.0),
        Vec3::unit_x(),
    )
    .expect("an ellipse");
    let (near, far) =
        piece_distance(&curve, (f64::NAN, 1.0), Point3::new(3.0, 0.0, 0.0)).expect("an ellipse");
    assert!(
        near.is_nan() && far.is_nan(),
        "a poisoned window: ({near}, {far})"
    );
    let (near, far) =
        piece_distance(&curve, (0.0, 1.0), Point3::new(f64::NAN, 0.0, 0.0)).expect("an ellipse");
    assert!(
        near.is_nan() && far.is_nan(),
        "a poisoned point: ({near}, {far})"
    );
}
