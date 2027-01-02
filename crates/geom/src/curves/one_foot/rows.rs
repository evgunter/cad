//! The one foot ([`super::search`], [`super::StoresFoot`]) against
//! feet known exactly: the enclosure it proves holds the exact foot, and
//! a dual's foot is its base's.

use geom_core::{Band, Dual64, DualInterval, Interval, Point3, Vec3};

use super::{FootSearch, StoresFoot, search};
use crate::Curve3;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

/// The unit circle about the origin in the `xy` plane, `t` its angle
/// from `x`.
fn unit_circle() -> Curve3<f64> {
    Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    )
}

/// `C(t) = (3t, t³, 0)`, a cubic whose control points are exact.
fn cubic() -> Curve3<f64> {
    let knots =
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
            .unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            knots,
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(2.0, 0.0, 0.0),
                Point3::new(3.0, 1.0, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap(),
    ))
}

/// A carrier, a point, a seed, and the exact foot as the closed
/// interval of `f64`s that holds it.
struct Case {
    what: &'static str,
    carrier: Curve3<f64>,
    q: Point3<f64>,
    seed: f64,
    exact: (f64, f64),
}

fn cases() -> Vec<Case> {
    use core::f64::consts::FRAC_PI_4;
    // π/4 = 0.785398163397448309…, above the constant and below its next
    // float.
    vec![
        Case {
            what: "a line",
            carrier: Curve3::Line(crate::Line {
                origin: Point3::origin(),
                dir: crate::stated_direction(Vec3::unit_x()),
            }),
            q: Point3::new(0.375, 2.0, 0.0),
            seed: 0.9,
            exact: (0.375, 0.375),
        },
        Case {
            what: "a circle",
            carrier: unit_circle(),
            q: Point3::new(1.5, 1.5, 0.0),
            seed: 0.2,
            exact: (FRAC_PI_4, FRAC_PI_4.next_up()),
        },
        // The point stands 0.125 along the normal `(−0.75, 3)` from
        // `C(1/2) = (1.5, 0.125)`, so the residual is zero there exactly.
        Case {
            what: "a cubic",
            carrier: cubic(),
            q: Point3::new(1.40625, 0.5, 0.0),
            seed: 0.3,
            exact: (0.5, 0.5),
        },
        // A point a micrometre from the circle's centre: the residual
        // `−δ·sin t` falls at `δ` per radian, a shallow root. Gauss–Newton
        // moves by `δ` a step there, so the seed is the caller's, near.
        Case {
            what: "a near-tangent foot",
            carrier: unit_circle(),
            q: Point3::new(1e-6, 0.0, 0.0),
            seed: 1e-3,
            exact: (0.0, 0.0),
        },
    ]
}

/// The search over `case` at `V`, with the carrier's speed bound.
fn searched<V: StoresFoot + geom_core::Decide<Value = V>>(case: &Case) -> (FootSearch, f64)
where
    Curve3<V>: Clone,
{
    let carrier: Curve3<V> = case.carrier.fixture_at(geom_core::lift::Embed);
    let q = case
        .q
        .map(|x| geom_core::lift::Lift::<f64, V>::of(&geom_core::lift::Embed, x));
    let found = super::with_reads(&carrier, |reads| {
        search(
            reads,
            q,
            case.seed,
            None,
            band(),
            geom_core::tolerance::SESSION_BOX_EXTENT,
        )
    });
    let speed_hi = |a: f64, b: f64| carrier.speed_hi_between_at(a, b).unasked_ends().unwrap().1;
    let speed = match found {
        FootSearch::Root(found) => speed_hi(found.bracket().0, found.bracket().1),
        _ => f64::NAN,
    };
    (found, speed)
}

/// **The admitted foot's enclosure holds the exact foot**, at `f64` and
/// at `Interval`, on a line, a circle, a cubic and a shallow root, and
/// the door admits its candidate with the enclosure's length along the
/// carrier. The exact-oracle rows on rational quadratics
/// (`geom/tests/curves/one_foot_exact.rs`) and the shallow table
/// (`exact_rows`) hold the search's mutants
/// (`ONE_FOOT_MUTANT`, [`super::MUTANT_SITES`]).
#[test]
fn the_admitted_foots_enclosure_holds_the_exact_foot() {
    fn at<V: StoresFoot + geom_core::Decide<Value = V>>(case: &Case, scalar: &str)
    where
        Curve3<V>: Clone,
    {
        let (found, speed_hi) = searched::<V>(case);
        let FootSearch::Root(found) = found else {
            panic!("{} at {scalar}: no enclosure: {found:?}", case.what);
        };
        let (lo, hi) = found.bracket();
        // A steep bracket claims the root to the pose's rounding lever, a
        // shallow or proved one exactly.
        let slack = match found.posed() {
            super::Posed::Steep => {
                geom_core::SHORT_CHAIN_ULPS * geom_core::UNIT_ROUNDOFF * found.lever() / speed_hi
            }
            super::Posed::Shallow | super::Posed::Proved => 0.0,
        };
        let holds = |(lo, hi): (f64, f64)| lo - slack <= case.exact.0 && case.exact.1 <= hi + slack;
        assert!(
            holds((lo, hi)),
            "{} at {scalar}: [{lo:e}, {hi:e}] holds {:?}",
            case.what,
            case.exact
        );
        assert!(
            lo <= found.candidate() && found.candidate() <= hi,
            "{} at {scalar}: the candidate is the bracket's",
            case.what
        );
        assert!(
            found.reach() >= (hi - lo) * speed_hi,
            "{} at {scalar}: the reach is the bracket's length",
            case.what
        );
        let carrier: Curve3<V> = case.carrier.fixture_at(geom_core::lift::Embed);
        let q = case
            .q
            .map(|x| geom_core::lift::Lift::<f64, V>::of(&geom_core::lift::Embed, x));
        let jet = |t: V| {
            let (c, d1) = carrier.ders1(t);
            (c, d1, carrier.deriv2(t))
        };
        let admitted = V::store_foot(&found, q, &jet, &jet, band());
        assert!(
            matches!(admitted, Ok((_, reach)) if reach.along() == Some(geom_core::solved::Reach::metres(found.reach()))),
            "{} at {scalar}: admitted with the enclosure's reach: {admitted:?}",
            case.what
        );
    }
    for case in cases() {
        at::<f64>(&case, "f64");
        at::<Interval>(&case, "Interval");
    }
}

/// **A dual's foot is its base's, bit for bit, with the root's
/// tangent**: on the cubic, with the point's `x` the one varied, the
/// foot read at `Dual64` and at `Dual<Interval>` is the one read at
/// `f64` and at `Interval` on the value channel, and its tangent is
/// `dt/dx = −(∂g/∂x)/g′ = −3 / (3·0.375 − 9.5625)`, from
/// `g = C′·(q − C)`: no tangent is set to zero. Red where the dual side
/// re-enters the base's value with a zero tangent, or solves its own.
#[test]
fn a_dual_foot_is_its_bases_bit_for_bit() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Dual, Dual64, DualInterval};
    let base = cubic();
    let q = Point3::new(1.40625, 0.5, 0.0);
    let want = -3.0 / (3.0 * 0.375 - 9.5625);
    let at_f64 = base.foot(q, 0.3, band()).seed();
    let lift = |x: f64| Dual64::constant(x);
    let dual = base.fixture_at(geom_core::lift::Stated(&lift));
    let qd = Point3::new(Dual64::variable(q.x), lift(q.y), lift(q.z));
    let t = dual.foot(qd, lift(0.3), band()).seed();
    assert_eq!(
        t.value.to_bits(),
        at_f64.to_bits(),
        "Dual64's value is f64's"
    );
    assert!(
        (t.deriv - want).abs() < 1e-9,
        "Dual64's tangent is the root's: {} against {want}",
        t.deriv
    );
    let point = |x: f64| Interval::from_bounds(x, x);
    let ibase: Curve3<Interval> = base.fixture_at(geom_core::lift::Embed);
    let qi = q.map(point);
    let at_interval = ibase.foot(qi, point(0.3), band()).seed();
    let ilift = |x: f64| DualInterval::still(point(x));
    let idual = base.fixture_at(geom_core::lift::Stated(&ilift));
    let qid = Point3::new(Dual::new(point(q.x), point(1.0)), ilift(q.y), ilift(q.z));
    let ti = idual.foot(qid, ilift(0.3), band()).seed();
    assert!(
        ti.value.lo().to_bits() == at_interval.lo().to_bits()
            && ti.value.hi().to_bits() == at_interval.hi().to_bits(),
        "Dual<Interval>'s value is Interval's: {:?} against {at_interval:?}",
        ti.value
    );
    assert!(
        ti.deriv.lo() <= want && want <= ti.deriv.hi() && ti.deriv.hi() - ti.deriv.lo() < 1e-6,
        "Dual<Interval>'s tangent encloses the root's: {:?}",
        ti.deriv
    );
}

/// **The search's route is off the verdict log** (ledger row F55): at
/// `f64` and at `Interval`, over every case, the search records no
/// verdict of its own on the enclosing log and still finds its foot,
/// where its route run outside the scope records some (`proved` at
/// `Interval`, `FootRead::Bracket`). Red where the search's route runs
/// on the log. It pins the verdicts' half of the scope alone: no route
/// leaves an escalation live today, so a search read under plain
/// `unlogged` passes it too (ledger row F55).
#[test]
fn the_searchs_route_is_off_the_verdict_log() {
    fn route(log: &geom_core::k_stats::Recorded) -> Vec<geom_core::Predicate> {
        let names = log.verdicts.iter().map(|v| v.predicate);
        names
            .filter(|&p| <crate::FootRead as geom_core::Decision>::of(p).is_some())
            .collect()
    }
    fn at<V: StoresFoot + geom_core::Decide<Value = V>>(case: &Case, scalar: &str) -> usize
    where
        Curve3<V>: Clone,
    {
        let ((found, _), log) = geom_core::k_stats::detached(|| searched::<V>(case));
        assert!(
            matches!(found, FootSearch::Root(_)),
            "{} at {scalar}: no enclosure: {found:?}",
            case.what
        );
        assert_eq!(
            route(log.recorded()),
            Vec::<geom_core::Predicate>::new(),
            "{} at {scalar}",
            case.what
        );
        if !matches!(V::WITNESS, geom_core::Witness::Exact) {
            return 0;
        }
        let carrier: Curve3<V> = case.carrier.fixture_at(geom_core::lift::Embed);
        let q = case
            .q
            .map(|x| geom_core::lift::Lift::<f64, V>::of(&geom_core::lift::Embed, x));
        let FootSearch::Root(found) = found else {
            unreachable!()
        };
        let (_, bare) = geom_core::k_stats::detached(|| {
            super::with_reads(&carrier, |reads| {
                super::proved(reads, q, found.candidate(), None)
            })
        });
        route(bare.recorded()).len()
    }
    let mut proved = 0;
    for case in cases() {
        at::<f64>(&case, "f64");
        proved += at::<Interval>(&case, "Interval");
    }
    assert!(proved > 0, "the route outside the scope records nothing");
}

/// A clamped cubic of `n` control points on `at`, weights `w`.
fn spline(n: usize, at: impl Fn(f64) -> [f64; 3], w: impl Fn(usize) -> f64) -> Curve3<f64> {
    let mut knots = vec![0.0; 3];
    #[allow(clippy::cast_precision_loss)]
    knots.extend((0..=n - 3).map(|i| i as f64));
    #[allow(clippy::cast_precision_loss)]
    knots.extend([(n - 3) as f64; 3]);
    #[allow(clippy::cast_precision_loss)]
    let control = (0..n)
        .map(|i| at(i as f64))
        .map(|[x, y, z]| Point3::new(x, y, z));
    Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
            control.collect(),
            (0..n).map(w).collect(),
        )
        .unwrap(),
    ))
}

/// A closed wobbling loop of nine knots, `centre` off the origin.
fn periodic(centre: f64) -> Curve3<f64> {
    let n = 9;
    let points = (0..n).map(|i| {
        let a = core::f64::consts::TAU * f64::from(i) / f64::from(n);
        Point3::new(centre + 2.0 * a.cos(), a.sin(), 0.3 * (2.0 * a).cos())
    });
    let loop_ = crate::PeriodicNurbs3::new(
        3,
        (0..n).map(f64::from).collect(),
        points.collect(),
        f64::from(n),
    );
    Curve3::Periodic(std::sync::Arc::new(loop_.unwrap()))
}

/// **Many feet on one spline read its net no more than one does**: from
/// a fresh carrier each, eight feet along it take the restrictions the
/// first takes, and the same eight again cut no knot span into its speed
/// pieces that the first eight cut, at `f64`, at
/// `Interval` and at a dual over each, on a clamped spline of uneven
/// weights and on a periodic one. Over `f64` the first takes its
/// carrier's one cover, which its rounding scale is read off; over
/// `Interval`, where a bracket is proved, no foot takes one. Red where
/// the scale is not held with the carrier, or at a dual the value view
/// that holds it.
#[test]
fn many_feet_on_a_spline_read_its_net_no_more_than_one() {
    use crate::curves::nurbs::speed_cuts;
    use geom_core::spline::restrictions;
    fn at<V: StoresFoot>(make: &dyn Fn() -> Curve3<f64>, covers: bool, what: &str) {
        let v = |x: f64| geom_core::lift::Lift::<f64, V>::of(&geom_core::lift::Embed, x);
        let stated = make();
        let (lo, hi) = stated.domain();
        let feet = |count: u32| {
            let carrier: Curve3<V> = make().fixture_at(geom_core::lift::Embed);
            let on = |k: u32| lo + (hi - lo) * (f64::from(k % 8) + 0.5) / 8.0;
            let (restricted, (cut, ())) = restrictions::taken_by(|| {
                speed_cuts::taken_by(|| {
                    for k in 0..count {
                        let t = on(k);
                        let q = stated.eval(t).map(|x| x + 1e-3);
                        let foot = carrier.settle_foot(
                            q.map(v),
                            v(t + 1e-3),
                            None,
                            band(),
                            geom_core::tolerance::SESSION_BOX_EXTENT,
                        );
                        assert!(
                            matches!(foot, Ok(super::Settled::Admitted { .. })),
                            "{what}, foot {k}: {foot:?}"
                        );
                    }
                })
            });
            (restricted, cut)
        };
        let (one, many, again) = (feet(1), feet(8), feet(16));
        assert_eq!(
            many.0, one.0,
            "{what}: the restrictions of eight feet, and of one"
        );
        assert_eq!(
            again, many,
            "{what}: the restrictions and the speed cuts of eight feet read twice, and once"
        );
        assert!(one.1 > 0, "{what}: the count sees a foot's speed bound");
        let carrier: Curve3<V> = make().fixture_at(geom_core::lift::Embed);
        let (covered, _) =
            restrictions::taken_by(|| carrier.value_view().cover_over_at(lo, hi).unwrap());
        assert!(covered > 0, "{what}: the count sees a cover's restrictions");
        assert_eq!(
            one.0 >= covered,
            covers,
            "{what}: one foot took {} restrictions, a cover {covered}",
            one.0
        );
    }
    let clamped = || {
        spline(
            9,
            |s| [s, (0.7 * s).sin(), 0.1 * s],
            |i| [1.0, 2.5, 0.4][i % 3],
        )
    };
    at::<f64>(&clamped, true, "clamped, f64");
    at::<Interval>(&clamped, false, "clamped, Interval");
    at::<Dual64>(&clamped, true, "clamped, Dual64");
    at::<DualInterval>(&clamped, false, "clamped, DualInterval");
    let looped = || periodic(0.0);
    at::<f64>(&looped, true, "periodic, f64");
    at::<Interval>(&looped, false, "periodic, Interval");
    at::<Dual64>(&looped, true, "periodic, Dual64");
    at::<DualInterval>(&looped, false, "periodic, DualInterval");
}

/// The scale `carrier`'s search reads ([`super::Reads::far`]).
fn scale<V: geom_core::Decide<Value = V>>(carrier: &Curve3<V>, at: f64) -> f64 {
    super::with_reads(carrier, |reads| (reads.far)(at, at.next_up()))
}

/// A line of twelve control points, the seventh a kilometre off at a
/// weight of `1e-4`: a sharp bend the curve stands far short of.
fn sharp_bend() -> Curve3<f64> {
    spline(
        12,
        |s| [s, if s == 6.0 { -1000.0 } else { 0.0 }, 0.0],
        |i| if i == 6 { 1e-4 } else { 1.0 },
    )
}

/// **A spline's rounding scale is its cover's**: bit for bit the largest
/// coordinate of the carrier's cover over its whole domain, on the first
/// read and on a later one at another bracket, on splines of uneven
/// weights, far from the origin and at a sharp bend, and on a periodic
/// loop and the loop run back. Red where the scale is read off another
/// region, or over the bracket.
#[test]
fn a_splines_rounding_scale_is_its_whole_covers_largest_coordinate() {
    let wavy = |o: f64| move |s: f64| [s - o, (0.7 * s).sin() + o, 0.1 * s];
    let uneven = |i: usize| [1.0, 40.0, 0.02][i % 3];
    let around = periodic(900.0);
    let Curve3::Periodic(p) = &around else {
        unreachable!("the fixture is a periodic loop")
    };
    let back = Curve3::Periodic(std::sync::Arc::new(p.reversed()));
    for (carrier, what) in [
        (spline(12, wavy(0.0), uneven), "uneven weights"),
        (spline(12, wavy(900.0), uneven), "far from the origin"),
        (sharp_bend(), "a sharp bend"),
        (around, "a periodic loop"),
        (back, "a periodic loop run back"),
    ] {
        let (lo, hi) = carrier.domain();
        let (a, b) = carrier
            .cover_over_at(lo, hi)
            .unwrap()
            .box_in(&crate::cover::BoxAxes::World);
        let largest = [a.x, a.y, a.z, b.x, b.y, b.z]
            .into_iter()
            .fold(0.0, |m: f64, x| m.max(x.abs()));
        for at in [lo, geom_core::bracket_mid((lo, hi))] {
            assert_eq!(
                scale(&carrier, at).to_bits(),
                largest.to_bits(),
                "{what}, the bracket at {at}: {} for {largest}",
                scale(&carrier, at)
            );
        }
    }
}

/// **A light, far control point leaves its curve's feet posed steep**: on
/// a sharp bend whose net reaches a kilometre and whose curve stands
/// within twelve metres, the residual rounds at the curve's own scale,
/// and the foot is two adjacent floats, read as real numbers. Red where
/// the scale is the net's, which poses it shallow with a reach some 1e7
/// times longer.
#[test]
fn a_light_far_control_point_leaves_its_curves_feet_steep() {
    let carrier = sharp_bend();
    let (t, gap) = (2.3, 1e-3);
    assert!(
        scale(&carrier, t) < 12.0,
        "the curve stands within twelve metres"
    );
    let p = carrier.eval(t);
    let q = Point3::new(p.x, p.y + gap, p.z + gap);
    let found = super::with_reads(&carrier, |reads| {
        let reach = geom_core::tolerance::SESSION_BOX_EXTENT;
        search(reads, q, t + 1e-3, None, band(), reach)
    });
    let FootSearch::Root(found) = found else {
        panic!("the search encloses a root: {found:?}");
    };
    assert_eq!(found.posed(), super::Posed::Steep, "{found:?}");
    let (lo, hi) = found.bracket();
    assert_eq!(hi, lo.next_up(), "two adjacent floats");
}

/// **A searched place is drawn anew on a smaller box, so a box is final only
/// where no part of it decides.** A point 9 to 10.6 ε past a feature on a
/// line, its foot drawn from the middle of its box, 9.8 ε past, within 1.9 ε.
/// The part from 10.4 to 10.6 ε draws its own, at 10.5 ε, and decides. A box
/// cut in halves until each part decides or is final then decides every part
/// that stands clear past the band, ends within a few cuts of each edge, and
/// calls no part final that holds a member past it. Before the feature it is
/// the mirror, and the claim that the place stays short of the feature fails
/// where the sign is past it.
///
/// Red where the length drawn is taken to stay as the box shrinks: the whole
/// box is final at both signs and under the claim.
#[test]
fn a_searched_place_is_final_only_where_no_part_of_its_box_decides() {
    use geom_core::k_stats::decide_bound_reaching;
    use geom_core::solved::decide_reaching_signed;
    use geom_core::test_support::StandIn;
    use geom_core::{Margin, Real as _, UnitVec3};

    let line = Curve3::<Interval>::Line(crate::Line {
        origin: Point3::origin(),
        dir: UnitVec3::exact_x(),
    });
    // The two answers about a point `lo` to `hi` ε past the feature at 0.5, up
    // the line or down it: `Ok` where decided, and else whether it is final.
    let read = |side: f64, lo: f64, hi: f64| {
        let ends = [lo, hi].map(|e| 0.5 + side * e * ZERO);
        let q = Point3::new(
            Interval::from_bounds(ends[0].min(ends[1]), ends[0].max(ends[1])),
            Interval::from_f64(0.3),
            Interval::zero(),
        );
        let found = super::with_reads(&line, |reads| search(reads, q, 0.5, None, band(), 1e3));
        let FootSearch::Root(found) = found else {
            panic!("a line has a foot: {found:?}");
        };
        let at = |s| (line.ders1(s).0, line.ders1(s).1, line.deriv2(s));
        let (t, bound) = super::admit::<Interval>(&found, q, &at, band()).unwrap();
        let past = t - Interval::from_f64(0.5);
        let sign = decide_reaching_signed(StandIn::Reading, past, bound.along(), band())
            .map(|_| ())
            .map_err(|e| e.terminal_sliver);
        let short = if side > 0.0 { -past } else { past };
        let claim =
            decide_bound_reaching(StandIn::Reading, Margin::of(short), bound.along(), band())
                .map(|_| ())
                .map_err(|e| e.erased().terminal_sliver);
        [sign, claim]
    };
    for side in [1.0, -1.0] {
        assert_eq!(read(side, 9.0, 10.6), [Err(false); 2], "the whole");
        assert_eq!(read(side, 10.4, 10.6), [Ok(()); 2], "a part of it");
        for asked in 0..2 {
            let (mut parts, mut leaves, mut decided) = (vec![(9.0, 10.6, 0)], 0, 0.0);
            while let Some((lo, hi, cuts)) = parts.pop() {
                match read(side, lo, hi)[asked] {
                    Ok(()) => decided += hi - lo,
                    Err(true) => assert!(hi < 10.0, "[{lo}, {hi}] is final past the band"),
                    Err(false) if cuts < 8 => {
                        let mid = f64::midpoint(lo, hi);
                        parts.extend([(lo, mid, cuts + 1), (mid, hi, cuts + 1)]);
                        continue;
                    }
                    Err(false) => {}
                }
                leaves += 1;
            }
            assert!(decided > 0.58, "{decided} of the 0.6 ε past the band");
            assert!(leaves < 24, "{leaves} leaves");
        }
    }
}

/// [`super::proved`] of `case`'s foot at `Interval`, the point's `x` moving
/// `half` either way, from `t` and under `hold`: what it found, and how many
/// places the carrier was read at.
fn proved_over(
    case: &Case,
    half: f64,
    t: f64,
    hold: Option<(f64, f64)>,
) -> (FootSearch, usize, impl Fn(f64) -> Interval) {
    use geom_core::Real;
    let carrier: Curve3<Interval> = case.carrier.fixture_at(geom_core::lift::Embed);
    let point = Interval::from_f64;
    let q = Point3::new(
        Interval::from_bounds(case.q.x - half, case.q.x + half),
        point(case.q.y),
        point(case.q.z),
    );
    let read = core::cell::Cell::new(0);
    let found = super::with_reads(&carrier, |reads| {
        let jet = |s: f64| {
            read.set(read.get() + 1);
            (reads.jet)(s)
        };
        let counted = super::Reads {
            jet: &jet,
            ..*reads
        };
        super::proved(&counted, q, t, hold)
    });
    let residual = move |s: f64| super::with_reads(&carrier, |r| super::residual_at(r, q, s));
    (found, read.get(), residual)
}

/// **The first bracket about `t` whose sign change is proved, every width tried in
/// turn**, and whether the residual falls through it: what the search has to find, held
/// to `hold`.
fn first_proved(
    residual: &impl Fn(f64) -> Interval,
    t: f64,
    hold: Option<(f64, f64)>,
) -> Option<(usize, (f64, f64), bool)> {
    use geom_core::test_support::RawEnds as _;
    let clamp = |t: f64| hold.map_or(t, |(lo, hi)| t.clamp(lo, hi));
    (0..super::BRACKET_TRIES).find_map(|w| {
        let half = super::half_width(t, w);
        let (a, b) = (clamp(t - half), clamp(t + half));
        let at_a = residual(a);
        (a < b && (at_a * residual(b)).hi() < 0.0).then(|| (w, (a, b), at_a.lo() > 0.0))
    })
}

/// **A moving point's bracket is the narrowest that is proved, and is found
/// in a few reads whatever its width**, on a carrier whose rates have closed
/// forms: over boxes of the point's `x` from no width to half a unit, the
/// bracket is no wider than the first that is proved of every width in turn
/// about the candidate, and the reads are the bisection's ([`super::REFINE_STEPS`]) and a few brackets' ends. Red where
/// the search tries every width from one unit up, or from the last down.
#[test]
fn a_moving_points_bracket_is_the_narrowest_and_found_at_once() {
    let mut widest = 0;
    for case in cases() {
        for step in 0..200 {
            let half = match step {
                0 => 0.0,
                n => 0.5 * 0.85_f64.powi(n),
            };
            let (found, reads, residual) = proved_over(&case, half, case.exact.0, None);
            let FootSearch::Root(found) = found else {
                assert!(
                    first_proved(&residual, case.exact.0, None).is_none_or(|(.., falls)| !falls),
                    "{} over {half:e}: {found:?}",
                    case.what
                );
                // Nor has a box as narrow as this one no foot.
                assert!(half > 0.03 || case.what == "a near-tangent foot");
                continue;
            };
            let (a, b) = found.bracket();
            let c = found.candidate();
            let (width, (lo, hi), _) = first_proved(&residual, c, None).unwrap();
            let narrowest = hi - lo;
            widest = widest.max(width);
            assert!(
                b - a <= narrowest,
                "{} over {half:e}: [{a:e}, {b:e}] where {narrowest:e} is proved",
                case.what
            );
            assert!(
                case.what == "a cubic" || reads <= super::REFINE_STEPS + 24,
                "{} over {half:e}: {reads} reads",
                case.what
            );
        }
    }
    assert!(widest > 40, "the widest bracket is the {widest}th");
}

/// **Every width is tried where the residual's slope says too much**: the
/// point stands at the centre of curvature of `C(t) = (t − ½, (t − ½)²)` at
/// its foot, where the residual is `−2(t − ½)³` and its slope there none, so
/// the slope asks for the widest bracket there is, and nothing proves that it
/// has one root. The bracket is the first that is proved of every width in
/// turn. Red where the widths below that one are not tried.
#[test]
fn a_foot_at_a_centre_of_curvature_has_the_narrowest_bracket() {
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
    let control = [(-0.5, 0.25), (0.0, -0.25), (0.5, 0.25)];
    let parabola = crate::NurbsCurve3::new(
        knots.unwrap(),
        control.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
        vec![1.0; 3],
    );
    let case = Case {
        what: "a parabola",
        carrier: Curve3::Nurbs(std::sync::Arc::new(parabola.unwrap())),
        q: Point3::new(0.0, 0.5, 0.0),
        seed: 0.5,
        exact: (0.5, 0.5),
    };
    for half in [0.0, 1e-12, 1e-9, 1e-6] {
        let (found, _, residual) = proved_over(&case, half, 0.5, None);
        let FootSearch::Root(found) = found else {
            panic!("over {half:e}: {found:?}");
        };
        let (a, b) = found.bracket();
        let (width, (lo, hi), _) = first_proved(&residual, found.candidate(), None).unwrap();
        let narrowest = hi - lo;
        assert!(
            width < super::BRACKET_TRIES - 1,
            "the {width}th is the last"
        );
        assert!(
            b - a <= narrowest,
            "over {half:e}: [{a:e}, {b:e}] where {narrowest:e} is proved"
        );
    }
}

/// **A held end whose residual's sign is open is asked once**: the line's
/// foot at the end of its hold, the point moving about it, so that every
/// bracket ends at that place. Red where each width is tried.
#[test]
fn a_held_end_left_open_is_asked_once() {
    let line = &cases()[0];
    for (hold, end) in [((0.0, 0.375), 0.375), ((0.375, 1.0), 0.375)] {
        let (found, reads, _) = proved_over(line, 1e-9, end, Some(hold));
        assert!(
            matches!(found, FootSearch::Unproved { last } if last == end),
            "{found:?}"
        );
        assert!(reads <= 8, "{reads} reads");
    }
}

/// **A foot that some width proves is never refused, or called a farthest point**, and is
/// the one that the first such width holds: points between an ellipse's vertex and a
/// little past its centre of curvature there, where the residual's slope at a place says
/// little of its slope beside it. The place searched from stands about the foot, and the
/// search is held to nothing, or to end or start at that place.
///
/// Red where the search starts at the width that the slope asks for and no proof holds
/// that it has one root, and where a held end is taken to have no root beside it whatever its own sign.
#[test]
fn no_foot_that_some_width_proves_is_refused() {
    use core::f64::consts::{FRAC_PI_2, PI};
    let mut told = [0; 3];
    for ratio in [0.5, 0.75] {
        let carrier = Curve3::ellipse(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(ratio),
            Vec3::unit_x(),
        );
        let carrier = carrier.unwrap();
        // The vertex at π, its radius of curvature `b²/a`, and the one at 3π/2, `a²/b`.
        for (foot, [x, y], radius) in [
            (PI, [-1.0, 0.0], ratio * ratio),
            (3.0 * FRAC_PI_2, [0.0, -ratio], 1.0 / ratio),
        ] {
            for share in [0.9, 0.97, 0.999, 1.01] {
                let inward = 1.0 - share * radius / x.hypot(y);
                for from in [-0.12, -0.02, 1e-6, 0.027] {
                    let t = foot + from;
                    let case = Case {
                        what: "an ellipse",
                        carrier: carrier.clone(),
                        q: Point3::new(x * inward, y * inward, 0.0),
                        seed: t,
                        exact: (foot, foot),
                    };
                    for (half, hold) in [
                        (0.0, None),
                        (1e-9, None),
                        (0.0, Some((t - 1.0, t))),
                        (0.0, Some((t, t + 1.0))),
                    ] {
                        let (found, _, residual) = proved_over(&case, half, t, hold);
                        let what =
                            format!("{ratio}, {share}, {from}, {half:e}, {hold:?}: {found:?}");
                        match (found, first_proved(&residual, t, hold)) {
                            (FootSearch::Root(found), Some((_, (a, b), true))) => {
                                told[0] += 1;
                                let c = found.candidate();
                                assert!(a <= c && c <= b, "{what}, and [{a}, {b}] is proved");
                                let (at, end) = found.bracket();
                                let about = first_proved(&residual, c, hold);
                                let (_, (lo, hi), _) = about.unwrap();
                                // At these points: the search bounds no such ratio.
                                assert!(end - at <= 4.1 * (hi - lo), "{what}, and [{lo}, {hi}]");
                            }
                            (FootSearch::Farthest { .. }, Some((.., false))) => told[1] += 1,
                            (FootSearch::Unproved { .. }, None) | (FootSearch::End(_), _) => {
                                told[2] += 1;
                            }
                            (_, first) => panic!("{what}, and in turn {first:?}"),
                        }
                    }
                }
            }
        }
    }
    assert!(told.iter().all(|&n| n > 10), "premise: {told:?}");
}

/// A cubic of one span per three control points, its knots `span` apart with a corner
/// at each between two.
fn cubics(points: &[[f64; 2]], span: f64) -> Curve3<f64> {
    let spans = points.len() / 3;
    let mut knots = vec![0.0];
    for k in 0..=spans {
        #[allow(clippy::cast_precision_loss)]
        knots.extend([k as f64 * span; 3]);
    }
    knots.push(*knots.last().unwrap());
    let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
    let control = points
        .iter()
        .map(|&[x, y]| Point3::new(x, y, 0.0))
        .collect();
    let weights = vec![1.0; points.len()];
    Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(knots, control, weights).unwrap(),
    ))
}

/// **The foot is the one beside the place searched from, not another that a wide
/// bracket holds too**: a cubic near a cusp, where the residual's slope at the place is
/// small, so that the search would start at a bracket with three roots in it. Red where
/// it starts there, and goes down from it while a narrower one is proved.
#[test]
fn a_bracket_with_three_roots_does_not_give_another_foot() {
    let x = 0.003_227_607_165_677_8;
    let (t, half) = (0.030_712_262_950, 1e-9);
    let case = Case {
        what: "a cubic near a cusp",
        carrier: cubics(
            &[[0.0, 0.0], [1.0 + x, 1.0], [-x, 1.0], [1.0, 0.0]],
            0.104_212_077_968_039_05,
        ),
        q: Point3::new(-0.241_870_265_281_816_7, 0.912_919_850_893_769, 0.0),
        seed: t,
        exact: (t, t),
    };
    for from in [0.0, 1e-9, 7e-6] {
        let (found, ..) = proved_over(&case, 0.0, t + from, Some((0.0, case.carrier.domain().1)));
        let FootSearch::Root(found) = found else {
            panic!("from {from}: {found:?}");
        };
        assert!(
            (found.candidate() - t).abs() < half,
            "from {from}: {found:?}"
        );
    }
}

/// **At a corner the narrowest bracket is the first tried**: the residual jumps there, so
/// every width is proved, and its slope at the corner says that the root is far. Red
/// where the search starts at the width that the slope asks for.
#[test]
fn a_foot_at_a_corner_is_found_at_once() {
    let third = 1.0 / 3.0;
    let case = Case {
        what: "a corner",
        carrier: cubics(
            &[
                [0.0, 0.0],
                [third, third],
                [2.0 * third, 2.0 * third],
                [1.0, 1.0],
                [1.0 + third, 2.0 * third],
                [1.0 + 2.0 * third, third],
                [2.0, 0.0],
            ],
            1.0,
        ),
        q: Point3::new(1.0, 3.0, 0.0),
        seed: 1.0,
        exact: (1.0, 1.0),
    };
    let (found, reads, _) = proved_over(&case, 0.0, 1.0, Some((0.0, 2.0)));
    assert!(
        matches!(found, FootSearch::Root(f) if f.candidate() == 1.0),
        "{found:?}"
    );
    assert!(reads <= 9, "{reads} reads");
}

/// **The bound on how fast the residual falls about a place holds at the places beside
/// it, at every member of a box**: at points on the carrier, about its centre of curvature
/// and far off, each alone and in a box. And it proves each sign somewhere.
///
/// Red where the bound leaves out a term of the fall's derivative, is of less than the
/// whole width, or takes a box's middle for the box.
#[test]
fn the_fall_about_a_place_holds_the_fall_beside_it() {
    use geom_core::Real;
    use geom_core::test_support::RawEnds as _;
    let ellipse = Curve3::ellipse(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        geom_core::Size::fixture(0.1),
        Vec3::unit_x(),
    );
    let mut proves = [0; 2];
    for (what, carrier) in [
        ("an ellipse", ellipse.unwrap()),
        ("a circle", unit_circle()),
        ("a line", cases()[0].carrier.clone()),
    ] {
        let boxed: Curve3<Interval> = carrier.fixture_at(geom_core::lift::Embed);
        for t in [0.3, 0.5, 0.7] {
            let (c, d1, d2) = carrier.jet_at(t);
            let normal = d2 - d1 * (d2.dot(d1) / d1.dot(d1));
            let bend = normal.dot(normal);
            let centre = if bend > 0.0 {
                normal * (d1.dot(d1) / bend)
            } else {
                Vec3::unit_z()
            };
            let places = [(0.0, 0.0), (0.9, 0.0), (1.1, 0.0), (-9.0, 0.0), (0.0, 40.0)];
            for ((share, along), moves) in places
                .into_iter()
                .flat_map(|at| [0.0, 0.05].map(|moves| (at, moves)))
            {
                let q = c + centre * share + d1 * along;
                let about = |x: f64| Interval::from_bounds(x - moves, x + moves);
                let held = Point3::new(about(q.x), about(q.y), Interval::from_f64(q.z));
                for half in [0.3, 0.1, 0.03, 0.01, 1e-3] {
                    let fall = super::with_reads(&boxed, |reads| {
                        let rates = (reads.rates_hi)().unwrap();
                        super::fall_about(rates, held, (reads.jet)(t), half)
                    });
                    proves[0] += usize::from(fall.lo() > 0.0);
                    proves[1] += usize::from(fall.hi() < 0.0);
                    for k in 0..63 {
                        let s = t + half * f64::from(k % 21 - 10) / 10.0;
                        let by = moves * f64::from(k / 21 - 1);
                        let member = q + Vec3::new(by, -by, 0.0);
                        let (_, read) = super::foot_equation(member, carrier.jet_at(s));
                        let slack = 1e-12 * (1.0 + read.abs());
                        assert!(
                            fall.lo() <= read + slack && read - slack <= fall.hi(),
                            "{what} at {t}, {share}, {along}, {moves}, {half}: {fall:?} at {s}, {read}"
                        );
                    }
                }
            }
        }
    }
    assert!(proves.iter().all(|&n| n > 10), "premise: {proves:?}");
}

/// **A spline is asked width by width from the first, and for no bound**: the places
/// read are each width's two ends in turn, up to the first that is proved, and then the
/// bisection's. A bound on a spline's rates is of its whole net, and nothing holds it over
/// a symbolic session.
///
/// Red where a spline is given bounds, or a place is read before the widths.
#[test]
fn a_spline_is_asked_width_by_width_and_for_no_bound() {
    use geom_core::Real;
    let case = &cases()[2];
    let boxed: Curve3<Interval> = case.carrier.fixture_at(geom_core::lift::Embed);
    for half in [0.0, 1e-9, 1e-4] {
        let moved = Interval::from_bounds(case.q.x - half, case.q.x + half);
        let q = Point3::new(moved, Interval::from_f64(case.q.y), Interval::from_f64(0.0));
        let (read, asked) = (
            core::cell::RefCell::new(Vec::new()),
            core::cell::Cell::new(0),
        );
        let t = case.exact.0;
        let first = super::with_reads(&boxed, |reads| {
            let jet = |s: f64| {
                read.borrow_mut().push(s);
                (reads.jet)(s)
            };
            let rates_hi = || {
                let rates = (reads.rates_hi)();
                asked.set(asked.get() + usize::from(rates.is_some()));
                rates
            };
            let counted = super::Reads {
                jet: &jet,
                rates_hi: &rates_hi,
                ..*reads
            };
            let found = super::proved(&counted, q, t, None);
            assert!(
                matches!(found, FootSearch::Root(_)),
                "over {half:e}: {found:?}"
            );
            let (width, ..) = first_proved(&|s| super::residual_at(reads, q, s), t, None).unwrap();
            width
        });
        let in_turn = (0..=first).flat_map(|w| {
            let half = super::half_width(t, w);
            [t - half, t + half]
        });
        let in_turn: Vec<f64> = in_turn.collect();
        assert_eq!(read.borrow()[..in_turn.len()], in_turn, "over {half:e}");
        assert_eq!(asked.get(), 0, "over {half:e}");
    }
}

/// **The search goes down while a narrower bracket is proved**: of points beside an
/// ellipse, each bracket is the first proved of every width in turn. Red where the search
/// keeps the bracket that it starts at.
#[test]
fn a_bracket_beside_the_carrier_is_the_narrowest() {
    let carrier = Curve3::ellipse(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        geom_core::Size::fixture(0.4),
        Vec3::unit_x(),
    );
    let carrier = carrier.unwrap();
    for step in 0..60 {
        let t = 0.05 * f64::from(step);
        let (c, d1, _) = carrier.jet_at(t);
        for out in [0.02, 0.3] {
            let case = Case {
                what: "an ellipse",
                carrier: carrier.clone(),
                q: c + Vec3::new(d1.y, -d1.x, 0.0) * out,
                seed: t,
                exact: (t, t),
            };
            let (root, _, residual) = proved_over(&case, 0.0, t + 1e-5, None);
            let FootSearch::Root(root) = root else {
                panic!("{out} off at {t}: {root:?}");
            };
            let (_, narrowest, _) = first_proved(&residual, root.candidate(), None).unwrap();
            assert_eq!(root.bracket(), narrowest, "{out} off at {t}");
        }
    }
}
