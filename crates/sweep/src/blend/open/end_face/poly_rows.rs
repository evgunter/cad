//! **The end face's readings of a conic, against closed forms** at
//! semi-axes up to the edge certificate's size limit: the distance of a
//! point from an ellipse's arc ([`piece_distance`]), the section's
//! scaled radius over it ([`SectionFrame::scaled_over`]) and a
//! segment's clearance of it ([`conic_off_segment`]).
//!
//! Each row reads a short arc about the ellipse's vertex `V` (its point
//! at `θ = 0`, where its normal is its seam `u`) against a point `c` on
//! that normal at `δ` outside or inside it. `δ` is formed from the
//! stored numbers with no rounding (Sterbenz), so the nearest distance
//! is `δ` exactly; the window's ends are the farthest points, at
//! `(−2a·sin²(w/2) ∓ δ, ±b·sin w)` from `c`, each term read to its own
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

/// One row: the ellipse, the point `c` at `δ` along the outward normal
/// (`out`) or inward, the window `±w` of a metre of arc, and the exact
/// `(near, far)` of `‖P − c‖` over it, with the far end's offset
/// `(along u, along v)` from `c`.
struct Row {
    label: String,
    arc: bool,
    out: bool,
    curve: Curve3<f64>,
    c: Point3<f64>,
    window: (f64, f64),
    near: f64,
    far: (f64, f64),
}

fn rows() -> impl Iterator<Item = Row> {
    SIZES.into_iter().flat_map(|a| {
        [true, false].into_iter().flat_map(move |arc| {
            [true, false].into_iter().map(move |out| {
                let (curve, vertex) = ellipse(a, arc);
                let b = 0.6 * a;
                let delta = if out { 1.0e-3 } else { -1.0e-3 };
                let c = Point3::new(NEAR.x + vertex + delta, NEAR.y, NEAR.z);
                // Exact: `c.x − NEAR.x` loses nothing beside `c.x`, and
                // less the vertex's offset nothing by Sterbenz.
                let d = (c.x - NEAR.x) - vertex;
                let w = 1.0 / b;
                let s = (0.5 * w).sin();
                Row {
                    label: format!(
                        "a = {a:e}, held {}, {} at {d:e}",
                        if arc { "on its arc" } else { "at its centre" },
                        if out { "outside" } else { "inside" }
                    ),
                    arc,
                    out,
                    curve,
                    c,
                    window: (-w, w),
                    near: d.abs(),
                    far: (-2.0 * a * s * s - d, b * w.sin()),
                }
            })
        })
    })
}

/// **The distance from a point to an ellipse's arc**, held on its arc,
/// holds its closed form at every size: `near` to `1e-15` m and `far`
/// to `2e-3` of itself (the quadratic's reach over the window). Held at
/// its centre it is sound, and its squared distance is formed at the
/// centre's scale, so `near` keeps no digits past `u·a²`.
#[test]
fn an_ellipses_distance_from_a_point_holds_its_closed_form_to_the_size_limit() {
    for row in rows() {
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
        if row.arc {
            assert!(
                row.near - near <= 1.0e-15,
                "{}: near {near:e} of {:e}",
                row.label,
                row.near
            );
            assert!(
                far <= far_truth * (1.0 + 2.0e-3),
                "{}: far {far:e} of {far_truth:e}",
                row.label
            );
        }
    }
}

/// **The section's scaled radius over an ellipse's arc**: a circular
/// section of radius `1` reads the distance itself, and an elliptic one
/// of semi-axes `(2, 1)` along `(u, v)` reads `|δ|/2` at the vertex and
/// `√((2a·sin²(w/2) ± δ)²/4 + (b·sin w)²)` at the window's ends. Held on
/// its arc, each to the same digits as the distance.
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
    for row in rows() {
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
            if row.arc {
                assert!(
                    lo_truth - lo <= 1.0e-15,
                    "{what}: least {lo:e} of {lo_truth:e}"
                );
                assert!(
                    hi <= hi_truth * (1.0 + 2.0e-3),
                    "{what}: greatest {hi:e} of {hi_truth:e}"
                );
            }
        }
    }
}

/// **A segment's clearance of an ellipse's arc**: a segment through `c`
/// along the tangent at the vertex, a metre long, clears the arc by
/// `δ` outside (the arc curves away from it); one along the normal from
/// `c` away from the arc, outside or toward the centre, clears it by
/// `|δ|` at its near end. Held on its arc, each to `1e-15` m at every size.
#[test]
fn a_segments_clearance_of_an_ellipse_holds_its_closed_form_to_the_size_limit() {
    let n = Vec3::unit_z();
    for row in rows() {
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
            let got = conic_off_segment(k, row.window, (&Curve3::Line(line), span), n)
                .expect("a segment");
            eprintln!(
                "ORACLE segment {what} {}: err {:e}",
                row.label,
                row.near - got
            );
            let what = format!("{}: the segment {what}", row.label);
            assert!(got <= row.near, "{what}: {got:e} past {:e}", row.near);
            if row.arc {
                assert!(
                    row.near - got <= 1.0e-15,
                    "{what}: {got:e} of {:e}",
                    row.near
                );
            }
        }
    }
}
