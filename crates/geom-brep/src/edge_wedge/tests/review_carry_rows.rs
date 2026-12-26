//! Review rows of PR 11328: what an answering rung left open in the faces'
//! windows, and the lean at which a box first carries against its members'.
use super::*;
use geom_core::test_support::members::{Tally, trial};
use geom_core::{Interval, ParamSymbol, Sym, SymBudget, SymRules};

type Boxed = Sym<Interval>;

/// The rim of [`teardrop`] over `[0.6, to]`, run on past its seam on the last
/// piece's own parabola, between the tube and the floor. `gap` moves the
/// tube's last column off its first.
fn past_a_seam<T: Decide>(
    (gap, to): (T, T),
    lift: impl Fn(f64) -> T,
    lane: impl crate::NurbsLaneOf<T>,
) -> Option<Convexity> {
    let wall = teardrop((0.0, 1.0));
    let at = core::cell::Cell::new(0);
    let wall = wall
        .spline_chart()
        .unwrap()
        .fixture_at(&lift)
        .map_points(|q| {
            let i = at.replace(at.get() + 1);
            let off = if i >= 9 { gap } else { T::zero() };
            Point3::new(q.x + off, q.y, q.z)
        });
    let wall: Surface<T> = Surface::Nurbs(std::sync::Arc::new(wall));
    let floor: Surface<T> = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let ks = vec![0.5, 0.5, 0.5, 1.25, 1.25, 1.25];
    let edge = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(ks, 2).unwrap(),
        [(2.0, 0.0), (2.0, -1.5), (-2.5, 1.5)]
            .map(|(x, y)| Point3::new(x, y, 0.0))
            .to_vec(),
        vec![1.0; 3],
    )
    .unwrap();
    let edge: geom::Curve3<T> =
        geom::Curve3::Nurbs(std::sync::Arc::new(edge)).fixture_at(geom_core::lift::Stated(&lift));
    let row = crate::Pcurve::iso_row(T::zero(), (T::zero(), T::one()), (T::zero(), T::one()));
    let [wall, beside] = [&wall, &floor].map(|surface| crate::SideFace {
        surface,
        sense: crate::FaceSense::ALONG,
    });
    let walk = WedgeWalk::along_edge(wall, beside, &edge, lift(0.6), to)
        .on_charts(Some(SideImage::derived(row)), None)
        .bounded_by(Some(lane));
    let reach = crate::ReachBounds::exact(fixture_lever(T::one()));
    crease(edge_wedge_over(&walk, reach, band()))
}

fn boxed<R>(at: f64, half: f64, x: Interval, read: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("review_carry"));
        let x = Sym::param_over(
            symbol,
            Interval::from_bounds(at, at) + x,
            at - half,
            at + half,
        );
        read(x)
    })
    .0
}

/// A walk that ends about the wall's creased seam. The chain's own end is not
/// charged the seam while its place is undecided against it; a member that
/// ends past it is.
#[test]
fn a_walk_that_ends_about_a_seam_answers_as_every_member() {
    let tol = geom_core::Tol::witness();
    let mut tally = Tally::default();
    for half in [2.0, 10.0, 30.0, 1e3].map(|n| n * tol.eps()) {
        for off in [-0.5, 0.0, 0.5].map(|k| k * half) {
            trial(
                &mut tally,
                (half, tol),
                |x| {
                    boxed(1.0 + off, half, x, |to| {
                        past_a_seam(
                            (Boxed::zero(), to),
                            Boxed::from_f64,
                            crate::NurbsLane::certified(),
                        )
                    })
                },
                |x| past_a_seam((0.0, 1.0 + off + x), |v| v, crate::NurbsLane::certified()),
                || format!("ending {off:e} off the seam, ± {half:e}"),
            );
        }
    }
    println!("{tally:#?}");
    tally.answers_alike("ends", 0);
}

/// A walk that runs past the seam of a tube that a box closes at some members
/// and leaves open at others.
#[test]
fn a_walk_past_a_seam_that_may_be_open_answers_as_every_member() {
    let tol = geom_core::Tol::witness();
    let mut tally = Tally::default();
    for (at, half) in [
        (15.0, 15.0),
        (30.0, 30.0),
        (12.0, 5.0),
        (500.0, 500.0),
        (12.0, 12.0),
    ] {
        let (at, half) = (at * tol.eps(), half * tol.eps());
        trial(
            &mut tally,
            (half, tol),
            |x| {
                boxed(at, half, x, |gap| {
                    let to = Boxed::from_f64(1.02);
                    past_a_seam((gap, to), Boxed::from_f64, crate::NurbsLane::certified())
                })
            },
            |x| past_a_seam((at + x, 1.02), |v| v, crate::NurbsLane::certified()),
            || format!("a gap of {at:e} ± {half:e}"),
        );
    }
    println!("{tally:#?}");
    tally.answers_alike("gaps", 0);
}

/// What the two poses read at `f64`, and leave open.
#[test]
fn at_f64_beside_the_seam() {
    let eps = geom_core::Tol::witness().eps();
    for (gap, off) in [
        (0.0, -1e-3),
        (0.0, 0.0),
        (0.0, 0.5 * eps),
        (0.0, 0.3 * eps),
        (0.0, 5.0 * eps),
        (0.0, 30.0 * eps),
        (0.0, 0.02),
        (0.5 * eps, 0.02),
        (5.0 * eps, 0.02),
        (30.0 * eps, 0.02),
    ] {
        let scope = geom_core::k_stats::Bracket::open();
        let read = past_a_seam((gap, 1.0 + off), |v| v, crate::NurbsLane::certified());
        let left = scope.finish();
        println!(
            "gap {gap:e} off {off:e}: {read:?} open {:?}",
            left.escalations
                .iter()
                .map(|e| format!("{:?}", e.predicate()))
                .collect::<Vec<_>>()
        );
    }
}

/// Two smooth walls that close at a seam, turning a tight corner just past
/// it, `flare` apart along the rim they share, walked from `0.6` to `to`.
/// The corner is `corner` long in the parameter. The seam is smooth in both walls and in the edge; every station stands
/// ahead of it.
fn about_a_smooth_seam<T: Decide>(
    (corner, flare, to): (f64, f64, T),
    lift: impl Fn(f64) -> T,
    lane: impl crate::NurbsLaneOf<T>,
) -> Option<Convexity> {
    let knots = |ks| geom_core::spline::KnotVector::clamped(ks, 2).unwrap();
    let foot = [
        (0.0, 0.0),
        (0.5 * corner, 0.0),
        (0.0, 0.3),
        (-0.25, 0.3),
        (-0.25, 0.0),
        (0.0, 0.0),
    ];
    let wall = |by: f64| -> Surface<T> {
        let (cx, cy) = (-0.1, 0.15);
        let control = foot
            .iter()
            .flat_map(|&(x, y)| {
                let out = |c: f64, x: f64| c + (x - c) * (1.0 + by);
                [
                    Point3::new(x, y, 0.0),
                    Point3::new(out(cx, x), out(cy, y), 1.0),
                ]
            })
            .collect();
        let us = vec![0.0, 0.0, 0.0, corner, 0.25, 0.5, 1.0, 1.0, 1.0];
        let vs = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let net = geom::NurbsSurface::new(knots(us), vs, control, vec![1.0; 12]).unwrap();
        Surface::Nurbs(std::sync::Arc::new(net.fixture_at(&lift)))
    };
    let at = |a: (f64, f64), b: (f64, f64), w: f64| {
        Point3::new(a.0 + w * (b.0 - a.0), a.1 + w * (b.1 - a.1), 0.0)
    };
    let edge = geom::NurbsCurve3::new(
        knots(vec![
            0.5,
            0.5,
            0.5,
            1.0,
            1.0 + corner,
            1.0 + corner,
            1.0 + corner,
        ]),
        vec![
            at(foot[3], foot[4], 1.0 / 3.0),
            at(foot[4], foot[4], 0.0),
            at(foot[1], foot[1], 0.0),
            at(foot[1], foot[2], 4.0 * corner),
        ],
        vec![1.0; 4],
    )
    .unwrap();
    // The edge is the rim: ahead of the seam and past it.
    let chart = wall(0.0);
    for t in [0.6, 0.99, 1.0, 1.0 + 0.4 * corner] {
        let u = if t > 1.0 { t - 1.0 } else { t };
        let on = chart.spline_chart().unwrap().ders(lift(u), T::zero()).point;
        let q = edge.eval(t);
        let gap = (on - Point3::new(lift(q.x), lift(q.y), lift(q.z))).norm();
        let near = geom_core::k_stats::decide(WedgeChartRead::Span, Margin::of(gap), band());
        assert!(matches!(near, Ok(Sign::Zero)), "at {t}");
    }
    let edge: geom::Curve3<T> =
        geom::Curve3::Nurbs(std::sync::Arc::new(edge)).fixture_at(geom_core::lift::Stated(&lift));
    let row = || crate::Pcurve::iso_row(T::zero(), (T::zero(), T::one()), (T::zero(), T::one()));
    let (wall, beside) = (wall(flare), wall(0.0));
    let [wall, beside] = [&wall, &beside].map(|surface| crate::SideFace {
        surface,
        sense: crate::FaceSense::ALONG,
    });
    let walk = WedgeWalk::along_edge(wall, beside, &edge, lift(0.6), to)
        .on_charts(
            Some(SideImage::derived(row())),
            Some(SideImage::derived(row())),
        )
        .bounded_by(Some(lane));
    let reach = crate::ReachBounds::exact(fixture_lever(T::one()));
    crease(edge_wedge_over(&walk, reach, band()))
}

/// The lean at which a box of the walk's end first carries, against those at
/// which its members do: a member that first carries at a greater one refuses
/// where its box answers.
fn first_carried(of: Crease, to: f64, half: f64) {
    let tol = geom_core::Tol::witness();
    let least = |carries: &dyn Fn(f64) -> bool| {
        let (mut a, mut b) = (0.0, 0.6);
        for _ in 0..22 {
            let m = 0.5 * (a + b);
            if carries(m) { b = m } else { a = m }
        }
        b
    };
    let over = |lean: f64| {
        let scope = geom_core::k_stats::Bracket::open();
        let read = boxed(to, half, Interval::from_bounds(-half, half), |to| {
            turning_over(
                of,
                (Boxed::from_f64(lean), to),
                (Boxed::from_f64, crate::NurbsLane::certified()),
            )
        });
        read.is_some() && scope.finish().escalations.is_empty()
    };
    let box_at = least(&over);
    let members = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|k| {
        least(&|lean| {
            turning_over(
                of,
                (lean, to + k * half),
                (|v| v, crate::NurbsLane::certified()),
            )
            .is_some()
        })
    });
    println!("{of:?} to {to} ± {half:e}: box {box_at}, members {members:?}");
    let mut tally = Tally::default();
    for lean in [box_at, box_at * (1.0 + 1e-6), box_at * 1.001] {
        trial(
            &mut tally,
            (half, tol),
            |x| {
                boxed(to, half, x, |to| {
                    turning_over(
                        of,
                        (Boxed::from_f64(lean), to),
                        (Boxed::from_f64, crate::NurbsLane::certified()),
                    )
                })
            },
            |x| turning_over(of, (lean, to + x), (|v| v, crate::NurbsLane::certified())),
            || format!("{of:?} {lean} {to} {half:e}"),
        );
    }
    println!("{of:?} {to} {half:e}: {tally:?}");
    tally.answers_alike("first carried", 0);
}

#[test]
fn first_carried_across_the_knot() {
    first_carried(Crease::Knotted, 0.5, 1e-3);
}
#[test]
fn first_carried_across_the_knot_narrow() {
    first_carried(Crease::Knotted, 0.5, 1e-7);
}
#[test]
fn first_carried_round() {
    first_carried(Crease::Round, 0.9, 1e-2);
}

/// A box about the smooth seam, narrow enough that its stations leave nothing
/// open, at a flare between those at which the member on the seam and the one
/// at the box's far end first carry.
#[test]
fn a_narrow_box_about_a_smooth_seam_answers_as_every_member() {
    let tol = geom_core::Tol::witness();
    let (corner, half) = (0.0018, 5e-6);
    let member = |flare: f64, x: f64| {
        about_a_smooth_seam(
            (corner, flare, 1.0 + x),
            |v| v,
            crate::NurbsLane::certified(),
        )
    };
    let least = |x: f64| {
        let (mut a, mut b) = (0.0, 4.0);
        for _ in 0..30 {
            let m = 0.5 * (a + b);
            if member(m, x).is_some() { b = m } else { a = m }
        }
        b
    };
    let (seam, far) = (least(0.0), least(half));
    println!("carries from {seam} on the seam, {far} at {half:e} past it");
    let mut tally = Tally::default();
    for k in [0.3, 0.6, 0.9] {
        let flare = seam + k * (far - seam);
        trial(
            &mut tally,
            (half, tol),
            |x| {
                boxed(1.0, half, x, |to| {
                    about_a_smooth_seam(
                        (corner, flare, to),
                        Boxed::from_f64,
                        crate::NurbsLane::certified(),
                    )
                })
            },
            |x| member(flare, x),
            || format!("flare {flare}"),
        );
    }
    println!("{tally:?}");
    tally.answers_alike("narrow smooth", 0);
}

/// An interval at a point answers as `f64` does and leaves the same record.
#[test]
fn every_scalar_at_a_point_records_as_f64() {
    fn read(run: impl FnOnce() -> Option<Convexity>) -> (Option<Convexity>, Vec<String>, usize) {
        let scope = geom_core::k_stats::Bracket::open();
        let got = run();
        let log = scope.finish();
        let said = |v: &geom_core::k_stats::Verdict| format!("{:?} {:?}", v.predicate, v.sign);
        let verdicts = log.verdicts.iter().map(said).collect();
        (got, verdicts, log.escalations.len())
    }
    for of in [Crease::Round, Crease::Knotted] {
        for (lean, to) in [
            (0.3, 0.9),
            (0.1, 0.9),
            (0.06, 1.0),
            (0.02, 0.9),
            (0.004, 0.9),
        ] {
            let certified = || crate::NurbsLane::certified();
            let plain = read(|| turning_over(of, (lean, to), (|v| v, certified())));
            let i = Interval::from_f64;
            let at_i =
                read(|| turning_over(of, (i(lean), i(to)), (i, crate::NurbsLane::certified())));
            println!("{of:?} {lean} {to}: {:?}, {} open", plain.0, plain.2);
            assert_eq!(plain, at_i, "{of:?} {lean} {to}");
        }
    }
}
