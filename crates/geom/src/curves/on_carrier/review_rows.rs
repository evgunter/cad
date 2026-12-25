//! Review probes: a box's foot against its members', on curves with three
//! branches, needle ellipses, closed and rational splines, and wide seeds.

use super::{Foot, FootParam, OnCarrier};
use crate::Curve3;
use geom_core::{Band, Interval, Point3, Real, SpanLocate as _, Vec3};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn moved<T: geom_core::Decide>(c: &Curve3<T>, by: Vec3<T>) -> Curve3<T> {
    match c {
        Curve3::Nurbs(n) => Curve3::Nurbs(std::sync::Arc::new(n.map_points(|p| p + by))),
        c => c.translated(by).unwrap(),
    }
}

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn scale(&mut self, lo: f64, hi: f64) -> f64 {
        self.within(lo.ln(), hi.ln()).exp()
    }
}

fn nurbs(points: Vec<Point3<f64>>, weights: Vec<f64>) -> Curve3<f64> {
    let n = points.len();
    let mut knots = vec![0.0; 4];
    knots.extend((1..n - 3).map(|k| k as f64 / (n - 3) as f64));
    knots.extend([1.0; 4]);
    Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
            points,
            weights,
        )
        .unwrap(),
    ))
}

/// Three branches over `x` in about (0, 1), at the heights `y`.
fn zigzag(y: [f64; 3]) -> Curve3<f64> {
    let xs = [
        0.0, 0.33, 0.66, 1.2, 1.2, 0.66, 0.33, -0.2, -0.2, 0.33, 0.66, 1.0,
    ];
    let points = xs
        .iter()
        .enumerate()
        .map(|(i, x)| Point3::new(*x, y[i / 4], 0.0))
        .collect();
    nurbs(points, vec![1.0; 12])
}

fn on(foot: &Foot<'_, f64>) -> Option<FootParam<f64>> {
    match foot.on_carrier(band()) {
        Ok(OnCarrier::On { t, .. }) => Some(t),
        _ => None,
    }
}

/// The length of the carrier between two parameters, by the shorter way
/// where it closes.
fn along(c: &Curve3<f64>, closed: Option<f64>, a: f64, b: f64) -> f64 {
    let one = crate::carrier_speed::length_hi(c, a.min(b), a.max(b));
    closed.map_or(one, |turn| {
        let apart = (a - b).abs();
        one.min(crate::carrier_speed::speed_sup(c).get() * (turn - apart).abs())
    })
}

/// **Three feet**: the first two tie and the third is decided nearer than
/// the first alone. A member keeps the second.
#[test]
fn review_a_third_foot_decided_nearer_than_a_tie_keeps_the_ties_reach() {
    // The seed's branch at 0, the lower end's at 6e-10, the upper's at 3e-10.
    let c = zigzag([6e-10, 0.0, 3e-10]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let at = Interval::from_f64;
    let x = 0.5;
    let mut seen = Vec::new();
    // The feet over three pieces, folded by `least` as a tube's are.
    let pieces = [(0.35, 0.65, 0.5), (0.02, 0.30, 0.15), (0.70, 0.98, 0.85)];
    for y in [2.3e-10, 3e-10, 4e-10, 4.9e-10] {
        let q = Point3::new(x, y, 0.0);
        let foot = pieces
            .map(|(a, b, s)| c.foot_within(q, (a, b), s, band()))
            .into_iter()
            .reduce(Foot::least)
            .unwrap();
        seen.push((y, on(&foot)));
    }
    let q = Point3::new(at(x), Interval::from_bounds(2.2e-10, 5e-10), at(0.0));
    let foot = pieces
        .map(|(a, b, s)| ci.foot_within(q, (at(a), at(b)), at(s), band()))
        .into_iter()
        .reduce(Foot::least)
        .unwrap();
    let boxed = foot.on_carrier(band());
    println!("members {seen:?}\nbox {boxed:?}");
    let Ok(OnCarrier::On {
        t: FootParam::Own(t),
        ..
    }) = boxed
    else {
        return;
    };
    for (y, member) in seen {
        let Some(FootParam::Own(m)) = member else {
            continue;
        };
        let way = along(&c, None, t.middle().unwrap(), m);
        assert!(
            way < 2e-9,
            "the box is on at {t:?} and its member at {y:e} at {m}, {way} m along"
        );
    }
}

#[derive(Default, Debug)]
struct Tally {
    boxes: usize,
    own: usize,
    own_box_member_elsewhere: usize,
    own_box_member_not_own: usize,
    restarted: usize,
    restarted_member_restarted_elsewhere: usize,
    open: usize,
    off: usize,
    off_member_on: usize,
}

fn hunt(family: &str, wide_seed: bool, boxes: usize, seed: u64) -> (Tally, Vec<String>) {
    let mut r = Rng(seed);
    let mut tally = Tally::default();
    let mut shown = Vec::new();
    for _ in 0..boxes {
        let h = r.scale(5e-11, 2e-9);
        let (c, closed) = match family {
            "zigzag" => (
                zigzag([r.within(0.0, h), r.within(0.0, h), r.within(0.0, h)]),
                None,
            ),
            "needle" => (
                Curve3::Ellipse(crate::Ellipse::new(
                    crate::Frame::new(Point3::new(0.5, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
                    geom_core::Size::fixture(0.6),
                    geom_core::Size::fixture(h),
                )),
                Some(core::f64::consts::TAU),
            ),
            "rational" => (
                nurbs(
                    vec![
                        Point3::new(0.0, 0.0, 0.0),
                        Point3::new(1.4, 0.0, 0.0),
                        Point3::new(1.4, h, 0.0),
                        Point3::new(0.0, h, 0.0),
                    ],
                    (0..4).map(|_| r.scale(0.3, 3.0)).collect(),
                ),
                None,
            ),
            // A flat closed loop, clamped, its ends one point.
            _ => {
                let ends = Point3::new(0.5, 0.0, 0.0);
                let (l, u) = (r.within(0.0, h), h);
                (
                    nurbs(
                        vec![
                            ends,
                            Point3::new(0.8, 0.0, 0.0),
                            Point3::new(1.2, l, 0.0),
                            Point3::new(1.2, u, 0.0),
                            Point3::new(0.5, u, 0.0),
                            Point3::new(-0.2, u, 0.0),
                            Point3::new(-0.2, l, 0.0),
                            Point3::new(0.2, 0.0, 0.0),
                            ends,
                        ],
                        vec![1.0; 9],
                    ),
                    Some(1.0),
                )
            }
        };
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let turn = if family == "needle" {
            core::f64::consts::TAU
        } else {
            1.0
        };
        let (lo, hi) = if r.unit() < 0.3 {
            (0.0, turn)
        } else {
            (r.within(0.0, 0.3) * turn, r.within(0.7, 1.0) * turn)
        };
        let half = r.within(0.02, 0.3) * turn;
        let near = r.within(0.0, turn);
        let on_curve = c.eval(r.within(lo, hi));
        let mid = [on_curve.x, r.within(-0.3 * h, 1.3 * h)];
        let by = [r.scale(1e-13, 1e-9), r.scale(1e-13, 1.5e-9)];
        let at = Interval::from_f64;
        let across = |m: f64, w: f64| Interval::from_bounds(m - w, m + w);
        let q = Point3::new(across(mid[0], by[0]), across(mid[1], by[1]), at(0.0));
        let near_box = if wide_seed {
            across(near, half)
        } else {
            at(near)
        };
        let foot = ci.foot_within(q, (at(lo), at(hi)), near_box, band());
        let read = foot.on_carrier(band());
        tally.boxes += 1;
        let members = |r: &mut Rng, k: usize| {
            let mut part = |i: usize| {
                if k < 4 {
                    [-0.99, 0.99][(k >> i) & 1]
                } else {
                    r.within(-1.0, 1.0)
                }
            };
            let q = Point3::new(mid[0] + by[0] * part(0), mid[1] + by[1] * part(1), 0.0);
            let s = if wide_seed {
                near + half * part(1)
            } else {
                near
            };
            (
                c.foot_within(q, (lo, hi), s, band()).on_carrier(band()),
                q,
                s,
            )
        };
        match read {
            Ok(OnCarrier::On {
                t: FootParam::Own(t),
                ..
            }) => {
                tally.own += 1;
                let t = t.middle().unwrap();
                let (mut elsewhere, mut not_own) = (false, false);
                for k in 0..12 {
                    let (m, q, s) = members(&mut r, k);
                    match m {
                        Ok(OnCarrier::On {
                            t: FootParam::Own(m),
                            ..
                        }) => {
                            let way = along(&c, closed, t, m);
                            if way > 2.5e-9 && !elsewhere {
                                elsewhere = true;
                                if shown.len() < 3 {
                                    shown.push(format!(
                                        "{family} h {h:e} hold ({lo},{hi}) near {near} mid {mid:?} by {by:?}: box {t} member {q:?} seed {s} at {m}, {way} m; box's held {:?}",
                                        foot.held
                                    ));
                                }
                            }
                        }
                        other => {
                            if !not_own && shown.len() < 6 {
                                shown.push(format!("NOT-OWN {family} h {h:e} hold ({lo},{hi}) near {near} mid {mid:?} by {by:?}: box {t} member {q:?} {other:?}"));
                            }
                            not_own = true;
                        }
                    }
                }
                tally.own_box_member_elsewhere += usize::from(elsewhere);
                tally.own_box_member_not_own += usize::from(not_own);
            }
            Ok(OnCarrier::On {
                t: FootParam::Restarted(t),
                ..
            }) => {
                tally.restarted += 1;
                let t = t.middle().unwrap();
                let far = (0..12).any(|k| {
                    matches!(members(&mut r, k).0, Ok(OnCarrier::On { t: FootParam::Restarted(m), .. })
                        if along(&c, closed, t, m) > 3.5e-9)
                });
                tally.restarted_member_restarted_elsewhere += usize::from(far);
            }
            Ok(OnCarrier::Off) => {
                tally.off += 1;
                let on = (0..12).any(|k| matches!(members(&mut r, k).0, Ok(OnCarrier::On { .. })));
                tally.off_member_on += usize::from(on);
            }
            Err(_) => tally.open += 1,
        }
    }
    (tally, shown)
}

fn count() -> usize {
    std::env::var("REVIEW_BOXES")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(500)
}
fn report(family: &str, wide: bool) {
    let seed = std::env::var("REVIEW_SEED")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0x9e37_79b9_7f4a_7c15);
    let (tally, shown) = hunt(family, wide, count(), seed);
    println!("{family} wide={wide} {tally:?}");
    for s in shown {
        println!("  {s}");
    }
}
#[test]
#[ignore = "a hunt"]
fn review_hunt_zigzag() {
    report("zigzag", false);
}
#[test]
#[ignore = "a hunt"]
fn review_hunt_zigzag_wide() {
    report("zigzag", true);
}
#[test]
#[ignore = "a hunt"]
fn review_hunt_needle() {
    report("needle", false);
}
#[test]
#[ignore = "a hunt"]
fn review_hunt_rational() {
    report("rational", false);
}
#[test]
#[ignore = "a hunt"]
fn review_hunt_rational_wide() {
    report("rational", true);
}
#[test]
#[ignore = "a hunt"]
fn review_hunt_loop() {
    report("loop", false);
}

/// **An everyday closed spline at its join**, a box about the join at ever
/// smaller sizes: control points stated, and carried with a width.
#[test]
fn review_an_everyday_loop_at_its_join() {
    for (what, p) in [
        ("round", [0.0, 0.0]),
        ("0.1,0.7", [0.1, 0.7]),
        ("rational", [0.1, 0.7]),
    ] {
        let e = Point3::new(p[0], p[1], 0.3);
        let w = if what == "rational" { 0.7 } else { 1.0 };
        let v = |x: f64, y: f64| Point3::new(p[0] + x, p[1] + y, 0.3);
        let c = nurbs(
            vec![
                e,
                v(0.4, 0.0),
                v(1.1, 0.6),
                v(0.3, 1.7),
                v(-0.9, 0.8),
                v(-0.4, 0.0),
                e,
            ],
            vec![w, 1.0, 0.8, 1.0, 1.3, 1.0, w],
        );
        for wide in [0.0, 1e-13] {
            let point = |q: Point3<f64>, w: f64| {
                let f = |x: f64| Interval::from_bounds(x - w, x + w);
                Point3::new(f(q.x), f(q.y), f(q.z))
            };
            let ci: Curve3<Interval> = if wide == 0.0 {
                c.fixture_at(geom_core::lift::Embed)
            } else {
                {
                    let w = Interval::from_bounds(-wide, wide);
                    let at: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
                    moved(&at, Vec3::new(w, w, w))
                }
            };
            let (a, b) = ci.domain();
            let jump = (ci.eval(a) - ci.eval(b)).norm();
            for size in [1e-10, 1e-12, 1e-14, 0.0] {
                for (seed, hold) in [(0.01, true), (0.5, true), (0.01, false)] {
                    let q = point(e, size);
                    let at = Interval::from_f64;
                    let foot = if hold {
                        ci.foot_within(q, (a, b), at(seed), band())
                    } else {
                        ci.foot(q, at(seed), band())
                    };
                    let f = c.foot(e, seed, band());
                    println!(
                        "{what} wide {wide:e} jump {jump:?} box {size:e} seed {seed}: {} held {:?}; member {:?}",
                        match foot.on_carrier(band()) {
                            Ok(OnCarrier::On { t, .. }) => format!("On {t:?}"),
                            Ok(OnCarrier::Off) => "Off".into(),
                            Err(e) => format!("{e:?}").chars().take(60).collect(),
                        },
                        foot.held,
                        on(&f)
                    );
                }
            }
        }
    }
}

/// **A closed spline moved with a point at its join**, over a box of real
/// width at the leaf's scalar: the point is the join at every member, so
/// each is on. The open spline beside it is the control, and the last pair
/// is one foot found over two pieces of a carrier moved with its point.
#[test]
fn review_a_join_that_moves_with_its_point_over_a_box() {
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, Sym, SymBudget};
    type Boxed = Sym<Interval>;
    let e = Point3::new(0.0, 0.0, 0.3);
    let v = |x: f64, y: f64| Point3::new(x, y, 0.3);
    let closed = nurbs(
        vec![
            e,
            v(0.4, 0.0),
            v(1.1, 0.6),
            v(0.3, 1.7),
            v(-0.9, 0.8),
            v(-0.4, 0.0),
            e,
        ],
        vec![1.0; 7],
    );
    let open = nurbs(
        vec![
            e,
            v(0.4, 0.0),
            v(1.1, 0.6),
            v(0.3, 1.7),
            v(-0.9, 0.8),
            v(-0.4, 0.0),
            v(-0.4, -0.5),
        ],
        vec![1.0; 7],
    );
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let mut lines = Vec::new();
    for (what, c) in [("open", &open), ("closed", &closed), ("circle", &open)] {
        for w in [1e-2, 1e-4, 1e-6, 1e-8, 1e-9, 1e-10, 1e-11, 1e-13] {
            let read = with_session(budget, || {
                let r = Sym::param_over(
                    ParamSymbol::new(test_utils::symbol_id("review_moved")),
                    Interval::from_bounds(0.5 - w, 0.5 + w),
                    0.5 - w,
                    0.5 + w,
                );
                let f = Boxed::from_f64;
                let by = Vec3::new(r, f(0.0), f(0.0));
                let still: Curve3<Boxed> = c.fixture_at(geom_core::lift::Embed);
                let c = if what == "circle" {
                    let up = Vec3::new(f(0.0), f(0.0), f(1.0));
                    let along = Vec3::new(f(1.0), f(0.0), f(0.0));
                    let at = Point3::new(f(0.0), f(0.0), f(0.3)) + by;
                    Curve3::circle(at, up, geom_core::Size::fixture(f(1.0)), along)
                } else {
                    moved(&still, by)
                };
                let q = Point3::new(f(0.0), f(0.0), f(0.3)) + by;
                let foot = if what == "circle" {
                    let q = Point3::new(f(1.0), f(0.0), f(0.3)) + by;
                    c.foot_within(q, (f(-0.4), f(0.1)), f(0.0), band())
                        .least(c.foot_within(q, (f(-0.1), f(0.4)), f(0.0), band()))
                } else {
                    c.foot_within(q, (f(0.0), f(1.0)), f(0.0), band())
                };
                let whole = c.foot(q, f(0.0), band());
                let say = |foot: Foot<'_, Boxed>| match foot.on_carrier(band()) {
                    Ok(OnCarrier::On {
                        t: FootParam::Own(_),
                        ..
                    }) => "on",
                    Ok(OnCarrier::On { .. }) => "RESTARTED",
                    Ok(OnCarrier::Off) => "off",
                    Err(_) => "OPEN",
                };
                format!("{} / whole {}", say(foot), say(whole))
            })
            .0;
            let c = if what == "closed" { &closed } else { &open };
            let members = [-0.9, 0.0, 0.7].map(|k| {
                let by = Vec3::new(0.5 + k * w, 0.0, 0.0);
                on(&moved(c, by).foot_within(e + by, (0.0, 1.0), 0.0, band()))
            });
            lines.push(format!("{what} box {w:e}: {read}; members {members:?}"));
        }
    }
    println!("{}", lines.join("\n"));
}

/// The parameter of `c` between `a` and `b` where its `x` is `x`.
fn where_x(c: &Curve3<f64>, x: f64, (mut a, mut b): (f64, f64)) -> f64 {
    let up = c.eval(b).x > c.eval(a).x;
    for _ in 0..60 {
        let m = 0.5 * (a + b);
        if (c.eval(m).x < x) == up {
            a = m
        } else {
            b = m
        }
    }
    0.5 * (a + b)
}

/// **The same three feet inside one held search**: the seed's, and the two
/// that the ends of the interval lead to.
#[test]
fn review_a_held_search_of_three_branches() {
    let c = zigzag([6e-10, 0.0, 3e-10]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let at = Interval::from_f64;
    let (lo, hi) = (where_x(&c, 0.5, (0.02, 0.2)), where_x(&c, 0.5, (0.8, 0.98)));
    let seed = 0.5;
    let members: Vec<_> = [2.3e-10, 3e-10, 4e-10, 4.9e-10]
        .into_iter()
        .map(|y| {
            (
                y,
                on(&c.foot_within(Point3::new(0.5, y, 0.0), (lo, hi), seed, band())),
            )
        })
        .collect();
    let q = Point3::new(at(0.5), Interval::from_bounds(2.2e-10, 5e-10), at(0.0));
    let foot = ci.foot_within(q, (at(lo), at(hi)), at(seed), band());
    println!(
        "HELD ({lo},{hi}) members {members:?} box {:?}",
        foot.on_carrier(band())
    );
}

/// **Feet over three pieces folded by `least`**, in a drawn order, each box
/// against its members.
#[test]
#[ignore = "a hunt"]
fn review_hunt_pieces() {
    let mut r = Rng(0x1234_5678_9abc_def1);
    let (mut own, mut missed) = (0, 0);
    for _ in 0..3 * count() {
        let h = r.scale(1e-10, 2e-9);
        let c = zigzag([r.within(0.0, h), r.within(0.0, h), r.within(0.0, h)]);
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let mut pieces = [(0.35, 0.65, 0.5), (0.02, 0.30, 0.15), (0.70, 0.98, 0.85)];
        for i in 0..3 {
            pieces.swap(i, (r.unit() * 3.0) as usize);
        }
        let (x, y, w) = (r.within(0.2, 0.8), r.within(0.0, h), r.scale(1e-12, 1e-9));
        let at = Interval::from_f64;
        let q = Point3::new(at(x), Interval::from_bounds(y - w, y + w), at(0.0));
        let read = pieces
            .map(|(a, b, s)| ci.foot_within(q, (at(a), at(b)), at(s), band()))
            .into_iter()
            .reduce(Foot::least)
            .unwrap()
            .on_carrier(band());
        let Ok(OnCarrier::On {
            t: FootParam::Own(t),
            ..
        }) = read
        else {
            continue;
        };
        own += 1;
        let t = t.middle().unwrap();
        missed += usize::from((0..12).any(|_| {
            let q = Point3::new(x, y + w * r.within(-1.0, 1.0), 0.0);
            let m = pieces
                .map(|(a, b, s)| c.foot_within(q, (a, b), s, band()))
                .into_iter()
                .reduce(Foot::least)
                .unwrap();
            matches!(on(&m), Some(FootParam::Own(m)) if along(&c, None, t, m) > 2.5e-9)
        }));
    }
    println!("pieces: on {own}, a member elsewhere {missed}");
}

/// **An ellipse whose axes are both sizes**, its smaller one past the band:
/// a box across its long axis by the tip, where the two sides are within
/// the zero of each other. One seed, the point's own angle.
#[test]
fn review_a_slender_ellipses_tip_from_the_points_own_angle() {
    let (a, b) = (1.0, 2e-8);
    let c = Curve3::Ellipse(crate::Ellipse::new(
        crate::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    ));
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let at = Interval::from_f64;
    let side: f64 = 1.5e-10;
    let x = a * (1.0 - (side / b).powi(2)).sqrt();
    for w in [1e-10, 1e-11, 1e-12] {
        let q = Point3::new(at(x), Interval::from_bounds(-w, 1.1 * w), at(0.0));
        let read = ci.foot(q, at(0.0), band()).on_carrier(band());
        let members: Vec<_> = [-0.9 * w, 0.9 * w]
            .map(|y| on(&c.foot(Point3::new(x, y, 0.0), 0.0, band())))
            .into();
        println!("SLENDER w {w:e}: box {read:?} members {members:?}");
    }
}
