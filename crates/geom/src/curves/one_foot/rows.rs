//! The one foot ([`super::search`], [`super::StoresFoot`]) against
//! feet known exactly: the enclosure it proves holds the exact foot, and
//! a dual's foot is its base's.

use geom_core::{Band, Interval, Point3, Vec3};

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
    let speed_hi = |a: f64, b: f64| {
        carrier
            .speed_hi_between_at(a, b)
            .structure_bracket()
            .unwrap()
            .1
    };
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
            matches!(admitted, Ok((_, reach)) if reach.along() == found.reach()),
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
    use geom_core::{Bounds, Dual, Dual64, DualInterval};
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
/// `Interval`, `curve_foot_bracket`). Red where the search's route runs
/// on the log. It pins the verdicts' half of the scope alone: no route
/// leaves an escalation live today, so a search read under plain
/// `unlogged` passes it too (ledger row F55).
#[test]
fn the_searchs_route_is_off_the_verdict_log() {
    fn route(log: &geom_core::k_stats::Recorded) -> Vec<&'static str> {
        let names = log.verdicts.iter().map(|v| v.predicate);
        names.filter(|p| p.starts_with("curve_foot_")).collect()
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
            Vec::<&str>::new(),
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
        (0..n).map(f64::from).collect(),
        points.collect(),
        f64::from(n),
    );
    Curve3::Periodic(std::sync::Arc::new(loop_.unwrap()))
}

/// **Many feet on one spline restrict its net no more than one does**:
/// from a fresh carrier each, eight feet along it take the restrictions
/// the first takes, at `f64` and at `Interval`, on a clamped spline of
/// uneven weights and on a periodic one. Red where a foot covers its
/// carrier.
#[test]
fn many_feet_on_a_spline_restrict_its_net_no_more_than_one() {
    use geom_core::spline::restrictions::taken_by;
    fn at<V: StoresFoot + geom_core::Decide<Value = V>>(make: &dyn Fn() -> Curve3<f64>, what: &str)
    where
        Curve3<V>: Clone,
    {
        let stated = make();
        let (lo, hi) = stated.domain();
        let feet = |count: u32| {
            let carrier: Curve3<V> = make().fixture_at(geom_core::lift::Embed);
            let on = |k: u32| lo + (hi - lo) * (f64::from(k) + 0.5) / 8.0;
            let (taken, ()) = taken_by(|| {
                for k in 0..count {
                    let t = on(k);
                    let q = stated.eval(t).map(|x| x + 1e-3);
                    let v =
                        |x: f64| geom_core::lift::Lift::<f64, V>::of(&geom_core::lift::Embed, x);
                    let foot = carrier.settle_foot(
                        q.map(v),
                        v(t + 1e-3),
                        None,
                        band(),
                        geom_core::tolerance::SESSION_BOX_EXTENT,
                    );
                    assert!(
                        matches!(foot, super::Settled::Admitted { .. }),
                        "{what}, foot {k}: {foot:?}"
                    );
                }
            });
            taken
        };
        let (one, many) = (feet(1), feet(8));
        assert!(
            many <= one,
            "{what}: eight feet took {many} restrictions, one took {one}"
        );
        let carrier: Curve3<V> = make().fixture_at(geom_core::lift::Embed);
        let (covered, _) = taken_by(|| carrier.cover_over_at(lo, hi).unwrap());
        assert!(covered > 0, "{what}: the count sees a cover's restrictions");
    }
    let clamped = || {
        spline(
            24,
            |s| [s, (0.7 * s).sin(), 0.1 * s],
            |i| [1.0, 2.5, 0.4][i % 3],
        )
    };
    at::<f64>(&clamped, "clamped, f64");
    at::<Interval>(&clamped, "clamped, Interval");
    at::<f64>(&|| periodic(0.0), "periodic, f64");
    at::<Interval>(&|| periodic(0.0), "periodic, Interval");
}

/// **A spline's rounding scale is at least every coordinate an evaluation
/// reads or answers**: its net's points and its own, on splines of uneven
/// weights, far from the origin and with one control point a kilometre
/// off at a light weight (a sharp bend the curve stands far short of),
/// at `f64` and at `Interval`, and on a periodic loop. Red where the
/// scale is read off a region narrower than the net, as the curve's own
/// cover is at the bend.
#[test]
fn a_splines_rounding_scale_bounds_every_coordinate_its_evaluation_reads() {
    fn at<V: geom_core::Decide<Value = V>>(carrier: &Curve3<f64>, what: &str) {
        let held: Curve3<V> = carrier.fixture_at(geom_core::lift::Embed);
        let (lo, hi) = carrier.domain();
        let net = match carrier {
            Curve3::Nurbs(n) => n.control(),
            Curve3::Periodic(p) => p.whole_loop().control(),
            _ => unreachable!(),
        };
        let stations = (0..=200).map(|k| carrier.eval(lo + (hi - lo) * f64::from(k) / 200.0));
        let largest = net
            .iter()
            .copied()
            .chain(stations)
            .flat_map(|p| [p.x, p.y, p.z])
            .fold(0.0, |m: f64, x| m.max(x.abs()));
        let scale = super::with_reads(&held, |reads| (reads.far)(lo, lo.next_up()));
        assert!(
            scale >= largest && scale.is_finite(),
            "{what}: the scale {scale} is under {largest}"
        );
    }
    let wavy = |o: f64| move |s: f64| [s - o, (0.7 * s).sin() + o, 0.1 * s];
    let bend = |s: f64| [s, if s == 6.0 { -1000.0 } else { 0.0 }, 0.0];
    let uneven = |i: usize| [1.0, 40.0, 0.02][i % 3];
    let light = |i: usize| if i == 6 { 1e-4 } else { 1.0 };
    for (carrier, what) in [
        (spline(12, wavy(0.0), uneven), "uneven weights"),
        (spline(12, wavy(900.0), uneven), "far from the origin"),
        (spline(12, bend, light), "a sharp bend"),
        (periodic(900.0), "a periodic loop"),
    ] {
        at::<f64>(&carrier, what);
        at::<Interval>(&carrier, what);
    }
}

// ===== review probes (not the PR's) =====

/// The scale the search read before: the carrier's whole cover's box.
fn cover_scale(carrier: &Curve3<f64>) -> f64 {
    let (lo, hi) = carrier.domain();
    carrier.cover_over_at(lo, hi).map_or(f64::INFINITY, |c| {
        let (lo, hi) = c.box_in(&crate::cover::BoxAxes::World);
        crate::net::largest_coordinate(&[lo, hi])
    })
}

fn net_scale(carrier: &Curve3<f64>) -> f64 {
    let (lo, _) = carrier.domain();
    super::with_reads(carrier, |reads| (reads.far)(lo, lo.next_up()))
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        #[allow(clippy::cast_precision_loss)]
        let x = (self.0 >> 11) as f64 / (1u64 << 53) as f64;
        x
    }
}

#[test]
fn probe_cover_scale_against_net_scale() {
    let mut r = Lcg(7);
    let (mut above, mut worst, mut worst_ratio_new_old) = (0, 0.0f64, 1.0f64);
    let total = 400;
    for k in 0..total {
        let n = 6 + (k % 20);
        let off = [0.0, 3.0, 900.0, -77.7][k % 4];
        let pts: Vec<[f64; 3]> = (0..n)
            .map(|_| {
                [
                    off + 10.0 * r.next() - 5.0,
                    off * 0.3 + 4.0 * r.next(),
                    r.next(),
                ]
            })
            .collect();
        let ws: Vec<f64> = (0..n)
            .map(|_| {
                if k % 3 == 0 {
                    1.0
                } else {
                    10f64.powf(4.0 * r.next() - 2.0)
                }
            })
            .collect();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let c = spline(n, |s| pts[s as usize], |i| ws[i]);
        let (old, new) = (cover_scale(&c), net_scale(&c));
        if old > new {
            above += 1;
            worst = worst.max((old - new) / new);
        }
        worst_ratio_new_old = worst_ratio_new_old.max(new / old);
    }
    for centre in [0.0, 900.0, 0.1, 123.456] {
        let c = periodic(centre);
        let (old, new) = (cover_scale(&c), net_scale(&c));
        println!(
            "periodic {centre}: old {old:e} new {new:e} diff {:e}",
            old - new
        );
    }
    println!(
        "PROBE cover>net in {above} of {total}; worst relative excess {worst:e}; largest new/old {worst_ratio_new_old}"
    );
}

/// A light-weighted control point `d` off, weight `w`.
fn bend_at(d: f64, w: f64) -> Curve3<f64> {
    spline(
        12,
        move |s| [s, if s == 6.0 { -d } else { 0.0 }, 0.0],
        move |i| if i == 6 { w } else { 1.0 },
    )
}

#[test]
fn probe_a_far_light_control_point_unposes_the_steep_bracket() {
    for (d, w) in [
        (10.0, 1e-2),
        (100.0, 1e-3),
        (500.0, 2e-4),
        (900.0, 1.1e-4),
        (990.0, 1e-4),
        (1000.0, 1e-4),
        (1100.0, 1e-4),
        (2000.0, 5e-5),
        (1e4, 1e-5),
        (1e6, 1e-7),
    ] {
        let c = bend_at(d, w);
        for (t, gap) in [(2.3, 1e-3), (5.7, 1e-3), (5.7, 0.5), (8.1, 3.0)] {
            let p = c.eval(t);
            let q = Point3::new(p.x, p.y + gap, p.z + gap);
            let run = |far: Option<f64>, reach: f64| {
                super::with_reads(&c, |reads| {
                    let f = move |_: f64, _: f64| far.unwrap();
                    let reads2 = super::Reads {
                        far: if far.is_some() { &f } else { reads.far },
                        ..*reads
                    };
                    search(&reads2, q, t + 1e-3, None, band(), reach)
                })
            };
            let show = |f: FootSearch| match f {
                FootSearch::Root(e) => format!(
                    "{:?} reach {:.3e} width {:.3e} lever {:.4e}",
                    e.posed(),
                    e.reach(),
                    e.bracket().1 - e.bracket().0,
                    e.lever()
                ),
                other => format!("{other:?}"),
            };
            let old = cover_scale(&c);
            let r = geom_core::tolerance::SESSION_BOX_EXTENT;
            println!(
                "PROBE d={d:e} w={w:e} t={t} gap={gap}: old scale {old:.4} new {:.4}\n   old: {}\n   new: {}",
                net_scale(&c),
                show(run(Some(old), r)),
                show(run(None, r))
            );
            let settled = c.settle_foot(q, t + 1e-3, None, band(), r);
            println!("   settle(new): {settled:?}");
        }
    }
}

/// The scatter of the f64 residual over adjacent floats about a foot,
/// as a distance along the carrier, in units of 2^-53·(L ÷ s).
#[test]
fn probe_residual_rounding_against_the_lever() {
    let wavy = |o: f64| move |s: f64| [s - o, (0.7 * s).sin() + o, 0.1 * s];
    let tiny = |s: f64| [900.0 + 1e-3 * s, 900.0 + 1e-3 * (0.7 * s).sin(), 1e-4 * s];
    let uneven = |i: usize| [1.0, 40.0, 0.02][i % 3];
    let wild = |i: usize| [1.0, 1e6, 1e-6][i % 3];
    let one = |_: usize| 1.0;
    let cases: Vec<(&str, Curve3<f64>)> = vec![
        ("plain at origin", spline(12, wavy(0.0), one)),
        ("plain 900 out", spline(12, wavy(900.0), one)),
        ("uneven", spline(12, wavy(0.0), uneven)),
        ("uneven 900 out", spline(12, wavy(900.0), uneven)),
        ("wild weights", spline(12, wavy(0.0), wild)),
        ("wild weights 900 out", spline(12, wavy(900.0), wild)),
        ("tiny feature 900 out", spline(12, tiny, one)),
        ("tiny feature 900 out uneven", spline(12, tiny, uneven)),
        ("bend 1000", bend_at(1000.0, 1e-4)),
        ("periodic 900", periodic(900.0)),
    ];
    for (what, c) in cases {
        let (lo, hi) = c.domain();
        let (old, new) = (cover_scale(&c), net_scale(&c));
        for frac in [0.13, 0.37, 0.52, 0.81] {
            for gap in [1e-3, 1.0] {
                let t0 = lo + (hi - lo) * frac;
                let (p, d1, _) = c.jet_at(t0);
                // q off the curve along a normal
                let n = d1.cross(Vec3::new(0.3, 0.2, 1.0));
                let n = n * (gap / n.norm());
                let q = p + n;
                let ulp = t0.next_up() - t0;
                let m = 400;
                let xs: Vec<f64> = (0..m).map(|k| f64::from(k) - 200.0).collect();
                let gs: Vec<f64> = xs
                    .iter()
                    .map(|k| {
                        let (c0, d, _) = c.jet_at(t0 + k * ulp);
                        d.dot(q - c0)
                    })
                    .collect();
                // least squares line
                let mf = f64::from(m);
                let (sx, sy) = (xs.iter().sum::<f64>(), gs.iter().sum::<f64>());
                let sxx: f64 = xs.iter().map(|x| x * x).sum();
                let sxy: f64 = xs.iter().zip(&gs).map(|(x, y)| x * y).sum();
                let b = (mf * sxy - sx * sy) / (mf * sxx - sx * sx);
                let a = (sy - b * sx) / mf;
                let noise = xs
                    .iter()
                    .zip(&gs)
                    .map(|(x, y)| (y - a - b * x).abs())
                    .fold(0.0, f64::max);
                let (pc, d1, d2) = c.jet_at(t0);
                let gp = d2.dot(q - pc) - d1.dot(d1);
                let speed = d1.norm();
                let s = -gp / (speed * speed);
                let along = noise / gp.abs() * speed;
                let u = f64::EPSILON / 2.0;
                println!(
                    "PROBE {what:28} t={t0:6.3} gap={gap:5}: |C'|={speed:.3e} s={s:.3} noise along {along:.3e} m = {:9.1} u·Lold/s = {:9.1} u·Lnew/s  (Lold {:.4e} Lnew {:.4e})",
                    along / (u * (old + gap) / s),
                    along / (u * (new + gap) / s),
                    old + gap,
                    new + gap
                );
            }
        }
    }
}

#[test]
fn probe_cover_scale_on_a_planar_spline() {
    let mut r = Lcg(11);
    let (mut above, mut worst, total) = (0, 0.0f64, 600);
    for k in 0..total {
        let c0 = [0.1, 900.1, 1.0 / 3.0, 123.456, 7.7e-3, 999.9][k % 6];
        let n = 6 + (k % 9);
        let pts: Vec<[f64; 3]> = (0..n)
            .map(|_| [c0, 0.5 * c0 * r.next(), 0.3 * c0 * r.next()])
            .collect();
        let ws: Vec<f64> = (0..n)
            .map(|_| {
                if k % 2 == 0 {
                    1.0
                } else {
                    10f64.powf(2.0 * r.next() - 1.0)
                }
            })
            .collect();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let c = spline(n, |s| pts[s as usize], |i| ws[i]);
        let (old, new) = (cover_scale(&c), net_scale(&c));
        if old > new {
            above += 1;
            worst = worst.max((old - new) / new);
        }
    }
    println!("PROBE planar: cover>net in {above} of {total}; worst relative excess {worst:e}");
}

/// **The scale reads every control point and every channel** (review
/// row): the net's largest coordinate stands at the first control point,
/// at the last, and in `z` alone, on splines whose curve stands under
/// it everywhere else. Red where the scale skips an end of the net or a
/// channel, which the PR's bounding row stays green under.
#[test]
fn the_scale_reads_the_nets_first_point_its_last_and_every_channel() {
    let light = |at: usize| move |i: usize| if i == at { 1e-3 } else { 1.0 };
    let one = |_: usize| 1.0;
    for (what, carrier, want) in [
        (
            "an interior point light and far in z",
            spline(
                12,
                |s| [s, 0.0, if s == 5.0 { 700.0 } else { 0.0 }],
                light(5),
            ),
            700.0,
        ),
        (
            "the first point the largest",
            spline(12, |s| [if s == 0.0 { -50.0 } else { s }, 0.0, 0.0], one),
            50.0,
        ),
        (
            "the last point the largest, in z",
            spline(12, |s| [s, 0.0, if s == 11.0 { 60.0 } else { 0.0 }], one),
            60.0,
        ),
    ] {
        for scale in [net_scale(&carrier), {
            let held: Curve3<Interval> = carrier.fixture_at(geom_core::lift::Embed);
            let (lo, _) = carrier.domain();
            super::with_reads(&held, |reads| (reads.far)(lo, lo.next_up()))
        }] {
            assert!(
                scale >= want && scale.is_finite(),
                "{what}: the scale {scale} is under {want}"
            );
        }
    }
}

/// **What the net's scale costs at a light, far control point** (review
/// row, a characterisation and not a requirement): on the PR's own
/// sharp-bend fixture, a control point 1000 m off at weight 1e-4, the
/// residual's rounding about a foot is that of the curve's own
/// coordinates (11 m), and the foot the cover's scale posed steep, two
/// adjacent floats, is posed shallow under the net's, its reach some
/// 1e7 times longer. The fix pass decides whether that is wanted; this
/// row goes red when the answer changes either way.
#[test]
fn a_light_far_control_point_poses_its_curves_feet_shallow() {
    let carrier = bend_at(1000.0, 1e-4);
    let (t, gap) = (2.3, 1e-3);
    let p = carrier.eval(t);
    let q = Point3::new(p.x, p.y + gap, p.z + gap);
    let reach = geom_core::tolerance::SESSION_BOX_EXTENT;
    let old = cover_scale(&carrier);
    assert!(old < 12.0 && net_scale(&carrier) >= 1000.0);
    let (before, after) = super::with_reads(&carrier, |reads| {
        let far = move |_: f64, _: f64| old;
        let covered = super::Reads {
            far: &far,
            ..*reads
        };
        (
            search(&covered, q, t + 1e-3, None, band(), reach),
            search(reads, q, t + 1e-3, None, band(), reach),
        )
    });
    let (FootSearch::Root(before), FootSearch::Root(after)) = (before, after) else {
        panic!("both searches enclose a root: {before:?}, {after:?}");
    };
    assert_eq!(before.posed(), super::Posed::Steep);
    assert_eq!(after.posed(), super::Posed::Shallow);
    assert!(
        after.reach() > 1e6 * before.reach(),
        "{} against {}",
        after.reach(),
        before.reach()
    );
}
