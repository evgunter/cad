//! **A surface's cover over a chart rectangle** ([`Surface::cover_over`])
//! read along a direction: the same in every pose, holding the
//! rectangle's points within a few per cent of their range, and the arc
//! window's harmonic extent ([`ArcWindow::extent`]) it rests on; and
//! read from a point of the rectangle, at no distance.

#![allow(
    clippy::panic,
    clippy::expect_used,
    reason = "test rows fail by panicking"
)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::lift::Embed;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real as _, Tol, Vec3};

use crate::cover::{ParamWindow, Site};
use crate::curves::boxes::ArcWindow;
use crate::{ConeSlope, Frame, Radius, RingTorus, SpindleSheet, Surface};

type P = [f64; 3];

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// **A carrier of each analytic kind on one frame**, by name.
fn carriers(origin: P, axis: P, u_ref: P) -> Vec<(&'static str, Surface<f64>)> {
    let v = |p: P| Vec3::new(p[0], p[1], p[2]);
    let frame = Frame::new(
        Point3::new(origin[0], origin[1], origin[2]),
        v(axis),
        v(u_ref),
    );
    let tol = Tol::witness();
    vec![
        ("plane", Surface::Plane { frame }),
        (
            "cylinder",
            Surface::Cylinder {
                frame,
                radius: Radius::fixture(0.7, tol),
            },
        ),
        (
            "elliptic cylinder",
            Surface::EllipticCylinder {
                frame,
                section: crate::SectionAxes::fixture(0.7, 0.3, tol),
            },
        ),
        (
            "cone",
            Surface::Cone(crate::Cone::at_apex(
                frame,
                ConeSlope::fixture_half_angle(0.5),
            )),
        ),
        (
            "sphere",
            Surface::Sphere {
                frame,
                radius: Radius::fixture(0.9, tol),
            },
        ),
        (
            "torus",
            Surface::Torus {
                frame,
                ring: RingTorus::fixture(1.6, 0.8, tol),
            },
        ),
        (
            "apple",
            Surface::Spindle {
                frame,
                sheet: SpindleSheet::fixture(0.5, 0.8, tol),
            },
        ),
        (
            "lemon",
            Surface::Spindle {
                frame,
                sheet: SpindleSheet::fixture(-0.5, 0.8, tol),
            },
        ),
    ]
}

/// **A spheroid's cover holds it, and says no level**: every sampled point
/// lies within its cover's range along each axis of the world and between
/// its two distances from a site, whole and over a rectangle; the poles and
/// the equator reach the ends along the axis and across it. It lies at no
/// level, and states no meridian distance.
///
/// Mutant: the sphere's shell of either radius, which the other's points
/// leave.
#[test]
fn a_spheroids_cover_holds_it_and_says_no_level() {
    let frame = Frame::new(
        Point3::new(0.3, -0.2, 0.5),
        Vec3::new(0.0, 0.6, 0.8),
        Vec3::unit_x(),
    );
    for (a, c) in [(1.3, 0.5), (0.4, 1.1)] {
        let s: Surface<f64> = Surface::Spheroid {
            frame,
            radii: crate::SpheroidRadii::fixture(a, c, Tol::witness()),
        };
        assert!(!s.lies_at_a_level());
        assert!(crate::cover::carrier::Meridian::of(&s).is_none());
        let site = Point3::new(0.1, 0.9, -0.4);
        let window = |lo, hi| ParamWindow::new(lo, hi);
        for cover in [
            s.cover().expect("bounded"),
            s.cover_over(window(0.0, TAU), window(-FRAC_PI_2, FRAC_PI_2))
                .expect("bounded"),
        ] {
            let (near, far) = cover.distance_range(&Site::Point(site));
            for i in 0..24 {
                for j in 0..=12 {
                    let p = s.eval(
                        TAU * f64::from(i) / 24.0,
                        PI * f64::from(j) / 12.0 - FRAC_PI_2,
                    );
                    for e in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()] {
                        let (lo, hi) = cover.range_along(Point3::origin(), e);
                        let at = (p - Point3::origin()).dot(e);
                        assert!(lo - rounding() <= at && at <= hi + rounding(), "{p:?}");
                    }
                    let d = (p - site).norm();
                    assert!(near - rounding() <= d && d <= far + rounding(), "{p:?}");
                }
            }
            let centre = (frame.origin() - Point3::origin()).dot(frame.axis());
            let (lo, hi) = cover.range_along(Point3::origin(), frame.axis());
            assert!((hi - centre - c).abs() < rounding() && (centre - lo - c).abs() < rounding());
            let (lo, hi) = cover.range_along(Point3::origin(), frame.u_ref());
            assert!((hi - lo - 2.0 * a).abs() < rounding());
        }
    }
}

/// **A spheroid's cover over a rectangle holds the rectangle and closes on
/// it**: every sampled point of a cell lies within the cell's cover's range
/// along each direction, and what the range runs past the points' own by
/// falls with the square of the cell's width.
///
/// Mutants: the chord's hull without the tangents' meeting point, which the
/// arc's middle leaves; the whole carrier's cover, which does not close.
#[test]
fn a_spheroids_cover_over_a_rectangle_closes_on_it() {
    let frame = Frame::new(
        Point3::new(0.3, -0.2, 0.5),
        Vec3::new(0.0, 0.6, 0.8),
        Vec3::unit_x(),
    );
    let directions = [
        Vec3::unit_x(),
        Vec3::unit_y(),
        Vec3::unit_z(),
        Vec3::new(0.6, -0.48, 0.64),
        frame.axis(),
    ];
    for (a, c) in [(1.3, 0.5), (0.4, 1.1), (0.2, 2.0), (2.0, 0.2)] {
        let s: Surface<f64> = Surface::Spheroid {
            frame,
            radii: crate::SpheroidRadii::fixture(a, c, Tol::witness()),
        };
        for (u0, v0) in [(0.3, -FRAC_PI_2), (2.0, -0.2), (4.5, 0.9), (5.9, 1.3)] {
            let mut width = 0.27;
            for _ in 0..5 {
                let (u, v) = ((u0, u0 + width), (v0, v0 + width));
                let cover = s
                    .cover_over(ParamWindow::new(u.0, u.1), ParamWindow::new(v.0, v.1))
                    .expect("bounded");
                for e in directions {
                    let (lo, hi) = cover.range_along(Point3::origin(), e);
                    let (mut least, mut most) = (f64::INFINITY, f64::NEG_INFINITY);
                    for i in 0..=16 {
                        for j in 0..=16 {
                            let at =
                                |(lo, hi): (f64, f64), k: i32| lo + (hi - lo) * f64::from(k) / 16.0;
                            let h = (s.eval(at(u, i), at(v, j)) - Point3::origin()).dot(e);
                            (least, most) = (least.min(h), most.max(h));
                        }
                    }
                    assert!(lo - rounding() <= least && most <= hi + rounding());
                    let excess = (least - lo).max(hi - most);
                    assert!(
                        excess <= a.max(c) * width * width + rounding(),
                        "({a}, {c}) at ({u0}, {v0}) by {width}: {excess}"
                    );
                }
                width *= 0.5;
            }
        }
    }
}

/// **The rounding a fixture's support may differ by**: 256 ulps of the
/// fixture's reach, the largest distance of a point of its rectangles
/// from the world's origin (here under 4: an origin and a move each
/// under 1, the torus's `R + r` 2.4).
fn rounding() -> f64 {
    const REACH: f64 = 4.0;
    256.0 * f64::EPSILON * REACH
}

/// The range of `⟨x, n⟩` over the rectangle's cover, as one enclosure.
fn support(s: &Surface<Interval>, u: (f64, f64), v: (f64, f64), n: Vec3<Interval>) -> Interval {
    let window = |(lo, hi): (f64, f64)| ParamWindow::new(span((lo, lo)), span((hi, hi)));
    let (lo, hi) = s
        .cover_over(window(u), window(v))
        .expect("an analytic rectangle is covered")
        .range_along(Point3::origin(), n);
    Interval::from_bounds(lo.lo(), hi.hi())
}

fn span((lo, hi): (f64, f64)) -> Interval {
    Interval::from_bounds(lo, hi)
}

fn point(n: P) -> Vec3<Interval> {
    Vec3::new(n[0], n[1], n[2]).map(Interval::from_f64)
}

/// `⟨S(u, v), n⟩` at a point, enclosed.
fn at(s: &Surface<Interval>, u: f64, v: f64, n: Vec3<Interval>) -> Interval {
    let p = s.point_eval(u, v);
    p.x * n.x + p.y * n.y + p.z * n.z
}

/// The unit normal at a cell's centre, as a point direction; `None`
/// at a chart's singular point.
fn centre_normal(s: &Surface<Interval>, (u, v): ((f64, f64), (f64, f64))) -> Option<P> {
    let n = s.point_normal(f64::midpoint(u.0, u.1), f64::midpoint(v.0, v.1));
    let mid = |i: Interval| f64::midpoint(i.lo(), i.hi());
    let n = [mid(n.x), mid(n.y), mid(n.z)];
    n.iter().all(|x| x.is_finite()).then_some(n)
}

/// 0.7 rad about `(1, 2, 3)`.
fn turn(w: P) -> P {
    let k = {
        let l = 14f64.sqrt();
        [1.0 / l, 2.0 / l, 3.0 / l]
    };
    let (sin, cos) = 0.7f64.sin_cos();
    let d = dot(k, w);
    let cross = [
        k[1] * w[2] - k[2] * w[1],
        k[2] * w[0] - k[0] * w[2],
        k[0] * w[1] - k[1] * w[0],
    ];
    core::array::from_fn(|i| w[i] * cos + cross[i] * sin + k[i] * d * (1.0 - cos))
}

/// The reflection across the plane through the origin with normal
/// `(2, −1, 0.5)`.
fn mirror(w: P) -> P {
    let k = {
        let l = 5.25f64.sqrt();
        [2.0 / l, -1.0 / l, 0.5 / l]
    };
    let d = 2.0 * dot(k, w);
    core::array::from_fn(|i| w[i] - d * k[i])
}

/// **A cell's support along a direction is the same enclosure, to
/// rounding, in every rigid pose.** Each analytic carrier on the
/// world's axes, a cell of it and three directions (its centre
/// normal and two others), against the same carrier and directions
/// turned 0.7 rad about `(1, 2, 3)` and moved by `t`, and mirrored
/// across a generic plane and moved by `t` (its image chart reverses
/// `u` on a revolved kind and `v` on a plane, so the image cell is
/// reversed with it): each posed support less `⟨t, n'⟩` agrees with
/// the one as built at both ends within [`rounding`]. Red if a partial is
/// enclosed in world coordinates before it meets the direction: the
/// posed cell's terms no longer cancel, and the support widens by
/// about `r·Δu²`.
#[test]
fn a_rectangles_support_along_a_direction_is_the_same_in_every_pose() {
    let rounding = rounding();
    let o: P = [0.3, -0.2, 0.1];
    let t: P = [0.4, 0.25, -0.6];
    let cell = |what: &str| match what {
        "plane" => ((0.2, 0.5), (-0.3, 0.1)),
        "cylinder" | "cone" => ((0.3, 0.45), (0.8, 1.1)),
        _ => ((0.3, 0.45), (0.2, 0.35)),
    };
    type Map = fn(P) -> P;
    let poses: [(&str, Map, bool); 2] = [("turned", turn, false), ("mirrored", mirror, true)];
    let as_built = carriers(o, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    for (pose, linear, reflects) in poses {
        let moved = |p: P| -> P { core::array::from_fn(|i| linear(p)[i] + t[i]) };
        let posed = carriers(moved(o), linear([0.0, 0.0, 1.0]), linear([1.0, 0.0, 0.0]));
        for ((what, s), (_, s_posed)) in as_built.iter().zip(&posed) {
            let (s, s_posed) = (s.fixture_at(Embed), s_posed.fixture_at(Embed));
            let (u, v) = cell(what);
            let image = match (reflects, *what) {
                (false, _) => (u, v),
                (true, "plane") => (u, (-v.1, -v.0)),
                (true, _) => ((-u.1, -u.0), v),
            };
            let normal = centre_normal(&s, (u, v)).expect("a regular cell");
            for n in [normal, [1.0, 0.3, -0.2], [-0.4, 1.0, 0.7]] {
                let n_posed = linear(n);
                let built = support(&s, u, v, point(n));
                let moved = support(&s_posed, image.0, image.1, point(n_posed));
                let shift = dot(t, n_posed);
                let (lo, hi) = (moved.lo() - shift, moved.hi() - shift);
                assert!(
                    (lo - built.lo()).abs() <= rounding && (hi - built.hi()).abs() <= rounding,
                    "{what} {pose} along {n:?}: as built {built:?}, posed less ⟨t, n'⟩ \
                     [{lo:e}, {hi:e}], apart by {:e} and {:e}",
                    lo - built.lo(),
                    hi - built.hi()
                );
            }
        }
    }
}

/// **A cell's support holds the cell's points and is within a few
/// per cent of their true range, at every width.** Each analytic
/// carrier, posed generically, over cells from a full turn down to
/// `1e-6` wide, the sphere's cells at and across its pole, the
/// cone's at and across its apex, an apple's and a lemon's across
/// the sheet's apex (where the coefficient of `g` changes sign), the
/// torus's across its tube's inner half and over the tube's whole turn, along the cell's centre normal (where there
/// is one) and two other directions: every point of a 17 × 17 grid
/// of the cell meets the support, and the support is no wider than
/// `1.05` times the grid's range plus [`rounding`] (the grid's range is
/// at most the true range, so this bounds the support against the
/// true one). Along a direction box `1e-3` wide about a third
/// direction, every other grid point at each of the box's corners meets
/// it. Red if the support is wrong (a frame leg's sign, the origin's
/// term, the box collapsed to its midpoint) and red if it DEGRADES:
/// a form about the cell's centre reads a full turn's cell many
/// times its range, and a world-coordinate one a small posed cell's.
#[test]
fn a_rectangles_support_holds_its_points_within_a_few_per_cent_of_their_range() {
    const SLACK: f64 = 1.05;
    let rounding = rounding();
    const GRID: u32 = 16;
    let axis = turn([0.0, 0.0, 1.0]);
    let u_ref = turn([1.0, 0.0, 0.0]);
    let widths = [TAU, FRAC_PI_2, 0.1, 1e-3, 1e-6];
    for (what, s) in carriers([0.3, -0.2, 0.1], axis, u_ref) {
        let s = s.fixture_at(Embed);
        let v_mid = match what {
            "plane" => 0.4,
            "cylinder" | "elliptic cylinder" | "cone" => 1.0,
            _ => 0.3,
        };
        let mut cells: Vec<((f64, f64), (f64, f64))> = widths
            .iter()
            .map(|&w| {
                let v_w = if what == "plane" { w } else { w.min(0.5) };
                ((0.4, 0.4 + w), (v_mid - v_w / 2.0, v_mid + v_w / 2.0))
            })
            .collect();
        match what {
            "sphere" => {
                for w in [0.1, 1e-6] {
                    cells.push(((0.4, 0.4 + w), (FRAC_PI_2 - w, FRAC_PI_2)));
                }
                cells.push(((0.0, TAU), (FRAC_PI_2 - 0.2, FRAC_PI_2)));
                cells.push(((0.4, 0.5), (FRAC_PI_2 - 0.1, FRAC_PI_2 + 0.1)));
            }
            "apple" | "lemon" => {
                // `R + r·cos v` changes sign at the sheet's apex.
                let major = if what == "apple" { 0.5 } else { -0.5 };
                let apex = (-major / 0.8f64).acos();
                for w in [0.3, 1e-6] {
                    cells.push(((0.4, 0.5), (apex - w, apex + w)));
                }
            }
            "torus" => {
                // The tube's inner half, about `v = π`, and its whole turn.
                for w in [0.6, 1e-6] {
                    cells.push(((0.4, 0.5), (PI - w / 2.0, PI + w / 2.0)));
                }
                cells.push(((0.4, 0.5), (0.0, TAU)));
            }
            "cone" => {
                for w in [0.1, 1e-6] {
                    cells.push(((0.4, 0.4 + w), (0.0, w)));
                    cells.push(((0.4, 0.4 + w), (-w, w)));
                }
                cells.push(((-PI, PI), (-0.1, 0.1)));
            }
            _ => {}
        }
        for (u, v) in cells {
            let grid =
                |k: u32, (lo, hi): (f64, f64)| lo + (hi - lo) * f64::from(k) / f64::from(GRID);
            let directions = centre_normal(&s, (u, v))
                .into_iter()
                .chain([[1.0, 0.3, -0.2], [-0.4, 1.0, 0.7]]);
            for n in directions {
                let support = support(&s, u, v, point(n));
                let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
                for i in 0..=GRID {
                    for j in 0..=GRID {
                        let (pu, pv) = (grid(i, u), grid(j, v));
                        let p = at(&s, pu, pv, point(n));
                        assert!(
                            support.lo() <= p.hi() && p.lo() <= support.hi(),
                            "{what} {u:?} × {v:?} along {n:?}: the support {support:?} \
                             meets ({pu}, {pv})'s {p:?}"
                        );
                        let mid = f64::midpoint(p.lo(), p.hi());
                        (low, high) = (low.min(mid), high.max(mid));
                    }
                }
                let (width, range) = (support.hi() - support.lo(), high - low);
                assert!(
                    width <= SLACK * range + rounding,
                    "{what} {u:?} × {v:?} along {n:?}: the support {support:?} is {width:e} \
                     wide against a range of at least {range:e}"
                );
            }
            let n = [0.6, -0.5, 0.9];
            let boxed =
                Vec3::new(n[0], n[1], n[2]).map(|x| Interval::from_bounds(x - 5e-4, x + 5e-4));
            let support = support(&s, u, v, boxed);
            for corner in 0..8u8 {
                let c: P = core::array::from_fn(|k| {
                    n[k] + if corner >> k & 1 == 1 { 5e-4 } else { -5e-4 }
                });
                for i in (0..=GRID).step_by(2) {
                    for j in (0..=GRID).step_by(2) {
                        let (pu, pv) = (grid(i, u), grid(j, v));
                        let p = at(&s, pu, pv, point(c));
                        assert!(
                            support.lo() <= p.hi() && p.lo() <= support.hi(),
                            "{what} {u:?} × {v:?} along the box about {n:?}: the support \
                             {support:?} meets ({pu}, {pv})'s {p:?} along the corner {c:?}"
                        );
                    }
                }
            }
        }
    }
}

/// **A rectangle's cover holds the rectangle, read from inside it.**
/// Each analytic carrier, turned, over a rectangle wide in both
/// parameters (a plane's `[-1, 1]²`, a cylinder's and a cone's
/// `[0, 1] × [1, 11]`, a revolved kind's `[0.4, 1.4] × [0.2, 1.2]`): from
/// each point of a 5 × 5 grid of it, the cover's nearest distance
/// ([`Cover::nearest_from`](crate::cover::Cover::nearest_from)) is
/// at most [`rounding`]. Red if a cover holds only the rectangle's
/// corners or its two iso-`v` arcs, not the region between them: its
/// support is the same, but the plane's reads about `1.4` from the
/// centre, the cylinder's and the cone's about `5`. The sphere and the
/// torus are the control.
#[test]
fn a_rectangles_cover_reads_no_distance_from_its_own_points() {
    let rounding = rounding();
    const GRID: u32 = 4;
    let carriers = carriers(
        [0.3, -0.2, 0.1],
        turn([0.0, 0.0, 1.0]),
        turn([1.0, 0.0, 0.0]),
    );
    for (what, s) in carriers {
        let (u, v) = match what {
            "plane" => ((-1.0, 1.0), (-1.0, 1.0)),
            "cylinder" | "cone" => ((0.0, 1.0), (1.0, 11.0)),
            _ => ((0.4, 1.4), (0.2, 1.2)),
        };
        let cover = s
            .cover_over(ParamWindow::new(u.0, u.1), ParamWindow::new(v.0, v.1))
            .expect("an analytic rectangle is covered");
        let enclosed = s.fixture_at(Embed);
        let grid = |k: u32, (lo, hi): (f64, f64)| lo + (hi - lo) * f64::from(k) / f64::from(GRID);
        for i in 0..=GRID {
            for j in 0..=GRID {
                let (pu, pv) = (grid(i, u), grid(j, v));
                let p = enclosed.point_eval(pu, pv);
                let mid = |x: Interval| f64::midpoint(x.lo(), x.hi());
                let q = Point3::new(mid(p.x), mid(p.y), mid(p.z));
                let near = cover.nearest_from(&Site::Point(q));
                assert!(
                    near <= rounding,
                    "{what} {u:?} × {v:?}: the cover reads {near:e} from its own point \
                     ({pu}, {pv})"
                );
            }
        }
    }
}

/// **An arc window's extent holds the range of `p·cos x + q·sin x`
/// over `x` at every width and phase** ([`ArcWindow::extent`]). `x` a point, a sliver, a quarter, a half,
/// just under and just over a full turn, each about `0.3` and about
/// `40π + 0.3`; `(p, q)` points, boxes straddling zero, and zero.
/// Every grid point of `x` at every corner of `(p, q)` meets the
/// enclosure; at a point `(p, q)` it is no wider than `1.01` times
/// the grid's range plus [`rounding`]. Red if the extent is read at the
/// window's ends only (an interior crest is missed), or if a crest the
/// window holds is read as outside it.
#[test]
fn an_arc_windows_extent_is_held_at_every_width_and_phase() {
    const GRID: u32 = 400;
    let widths = [0.0, 1e-6, FRAC_PI_2, PI, TAU - 1e-3, TAU + 1e-3];
    let coefficients: [((f64, f64), (f64, f64)); 5] = [
        ((0.8, 0.8), (-0.6, -0.6)),
        ((-1.3, -1.3), (0.2, 0.2)),
        ((-1e-3, 2e-3), (0.5, 0.5)),
        ((-0.1, 0.2), (-0.3, 0.1)),
        ((0.0, 0.0), (0.0, 0.0)),
    ];
    for centre in [0.3, 40.0 * PI + 0.3] {
        for w in widths {
            let x = (centre - w / 2.0, centre + w / 2.0);
            for (p, q) in coefficients {
                let (lo, hi) = ArcWindow::new(span((x.0, x.0)), span((x.1, x.1))).extent(
                    Interval::zero(),
                    span(p),
                    span(q),
                );
                let range = Interval::from_bounds(lo.lo(), hi.hi());
                let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
                for (pc, qc) in [(p.0, q.0), (p.0, q.1), (p.1, q.0), (p.1, q.1)] {
                    for k in 0..=GRID {
                        let xk = x.0 + (x.1 - x.0) * f64::from(k) / f64::from(GRID);
                        let (sin, cos) = Interval::from_f64(xk).sin_cos();
                        let at = Interval::from_f64(pc) * cos + Interval::from_f64(qc) * sin;
                        assert!(
                            range.lo() <= at.hi() && at.lo() <= range.hi(),
                            "p {p:?}, q {q:?} over {x:?}: {range:?} meets {at:?} at \
                             ({pc}, {qc}, {xk})"
                        );
                        let mid = f64::midpoint(at.lo(), at.hi());
                        (low, high) = (low.min(mid), high.max(mid));
                    }
                }
                if p.0 == p.1 && q.0 == q.1 {
                    let width = range.hi() - range.lo();
                    assert!(
                        width <= 1.01 * (high - low) + rounding(),
                        "p {p:?}, q {q:?} over {x:?}: {range:?} is {width:e} wide against \
                         a range of at least {:e}",
                        high - low
                    );
                }
            }
        }
    }
}
