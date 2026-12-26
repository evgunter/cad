//! What a walk whose spans are cut finer, or halved, leaves on the record
//! ([`WedgeWalk::carry`]), and its boxes against their members.
use super::*;
use geom_core::test_support::members::{Tally, trial};
use geom_core::{Interval, ParamSymbol, Sym, SymBudget, SymRules};

/// The scalar that a leaf of a drive reads its box in.
type Boxed = Sym<Interval>;

/// How the crease of two walls reads, the material's normal along each
/// wall's own, walked over `span` of `edge`, bounded
/// through `lane`. The first `on_row` walls run along the edge on their charts'
/// first row.
fn walked<T: Decide>(
    walls: [&Surface<T>; 2],
    on_row: usize,
    edge: &geom::Curve3<T>,
    [from, to]: [T; 2],
    lane: impl crate::NurbsLaneOf<T>,
) -> WedgeVerdict {
    let row = |k: usize| {
        (k < on_row).then(|| {
            let unit = (T::zero(), T::one());
            SideImage::derived(crate::Pcurve::iso_row(T::zero(), unit, unit))
        })
    };
    let [wall, beside] = walls.map(|surface| crate::SideFace {
        surface,
        sense: crate::FaceSense::ALONG,
    });
    let walk = WedgeWalk::along_edge(wall, beside, edge, from, to)
        .on_charts(row(0), row(1))
        .bounded_by(Some(lane));
    let reach = crate::ReachBounds::exact(fixture_lever(T::one()));
    edge_wedge_over(&walk, reach, band())
}

/// `read` of a parameter over the box `at ± half`, in the scalar of a leaf,
/// `x` the box about zero.
fn boxed<R>(at: f64, half: f64, x: Interval, read: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("carry_rows"));
        let at_x = Interval::from_bounds(at, at) + x;
        read(Sym::param_over(symbol, at_x, at - half, at + half))
    })
    .0
}

/// What `run` answers, and how many spans its walks halved.
fn halved<R>(run: impl FnOnce() -> R) -> (R, usize) {
    let before = HALVED.with(core::cell::Cell::get);
    let out = run();
    (out, HALVED.with(core::cell::Cell::get) - before)
}

fn plane_at_zero<T: Decide>() -> Surface<T> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// The spline wall `net`, linear across its rows, each row's second point
/// put where `top` says over its first, the foot.
fn ruled_from<T: Decide>(
    net: &geom::NurbsSurface<f64>,
    lift: impl Fn(f64) -> T,
    top: impl Fn(Point3<T>) -> Point3<T>,
) -> Surface<T> {
    let foot = core::cell::Cell::new(None);
    let net = net.fixture_at(&lift).map_points(|q| match foot.take() {
        None => {
            foot.set(Some(q));
            q
        }
        Some(foot) => top(foot),
    });
    Surface::Nurbs(std::sync::Arc::new(net))
}

/// A crease whose spline wall leans `lean` off the face beside it, all
/// along an edge that turns.
#[derive(Clone, Copy, Debug)]
enum Crease {
    /// The walls of [`turning_together`], over a quarter turn.
    Round,
    /// A wall ruled off a plane curve with a knot at a half, where its
    /// speed changes, and the plane.
    Knotted,
}

/// The crease at `lean`, walked from its start `to` a parameter of it.
fn turning_over<T: Decide>(
    of: Crease,
    pose: (T, T),
    with: (impl Fn(f64) -> T, impl crate::NurbsLaneOf<T>),
) -> Option<Convexity> {
    crease(match of {
        Crease::Round => round_walls(pose, with),
        Crease::Knotted => knotted_wall(pose, with),
    })
}

fn round_walls<T: Decide>(
    (lean, to): (T, T),
    (lift, lane): (impl Fn(f64) -> T, impl crate::NurbsLaneOf<T>),
) -> WedgeVerdict {
    let (_, wall, edge) = turning_together(0.0);
    let up = (T::one() - lean.powi(2)).sqrt();
    let out = T::one() + lean;
    let wall = ruled_from(wall.spline_chart().unwrap(), &lift, |q| {
        Point3::new(q.x * out, q.y * out, up)
    });
    let beside = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(T::one(), geom_core::Tol::witness()),
    };
    let edge = edge.fixture_at(geom_core::lift::Stated(&lift));
    walked([&wall, &beside], 1, &edge, [T::zero(), to], lane)
}

fn knotted_wall<T: Decide>(
    (lean, to): (T, T),
    (lift, lane): (impl Fn(f64) -> T, impl crate::NurbsLaneOf<T>),
) -> WedgeVerdict {
    let ku = || {
        let knots = vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];
        geom_core::spline::KnotVector::clamped(knots, 2).unwrap()
    };
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let foot =
        [(0.0, 0.0), (0.1, 0.0), (0.5, 0.2), (1.0, 0.9)].map(|(x, y)| Point3::new(x, y, 0.0));
    let twice = foot.iter().flat_map(|&p| [p, p]).collect();
    let net = geom::NurbsSurface::new(ku(), kv, twice, vec![1.0; 8]).unwrap();
    let up = (T::one() - lean.powi(2)).sqrt();
    let wall = ruled_from(&net, &lift, |q| {
        Point3::new(q.x + lift(0.6) * up, q.y - lift(0.8) * up, lean)
    });
    let edge = geom::NurbsCurve3::new(ku(), foot.to_vec(), vec![1.0; 4]).unwrap();
    let edge = geom::Curve3::Nurbs(std::sync::Arc::new(edge));
    let edge = edge.fixture_at(geom_core::lift::Stated(&lift));
    walked([&wall, &plane_at_zero()], 1, &edge, [T::zero(), to], lane)
}

/// The rim of [`teardrop`] over `[0.6, to]`, run on past its seam on the last
/// piece's own parabola, between the tube and the floor. `gap` moves the
/// tube's last column off its first.
fn past_a_seam<T: Decide>(
    (gap, to): (T, T),
    (lift, lane): (impl Fn(f64) -> T, impl crate::NurbsLaneOf<T>),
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
    let wall = Surface::Nurbs(std::sync::Arc::new(wall));
    let ks = vec![0.5, 0.5, 0.5, 1.25, 1.25, 1.25];
    let edge = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(ks, 2).unwrap(),
        [(2.0, 0.0), (2.0, -1.5), (-2.5, 1.5)]
            .map(|(x, y)| Point3::new(x, y, 0.0))
            .to_vec(),
        vec![1.0; 3],
    )
    .unwrap();
    let edge = geom::Curve3::Nurbs(std::sync::Arc::new(edge));
    let edge = edge.fixture_at(geom_core::lift::Stated(&lift));
    crease(walked(
        [&wall, &plane_at_zero()],
        1,
        &edge,
        [lift(0.6), to],
        lane,
    ))
}

/// Two smooth walls that close at a seam, turning a tight corner just past
/// it, `flare` apart along the rim that they share, walked from `0.6` to `to`.
/// The corner is `corner` long in the parameter. The seam is smooth in both
/// walls and in the edge, and every station stands ahead of it.
fn about_a_smooth_seam<T: Decide>(
    (corner, flare, to): (f64, f64, T),
    (lift, lane): (impl Fn(f64) -> T, impl crate::NurbsLaneOf<T>),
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
    crease(walked(
        [&wall(flare), &wall(0.0)],
        2,
        &edge,
        [lift(0.6), to],
        lane,
    ))
}

/// A lane of numbers, and of boxes.
fn plain() -> (impl Fn(f64) -> f64, impl crate::NurbsLaneOf<f64>) {
    (|v| v, crate::NurbsLane::certified())
}
fn over_boxes() -> (impl Fn(f64) -> Boxed, impl crate::NurbsLaneOf<Boxed>) {
    (Boxed::from_f64, crate::NurbsLane::certified())
}

/// **A span that is halved and carried leaves nothing open**: the walls
/// turning together at `0.1` carry in halves alone. A walk that refuses, at
/// `0.03`, leaves one escalation, and it is the whole span's and not the
/// refused piece's.
///
/// Red where a halved span's readings stay on the record, and where the
/// refused piece's lead it.
#[test]
fn a_span_carried_in_halves_leaves_nothing_open() {
    for (lean, carried) in [(0.1, true), (0.03, false)] {
        let scope = geom_core::k_stats::Bracket::open();
        let (read, cuts) = halved(|| round_walls((lean, 1.0), plain()));
        let open = scope.finish().escalations;
        assert!(cuts > 0, "{lean}: halved");
        assert_eq!(open.len(), usize::from(!carried), "{lean}: {open:?}");
        let Some(first) = open.first() else {
            assert!(crease(read).is_some(), "{lean}: {read:?}");
            continue;
        };
        let WedgeVerdict::InBand(stop) = read else {
            panic!("{lean}: a walk out of its cap decides nothing: {read:?}")
        };
        assert_ne!(
            first.source.margin,
            stop.diag().margin,
            "{lean}: the piece's"
        );
    }
}

/// **A carried span leaves one verdict however it is cut**: the walls turning
/// together are halved less at `0.5` than at `0.1`, over as many spans.
#[test]
fn a_carried_span_leaves_one_verdict_however_it_is_cut() {
    let spans = |lean: f64| {
        let scope = geom_core::k_stats::Bracket::open();
        let (read, cuts) = halved(|| turning_over(Crease::Round, (lean, 1.0), plain()));
        assert!(read.is_some(), "{lean}");
        let log = scope.finish().verdicts;
        let of_span =
            |v: &&geom_core::k_stats::Verdict| v.predicate == WedgeChartRead::Span.erased();
        (log.iter().filter(of_span).count(), cuts)
    };
    let ((few, less), (many, more)) = (spans(0.5), spans(0.1));
    assert!(less < more, "{less} and {more} halvings");
    assert_eq!((few, many), (8, 8));
}

/// **What the cell size that carries a span read past stays open**: whether a
/// tube whose sides stand 5 ε apart closes, and whether an end 0.3 ε past its
/// seam is past it. Both are read as no, and the seam's crease is not charged.
#[test]
fn a_carried_span_says_what_its_walls_left_open() {
    let eps = geom_core::Tol::witness().eps();
    for (gap, to) in [(5.0 * eps, 1.02), (0.0, 1.0 + 0.3 * eps)] {
        let scope = geom_core::k_stats::Bracket::open();
        let read = past_a_seam((gap, to), plain());
        let left = scope.finish().escalations;
        assert!(read.is_some(), "{gap:e} to {to}");
        assert!(!left.is_empty(), "{gap:e} to {to}");
    }
}

/// **An interval at a point answers as its number does, and leaves its
/// record.**
#[test]
fn an_interval_at_a_point_records_as_its_number() {
    fn read(run: impl FnOnce() -> Option<Convexity>) -> (Option<Convexity>, Vec<String>, usize) {
        let scope = geom_core::k_stats::Bracket::open();
        let got = run();
        let log = scope.finish();
        let said = |v: &geom_core::k_stats::Verdict| format!("{:?} {:?}", v.predicate, v.sign);
        (
            got,
            log.verdicts.iter().map(said).collect(),
            log.escalations.len(),
        )
    }
    let i = Interval::from_f64;
    for of in [Crease::Round, Crease::Knotted] {
        for (lean, to) in [(0.1, 0.9), (0.02, 0.9)] {
            let number = read(|| turning_over(of, (lean, to), plain()));
            let lane = || (i, crate::NurbsLane::certified());
            let point = read(|| turning_over(of, (i(lean), i(to)), lane()));
            assert_eq!(number, point, "{of:?} {lean} {to}");
        }
    }
}

/// **A box of leaning walls answers as every member does**, over the
/// wall's lean, and over where the walk ends, about the knot where the
/// edge's speed changes; and beside the lean at which the walk first
/// refuses. In the symbolic scalar, as a leaf reads it.
///
/// A box may cut a span that a member carries whole, and the two leave one
/// record. Red where a piece's verdicts stand on it.
#[test]
fn a_box_of_walls_turning_together_answers_as_every_member() {
    let tol = geom_core::Tol::witness();
    let mut rng = test_utils::fuzz::start("walls turning together");
    // The clean boxes that halve otherwise than a member of theirs.
    let otherwise = core::cell::Cell::new(0);
    // A box of the lean where `leans`, and of the walk's end otherwise.
    let read = |tally: &mut Tally, of: Crease, [lean, to]: [f64; 2], leans: bool, half: f64| {
        let cuts = core::cell::Cell::new(0);
        let apart = core::cell::Cell::new(false);
        trial(
            tally,
            (half, tol),
            |x| {
                let at = if leans { lean } else { to };
                let (read, n) = halved(|| {
                    boxed(at, half, x, |x| {
                        let point = Boxed::from_f64;
                        let pose = if leans {
                            (x, point(to))
                        } else {
                            (point(lean), x)
                        };
                        turning_over(of, pose, over_boxes())
                    })
                });
                cuts.set(n);
                read
            },
            |x| {
                let pose = if leans {
                    (lean + x, to)
                } else {
                    (lean, to + x)
                };
                let (read, n) = halved(|| turning_over(of, pose, plain()));
                apart.set(apart.get() || n != cuts.get());
                read
            },
            || format!("{of:?} leaning {lean} to {to}, over leans {leans}"),
        );
        otherwise.set(otherwise.get() + usize::from(apart.get()));
    };
    let halves = [1e-3 * tol.eps(), tol.eps(), 1e-6, 1e-4];
    let (mut clean, mut across) = (0, 0);
    for of in [Crease::Round, Crease::Knotted] {
        let least = match of {
            Crease::Round => 0.06,
            Crease::Knotted => 0.006,
        };
        let (mut leans, mut ends, mut turning) = <(Tally, Tally, Tally)>::default();
        let lean = |rng: &mut test_utils::fuzz::Rng| least + (0.6 - least) * rng.unit().powi(3);
        for _ in 0..test_utils::fuzz::scaled(3) {
            let at = lean(&mut rng);
            read(&mut leans, of, [at, 0.9], true, halves[rng.below(4)]);
        }
        if matches!(of, Crease::Knotted) {
            for _ in 0..test_utils::fuzz::scaled(10) {
                // The walk ends at the knot at some members. A box with a
                // station's place about it, tried apart, left that
                // station's `WedgeChartRead::Crossing` open: no leaf.
                let half = [tol.eps(), 1e-7, 1e-6][rng.below(3)];
                let off = half * [-0.5, 0.0, 0.5][rng.below(3)];
                let at = lean(&mut rng);
                read(&mut ends, of, [at, 0.5 + off], false, half);
            }
            across = ends.answered;
        }
        let (mut a, mut b) = (0.0, 0.6);
        for _ in 0..60 {
            let m = 0.5 * (a + b);
            match turning_over(of, (m, 0.9), plain()) {
                Some(_) => b = m,
                None => a = m,
            }
        }
        for half in [halves[0], halves[2]] {
            for off in [-1.0, 1.01, 3.0, 30.0] {
                read(&mut turning, of, [b + off * half, 0.9], true, half);
            }
        }
        println!(
            "{of:?}\nleans {leans:?}\nends {ends:?}\nbeside the first refusal, {b}: {turning:?}"
        );
        for tally in [leans, ends, turning] {
            clean += tally.answered;
            tally.holds(&format!("{of:?} {}", test_utils::fuzz::replay()), 0);
        }
    }
    let otherwise = otherwise.get();
    println!("{clean} clean, {across} ending across the knot, {otherwise} halved otherwise");
    assert!(
        clean >= 6 && across >= 3 && otherwise >= 2,
        "{clean} clean, {across} across, {otherwise} halved otherwise {}",
        test_utils::fuzz::replay()
    );
}

/// **A box about a closed wall's seam answers as every member does**: the
/// walk ends about the seam, or runs past it where the wall's two sides stand
/// about the band apart. A member past the seam, or one whose sides close, is
/// charged the seam's crease and refuses, and a box that cannot tell leaves
/// that open.
///
/// Red where a cell size that carries a span drops what it read past.
#[test]
fn a_box_about_a_walls_seam_answers_as_every_member() {
    let tol = geom_core::Tol::witness();
    let eps = tol.eps();
    let mut rng = test_utils::fuzz::start("a box about a wall's seam");
    let (mut ends, mut gaps) = <(Tally, Tally)>::default();
    for _ in 0..test_utils::fuzz::scaled(3) {
        let half = eps * 10f64.powf(3.0 * rng.unit());
        let to = 1.0 + half * rng.range(-0.9, 0.9);
        trial(
            &mut ends,
            (half, tol),
            |x| {
                boxed(to, half, x, |to| {
                    past_a_seam((Boxed::zero(), to), over_boxes())
                })
            },
            |x| past_a_seam((0.0, to + x), plain()),
            || format!("ending at {to} ± {half:e}"),
        );
        let gap = eps * 10f64.powf(2.5 * rng.unit());
        // Down to sides that meet, which close.
        let half = gap;
        trial(
            &mut gaps,
            (half, tol),
            |x| {
                boxed(gap, half, x, |gap| {
                    past_a_seam((gap, Boxed::from_f64(1.02)), over_boxes())
                })
            },
            |x| past_a_seam((gap + x, 1.02), plain()),
            || format!("sides {gap:e} ± {half:e} apart"),
        );
    }
    println!("ends {ends:?}\ngaps {gaps:?}");
    for (tally, of) in [(ends, "ends"), (gaps, "gaps")] {
        assert!(tally.answered + tally.open > 0, "{of}: {tally:?}");
        tally.answers_alike(&format!("{of} {}", test_utils::fuzz::replay()), 0);
    }
}

/// **A narrow box about a smooth seam answers as every member does.** Its
/// stations leave nothing open. It is read at flares at which the member on
/// the seam carries, and the one at the box's far end, past it, refuses.
#[test]
fn a_narrow_box_about_a_smooth_seam_answers_as_every_member() {
    let tol = geom_core::Tol::witness();
    let (corner, half) = (0.0018, 5e-6);
    let member = |flare: f64, x: f64| about_a_smooth_seam((corner, flare, 1.0 + x), plain());
    let mut tally = Tally::default();
    for flare in [0.8, 1.2] {
        let ends = [0.0, half].map(|x| member(flare, x).is_some());
        assert_eq!(ends, [true, false], "{flare}: on the seam, and past it");
        trial(
            &mut tally,
            (half, tol),
            |x| {
                boxed(1.0, half, x, |to| {
                    about_a_smooth_seam((corner, flare, to), over_boxes())
                })
            },
            |x| member(flare, x),
            || format!("flare {flare}"),
        );
    }
    println!("{tally:?}");
    assert!(tally.answered + tally.open > 0, "{tally:?}");
    tally.answers_alike("a smooth seam", 0);
}

/// A flat spline floor in the unit circle, walked round at `n` phases, the seam
/// of its own edge `seam` round: against a cylinder, or against a ring of tube
/// `tube` about its outer equator, which turns too fast to be carried whole.
fn rim<T: Decide>(
    (n, tube): (u32, Option<f64>),
    seam: T,
    (lift, lane): (impl Fn(f64) -> T, impl crate::NurbsLaneOf<T>),
) -> Option<Convexity> {
    let floor = flat_square().fixture_at(geom_core::lift::Stated(&lift));
    let circle = |phase: T| {
        geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(T::one()),
            Vec3::new(phase.cos(), phase.sin(), T::zero()),
        )
    };
    let quarter = lift(0.25);
    let (c, s) = (seam.cos() * quarter, seam.sin() * quarter);
    let image = crate::Pcurve::free_harmonic(
        geom_core::Point2::new(lift(0.5), lift(0.5)),
        geom_core::Vec2::new(c, s),
        geom_core::Vec2::new(-s, c),
        geom_core::Vec2::new(T::zero(), T::zero()),
    );
    let image = SideImage::along(circle(seam), (T::zero(), T::pi() + T::pi()), image);
    let (frame, tol) = (
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Tol::witness(),
    );
    let cylinder = match tube {
        None => Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(T::one(), tol),
        },
        Some(r) => Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(lift(1.0 - r), lift(r), tol),
        },
    };
    let round = circle(T::zero());
    let [floor, cylinder] = [&floor, &cylinder].map(|surface| crate::SideFace {
        surface,
        sense: crate::FaceSense::ALONG,
    });
    let phases = core::num::NonZeroU32::new(n).unwrap();
    let walk = WedgeWalk::around_circle(floor, cylinder, &round, phases)
        .on_charts(Some(image), None)
        .bounded_by(Some(lane));
    let reach = crate::ReachBounds::exact(fixture_lever(T::one()));
    crease(edge_wedge_over(&walk, reach, band()))
}

/// **A rim reads wherever its face's own seam stands**: at each of these seams
/// a phase of the walk is a crest or a trough of the face's image, whose value
/// there is a rounding past the amplitude, and the box of that one point was
/// empty. Red where such a box is.
#[test]
fn a_rim_whose_phase_is_a_crest_of_its_image_reads() {
    for (n, seam) in [
        (5, 1.6421281798666925),
        (8, 1.0805176124166826),
        (32, 0.28415440310417067),
    ] {
        assert!(rim((n, None), seam, plain()).is_some(), "{n} at {seam}");
    }
}

/// **A closed rim's box answers as every member does**, over where its face's
/// own seam stands: on a phase, on a middle that a halving reads, and off both;
/// and at a number it reads at every seam. Red as the row above.
#[test]
fn a_box_of_a_rims_seam_answers_as_every_member() {
    let tol = geom_core::Tol::witness();
    let mut rng = test_utils::fuzz::start("a rim's seam");
    for (n, tube) in [(3, None), (5, None), (9, Some(0.2)), (9, Some(0.4))] {
        let step = core::f64::consts::TAU / f64::from(n);
        let mut tally = Tally::default();
        for k in [1.0, 1.5, 1.0 + rng.unit()] {
            for half in [0.5, 20.0, 1e4, 1e6].map(|h| h * tol.eps()) {
                let at = k * step;
                trial(
                    &mut tally,
                    (half, tol),
                    |x| boxed(at, half, x, |seam| rim((n, tube), seam, over_boxes())),
                    |x| rim((n, tube), at + x, plain()),
                    || format!("a rim of {n}, tube {tube:?}, its seam at {at} ± {half:e}"),
                );
            }
        }
        println!("{n} {tube:?}: {tally:?}");
        tally.holds(&format!("{n} {tube:?} {}", test_utils::fuzz::replay()), 6);
        for _ in 0..test_utils::fuzz::scaled(100) {
            let seam = rng.range(0.0, core::f64::consts::TAU);
            let read = rim((n, tube), seam, plain());
            assert!(read.is_some(), "a rim of {n}, tube {tube:?}, at {seam}");
        }
    }
}
