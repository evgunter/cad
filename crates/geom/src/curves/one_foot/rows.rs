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
/// `Interval`, `FootRead::Bracket`). Red where the search's route runs
/// on the log. It pins the verdicts' half of the scope alone: no route
/// leaves an escalation live today, so a search read under plain
/// `unlogged` passes it too (ledger row F55).
#[test]
fn the_searchs_route_is_off_the_verdict_log() {
    use geom_core::decision::Decision as _;
    fn route(log: &geom_core::k_stats::Recorded) -> Vec<&'static str> {
        let names = log.verdicts.iter().map(|v| v.predicate);
        names
            .filter(|p| crate::FootRead::of_key(p).is_some())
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
