//! The pose's one-curve reading ([`super::pose::one_curve`]): two conics
//! the band reads in one plane are one curve only where each lies within
//! the band of the other, a tilt out of the plane counted like any other
//! move, and [`meet`] reads it alike on every conic pair.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use geom::Curve3;
use geom_core::{Band, Point3, Size, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

use super::meet_rows::{circle, ellipse};
use super::pose::{one_curve, one_curve_gap};
use super::{MeetFault, MeetRefusal, Meetings, Span, meet};
use geom::Conic;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The meetings of two carriers over most of a turn each.
fn met(a: &Curve3<f64>, b: &Curve3<f64>, band: Band) -> Result<Meetings<f64>, MeetRefusal<f64>> {
    meet(&Span::new(a, (-3.0, 3.0)), &Span::new(b, (-3.0, 3.0)), band)
}

/// **Two sections read coplanar are one curve only where they are.**
/// The unit cylinder cut by `z = m·x` and `z = m(1 + d)·x`, `m = 100`:
/// the two ellipses cross at `(0, ±1, 0)`. With `d` set so the planes'
/// tilt carries `k·z` across the larger semi-axis (`z` the band's zero,
/// `k` = 0.1, 0.5, 0.9), the band reads the planes parallel and through
/// one point, while the larger semi-axes differ by about `m·k·z`. That is
/// no certified absence of meetings, nor two certified crossings: one's
/// level on the other stays within the band over long arcs about the
/// crossings, so the coplanar subdivision refuses typed (`Unsettled`), or
/// the reading escalates. Red where the pair is decided.
#[test]
fn two_sections_read_coplanar_in_band_are_one_curve_only_where_they_are() {
    let b = band();
    let z = b.zero();
    let m = 100.0f64;
    let section = |slope: f64| {
        ellipse(
            [0.0; 3],
            [-slope, 0.0, 1.0],
            [1.0, 0.0, slope],
            slope.hypot(1.0),
            1.0,
        )
    };
    let tilt_reach = |d: f64| {
        let (e, f) = (section(m), section(m * (1.0 + d)));
        let (Curve3::Ellipse(e), Curve3::Ellipse(f)) = (e, f) else {
            unreachable!("two ellipses")
        };
        let carrier_frame = e.frame();
        let frame = f.frame();
        let n1 = carrier_frame.axis();
        let n2 = frame.axis();
        n1.cross(n2).norm() * f.semi_u()
    };
    for k in [0.1, 0.5, 0.9] {
        let d = k * z * (k * z / tilt_reach(k * z));
        assert!(
            (tilt_reach(d) / z - k).abs() < 1e-3,
            "k = {k}: the tilt carries {} z",
            tilt_reach(d) / z
        );
        let (e, f) = (section(m), section(m * (1.0 + d)));
        for (x, y, order) in [(&e, &f, "e × f"), (&f, &e, "f × e")] {
            let got = met(x, y, b);
            let fault = got.as_ref().err().map(|r| r.fault);
            let two = matches!(fault, Some(MeetFault::Unsettled(_)));
            let escalated = matches!(fault, Some(MeetFault::Escalated(_) | MeetFault::Touch(_)));
            assert!(
                two || escalated,
                "k = {k}, {order}: two crossing sections are not one curve: {got:?}"
            );
        }
    }
}

/// **Two ellipses are one curve only where each lies within the band
/// of the other**, a tilt out of the plane counted like any other
/// move. An ellipse in a skew plane, of semi-axis ratio 1 to 100 at
/// two sizes, against itself moved so that its farthest point leaves
/// it by `d`: its centre within the plane and off it, each semi-axis,
/// a turn in the plane (`d = (a − b)·φ`), and a tilt about either
/// axis and the diagonal (`d` = the tilt times the extent across the
/// hinge). Each is stored as built, with its semi-axes in the other
/// order, and upside down. With `z` the band's zero, `d = 0.6·z` is
/// one curve, `1.5·z` is not, and twice the escalation edge is
/// definitely two, read the same in either order, the gap itself
/// bit for bit. A circle turned in its plane is itself.
#[test]
fn two_ellipses_are_one_curve_only_within_the_band_of_each_other() {
    let b = band();
    let z = b.zero();
    let turn = |x: Vec3<f64>, k: Vec3<f64>, t: f64| {
        let (s, c) = t.sin_cos();
        x * c + k.cross(x) * s + k * (k.dot(x) * (1.0 - c))
    };
    let n = Vec3::new(1.0, 2.0, 3.0).normalize();
    let u = n.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
    let v = n.cross(u);
    let read = |e: &dyn Conic<f64>, f: &dyn Conic<f64>| {
        assert_eq!(
            one_curve_gap(e, f).to_bits(),
            one_curve_gap(f, e).to_bits(),
            "the gap is the same either way round: {e:?} {f:?}"
        );
        let (ef, fe) = (one_curve(e, f, b), one_curve(f, e, b));
        let key = |r: &Result<bool, MeetFault>| match r {
            Ok(one) => Some(*one),
            Err(MeetFault::Escalated(_)) => None,
            Err(other) => panic!("only a band reading refuses: {other:?}"),
        };
        assert_eq!(key(&ef), key(&fe), "either order: {e:?} {f:?}");
        key(&ef)
    };
    for ratio in [1.0, 1.001, 2.0, 10.0, 100.0] {
        for size in [0.01, 1.0] {
            let (major, minor) = (ratio * size, size);
            let e = geom::Ellipse::new(
                geom::Frame::new(Point3::new(1.0, -2.0, 0.5), n, u),
                geom_core::Size::fixture(major),
                geom_core::Size::fixture(minor),
            );
            let tilt = |hinge: Vec3<f64>, d: f64| {
                let across = n.cross(hinge);
                let reach = (major * across.dot(u)).hypot(minor * across.dot(v));
                geom::Ellipse::new(
                    geom::Frame::new(
                        e.frame().origin(),
                        turn(n, hinge, d / reach),
                        turn(u, hinge, d / reach),
                    ),
                    geom_core::Size::fixture(e.semi_u()),
                    geom_core::Size::fixture(e.semi_v()),
                )
            };
            let pose = |what: &str, d: f64| match what {
                "centre in the plane" => geom::Ellipse::new(
                    geom::Frame::new(
                        e.frame().origin() + (u + v).normalize() * d,
                        e.frame().axis(),
                        e.frame().u_ref(),
                    ),
                    geom_core::Size::fixture(e.semi_u()),
                    geom_core::Size::fixture(e.semi_v()),
                ),
                "centre off the plane" => geom::Ellipse::new(
                    geom::Frame::new(
                        e.frame().origin() + n * d,
                        e.frame().axis(),
                        e.frame().u_ref(),
                    ),
                    geom_core::Size::fixture(e.semi_u()),
                    geom_core::Size::fixture(e.semi_v()),
                ),
                "major" => geom::Ellipse::new(
                    e.frame(),
                    geom_core::Size::fixture(major + d),
                    geom_core::Size::fixture(minor),
                ),
                "minor" => geom::Ellipse::new(
                    e.frame(),
                    geom_core::Size::fixture(major),
                    geom_core::Size::fixture(minor - d),
                ),
                "tilt about û" => tilt(u, d),
                "tilt about v̂" => tilt(v, d),
                "tilt about û + v̂" => tilt((u + v).normalize(), d),
                "turn" => geom::Ellipse::new(
                    geom::Frame::new(
                        e.frame().origin(),
                        e.frame().axis(),
                        turn(u, n, d / (major - minor)),
                    ),
                    geom_core::Size::fixture(e.semi_u()),
                    geom_core::Size::fixture(e.semi_v()),
                ),
                other => panic!("no pose {other}"),
            };
            let mut poses = vec![
                "centre in the plane",
                "centre off the plane",
                "major",
                "minor",
                "tilt about û",
                "tilt about v̂",
                "tilt about û + v̂",
            ];
            if ratio > 1.1 {
                poses.push("turn");
            }
            for what in poses {
                for (d, want) in [
                    (0.6 * z, Some(true)),
                    (1.5 * z, None),
                    (2.0 * b.escalate(), Some(false)),
                ] {
                    let f = pose(what, d);
                    let stored = [
                        f,
                        geom::Ellipse::new(
                            geom::Frame::new(
                                f.frame().origin(),
                                f.frame().axis(),
                                f.frame().v_ref(),
                            ),
                            geom_core::Size::fixture(f.semi_v()),
                            geom_core::Size::fixture(f.semi_u()),
                        ),
                        geom::Ellipse::new(
                            geom::Frame::new(
                                f.frame().origin(),
                                -f.frame().axis(),
                                f.frame().u_ref(),
                            ),
                            geom_core::Size::fixture(f.semi_u()),
                            geom_core::Size::fixture(f.semi_v()),
                        ),
                    ];
                    for g in stored {
                        let got = read(&e, &g);
                        let fits = match want {
                            None => got != Some(true),
                            _ => got == want,
                        };
                        assert!(
                            fits,
                            "a/b = {ratio}, b = {size}, {what} by {} z: {got:?}",
                            d / z
                        );
                    }
                }
            }
            if ratio == 1.0 {
                for angle in [0.3, 2.0] {
                    let f = geom::Ellipse::new(
                        geom::Frame::new(e.frame().origin(), e.frame().axis(), turn(u, n, angle)),
                        geom_core::Size::fixture(e.semi_u()),
                        geom_core::Size::fixture(e.semi_v()),
                    );
                    assert_eq!(read(&e, &f), Some(true), "a circle turned {angle}");
                }
            }
        }
    }
}

/// **Two of a sphere's circles the band reads coplanar are one only
/// within it.** The unit sphere's great circle in `z = 0`, against
/// its section by that plane turned `θ = k·z` about the line
/// `x = 0.9` (`z` the band's zero): the two cross at
/// `(0.9, ±√0.19, 0)` and lie about `1.9·θ` apart at `x = −1`. The
/// planes' tilt (`0.9·θ` over the radius), the section's offset from
/// `z = 0` and its centre's from the origin (each about `0.81·θ`) all
/// read zero at `k = 0.9`, yet the circles are in band of one
/// another, and the pair escalates; at `k = 0.2` they are one within
/// the band. Between the crossings the great circle dips at most `0.1·θ`
/// below the section's plane, so at `k = 30` the two stay within the
/// band's gap of each other over that whole arc and escalate too. At
/// `θ = 0.2`, past the basin floor at every ε row, they cross
/// definitely, and meet at both crossings.
#[test]
fn two_sphere_sections_read_coplanar_are_one_circle_only_within_the_band() {
    let b = band();
    let z = b.zero();
    let great = circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
    let section = |theta: f64| {
        let n = Vec3::new(-theta.sin(), 0.0, theta.cos());
        let centre = n * (-0.9 * theta.sin());
        circle(
            centre.to_array(),
            n.to_array(),
            (1.0 - (0.9 * theta.sin()).powi(2)).sqrt(),
        )
    };
    for (x, y) in [(&great, &section(0.9 * z)), (&section(0.9 * z), &great)] {
        let got = met(x, y, b);
        assert!(
            matches!(got, Err(ref r) if matches!(r.fault, MeetFault::Escalated(_))),
            "k = 0.9: in band of one circle: {got:?}"
        );
    }
    let got = met(&great, &section(0.2 * z), b).unwrap();
    assert!(got.shared.is_some(), "k = 0.2: one circle: {got:?}");
    let got = met(&great, &section(30.0 * z), b);
    assert!(
        matches!(got, Err(ref r) if matches!(r.fault, MeetFault::Escalated(_))),
        "k = 30: in band between the crossings: {got:?}"
    );
    let m = met(&great, &section(0.2), b).unwrap();
    let h = 0.19f64.sqrt();
    for w in [[0.9, h, 0.0], [0.9, -h, 0.0]] {
        assert!(
            m.points
                .iter()
                .any(|p| p.point.distance(Point3::from_array(w)) < 1e-6),
            "θ = 0.2: {w:?} in {m:?}"
        );
    }
}

/// **A conic read twice is one curve at interval too.** A circle and an
/// ellipse in a plane turned off every axis, each paired with itself
/// and with itself re-seamed a third of a turn on (the circle) or half a
/// turn on (the ellipse, its `u_ref` reversed), every coordinate an
/// interval a few ulps wide. The frames' differences enclose zero, so
/// their self-dots, read as interval products, reach below it; the
/// one-curve margin squares them under a root and must still certify
/// zero. Red where that root reads a straddling enclosure, which makes
/// the margin `Invalid` and the census escalate on a body's coincident
/// rims (editor-core's `boss_union` at `Interval`).
#[test]
fn a_conic_read_twice_is_one_curve_at_interval() {
    use geom_core::Interval;
    let b = band();
    let ulps = |x: f64| {
        Interval::from_bounds(
            x - 4.0 * f64::EPSILON * x.abs(),
            x + 4.0 * f64::EPSILON * x.abs(),
        )
    };
    let iv = |v: Vec3<f64>| Vec3::new(ulps(v.x), ulps(v.y), ulps(v.z));
    let n = Vec3::new(1.0, 2.0, 3.0).normalize();
    let u = n.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
    let v = n.cross(u);
    let conic = |u_ref: Vec3<f64>, (a, c): (f64, f64)| {
        geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(ulps(1.0), ulps(-2.0), ulps(0.5)),
                iv(n),
                iv(u_ref),
            ),
            geom_core::Size::fixture(ulps(a)),
            geom_core::Size::fixture(ulps(c)),
        )
    };
    let third = u * (2.0 * std::f64::consts::FRAC_PI_3).cos()
        + v * (2.0 * std::f64::consts::FRAC_PI_3).sin();
    for (what, e, f) in [
        (
            "a circle and itself",
            conic(u, (0.7, 0.7)),
            conic(u, (0.7, 0.7)),
        ),
        (
            "a circle re-seamed",
            conic(u, (0.7, 0.7)),
            conic(third, (0.7, 0.7)),
        ),
        (
            "an ellipse and itself",
            conic(u, (1.3, 0.4)),
            conic(u, (1.3, 0.4)),
        ),
        (
            "an ellipse re-seamed",
            conic(u, (1.3, 0.4)),
            conic(-u, (1.3, 0.4)),
        ),
    ] {
        for (order, got) in [
            ("e, f", one_curve(&e, &f, b)),
            ("f, e", one_curve(&f, &e, b)),
        ] {
            assert!(
                matches!(got, Ok(true)),
                "{what} ({order}): one curve at interval: {got:?}"
            );
        }
    }
}

/// **A near-circle at radius `10³` past the zero is not one curve.**
/// Semi-axes `1000` and `1000 − 3e-11`, re-framed and moved: the gap
/// read bare is `9.69e-13`, under ε = 1e-12, while the pair's Hausdorff
/// distance (mpmath) is `1.071e-12`. Charged, the reading escalates.
/// (The pose itself escalates earlier, on the planes' offset; this row
/// holds the one-curve reading, which every caller of the pose shares.)
#[test]
fn a_near_circle_at_radius_a_thousand_past_the_zero_is_not_one_curve() {
    let bits = "3fb999999999999c 3fc9999999999998 3fd3333333333332 3fef06032db7307e bfcef0485ef0c38b 3fa4f97e65b8a6ac 3fc3612ad532465a 3fdd5e6d2519bc63 bfec0416b5d5c693 408f3fffffffffff 408f3fffffffe0c0 3fb999999999c92d 3fc999999999f9d1 3fd3333333333585 3fef06032db73081 bfcef0485ef0c38c 3fa4f97e65b8a6b5 3fc3612ad5324668 3fdd5e6d2519bc73 bfec0416b5d5c68f 408f3ffffffffffd 408f3fffffffe0c0";
    let x: Vec<f64> = bits
        .split_whitespace()
        .map(|h| f64::from_bits(u64::from_str_radix(h, 16).unwrap()))
        .collect();
    let conic = |x: &[f64]| {
        geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(x[0], x[1], x[2]),
                Vec3::new(x[3], x[4], x[5]),
                Vec3::new(x[6], x[7], x[8]),
            ),
            geom_core::Size::fixture(x[9]),
            geom_core::Size::fixture(x[10]),
        )
    };
    let (e, f) = (conic(&x[..11]), conic(&x[11..]));
    let b = Band::linear_at(Tol::witness(), 1e-12).unwrap();
    for (order, got) in [
        ("e, f", one_curve(&e, &f, b)),
        ("f, e", one_curve(&f, &e, b)),
    ] {
        assert!(
            !matches!(got, Ok(true)),
            "{order}: a pair 1.071e-12 apart is not one curve at 1e-12: {got:?}"
        );
    }
}

/// **Two arcs of one stored circle are one curve over any box on its
/// radius**: a circle and the same circle seamed a half turn on, its
/// radius boxed to a thousand times the band's zero either side of 1. A
/// circle whose radius is another unknown over the same box is not read
/// one with it: that pair escalates. Each records one reading, its
/// verdict or its escalation. *Red where* the charged gap alone is read:
/// both pairs then escalate alike.
#[test]
fn two_arcs_of_one_circle_are_one_curve_over_a_box_on_its_radius() {
    use geom_core::sym::{ParamSymbol, with_session};
    use geom_core::{Interval, Real, Sym, SymBudget};
    type S = Sym<Interval>;
    let b = band();
    let half = 1e3 * b.zero();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session(budget, || {
        let l = S::from_f64;
        let boxed = |id: u64| {
            Sym::param(
                ParamSymbol::new(id),
                Interval::from_bounds(1.0 - half, 1.0 + half),
            )
        };
        let seamed = |seam: f64, r: S| {
            geom::Circle::new(
                geom::Frame::new(
                    Point3::new(l(0.0), l(0.0), l(0.0)),
                    Vec3::new(l(0.0), l(0.0), l(1.0)),
                    Vec3::new(l(seam), l(0.0), l(0.0)),
                ),
                Size::fixture(r),
            )
        };
        let (r, other) = (boxed(7), boxed(8));
        let read = |e: &dyn Conic<S>, f: &dyn Conic<S>| {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = one_curve(e, f, b);
            let left = bracket.finish();
            (got, left.verdicts.len(), left.escalations.len())
        };
        let (e, f, g) = (seamed(1.0, r), seamed(-1.0, r), seamed(-1.0, other));
        for (x, y) in [(&e, &f), (&f, &e)] {
            assert_eq!(read(x, y), (Ok(true), 1, 0), "two arcs of one circle");
        }
        for (x, y) in [(&e, &g), (&g, &e)] {
            let (got, verdicts, escalations) = read(x, y);
            assert!(
                matches!(got, Err(MeetFault::Escalated(_))),
                "two circles whose radii are two unknowns: {got:?}"
            );
            assert_eq!((verdicts, escalations), (0, 1), "one escalation, once");
        }
    });
}

/// **Two circles of one radius are one curve over a box and at a point of it,
/// where only the ring's attempt proves the radii one.** The radius is spelled
/// `c⁶·k·x²` and `c³·(c³·k·x·x)`, half a million metres at ε 1e-9. Over `x` in
/// `1 ± 1e-3` the gap's number is open. At `x = 1` it is a zero of the band,
/// and its rounding charge alone reaches past that zero, so the charged gap is
/// not read one curve. The proof answers over both. *Red where* the proof is
/// not sought: the point is then left open and the box is not.
#[test]
fn two_spellings_of_one_radius_are_one_curve_over_a_box_and_at_a_point_of_it() {
    use geom_core::sym::{ParamSymbol, with_session_retry};
    use geom_core::{Interval, Real, Sym, SymBudget, SymRetry, SymRules};
    type S = Sym<Interval>;
    let b = band();
    let read = |half: f64, bits| {
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let ladder = SymRetry {
            bits,
            ..SymRetry::none()
        };
        with_session_retry(budget, SymRules::shipped(), ladder, || {
            let l = S::from_f64;
            let (lo, hi) = (1.0 - half, 1.0 + half);
            let symbol = ParamSymbol::new(test_utils::symbol_id("one_radius_twice"));
            let x = S::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
            let c = || l(1.0 / 3.0);
            let three = || c() * c() * c();
            let k = l(729.0 * 5e14 * b.zero());
            let circle = |radius: S| {
                geom::Circle::new(
                    geom::Frame::new(
                        Point3::new(l(0.0), l(0.0), l(0.0)),
                        Vec3::new(l(0.0), l(0.0), l(1.0)),
                        Vec3::new(l(1.0), l(0.0), l(0.0)),
                    ),
                    Size::fixture(radius),
                )
            };
            let e = circle(three() * three() * k * (x * x));
            let f = circle(three() * (three() * k * x * x));
            [one_curve(&e, &f, b), one_curve(&f, &e, b)]
        })
        .0
    };
    for half in [0.0, 1e-3] {
        let alone = read(half, None);
        assert!(
            alone
                .iter()
                .all(|got| matches!(got, Err(MeetFault::Escalated(_)))),
            "±{half}, with no ring: {alone:?}"
        );
        assert_eq!(read(half, Some(1024)), [Ok(true), Ok(true)], "±{half}");
    }
}

/// **Two circles of one centre and radius, their planes tilted, are not
/// one curve**: the unit circle about `ẑ` and the same circle about an
/// axis turned `100·z` rad (`z` the band's zero), which stand `100·z` m
/// apart at their widest, past the band's escalation edge at every `ε`.
/// The one-curve gap counts the tilt through the chord between the
/// normals; red where the circles' gap reads only their radii (the
/// review's mutant MT), which reads them one.
#[test]
fn two_circles_tilted_out_of_one_plane_are_not_one_curve() {
    let tilt: f64 = 100.0 * band().zero();
    let a = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0);
    let b = circle([0.0, 0.0, 0.0], [0.0, -tilt.sin(), tilt.cos()], 1.0);
    let (Some(ka), Some(kb)) = (a.conic(), b.conic()) else {
        panic!("two circles");
    };
    for (e, f) in [(ka, kb), (kb, ka)] {
        assert_eq!(one_curve(e, f, band()), Ok(false), "a tilt of {tilt:e} rad");
    }
}

/// `meet` in both orders.
fn either_way(
    a: &Span<'_, f64>,
    b: &Span<'_, f64>,
) -> [Result<Meetings<f64>, MeetRefusal<f64>>; 2] {
    [meet(a, b, band()), meet(b, a, band())]
}

/// **An overlap past the escalation is a run or a refusal, never points
/// alone**: one eleven to nineteen times the zero long, of a line and of a
/// circle, a short span inside a long one and two long ones over an end. On
/// the circle, also in a long span past half a turn, both of whose ends are
/// named past one end of the short span, so no witness lands on the other.
/// Red where the ends the reader found are dropped once the pair is read as
/// one curve, and where two ends on one curve are not asked what lies
/// between them.
#[test]
fn an_overlap_past_the_escalation_is_a_run() {
    let line = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
    let round = circle([0.0; 3], [0.0, 0.0, 1.0], 0.5);
    let mut wrong = Vec::new();
    for (what, c, r, long) in [
        ("line", &line, 1.0, 1.0),
        ("arc", &round, 0.5, 1.0),
        ("arc past half a turn", &round, 0.5, 5.0),
    ] {
        for l in [11.0, 13.0, 15.0, 19.0, 25.0] {
            let l = l * band().zero();
            let a = Span::new(c, (0.0, long));
            let inside = Span::new(c, (0.4137, 0.4137 + l / r));
            let over = Span::new(c, (long - l / r, long + 0.83));
            for (pose, b) in [("inside", &inside), ("over the end", &over)] {
                for met in either_way(&a, b) {
                    if !met.as_ref().is_ok_and(Meetings::shares_a_run) {
                        wrong.push(format!("{what}, {pose}, {l:e}: {met:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Nor where a witness stands just inside the overlap**: the short span
/// starts within the zero of the long one's middle, a witness that reads as
/// that end, up to the zero nearer the far one. Red where the witnesses are
/// listed before the ends: the witness's ring then holds the far end of an
/// overlap up to eleven times the zero long.
#[test]
fn a_witness_just_inside_an_overlap_hides_neither_end() {
    let line = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
    let round = circle([0.0; 3], [0.0, 0.0, 1.0], 0.5);
    let z = band().zero();
    for (what, c, r) in [("line", &line, 1.0), ("circle", &round, 0.5)] {
        let long = Span::new(c, (-1.0, 1.0));
        for (off, l) in [(0.9, 10.8), (0.5, 10.2), (0.9, 10.1)] {
            let short = Span::new(c, (-off * z / r, (l - off) * z / r));
            for met in either_way(&long, &short) {
                assert!(
                    met.as_ref().map_or(true, Meetings::shares_a_run),
                    "{what}, {l} long, {off} before the middle: {met:?}"
                );
            }
        }
    }
}

/// **Two touches either side of a gap are asked about along both spans**: an
/// arc comes round to fourteen times the zero from its start, and a sliver
/// lies over the gap, on both ends. Along the arc the two are most of a
/// turn apart; along the sliver, the gap's middle is on neither side
/// decided, and the pair refuses in either order. Red where the stretch rule
/// is asked along one span alone.
#[test]
fn two_touches_over_a_narrow_gap_refuse_in_either_order() {
    let r = 0.5;
    let c = circle([0.0; 3], [0.0, 0.0, 1.0], r);
    let turn = core::f64::consts::TAU;
    let z = band().zero() / r;
    let arc = Span::new(&c, (0.0, turn - 14.0 * z));
    let sliver = Span::new(&c, (turn - 14.5 * z, turn + 0.5 * z));
    for met in either_way(&arc, &sliver) {
        assert!(
            matches!(&met, Err(why) if matches!(why.fault, MeetFault::Escalated(_))),
            "{met:?}"
        );
    }
}

/// **A stretch is read across the seam of a span with no ends**: a circle
/// with no ends and its tangent, two meetings ten microns apart either side
/// of the seam, with the tangent in the zero between them, are one stretch;
/// a chord's two crossings there are two. Red where the last meeting is not
/// next to the first.
#[test]
fn a_stretch_is_read_across_the_seam() {
    let r = 0.5;
    let c = circle([0.0; 3], [0.0, 0.0, 1.0], r);
    let endless = Span::new(&c, (0.0, core::f64::consts::TAU)).endless();
    let read = |half: f64, x: f64| {
        let up = geom_core::UnitVec3::along(Vec3::new(0.0, 1.0, 0.0));
        let l = Curve3::line(Point3::new(x, 0.0, 0.0), up);
        let b = Span::new(&l, (-0.4, 0.4));
        let on = |t| super::Hit::On {
            t,
            margin: geom_core::MarginDiag::value(0.0),
            members: crate::curve_pair::Members::Enclosed,
        };
        let at = |angle: f64| super::Meeting {
            point: c.eval(angle),
            on_a: on(angle.rem_euclid(core::f64::consts::TAU)),
            on_b: on(r * angle.sin()),
            kind: super::MeetingKind::Undecided,
        };
        let points = [at(half), at(-half)];
        let on = super::stands_on((&endless, &b), &points);
        super::stretches((&endless, &on), &b, (&points, &[0, 1]), band())
    };
    assert!(
        matches!(read(1e-5, r), Err(MeetFault::Escalated(_))),
        "one stretch over the seam"
    );
    assert_eq!(read(0.1, r * 0.1_f64.cos()), Ok(()), "two crossings");
}

/// **An overlap over a closed span's seam is a run or a refusal past the
/// escalation**: a circle's and an ellipse's whole turn, closed and up to 0.9
/// of the zero short of it, and a short span laid over the seam. The seam is
/// an end of the turn and ends nothing on the curve: it stands inside the
/// overlap, and its ring takes in both ends of the short span. Red where two
/// ends in one meeting's ring are not asked whether they are one point; in
/// the last pose neither is on the list, each being left undecided.
#[test]
fn an_overlap_over_a_seam_is_a_run_or_a_refusal() {
    let turn = core::f64::consts::TAU;
    let round = circle([0.0; 3], [0.0, 0.0, 1.0], 0.5);
    let oval = ellipse([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 0.5, 0.3);
    let z = band().zero();
    for (what, c, speed) in [("circle", &round, 0.5), ("ellipse", &oval, 0.3)] {
        for (short, before, after) in [
            (0.0, 0.9, 9.9),
            (0.0, 9.9, 0.9),
            (0.0, 5.0, 9.9),
            (0.4, 0.5, 9.8),
            (0.9, 9.1, 1.05),
        ] {
            let whole = Span::new(c, (0.0, turn - short * z / speed));
            let over = Span::new(c, (-before * z / speed, after * z / speed));
            for met in either_way(&whole, &over) {
                assert!(
                    met.as_ref().map_or(true, Meetings::shares_a_run),
                    "{what}, {short} short, from {before} before to {after} after: {met:?}"
                );
            }
        }
    }
}

/// **A joined end is its vertex, and an overlap is as long as the vertices
/// are apart**: a span 10.5 times the zero long, its start joined to a vertex
/// 0.9 inside it, lies in a longer one. Between the vertices it is no longer
/// than the escalation, so it is one meeting, in either order.
#[test]
fn an_overlap_is_read_between_its_vertices() {
    let l = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
    let z = band().zero();
    let vertex = Point3::new(0.9 * z, 0.0, 0.0);
    let nested = Span::new(&l, (0.0, 10.5 * z)).joined(super::SpanEnd::Start, vertex, band());
    for met in either_way(&Span::new(&l, (-1.0, 1.3)), &nested) {
        let met = met.unwrap();
        assert_eq!(
            (met.points.len(), met.shares_a_run()),
            (1, false),
            "{met:?}"
        );
    }
}

/// **An end in the gap of the other span's refuses the pair, though another
/// end meets**: a sliver of a line, seven times the zero long, that starts
/// five times the zero inside a long span. Red where the ends' undecided
/// reading is dropped once the pair is read as one curve, which answers with
/// the sliver's far end alone.
#[test]
fn an_end_in_the_gap_is_not_passed_over_for_another() {
    let l = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
    let z = band().zero();
    let sliver = Span::new(&l, (5.0 * z, 12.0 * z));
    for met in either_way(&Span::new(&l, (0.0, 1.0)), &sliver) {
        assert!(
            matches!(&met, Err(why) if matches!(why.fault, MeetFault::Escalated(_))),
            "{met:?}"
        );
    }
}

/// **A run is one whatever an end of it is left at**: a line's span `[0, 1]`
/// and one from a little inside or before its start, 1.1 to 9.9 times the
/// zero, to past its stop. Their run is a metre long, and which of the two
/// starts bounds it is left undecided, on the record and on the answer
/// ([`Meetings::undecided`]). Red where an end's undecided reading refuses a
/// pair whose run is found.
#[test]
fn a_run_is_read_beside_an_end_in_the_gap() {
    let l = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
    let z = band().zero();
    for off in [1.1, 2.1, 5.0, 9.9].into_iter().flat_map(|k| [k, -k]) {
        let bracket = geom_core::k_stats::Bracket::open();
        for met in either_way(&Span::new(&l, (0.0, 1.0)), &Span::new(&l, (off * z, 2.0))) {
            let met = met.unwrap_or_else(|r| panic!("{off}: {r:?}"));
            assert!(met.shares_a_run(), "{off}: {met:?}");
            assert!(met.undecided.is_some(), "{off}: {met:?}");
        }
        let left = bracket.finish().escalations;
        assert!(!left.is_empty(), "{off}: the end is on the record");
    }
}

/// **A run says that an end beside it is left undecided**
/// ([`Meetings::undecided`]): a unit circle's arcs `(0, 4)` and `(3, 2π)`
/// share the run `(3, 4)` and touch at the circle's start, a meeting of two
/// ends. With the second's stop five zeros short of there or past it,
/// whether they touch is undecided, and the answer says so. Red where the
/// end is dropped once the run is found.
#[test]
fn a_run_says_that_an_end_beside_it_is_open() {
    let c = circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
    let z = band().zero();
    let touch = |m: &super::Meeting<f64>| {
        matches!((m.on_a, m.on_b), (super::Hit::End(_), super::Hit::End(_)))
    };
    for (off, open) in [(0.0, false), (5.0, true), (-5.0, true)] {
        let far = core::f64::consts::TAU + off * z;
        for met in either_way(&Span::new(&c, (0.0, 4.0)), &Span::new(&c, (3.0, far))) {
            let met = met.unwrap_or_else(|r| panic!("{off}: {r:?}"));
            assert!(met.shares_a_run(), "{off}: {met:?}");
            assert_eq!(
                (met.undecided.is_some(), met.points.iter().any(touch)),
                (open, !open),
                "{off}: {met:?}"
            );
        }
    }
}

/// **A shared vertex joins two ends that lie either side of it**, up to
/// twice the zero apart, whichever way they pass: one touch, in either
/// order. Red where a held witness is read against the carrier's own end.
#[test]
fn a_joined_vertex_reads_one_touch() {
    use super::SpanEnd::{Start, Stop};
    let l = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
    let v = Point3::new(1.0, 0.0, 0.0);
    let z = band().zero();
    for (p, q) in [(-0.75, 0.75), (0.75, -0.75), (-0.95, 0.95), (0.95, -0.95)] {
        let a = Span::new(&l, (0.0, 1.0 + p * z)).joined(Stop, v, band());
        let b = Span::new(&l, (1.0 + q * z, 2.0)).joined(Start, v, band());
        for met in either_way(&a, &b) {
            let met = met.unwrap_or_else(|r| panic!("{p}, {q}: {r:?}"));
            assert_eq!(
                (met.points.len(), met.shares_a_run()),
                (1, false),
                "{p}, {q}"
            );
        }
    }
}

/// A distance in metres from an end of the other span, past the band's gap
/// of it: on it, inside it up to twice the escalation or past that, or
/// outside it, near it or far.
fn off_an_end(rng: &mut Rng) -> f64 {
    let e = band().escalate();
    match rng.below(5) {
        0 => rng.range(-0.8, 0.8) * band().zero(),
        4 => e * rng.range(1.05, 2.2),
        1 => e * rng.range(2.2, 30.0),
        2 => -e * rng.range(1.05, 3.0),
        _ => 0.1 * rng.range(-1.0, 1.0).powi(3),
    }
}

/// **Two spans of one curve are read as they overlap**: a line's or a
/// circle's, each on a carrier of its own naming, the second's ends set
/// about the first's ([`off_an_end`]), so that no two ends stand in the
/// band's gap of each other. By the overlap's true length: past the
/// escalation it is a run, and no longer than the zero it is no run. None is
/// refused. Red where a run is shown by a point halfway, which refuses an
/// overlap of up to about twice the escalation, and where a short overlap is
/// answered by its ends alone.
#[test]
fn two_spans_of_one_curve_are_read_as_they_overlap() {
    let mut rng = fuzz::start("two_spans_of_one_curve_are_read_as_they_overlap");
    let (z, e) = (band().zero(), band().escalate());
    let settled = |d: f64| d.abs() < 0.9 * z || d.abs() > 1.02 * e;
    let (mut runs, mut none) = (0, 0);
    for draw in 0..fuzz::scaled(600) {
        let r = rng.log_uniform(0.3, 10.0);
        let turned = rng.range(-1.0, 1.0);
        let round = draw % 2 == 1;
        // The first span is `[0, long]` metres along its curve.
        let long = rng.range(1.0, 2.5) * r;
        let (lo, hi) = match rng.below(5) {
            // An end within twice the zero of the first span's middle.
            4 => {
                let lo = 0.5 * long + z * rng.range(-2.0, 2.0);
                (lo, lo + e * rng.range(1.02, 2.5))
            }
            3 => {
                let lo = rng.range(0.1, 0.9) * long;
                (lo, lo + e * rng.range(1.05, 6.0))
            }
            0 => (off_an_end(&mut rng), long - off_an_end(&mut rng)),
            1 => (long - off_an_end(&mut rng), long + r),
            _ => (-r, off_an_end(&mut rng)),
        };
        // Each of the second's ends, into the first and into the second.
        let inside = [lo, long - lo, hi, long - hi];
        if !inside.into_iter().all(settled) {
            continue;
        }
        let (a, b, spans) = if round {
            let x = Vec3::new(turned.cos(), turned.sin(), 0.0);
            let whole = |x| Curve3::circle(Point3::origin(), Vec3::unit_z(), Size::fixture(r), x);
            let b = (lo / r - turned, hi / r - turned);
            (whole(Vec3::unit_x()), whole(x), [(0.0, long / r), b])
        } else {
            let along = |x| Curve3::line(Point3::new(x, 0.0, 0.0), geom_core::UnitVec3::exact_x());
            let b = (lo - turned, hi - turned);
            (along(0.0), along(turned), [(0.0, long), b])
        };
        let (a, b) = (Span::new(&a, spans[0]), Span::new(&b, spans[1]));
        let overlap = hi.min(long) - lo.max(0.0);
        for (p, q) in [(&a, &b), (&b, &a)] {
            let label = format!(
                "draw {draw}: {lo:e} to {hi:e} on {long:e}; {}",
                fuzz::replay()
            );
            let met = meet(p, q, band()).unwrap_or_else(|r| panic!("{label}: {r:?}"));
            let run = met.shares_a_run();
            if overlap > e {
                assert!(run, "{label}: a run of {overlap:e}: {met:?}");
                runs += 1;
            } else {
                assert!(!run, "{label}: an overlap of {overlap:e}: {met:?}");
                none += 1;
            }
        }
    }
    assert!(runs > 0 && none > 0, "{runs} runs and {none} without");
}

/// **Two arcs of one circle meet on one record in every lane**, where an end
/// of the one lies opposite the middle of the other: a half turn, and an arc
/// ending at its middle's antipode or starting there, clear of it, touching
/// its end or overlapping it. Red where that end's foot is held to the half
/// turn: the lanes then read their witnesses at different ends of it.
#[test]
fn an_arc_ending_opposite_anothers_middle_meets_it_alike_in_every_lane() {
    use core::f64::consts::PI;
    use geom_core::{Interval, k_stats::Bracket};
    fn read<T: geom::StoresFoot>(
        [t0, from, to]: [f64; 3],
        swap: bool,
    ) -> (Option<(bool, usize)>, Vec<String>) {
        let k = T::from_f64;
        let v = |x, y, z| Vec3::new(k(x), k(y), k(z));
        let c = Curve3::circle(
            Point3::new(k(0.0), k(0.25), k(0.0)),
            v(0.0, 0.0, 1.0),
            Size::fixture(k(0.875)),
            v(1.0, 0.0, 0.0),
        );
        let (a, b) = (
            Span::new(&c, (k(t0), k(t0 + PI))),
            Span::new(&c, (k(from), k(to))),
        );
        let bracket = Bracket::open();
        let got = if swap {
            meet(&b, &a, band())
        } else {
            meet(&a, &b, band())
        };
        let rec = bracket.finish();
        let said = rec
            .verdicts
            .iter()
            .map(|v| format!("{}:{:?}", v.predicate, v.sign));
        let left = rec
            .escalations
            .iter()
            .map(|e| format!("ESC {}", e.predicate()));
        let got = got.ok().map(|m| (m.shares_a_run(), m.points.len()));
        (got, said.chain(left).collect())
    }
    for i in 0..8 {
        let t0 = -1.0 + 0.39 * f64::from(i);
        let far = t0 + 1.5 * PI;
        for (from, to, want) in [
            (far, far + 0.4, (false, 0)),
            (far - 0.4, far, (false, 0)),
            (far, far + 0.5 * PI, (false, 1)),
            (far, far + 2.0, (true, 0)),
        ] {
            for swap in [false, true] {
                let at = [t0, from, to];
                let point = read::<f64>(at, swap);
                let (runs, met) = point.0.expect("the arcs are read");
                assert_eq!(runs, want.0, "{at:?}, swapped {swap}");
                assert!(runs || met == want.1, "{at:?}, swapped {swap}: {met}");
                assert_eq!(point, read::<Interval>(at, swap), "{at:?}, swapped {swap}");
            }
        }
    }
}

/// **An end that a box leaves in or out of the other span refuses, and is
/// not read as no run**: a line's span `[0, 1]`, and one from `−1` to an end
/// over a thousand zeros each way of `0`. Some members share a run and some
/// share nothing, so the overlap's length is undecided, and so is the end's
/// own reading.
#[test]
fn an_overlap_a_box_leaves_open_refuses_and_is_not_read_as_none() {
    use geom_core::Interval;
    let line = |x| Curve3::line(Point3::new(x, 0.0, 0.0), geom_core::UnitVec3::exact_x());
    let c = line(0.0);
    let w = 1e3 * band().zero();
    let member = |stop: f64| {
        let met = meet(
            &Span::new(&c, (0.0, 1.0)),
            &Span::new(&c, (-1.0, stop)),
            band(),
        );
        let met = met.expect("a member is read");
        (met.shares_a_run(), met.points.len())
    };
    assert!(member(w).0, "a run of a thousand zeros");
    assert_eq!(member(-w), (false, 0), "a gap of a thousand zeros");
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let k = |x: f64| Interval::from_bounds(x, x);
    let (a, b) = (
        Span::new(&ci, (k(0.0), k(1.0))),
        Span::new(&ci, (k(-1.0), Interval::from_bounds(-w, w))),
    );
    for (p, q) in [(&a, &b), (&b, &a)] {
        let met = meet(p, q, band());
        assert!(met.is_err(), "the box holds both: {met:?}");
    }
}

/// **Two spans of one curve meet where their ends do, and nowhere past
/// them** ([`Span::witness_params`]), by the pose and by the walk:
/// on a line, a circle, an ellipse `60` to `1` read on its flank, and a
/// parabola's spline. Twelve bands apart they do not meet, though the
/// middle of the gap stands six from each; with one end shared and the
/// others twelve bands apart (a closed carrier's two arcs, or a second span
/// twelve bands long) they meet at that end alone. Ends in the band's gap
/// of each other still refuse, and ends within the zero band still meet.
///
/// Red where the gap's middle is read as a witness, a foot past the span
/// giving one.
#[test]
fn two_spans_of_one_curve_meet_only_where_their_ends_do() {
    let b = band();
    let z = b.zero();
    let line = super::meet_rows::line([0.3, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let round = circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
    let steep = ellipse([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 60.0, 1.0);
    let spline = |poles: [(f64, f64); 3]| {
        let knots = geom_core::spline::KnotVector::bezier(2, (0.0, 1.0)).unwrap();
        let poles = poles.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, poles, vec![1.0; 3]).unwrap(),
        ))
    };
    let bowl = spline([(-1.0, 1.0), (0.0, -1.0), (1.0, 1.0)]);
    for (name, c, (t0, at, t1)) in [
        ("line", &line, (-0.5, 0.2, 0.9)),
        ("circle", &round, (0.4, 1.3, 2.9)),
        ("ellipse", &steep, (-2.0, -0.785, 0.5)),
        ("spline", &bowl, (0.0, 0.4, 1.0)),
    ] {
        let speed = c.deriv(at).norm();
        // Two spans `bands` zero bands apart along the curve at `at`.
        let parted = |bands: f64| at + bands * z / speed;
        let read = |x: (f64, f64), y: (f64, f64)| {
            let (x, y) = (Span::new(c, x), Span::new(c, y));
            let got = [
                meet(&x, &y, b),
                meet(&y, &x, b),
                super::walk::meet(&x, &y, b),
                super::walk::meet(&y, &x, b),
            ];
            got.map(|got| got.map(|met| met.points.len()).map_err(|r| r.fault))
        };
        let all = |x, y, want: usize, what: &str| {
            for got in read(x, y) {
                assert!(matches!(got, Ok(n) if n == want), "{name}, {what}: {got:?}");
            }
        };
        all((t0, at), (parted(12.0), t1), 0, "twelve bands apart");
        all((t0, at), (parted(0.5), t1), 1, "ends within the zero band");
        all((t0, at), (at, parted(12.0)), 1, "a second span twelve long");
        for got in read((t0, at), (parted(6.0), t1)) {
            assert!(
                matches!(got, Err(MeetFault::Escalated(_))),
                "{name}, ends in the band's gap: {got:?}"
            );
        }
        if c.period().is_some() {
            let turn = core::f64::consts::TAU;
            let (x, y) = ((t0, at), (parted(12.0), t0 + turn));
            all(x, y, 1, "one end shared about a turn");
        }
    }
}
