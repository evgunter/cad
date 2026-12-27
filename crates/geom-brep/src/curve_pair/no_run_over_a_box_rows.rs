//! **"No run" over a box is every member's** (the pose's module docs, "Two
//! lines"): a pose of two lines that cross, or that offers no point, refuses
//! where some member of the box may share a run.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/pose.rs",
    "crates/geom-brep/src/curve_pair/runs_along.rs",
    "crates/geom-brep/src/curve_pair/lines_beside_rows.rs",
];

use geom_core::{Band, Interval, Point3, Real as _};
use test_utils::fuzz;

use super::lines_beside_rows::on_spans;
use super::{SpanEnd, meet};

type V = [f64; 3];

/// Two segments' four ends, first start, first stop, second start, second
/// stop, each with how far it goes over the box.
type Moving = [(V, V); 4];

fn band(eps: f64) -> Band {
    band_at(eps, 10.0)
}

fn band_at(eps: f64, k: f64) -> Band {
    Band::new(eps, k * eps).unwrap()
}

/// Whether two segments share a run, `None` where it is left open.
fn runs<T: geom::StoresFoot>([a0, a1, b0, b1]: [Point3<T>; 4], band: Band) -> Option<bool> {
    let met = on_spans(((a0, a1), (b0, b1)), |a, b| meet(a, b, band)).ok()?;
    match met.shares_a_run() {
        false if met.undecided.is_some() => None,
        run => Some(run),
    }
}

/// The member of `pair` at `at`, of 0 to 1 each way.
fn member(pair: &Moving, at: f64) -> [Point3<f64>; 4] {
    pair.map(|(from, go)| Point3::from_array([0, 1, 2].map(|i| from[i] + go[i] * at)))
}

/// Every member of `pair`, and more: each coordinate over its own range.
fn over(pair: &Moving) -> [Point3<Interval>; 4] {
    pair.map(|(from, go)| {
        Point3::from_array([0, 1, 2].map(|i| {
            let to = from[i] + go[i];
            Interval::from_bounds(from[i].min(to), from[i].max(to))
        }))
    })
}

fn turned<P: Copy>([a0, a1, b0, b1]: [P; 4]) -> [P; 4] {
    [b0, b1, a0, a1]
}

/// A segment in the plane from `(from, off)` at angle `tilt`, `len` long,
/// beside one along `x` that starts at 0 and stops at `stop`.
fn tilted(stop: f64, (from, off): (f64, f64), tilt: f64, len: f64) -> [V; 4] {
    let end = [from + len * tilt.cos(), off + len * tilt.sin(), 0.0];
    [[0.0; 3], [stop, 0.0, 0.0], [from, off, 0.0], end]
}

/// **A run is read along the line that does not move**: two lines 0.09 apart in
/// angle over an overlap of about the escalation, where the first's start moves
/// by a quarter of the zero. Along the first the overlap is open, and along the
/// second it is past the band: the box says what every member does.
#[test]
fn a_run_that_a_moving_start_leaves_open_is_read_along_the_other_line() {
    let from = (0.499_999_994_950_749_76, -6.065_953_415_215_277e-10);
    let ends = tilted(
        1.0,
        from,
        0.089_574_479_868_588_69,
        1.009_850_047_450_736_7e-8,
    );
    let mut pair = ends.map(|p| (p, [0.0; 3]));
    // The first's start, over ± 0.1388 of the zero.
    let reach = 0.1388e-9;
    pair[0] = ([-reach, 0.0, 0.0], [2.0 * reach, 0.0, 0.0]);
    let band = band(1e-9);
    for pair in [pair, turned(pair)] {
        for at in [0.0, 0.5, 1.0] {
            assert_eq!(runs(member(&pair, at), band), Some(true));
        }
        assert_eq!(runs(over(&pair), band), Some(true));
    }
}

/// **Two edges that leave one stored vertex opposite ways share no run**, though
/// they part by a millionth and their far ends each move by a tenth of the zero
/// up to a millimetre, which leaves either length of the overlap as wide as the
/// move. It lies between the two ends on the vertex, which are one point.
/// Whichever way either edge is stated, the box says what its members do.
#[test]
fn two_ends_on_one_vertex_bound_the_overlap_between_them() {
    fn at_a_vertex<T: geom::StoresFoot>(pair: [Point3<T>; 4], ways: [bool; 2]) -> Option<bool> {
        let band = band(1e-9);
        let [a0, a1, b0, b1] = pair;
        on_spans(((a0, a1), (b0, b1)), |a, b| {
            // An edge stated the other way starts at the vertex, or stops there.
            let end = |starts: bool| {
                if starts {
                    SpanEnd::Start
                } else {
                    SpanEnd::Stop
                }
            };
            let vertex = Point3::origin();
            let a = a.joined(end(ways[0]), vertex, band);
            let b = b.joined(end(ways[1]), vertex, band);
            let met = [meet(&a, &b, band), meet(&b, &a, band)];
            let [one, other] = met.map(|met| Some(met.ok()?.shares_a_run()));
            assert_eq!(one, other, "{ways:?}: the two orders");
            one
        })
    }
    let (origin, still, rise) = ([0.0; 3], [0.0; 3], 1e-6);
    for go in [1e-10, 1e-8, 1e-3] {
        let first = ([-1.0, 0.0, 0.0], [go, 0.0, 0.0]);
        let second = ([1.0, rise, 0.0], [go, go * rise, 0.0]);
        for ways in [[false, false], [false, true], [true, false], [true, true]] {
            let edge = |far, starts| {
                if starts {
                    [(origin, still), far]
                } else {
                    [far, (origin, still)]
                }
            };
            let ([a0, a1], [b0, b1]) = (edge(first, ways[0]), edge(second, ways[1]));
            let pair = [a0, a1, b0, b1];
            let what = format!("{ways:?}, moving by {go}");
            assert_eq!(at_a_vertex(member(&pair, 0.5), ways), Some(false), "{what}");
            assert_eq!(at_a_vertex(over(&pair), ways), Some(false), "{what}");
        }
    }
}

/// **An offset that some member has within the zero leaves a run open**,
/// though the tilt poses a crossing for every member.
#[test]
fn an_offset_open_over_the_box_leaves_a_run_open() {
    let still = [0.0; 3];
    let pair = [
        (
            [
                -0.585_358_015_347_597_9,
                -0.554_439_780_533_117_2,
                -0.771_724_086_349_116_6,
            ],
            still,
        ),
        (
            [
                -0.585_358_027_982_697_1,
                -0.554_439_776_426_285_7,
                -0.771_724_148_870_525,
            ],
            still,
        ),
        (
            [
                -0.585_358_025_889_090_4,
                -0.554_439_777_648_977_6,
                -0.771_724_138_822_638_2,
            ],
            [
                -2.022_414_945_107_197e-10,
                1.844_278_111_396_34e-11,
                6.116_817_209_596_472e-10,
            ],
        ),
        (
            [
                -0.590_228_199_632_562_7,
                -0.552_323_789_544_417,
                -0.795_811_416_273_593_6,
            ],
            [
                1.229_290_588_632_099e-10,
                1.751_472_775_079_837_6e-9,
                4.426_226_461_321_351e-10,
            ],
        ),
    ];
    let band = band(1e-9);
    for pair in [pair, turned(pair)] {
        assert_eq!(runs(member(&pair, 0.0), band), Some(true));
        assert_eq!(runs(over(&pair), band), None);
    }
}

/// **The longer of two tilted lines' overlaps is the run's**, whichever line
/// comes first: one is past the band here, and the other short of it.
#[test]
fn two_tilted_lines_run_in_either_order() {
    let from = (0.999_999_989_813_265_9, 5.352_621_274_951_981e-10);
    let (tilt, len) = (-0.117_574_690_014_554_42, 1.004_039_250_917_483_1e-8);
    let ends = tilted(1.0 - 0.078_32e-9, from, tilt, len).map(Point3::from_array);
    for pair in [ends, turned(ends)] {
        assert_eq!(runs(pair, band(1e-9)), Some(true));
    }
}

/// **"No run" is asked along both lines**: the pair above, whose second line
/// stops up to 0.06 of the zero sooner. Along the first the overlap is short of
/// the escalation at every member, and along the second a member has it past
/// and another short, so one runs and the other does not.
#[test]
fn an_overlap_open_along_one_line_alone_leaves_a_run_open() {
    let from = (0.999_999_989_813_265_9, 5.352_621_274_951_981e-10);
    let (tilt, len) = (-0.117_574_690_014_554_42_f64, 1.004_039_250_917_483_1e-8);
    let mut pair = tilted(1.0 - 0.078_32e-9, from, tilt, len).map(|p| (p, [0.0; 3]));
    let sooner = -0.06e-9;
    pair[3].1 = [sooner * tilt.cos(), sooner * tilt.sin(), 0.0];
    let band = band(1e-9);
    for pair in [pair, turned(pair)] {
        assert_eq!(runs(member(&pair, 0.0), band), Some(true));
        assert_ne!(runs(member(&pair, 1.0), band), Some(true));
        assert_eq!(runs(over(&pair), band), None);
    }
}

/// Two segments in a plane turned at random, overlapping by about the
/// escalation, `k` zeros, or by far more, within about the zero of each other at
/// one end of the overlap and up to a few zeros off at the other, whose ends each
/// move by up to a zero.
fn drawn(r: &mut fuzz::Rng, eps: f64, k: f64) -> Moving {
    let mut unit = || loop {
        let v = [0; 3].map(|_| r.range(-1.0, 1.0));
        let n = v.iter().map(|c| c * c).sum::<f64>().sqrt();
        if n > 0.1 && n < 1.0 {
            return v.map(|c| c / n);
        }
    };
    let (along, toward, moves) = (unit(), unit(), [0; 4].map(|_| unit()));
    let part: f64 = (0..3).map(|i| along[i] * toward[i]).sum();
    let across = [0, 1, 2].map(|i| toward[i] - part * along[i]);
    let n = across.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-3);
    let across = across.map(|c| c / n);

    let short = r.range(0.8, 1.2) * k * eps;
    let long = r.log_uniform(20.0 * eps, 1.0);
    let overlap = [short, long][r.below(2)];
    let (first, second) = (
        overlap + r.log_uniform(eps, 1.0),
        overlap + [0.0, r.log_uniform(eps, 1.0)][r.below(2)],
    );
    let off = r.range(-1.2, 1.2) * eps;
    let tilt = (r.range(-3.0, 3.0) * eps - off) / overlap;
    let ends = tilted(first, (first - overlap, off), tilt.clamp(-0.5, 0.5), second);
    let out = [0; 3].map(|_| r.range(-1.0, 1.0));
    let [a0, a1, b0, b1] = ends;
    let placed = |[x, y, _]: V| [0, 1, 2].map(|i| out[i] + along[i] * x + across[i] * y);
    let far = moves.map(|m| {
        let far = [0.0, r.log_uniform(1e-3, 1.0) * eps][r.below(2)];
        m.map(|c| c * far)
    });
    let [b0, b1] = if r.below(2) == 0 { [b0, b1] } else { [b1, b0] };
    let [a0, a1, b0, b1] = [a0, a1, b0, b1].map(placed);
    [(a0, far[0]), (a1, far[1]), (b0, far[2]), (b1, far[3])]
}

/// What [`meet`] says of a pair that shares a run, whole: its meetings, each by
/// where it is on either span, and its record. `None` where the log is left open.
fn run_told<T: geom::StoresFoot>(
    [a0, a1, b0, b1]: [Point3<T>; 4],
    band: Band,
) -> Option<Vec<String>> {
    let bracket = geom_core::k_stats::Bracket::open();
    let met = on_spans(((a0, a1), (b0, b1)), |a, b| meet(a, b, band));
    let log = bracket.finish();
    let met = met.ok().filter(|met| met.shares_a_run())?;
    if !log.escalations.is_empty() {
        return None;
    }
    let at = |hit: super::Hit<T>| match hit {
        super::Hit::End(end) => format!("{end:?}"),
        super::Hit::On { .. } => "inside".to_string(),
    };
    let points = met.points.iter();
    let points = points.map(|m| format!("{} {} {:?}", at(m.on_a), at(m.on_b), m.kind));
    let verdicts = log.verdicts.iter();
    let verdicts = verdicts.map(|v| format!("{} {:?}", v.predicate, v.sign));
    Some(points.chain(verdicts).collect())
}

/// **Whether two lines share a run is one answer of a box and of its
/// members**, over drawn pairs, in either order, at `K` of 10 and near the least a
/// band admits. A box may say nothing. **And a run is one run**: a box that leaves
/// nothing open lists its meetings and leaves its record as each member does,
/// whichever line, and whichever reading, showed the run to either.
#[test]
fn a_box_and_its_members_agree_on_a_run() {
    let mut r = fuzz::start("no_run_over_a_box");
    for (eps, k) in [(1e-9, 10.0), (1e-6, 10.0), (1.37e-12, 10.0), (1e-9, 2.1)] {
        let band = band_at(eps, k);
        for _ in 0..fuzz::scaled(3_000) {
            let drawn = drawn(&mut r, eps, k);
            for (order, pair) in [("as given", drawn), ("swapped", turned(drawn))] {
                let what = || format!("{order}, at {eps}, K {k}: {pair:?}, {}", fuzz::replay());
                let Some(boxed) = runs(over(&pair), band) else {
                    continue;
                };
                let told = run_told(over(&pair), band);
                for at in [0.0, 0.25, 0.5, 0.75, 1.0] {
                    let one = runs(member(&pair, at), band);
                    assert!(
                        one.is_none_or(|one| one == boxed),
                        "the box says {boxed}, its member at {at} {one:?}: {}",
                        what()
                    );
                    if let (Some(told), Some(one)) = (&told, run_told(member(&pair, at), band)) {
                        assert_eq!(*told, one, "the member at {at}: {}", what());
                    }
                }
            }
        }
    }
}

/// **A crossing along one line can be a run along the other**, where `K` is under
/// `√5`: the two edges here part along the first, and a member runs along the
/// second. Red where a pose that parts inside the overlap does not ask.
#[test]
fn a_crossing_along_one_line_asks_whether_a_member_runs_along_the_other() {
    let band = band_at(1e-9, 2.1);
    let still = [0.0; 3];
    let pair = [
        ([-3.047_398_282_931_218e-9, 0.0, 0.0], still),
        (
            [3.151_726_085_307_539e-9, 0.0, 0.0],
            [-4.789_628_033_367_184e-11, 0.0, 0.0],
        ),
        (
            [
                -1.030_614_781_610_873_3e-9,
                -2.823_473_991_341_574_6e-9,
                0.0,
            ],
            still,
        ),
        (
            [2.401_198_467_756_302e-9, 6.578_327_366_081_735e-9, 0.0],
            still,
        ),
    ];
    for pair in [pair, turned(pair)] {
        assert_eq!(runs(member(&pair, 0.0), band), Some(false));
        assert_eq!(runs(member(&pair, 1.0), band), Some(true));
        assert_eq!(runs(over(&pair), band), None);
    }
}

/// **A box that holds a run is not refused for good on its direction**: a span of
/// 13 zeros along a longer one, whose start moves by two zeros with one symbol.
/// Every member runs, and so does the box or it is left to a split. Red where the
/// direction is read over how far the spans reach from the overlap's middle.
#[test]
fn a_short_run_over_a_box_is_not_refused_on_its_direction() {
    use geom_core::Sym;
    use geom_core::sym::{ParamSymbol, SymBudget, SymRetry, SymRules, with_session_retry};
    let band = band(1e-9);
    let ends = [
        [
            26.909_269_892_988_586,
            -11.543_543_210_272_189,
            -6.529_762_969_657_334,
        ],
        [
            26.909_269_890_010_563,
            -11.543_543_202_967_086,
            -6.529_762_959_453_190_5,
        ],
        [
            26.909_269_890_054_443,
            -11.543_543_202_889_916,
            -6.529_762_959_497_329,
        ],
        [
            26.909_269_892_962_67,
            -11.543_543_210_350_732,
            -6.529_762_969_650_204,
        ],
    ];
    let go = [
        4.498_179_125_223_615_5e-10,
        -1.153_971_429_961_115_1e-9,
        -1.570_354_668_349_645_6e-9,
    ];
    let still = [0.0; 3];
    let pair = [
        (ends[0], still),
        (ends[1], still),
        (ends[2], go),
        (ends[3], still),
    ];
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let boxed = |pair: &Moving, lo: f64, hi: f64| {
        let read = || {
            let over = Interval::from_bounds(lo, hi);
            let s = Sym::param_over(ParamSymbol::new(1), over, lo, hi);
            let [a0, a1, b0, b1] = pair.map(|(from, go)| {
                let at = |i: usize| Sym::from_f64(from[i]) + Sym::from_f64(go[i]) * s;
                Point3::from_array([at(0), at(1), at(2)])
            });
            on_spans(((a0, a1), (b0, b1)), |a, b| {
                let met = meet(a, b, band).map(|met| met.shares_a_run());
                met.map_err(|refused| refused.fault)
            })
        };
        with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), read).0
    };
    for pair in [pair, turned(pair)] {
        for at in [0.0, 0.5, 1.0] {
            assert_eq!(runs(member(&pair, at), band), Some(true));
        }
        assert_eq!(boxed(&pair, 0.4375, 0.5625), Ok(true), "its middle eighth");
        match boxed(&pair, 0.0, 1.0) {
            Ok(run) => assert!(run, "the whole box"),
            Err(super::MeetFault::Escalated(open)) => assert!(!open.terminal_sliver, "{open:?}"),
            Err(other) => panic!("{other:?}"),
        }
    }
}

/// **A refusal is final only where no smaller box runs**: where a run is left
/// open, the pose refuses by that and leaves nothing on its log that says that
/// no split answers, though the tilt, an offset or the direction may lie wholly
/// in the band. Over drawn pairs.
#[test]
fn a_run_left_open_leaves_no_final_reading_beside_it() {
    type Boxed<'a> = super::Span<'a, Interval>;
    let mut r = fuzz::start("a_run_left_open_is_not_final");
    let band = band(1e-9);
    for _ in 0..fuzz::scaled(2_000) {
        let pair = drawn(&mut r, 1e-9, 10.0);
        let [a0, a1, b0, b1] = over(&pair);
        let read = |a: &Boxed<'_>, b: &Boxed<'_>| {
            super::pose::run_left_open(a, b, band)?;
            let bracket = geom_core::k_stats::Bracket::open();
            let refused = super::pose::pose(a, b, band).is_err();
            refused.then(|| bracket.finish().escalations)
        };
        let log = on_spans(((a0, a1), (b0, b1)), read);
        let last = log.iter().flatten().find(|e| e.source.terminal_sliver);
        assert!(last.is_none(), "{pair:?}: {last:?}, {}", fuzz::replay());
    }
}

/// What the pose says, and what an answer of it leaves on the record: its
/// verdicts, and the questions it left open.
type Told = (String, Option<(Vec<String>, Vec<String>)>);

fn told<T: geom::StoresFoot>([a0, a1, b0, b1]: [Point3<T>; 4], band: Band) -> Told {
    use super::Pose;
    let bracket = geom_core::k_stats::Bracket::open();
    let pose = on_spans(((a0, a1), (b0, b1)), |a, b| super::pose::pose(a, b, band));
    let log = bracket.finish();
    let said = match pose {
        Ok(Pose::Run { sense, .. }) => format!("a run, {sense:?}"),
        Ok(Pose::Coincident { sense, .. }) => format!("one line, {sense:?}"),
        Ok(Pose::Apart) => "apart".to_string(),
        Ok(Pose::Generic(at)) => format!("crossing at {}", at.len()),
        Ok(Pose::Tangent(_)) => "a touch".to_string(),
        Err(_) => return ("refused".to_string(), None),
    };
    let verdicts = log.verdicts.iter();
    let mut verdicts: Vec<_> = verdicts
        .map(|v| format!("{} {:?}", v.predicate, v.sign))
        .collect();
    let open = log.escalations.iter();
    let mut open: Vec<_> = open.map(|e| e.source.predicate.to_string()).collect();
    verdicts.sort();
    open.sort();
    (said, Some((verdicts, open)))
}

/// **Which edge comes first chooses neither the pose nor its record**: over
/// drawn pairs about the escalation and at any angle, at `f64` and over a box, a
/// pair is refused in both orders or in neither, and answered alike. Red where a
/// line is read alone: for its overlap, its tilt or its middle.
#[test]
fn either_order_gives_one_pose_and_one_record() {
    let mut r = fuzz::start("either_order_gives_one_pose");
    for eps in [1e-9, 1.37e-12] {
        let band = band(eps);
        for k in 0..fuzz::scaled(200) {
            let pair: Moving = if k % 2 == 0 {
                drawn(&mut r, eps, 10.0)
            } else {
                let (_, a, b) = super::lines_beside_rows::draw(&mut r, eps);
                let reach = r.log_uniform(1e-3, 3.0) * eps;
                [a.0, a.1, b.0, b.1].map(|p| {
                    let go = [0; 3].map(|_| [0.0, r.range(-1.0, 1.0) * reach][r.below(2)]);
                    (p, go)
                })
            };
            let swapped = turned(pair);
            let (one, other) = (member(&pair, 0.0), member(&swapped, 0.0));
            let (one, other) = (told(one, band), told(other, band));
            assert_eq!(one, other, "{pair:?}, {}", fuzz::replay());
            let (one, other) = (told(over(&pair), band), told(over(&swapped), band));
            assert_eq!(one, other, "the box of {pair:?}, {}", fuzz::replay());
        }
    }
}

/// **Two lines that pass within the zero at an end meet there, whichever comes
/// first**: their closest pair is a point on each, and each edge is asked with its
/// own. Here the first's is its stop, to within the zero, and the second's is
/// inside the second, 0.6 of the zero from it and past the zero from that stop.
/// Red where both edges are asked with one of the two points. As stated, and two
/// that a draw found; at `f64`, and over a box that moves the second across the
/// first by a hundredth of the zero.
#[test]
fn two_lines_that_pass_at_an_end_meet_there_in_either_order() {
    let eps = 1e-9;
    let (sin, cos) = 1.15_f64.sin_cos();
    let (at, up) = (1.0 + 0.97 * eps, 0.6 * eps);
    let stated = [
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [at - 0.5 * cos, -0.5 * sin, up],
        [at + 0.5 * cos, 0.5 * sin, up],
    ];
    let drawn = [
        [
            [
                0.911_418_457_621_664_6,
                -1.669_747_689_151_816_6,
                -0.670_335_097_192_227_5,
            ],
            [
                0.927_510_009_905_601_1,
                -1.674_915_549_395_396,
                -0.677_328_565_493_569_8,
            ],
            [
                0.927_510_009_710_923_5,
                -1.674_915_548_352_816,
                -0.677_328_565_853_389_7,
            ],
            [
                0.802_545_476_959_780_1,
                0.035_723_683_442_835_83,
                -3.094_114_395_721_836,
            ],
        ],
        [
            [
                -0.415_832_428_902_339_73,
                -1.711_736_254_903_452,
                -1.770_599_702_607_689_6,
            ],
            [
                -0.361_578_579_227_389_4,
                -1.614_071_444_280_018_1,
                -1.837_193_147_924_623_5,
            ],
            [
                -0.508_795_766_654_156_6,
                -1.681_238_893_261_148,
                -1.911_445_771_027_602_7,
            ],
            [
                0.182_890_472_182_534_3,
                -1.365_658_892_232_21,
                -1.562_576_745_054_447_2,
            ],
        ],
    ];
    let band = band(eps);
    let ends = |pair: [Point3<f64>; 4]| {
        let [a0, a1, b0, b1] = pair;
        let met = on_spans(((a0, a1), (b0, b1)), |a, b| meet(a, b, band)).unwrap();
        let [m] = met.points[..] else {
            panic!("{:?}", met.points);
        };
        assert!(met.shared.is_none());
        [m.on_a, m.on_b].map(|hit| match hit {
            super::Hit::End(end) => Some(end),
            super::Hit::On { .. } => None,
        })
    };
    for pair in [stated, drawn[0], drawn[1]] {
        let plain = pair.map(Point3::from_array);
        let ([a, b], [q, p]) = (ends(plain), ends(turned(plain)));
        assert_eq!([a, b], [p, q], "{pair:?}: the two orders");
        assert!(a.is_some() || b.is_some(), "{pair:?}: at an end of one");
    }
    let go = [0.0, 0.0, 0.01 * eps];
    let [a0, a1, b0, b1] = stated;
    let moving: Moving = [(a0, [0.0; 3]), (a1, [0.0; 3]), (b0, go), (b1, go)];
    for pair in [moving, turned(moving)] {
        let [a0, a1, b0, b1] = over(&pair);
        let met = on_spans(((a0, a1), (b0, b1)), |a, b| meet(a, b, band));
        assert_eq!(met.unwrap().points.len(), 1, "over the box");
    }
}
