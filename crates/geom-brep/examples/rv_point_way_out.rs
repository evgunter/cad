//! Review probe for PR 11671, the way out of `own_meeting` at a point: a line
//! turning about its own origin across the plane of a circle that stands
//! still. The two are read at one point each over the whole box, a gap `h`
//! apart, and each member's own crossing slides.
#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::expect_used)]

use geom::{Curve3, StoresFoot};
use geom_brep::curve_pair::{Hit, Span, meet, own_meeting};
use geom_core::k_stats::Bracket;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real, Size, UnitVec3, Vec3};

/// The line through `(1 + h, 0, 0)` along `(δ, cos β, sin β)`, and the unit
/// circle in `z = 0`, or the line along its tangent at `(1, 0, 0)`.
fn pair<T: StoresFoot>(delta: T, h: f64, beta: f64, flat: bool) -> (Curve3<T>, Curve3<T>) {
    let k = T::from_f64;
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(k(1.0 + h), k(0.0), k(0.0)),
        dir: UnitVec3::squared(Vec3::new(delta, k(beta.cos()), k(beta.sin()))),
    });
    let o = Point3::new(k(0.0), k(0.0), k(0.0));
    let other = if flat {
        Curve3::Line(geom::Line {
            origin: Point3::new(k(1.0), k(0.0), k(0.0)),
            dir: UnitVec3::squared(Vec3::new(k(0.0), k(1.0), k(0.0))),
        })
    } else {
        Curve3::circle(
            o,
            Vec3::new(k(0.0), k(0.0), k(1.0)),
            Size::fixture(k(1.0)),
            Vec3::new(k(1.0), k(0.0), k(0.0)),
        )
    };
    (line, other)
}

/// The line through `(0, 0, h)` along `(cos β, sin β, δ)`, and a straight
/// spline along `x` whose middle parameter is at the origin.
fn over_a_spline<T: StoresFoot>(delta: T, h: f64, beta: f64) -> (Curve3<T>, Curve3<T>) {
    let k = T::from_f64;
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(k(0.0), k(0.0), k(h)),
        dir: UnitVec3::squared(Vec3::new(k(beta.cos()), k(beta.sin()), delta)),
    });
    let knots = geom_core::spline::Knots::from(
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
            .unwrap(),
    )
    .fixture_at(k);
    let net = [-1.0, -0.375, 0.375, 1.0]
        .map(|x| Point3::new(k(x), k(0.0), k(0.0)))
        .to_vec();
    let spline = geom::NurbsCurve3::new(knots, net, vec![T::one(); 4]).unwrap();
    (line, Curve3::Nurbs(std::sync::Arc::new(spline)))
}

/// A line tilting out of its plane over a spline, through [`meet`].
fn tilts() {
    for eps in [1e-9, 1e-6] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for beta in [0.3, 0.1, 0.03, 0.01, 0.003, 0.001] {
            for part in [0.1, 1.0, 5.0, 20.0] {
                for first in [true, false] {
                    let (h, w) = (0.9 * eps, part * beta * beta);
                    if w > 0.3 * beta {
                        continue;
                    }
                    let i = Interval::from_f64;
                    let read = |s: Interval| format!("[{:.2}, {:.2}]", s.lo() / eps, s.hi() / eps);
                    let (a, b) = over_a_spline(Interval::from_bounds(-w, w), h, beta);
                    let on = [
                        Span::new(&a, (i(-0.5), i(0.5))),
                        Span::new(&b, (i(0.1), i(0.9))),
                    ];
                    let (x, y) = if first { (&on[0], &on[1]) } else { (&on[1], &on[0]) };
                    let bracket = Bracket::open();
                    let met = meet(x, y, band);
                    let open = bracket.finish().escalations.len();
                    let own = met.as_ref().map(|met| {
                        met.points
                            .iter()
                            .map(|m| {
                                let at = (x.at(m.on_a), y.at(m.on_b));
                                let p = m.point;
                                let point = [p.x, p.y, p.z].iter().all(|c| c.lo() == c.hi());
                                match own_meeting((x, y), at, band) {
                                    Ok(Some((s, _))) => {
                                        format!("found {}, point {point}, own {}", read(at.0), read(s))
                                    }
                                    Ok(None) => format!("found {}, no place", read(at.0)),
                                    Err(_) => format!("found {}, undecided", read(at.0)),
                                }
                            })
                            .collect::<Vec<_>>()
                    });
                    let mut ends = (f64::INFINITY, f64::NEG_INFINITY);
                    let mut met_at = 0;
                    for m in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                        let (a, b) = over_a_spline(m * w, h, beta);
                        let on = [Span::new(&a, (-0.5, 0.5)), Span::new(&b, (0.1, 0.9))];
                        let (x, y) = if first { (&on[0], &on[1]) } else { (&on[1], &on[0]) };
                        if let Ok(met) = meet(x, y, band)
                            && let [m] = met.points[..]
                            && let Hit::On { t, .. } = m.on_a
                        {
                            ends = (ends.0.min(t), ends.1.max(t));
                            met_at += 1;
                        }
                    }
                    println!(
                        "tilt eps {eps:e} sine {beta} δ ±{part}β² line first {first}: {met_at} members at [{:.2}, {:.2}]; open {open}; {}",
                        ends.0 / eps,
                        ends.1 / eps,
                        match own {
                            Ok(own) => own.join("; "),
                            Err(why) => format!("refused {:?}", why.fault),
                        }
                    );
                }
            }
        }
    }
}

/// The same pose with every member tilted one way: the box's enclosure of the
/// members' own meetings beside the place that each member itself finds and,
/// at `f64`, hands back.
fn tilted_one_way() {
    let eps = 1e-9;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    for beta in [0.03, 0.01, 0.003, 0.001] {
        for part in [5.0, 10.0, 20.0, 40.0, 80.0] {
            let (h, w) = (0.9 * eps, part * beta * beta);
            if w > 0.5 * beta {
                continue;
            }
            let i = Interval::from_f64;
            let (a, b) = over_a_spline(Interval::from_bounds(0.8 * w, w), h, beta);
            let (x, y) = (
                &Span::new(&a, (i(-0.5), i(0.5))),
                &Span::new(&b, (i(0.1), i(0.9))),
            );
            let over = match meet(x, y, band) {
                Ok(met) => met
                    .points
                    .iter()
                    .map(|m| match own_meeting((x, y), (x.at(m.on_a), y.at(m.on_b)), band) {
                        Ok(Some((s, _))) => format!("own [{:.1}, {:.1}]ε", s.lo() / eps, s.hi() / eps),
                        Ok(None) => "no place".into(),
                        Err(_) => "undecided".into(),
                    })
                    .collect::<String>(),
                Err(_) => "meet refused".into(),
            };
            let members = [0.8, 0.9, 1.0].map(|m| {
                let (a, b) = over_a_spline(m * w, h, beta);
                let (x, y) = (&Span::new(&a, (-0.5, 0.5)), &Span::new(&b, (0.1, 0.9)));
                let bracket = Bracket::open();
                let met = meet(x, y, band);
                let closed = bracket.finish().escalations.is_empty();
                match met {
                    Ok(met) => met
                        .points
                        .iter()
                        .map(|m| {
                            let (s, t) = (x.at(m.on_a), y.at(m.on_b));
                            let own = own_meeting((x, y), (s, t), band).unwrap().unwrap().0;
                            format!("{:.1}ε {:?} closed {closed}", own / eps, m.kind)
                        })
                        .collect::<String>(),
                    Err(_) => "refused".into(),
                }
            });
            println!(
                "one way: sine {beta} δ {part}β²: the closest pairs at [{:.1}, {:.1}]ε; the box {over}; the members' own_meeting {members:?}",
                -0.9 * w / (beta.sin().powi(2) + w * w),
                -0.9 * 0.8 * w / (beta.sin().powi(2) + 0.64 * w * w),
            );
        }
    }
}

fn main() {
    tilted_one_way();
    tilts();
    for eps in [1e-9, 1e-6] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for flat in [true, false] {
            for (beta, part) in [(0.3, 0.3), (0.03, 0.3), (0.003, 0.3), (0.003, 0.03)] {
                let h = 0.9 * eps;
                let w = part * f64::sin(beta);
                let (a, b) = pair(Interval::from_bounds(-w, w), h, beta, flat);
                let i = Interval::from_f64;
                let spans = (
                    &Span::new(&a, (i(-0.5), i(0.5))),
                    &Span::new(&b, (i(-0.5), i(0.5))),
                );
                let over = own_meeting(spans, (i(0.0), i(0.0)), band);
                let bracket = Bracket::open();
                let met = meet(spans.0, spans.1, band);
                let open = bracket.finish().escalations.len();
                let mut ends = (f64::INFINITY, f64::NEG_INFINITY);
                let mut closed = 0;
                for m in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                    let (a, b) = pair(m * w, h, beta, flat);
                    let bracket = Bracket::open();
                    let met = meet(&Span::new(&a, (-0.5, 0.5)), &Span::new(&b, (-0.5, 0.5)), band);
                    if let Ok(met) = met
                        && let [m] = met.points[..]
                        && let Hit::On { t, .. } = m.on_a
                    {
                        ends = (ends.0.min(t), ends.1.max(t));
                        closed += usize::from(bracket.finish().escalations.is_empty());
                    }
                }
                let show = |s: Interval| format!("[{:.1}, {:.1}]ε", s.lo() / eps, s.hi() / eps);
                println!(
                    "eps {eps:e} {} β {beta} δ ±{part}β: members' own [{:.1}, {:.1}]ε, {closed} closed; own_meeting at the point {}; meet (open {open}): {}",
                    if flat { "line  " } else { "circle" },
                    ends.0 / eps,
                    ends.1 / eps,
                    match &over {
                        Ok(Some((s, _))) => show(*s),
                        Ok(None) => "none".into(),
                        Err(why) => format!("undecided {:?}", why.predicate),
                    },
                    match &met {
                        Ok(met) => met
                            .points
                            .iter()
                            .map(|m| {
                                let (s, t) = (spans.0.at(m.on_a), spans.1.at(m.on_b));
                                let own = own_meeting(spans, (s, t), band);
                                format!(
                                    "at {}, own {}",
                                    show(s),
                                    match own {
                                        Ok(Some((s, _))) => show(s),
                                        Ok(None) => "none".into(),
                                        Err(why) => format!("undecided {:?}", why.predicate),
                                    }
                                )
                            })
                            .collect::<String>(),
                        Err(why) => format!("refused {:?}", why.fault),
                    }
                );
            }
        }
    }
}
