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
            assert!(got <= truth, "{what}: {got:e} past the truth");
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

/// The frame at the origin about `z`, its reference `x`: the box rows'
/// circle's. It is one function, so the centre census reads its mint once;
/// written in [`in_the_box`], the macro's two expansions would read it
/// twice and count a test's mint as production.
fn origin_frame<T: geom_core::Real>(z: Vec3<T>, x: Vec3<T>) -> Frame<T> {
    Frame::new(Point3::new(T::zero(), T::zero(), T::zero()), z, x)
}

/// The lower ends of the in-the-box readings at a scalar `T`, a macro
/// so each scalar is named where it is read: the point
/// `(c, 0, 0)` from an ellipse of semi-axes `(a, 0.6·a)` about the
/// origin, and the segments from it along `x` and through it along `y`
/// from that ellipse and from a circle of radius `a`.
macro_rules! in_the_box {
    ($T:ty, $a:expr, $c:expr) => {{
        use geom_core::{Bounds, Real};
        use geom_core::test_support::RawEnds as _;
        type T = $T;
        let (a, c): (f64, f64) = ($a, $c);
        let f = T::from_f64;
        let point = |x: f64| Point3::new(f(x), f(0.0), f(0.0));
        let (z, x) = (Vec3::<T>::unit_z(), Vec3::<T>::unit_x());
        let ellipse = Curve3::ellipse(
            point(0.0),
            z,
            Size::fixture(f(a)),
            Size::fixture(f(0.6 * a)),
            x,
        )
        .expect("an ellipse");
        let circle = Curve3::Circle(geom::Circle::new(origin_frame(z, x), Size::fixture(f(a))));
        let window = (f(-0.5), f(0.5));
        let (near, _) = piece_distance(&ellipse, window, point(c)).expect("an ellipse");
        let mut out = vec![("ellipse, the point".to_owned(), near.lo())];
        let segments = [
            ("a segment end-on", UnitVec3::<T>::exact_x(), (0.0, 0.25)),
            ("a segment beside", UnitVec3::<T>::exact_y(), (-0.1, 0.1)),
        ];
        for (name, curve) in [("circle", &circle), ("ellipse", &ellipse)] {
            let k = curve.conic().expect("a conic");
            for (how, dir, (s0, s1)) in segments {
                let line = Curve3::Line(geom::Line {
                    origin: point(c),
                    dir,
                });
                let got = conic_off_segment(k, window, (&line, (f(s0), f(s1)))).expect("a segment");
                out.push((format!("{name}, {how}"), got.lo()));
            }
        }
        out
    }};
}

/// **At `Interval` a conic held at its centre in the box keeps its
/// small distances as at `f64`**: the f64 rows above
/// ([`a_centre_held_conic_in_the_box_keeps_its_small_distances`]) read
/// in the box lane, the point and the segments clearing a circle or an
/// ellipse about the origin by `δ`. Each lower end is at most the truth,
/// within the f64 slack `1.6e-14·(a + 1)` of it, and within that slack
/// of the f64 lane's own reading. The component is read along a point
/// direction: an enclosed one carries the heights' width over `δ` into
/// it, and loses `δ` as `u·a²/δ` does.
#[test]
fn a_centre_held_conic_at_interval_keeps_its_small_distances() {
    let slack = |a: f64| 1.6e-14 * (a + 1.0);
    for a in [0.5, 1.0, 10.0, 100.0, 500.0, 1.0e4, 1.0e6] {
        for delta in [1.0e-3, 1.0e-6, 1.0e-8] {
            let c = a + delta;
            let d = c - a;
            let boxed = in_the_box!(geom_core::Interval, a, c);
            let at_f64 = in_the_box!(f64, a, c);
            for ((what, got), (_, f64_got)) in boxed.into_iter().zip(at_f64) {
                let what = format!("{what} a = {a} at {d:e}");
                assert!(got <= d, "{what}: {got:e} past the truth");
                assert!(d - got <= slack(a), "{what}: {got:e} short of {d:e}");
                assert!(
                    (f64_got - got).abs() <= slack(a),
                    "{what}: {got:e} apart from f64's {f64_got:e}"
                );
            }
        }
    }
}

/// **The arc-held distance at `Interval`** encloses its closed form and
/// keeps its digits, on a symmetric and an asymmetric window, to
/// `4e-13` m per metre of arc: a hundred times the `f64` slack, as the
/// height's coefficients at `Interval` carry their enclosures' widths in
/// their first-order bounds ([`geom::Position::height`]), which the
/// reading stops at.
#[test]
fn an_arc_held_ellipses_distance_at_interval_keeps_its_digits() {
    use geom_core::{Bounds, Interval, Real};
    use geom_core::test_support::RawEnds as _;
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
            let slack = 4.0e-13 * (0.6 * a * w * (f1 - f0) + 1.0);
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
    let k = curve.conic().expect("an ellipse");
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(3.0, 0.0, 0.0),
        dir: UnitVec3::exact_y(),
    });
    let got = conic_off_segment(k, (f64::NAN, 1.0), (&line, (0.0, 1.0))).expect("a segment");
    assert!(got.is_nan(), "a segment against a poisoned window: {got}");
}

/// One case of the review's fuzz (PR 9165): the conic as the fuzz made
/// it, the window, the point `c` and the segment from it, every number
/// its stored bits; and the exact nearest distance of the arc from `c`
/// and from the segment, each read at fifty digits (`mpmath`, a dense
/// grid refined by golden section) and rounded up to an `f64`.
struct Case {
    id: u32,
    arc: bool,
    a: u64,
    b: u64,
    phi: u64,
    s: [u64; 3],
    window: [u64; 2],
    c: [u64; 3],
    dir: [u64; 3],
    span: [u64; 2],
    near: u64,
    segment: u64,
}

/// **A fixed sample of the review's 600-case fuzz reads soundly and to
/// its rounding**: the four cases where the segment reading once stood
/// past the truth (an end point rounded at its coordinates' scale, a
/// window's crest test misjudged), the worst shortfall of each class,
/// and four plain ones. Every reading is at most the truth and short of
/// it by no more than `1.6e-14` of the case's scale (its semi-axis, its
/// stored point's distance from the origin, and the distance itself).
#[test]
fn a_sample_of_the_reviews_fuzz_reads_soundly_to_its_rounding() {
    let f = f64::from_bits;
    let cases = [
        Case {
            id: 0,
            arc: true,
            a: 0x4017b70b5952591e,
            b: 0x3ff3f03306a47d3f,
            phi: 0xc008f7fe4805a9ec,
            s: [0xbfb058efd239f830, 0x3fead80437c4f52c, 0x3fc0000000000000],
            window: [0x3ff04236cf455250, 0x3ff042e8d86394c9],
            c: [0x4016bc2f4f246638, 0x40019f1b83ca2444, 0x3fc0000000000000],
            dir: [0xbfeffd3c77f87237, 0xbf9a98e349ba9b14, 0x0000000000000000],
            span: [0x0000000000000000, 0x3f525611009186e3],
            near: 0x400e0eddcf044a70,
            segment: 0x400e0d0c86c47a00,
        }, // near 3.757259, segment 3.7563715, a 5.929
        Case {
            id: 1,
            arc: false,
            a: 0x41066ca9068d997e,
            b: 0x40e8c7a76ba065ea,
            phi: 0x4001700ba71dc3b2,
            s: [0x3fc5d204e7471a50, 0xbfe228e1518de948, 0x3fc0000000000000],
            window: [0x3ff6f77890ac6e26, 0x3ff7028fe31f0bb4],
            c: [0xc0eb148b3be62346, 0xc0c05b9034724bfc, 0x3fc0000000000000],
            dir: [0xbfe3c13e4f69cac0, 0xbfe92c9f3dd25a73, 0x0000000000000000],
            span: [0xbf9625d2f67c256a, 0x3f7950a25769cfd4],
            near: 0x404db959f9a9ca3a,
            segment: 0x404db9178eed34d3,
        }, // near 59.448058, segment 59.446031, a 1.837e+5
        Case {
            id: 2,
            arc: true,
            a: 0x3fad60e00ad61a6b,
            b: 0x3fa5b20a0e518c49,
            phi: 0xbff9f022dbcec2a7,
            s: [0x3fefafc4cdb4dd44, 0x3fea5d7e57d19630, 0x3fc0000000000000],
            window: [0xc0033804c831ec31, 0x40041c5005a5d5cd],
            c: [0x3fed9b07c9dc343c, 0x3fecdad747855e92, 0x3fc0000000000000],
            dir: [0xbfed95cd4c58e5e2, 0x3fd863d755aab160, 0x0000000000000000],
            span: [0x0000000000000000, 0x3f60c3dc9f546fd6],
            near: 0x3f9c8cd873595fa4,
            segment: 0x3f9c8cd873595fa4,
        }, // near 0.027881033, segment 0.027881033, a 0.05738
        Case {
            id: 3,
            arc: true,
            a: 0x40664964c467a50f,
            b: 0x4045319c46edd3a4,
            phi: 0x0000000000000000,
            s: [0xbfb5cd92cf92d370, 0xbfe931a3b124b260, 0x3fc0000000000000],
            window: [0x3f88c8f9def030d0, 0x3fd0f342acca172a],
            c: [0xc0030f8f1595f84f, 0x4017fd172c1323c2, 0x3fc0000000000000],
            dir: [0xbfef9d757d97ce1d, 0xbfc3cb34d36c0a8a, 0x0000000000000000],
            span: [0xbff671f6f929e693, 0x3fb51004700df4a0],
            near: 0x3f5038822fb165be,
            segment: 0x3a7c2edcaa516850,
        }, // near 0.00099003519, segment 5.6915225e-27, a 178.3
        Case {
            id: 125,
            arc: false,
            a: 0x40f31faacb9e90af,
            b: 0x40dfe6ffc1248a37,
            phi: 0x3ff5d6e2597ca368,
            s: [0x404131d99eca1de0, 0x4082d7efc7e31dc6, 0x3fc0000000000000],
            window: [0x3fd879fe5e252298, 0x3fd850a16522c6b1],
            c: [0x40a78c7c7fc208af, 0x40f221e3ff0b868c, 0x3fc0000000000000],
            dir: [0xbfeb20eadad4a133, 0xbfe0f8c3f087e3a9, 0x0000000000000000],
            span: [0xbf5baa01c192cd08, 0x3f4a7f7d3b4f6b14],
            near: 0x3fd1a66e381bb502,
            segment: 0x3fd1a66e380e358f,
        }, // near 0.27578311, segment 0.27578311, a 7.833e+4
        Case {
            id: 160,
            arc: false,
            a: 0x40f5cf08ab65b0e2,
            b: 0x40e40bd61358f4a9,
            phi: 0x3fe64136bfb6954c,
            s: [0xbfadf42d6d914560, 0x3fd833c95b08863c, 0x3fc0000000000000],
            window: [0xc005b1b28985ce23, 0xc005b1b1f9b6d1e7],
            c: [0xc0e916d28a63e4fa, 0xc0efd18ddc53a25a, 0x3fc0000000000000],
            dir: [0x3fcccbfaf1815465, 0x3fef2dfe8b407c2a, 0x0000000000000000],
            span: [0xc0016e5498e07d4d, 0x4002e7af4c0260cd],
            near: 0x3e2666515cf44476,
            segment: 0x3a1329459d09c450,
        }, // near 2.6076658e-9, segment 6.0462145e-29, a 8.933e+4
        Case {
            id: 236,
            arc: true,
            a: 0x412ec10da448bd8c,
            b: 0x41283237d9b3722f,
            phi: 0x3ff062987bbb4060,
            s: [0xbfe7c8668e589656, 0xbfe91f3707ff4aac, 0x3fc0000000000000],
            window: [0xc007083a793b6d89, 0xc00707c9e4366284],
            c: [0xc12359d74ae8a657, 0xc13ba6413455b8d4, 0x3fc0000000000000],
            dir: [0xbfedd0f9c2380ebc, 0x3fd73ca10fe5e95d, 0x0000000000000000],
            span: [0xbfb1d3fe4ad3174f, 0x3fb1ca8b5d345949],
            near: 0x410ae125e740991b,
            segment: 0x410ae1255fdb04cf,
        }, // near 220196.74, segment 220196.67, a 1.008e+6
        Case {
            id: 251,
            arc: true,
            a: 0x4127cfc3fd0b787e,
            b: 0x4123fa446478ac81,
            phi: 0xbfe4446f7d4fec08,
            s: [0xc0870759678632db, 0x405961c7fcac69f0, 0x3fc0000000000000],
            window: [0xbffef4310126033e, 0xbfe4a64b38f11883],
            c: [0xc121c7b7e5e6cc67, 0x413176e44278a802, 0x3fc0000000000000],
            dir: [0x3fe86aa5feab062c, 0x3fe4af1dd091c4ac, 0x0000000000000000],
            span: [0xbf4e633d5ff25fc6, 0x3f526a664839a9fb],
            near: 0x413234be04811040,
            segment: 0x413234be044729ce,
        }, // near 1193150.0, segment 1193150.0, a 7.803e+5
        Case {
            id: 284,
            arc: false,
            a: 0x3fed3cd8e4ba7b58,
            b: 0x3fe79218ba06c194,
            phi: 0x3ff04762f16d196c,
            s: [0xc0870f20ee0bc4a2, 0xc08a1107dfcb2e78, 0x3fc0000000000000],
            window: [0xc001c1543ecd2c56, 0xc000dffcebfb9009],
            c: [0xc087144e788a3b81, 0xc08a0e36068c411c, 0x3fc0000000000000],
            dir: [0xbfe160f21a896bd6, 0xbfeadea4ea29f069, 0x0000000000000000],
            span: [0x0000000000000000, 0x3f709f70d01c8577],
            near: 0x3ff6b1ae6c8076a9,
            segment: 0x3ff6ac076ec6e739,
        }, // near 1.4183792, segment 1.4169993, a 0.9137
        Case {
            id: 368,
            arc: true,
            a: 0x40c063bf6815edf6,
            b: 0x40a06603d2624163,
            phi: 0x3fdccb67de3cdbd8,
            s: [0x40854c272ebeca12, 0x407f797ce6689050, 0x3fc0000000000000],
            window: [0xbe8bf2cf8e09fc84, 0xbe674e676a020224],
            c: [0x40854b1d3cf51df5, 0x407f787a7df4ef6f, 0x3fc0000000000000],
            dir: [0xbfefe383bd50e805, 0x3fb5548287e7b280, 0x0000000000000000],
            span: [0xbf6d26fbb7ccd74c, 0x3f56bef25b180830],
            near: 0x3fc27ab0d4d1dc81,
            segment: 0x3fc2169d7e3fefc0,
        }, // near 0.14436922, segment 0.14131516, a 8391.0
        Case {
            id: 398,
            arc: true,
            a: 0x40c63dd9c4f30194,
            b: 0x40b7654d32b5ebf0,
            phi: 0x0000000000000000,
            s: [0x406e7bc1d22d0d98, 0xc08e31f9b5a5e1be, 0x3fc0000000000000],
            window: [0xbec6ddc67d6a79cb, 0xbea7f65ba1859324],
            c: [0x406e7bc1d21eefd2, 0xc08e32162492e229, 0x3fc0000000000000],
            dir: [0x3ed27c6505d0d895, 0x3feffffffffeaa45, 0x0000000000000000],
            span: [0x0000000000000000, 0x3ffaae5202270874],
            near: 0x3e3279374f34dd70,
            segment: 0x3e3279374f34dd70,
        }, // near 4.3011969e-9, segment 4.3011969e-9, a 1.139e+4
        Case {
            id: 418,
            arc: false,
            a: 0x41333a0d02c87e82,
            b: 0x41325f1acdfc6321,
            phi: 0xc00326da7157f385,
            s: [0x4072319be7d2cafc, 0x4056b84fb311d460, 0x3fc0000000000000],
            window: [0xbffa1909dc601926, 0xbffa1eb378f36525],
            c: [0xc127370e3e1fba73, 0x412c7bdc5ea82a4a, 0x3fc0000000000000],
            dir: [0xbfe8b0344bfe084a, 0xbfe45be5e9dc7afc, 0x0000000000000000],
            span: [0x0000000000000000, 0x3f624bb3dd1756ba],
            near: 0x3f6a17cee69705e1,
            segment: 0x3f6a17cee69705e1,
        }, // near 0.0031851808, segment 0.0031851808, a 1.26e+6
        Case {
            id: 461,
            arc: true,
            a: 0x40ee404868112d93,
            b: 0x40e93e45cf48805f,
            phi: 0xc0031bb4cce29aec,
            s: [0xc066bd2e64aa9820, 0xc05e68e1575c2830, 0x3fc0000000000000],
            window: [0xc006643db159e45a, 0xc0064cd36f744971],
            c: [0x40f28027c9f5bb47, 0x40f724e8c4cebfee, 0x3fc0000000000000],
            dir: [0xbfeb0223f1f02147, 0xbfe12993ee6e6a55, 0x0000000000000000],
            span: [0x0000000000000000, 0x3f53d7d53eec1fbe],
            near: 0x40515593fc2be1f1,
            segment: 0x40515588f0fcc5b3,
        }, // near 69.337157, segment 69.336483, a 6.195e+4
        Case {
            id: 475,
            arc: false,
            a: 0x408d4fc57442d766,
            b: 0x408d32fe6840c954,
            phi: 0xc004ad31defbbe3c,
            s: [0xbfda425c053e73a0, 0x3fe6cc64420036b6, 0x3fc0000000000000],
            window: [0x40091bf8c1c739e7, 0x4009db5002be285a],
            c: [0xc0834a6ad48c5731, 0x4085f4ee19d49b92, 0x3fc0000000000000],
            dir: [0x3feef123e089f4fe, 0xbfd0523b0ab81651, 0x0000000000000000],
            span: [0xbfeab53405122eca, 0x3fefa807e7875854],
            near: 0x40956fe11e0de157,
            segment: 0x40956bf8c9959eb1,
        }, // near 1371.9698, segment 1370.993, a 938.0
        Case {
            id: 509,
            arc: true,
            a: 0x408a671885b61846,
            b: 0x4088a7492e60a7f8,
            phi: 0x0000000000000000,
            s: [0x407433151ac3174c, 0x408d036ddf4f9a3c, 0x3fc0000000000000],
            window: [0x40083c251e4f3a62, 0x40083c69bf3250eb],
            c: [0xc09543bf03ac1246, 0x408fc534a1f958ed, 0x3fc0000000000000],
            dir: [0x3fea663967e44c82, 0x3fe215d2e962ebb2, 0x0000000000000000],
            span: [0xbfe1b5120e0b1575, 0x40055055326beae9],
            near: 0x3fd5f0bed97ebb1b,
            segment: 0x3fcb692696ae4801,
        }, // near 0.34281894, segment 0.21414645, a 844.9
        Case {
            id: 567,
            arc: true,
            a: 0x3ff73993c14e3f1a,
            b: 0x3fdbc5c7a7f3eb7c,
            phi: 0x3ffc3f03632f5b3c,
            s: [0xc03b60451726f920, 0x408b87963d818712, 0x3fc0000000000000],
            window: [0xbfd43d6a7a7d424c, 0x3ff20c947c076d44],
            c: [0xc03b7f7b25b6707f, 0x408b7e23f2bd7fb1, 0x3fc0000000000000],
            dir: [0x3fedc83786bcf51c, 0xbfd76963d16debd5, 0x0000000000000000],
            span: [0xbf67a1f65f1f394d, 0x3f52324478cf5d72],
            near: 0x3fd3bd2c9c834cd4,
            segment: 0x3fd39e6481ada165,
        }, // near 0.30842128, segment 0.30654252, a 1.452
    ];
    for case in &cases {
        let (a, b, phi) = (f(case.a), f(case.b), f(case.phi));
        let s = Point3::new(f(case.s[0]), f(case.s[1]), f(case.s[2]));
        let toward = Vec3::new(phi.cos(), phi.sin(), 0.0);
        let semi = (Size::fixture(a), Size::fixture(b));
        let curve = if case.arc {
            Curve3::ellipse_anchored(s, Vec3::unit_z(), toward, semi).expect("an anchored ellipse")
        } else {
            Curve3::ellipse(s, Vec3::unit_z(), semi.0, semi.1, toward).expect("an ellipse")
        };
        let k = curve.conic().expect("an ellipse");
        let window = (f(case.window[0]), f(case.window[1]));
        let c = Point3::new(f(case.c[0]), f(case.c[1]), f(case.c[2]));
        let dir = UnitVec3::held(Vec3::new(f(case.dir[0]), f(case.dir[1]), f(case.dir[2])));
        let span = (f(case.span[0]), f(case.span[1]));
        let (near, _) = piece_distance(&curve, window, c).expect("an ellipse");
        let line = Curve3::Line(geom::Line { origin: c, dir });
        let segment = conic_off_segment(k, window, (&line, span)).expect("a segment");
        for (what, got, truth) in [
            ("near", near, f(case.near)),
            ("segment", segment, f(case.segment)),
        ] {
            let scale = a + (s - Point3::origin()).norm() + truth + 1.0;
            let label = format!("case {} ({what})", case.id);
            assert!(got <= truth, "{label}: {got:e} past the truth {truth:e}");
            assert!(
                truth - got <= 1.6e-14 * scale,
                "{label}: {got:e} short of {truth:e} by more than its rounding"
            );
        }
    }
}

/// **A circle about the section's centre reads its depth exactly**: its
/// scaled radius is the same at every parameter, so every piece's bound
/// from above loses alike, and the whole turn's bound
/// ([`geom::ConicPoly::range_over_turn`] of the norm's square) reads it.
/// A circle of radius `0.95` about the centre of a section of radius
/// `1` stands `0.05` inside it, over the whole turn and over any window,
/// to the turn bound's rounding (`1e-14`).
#[test]
fn a_circle_about_the_sections_centre_reads_its_depth_exactly() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let section = SectionFrame {
        shape: SectionShape::Circle(geom::Circle::new(frame, Size::fixture(1.0))),
    };
    let tau = core::f64::consts::TAU;
    for window in [(0.0, tau), (0.3, 2.0), (-1.0, 0.25)] {
        let got = section
            .depth(&circle(0.95), window, Point3::origin())
            .expect("a circle");
        assert!(
            (got - 0.05).abs() <= 1.0e-14,
            "over {window:?}: depth {got:e} of 0.05"
        );
    }
}
