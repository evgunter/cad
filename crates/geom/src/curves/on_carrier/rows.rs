//! [`Curve3::foot`] and [`Curve3::on_carrier`] on every kind: a point a
//! stated number of zero bands off the carrier, read at its foot.

use crate::curves::on_carrier::CarrierRead;
use crate::curves::one_foot::FootRead;
use geom_core::{Band, Decide, Point3, Vec3};

use super::{CarrierEscalation, CarrierRefusal, OnCarrier, PieceWalkRefusal, Reach, StoresFoot};
use crate::Curve3;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn circle() -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, 1.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(2.0),
        Vec3::unit_x(),
    )
}

pub(super) fn ellipse(a: f64, b: f64) -> Curve3<f64> {
    Curve3::Ellipse(crate::Ellipse::new(
        crate::Frame::new(Point3::new(0.2, -0.1, 0.4), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    ))
}

pub(super) fn spiric() -> Curve3<f64> {
    Curve3::Spiric {
        frame: crate::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        ring: crate::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        offset: 0.5,
    }
}

pub(super) fn spline() -> Curve3<f64> {
    Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2)
                .unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.5, 0.0),
                Point3::new(2.0, -0.5, 0.0),
                Point3::new(3.0, 0.0, 0.0),
            ],
            vec![1.0, 2.0, 1.0, 1.0],
        )
        .unwrap(),
    ))
}

/// The curve's in-plane-or-any normal at `t`.
fn normal(c: &Curve3<f64>, t: f64) -> Vec3<f64> {
    let d = c.ders1(t).1;
    let n = Vec3::unit_z().cross(d);
    if n.norm() > 1e-6 {
        n.normalize()
    } else {
        Vec3::unit_x().cross(d).normalize()
    }
}

fn name<T>(r: Result<OnCarrier<T>, CarrierRefusal>) -> &'static str {
    match r {
        Ok(OnCarrier::On { .. }) => "on",
        Ok(OnCarrier::Off) => "off",
        Err(CarrierRefusal::Escalated(_)) => "escalated",
        Err(CarrierRefusal::Unwalked(PieceWalkRefusal::Exhausted)) => "exhausted",
        Err(CarrierRefusal::Unwalked(PieceWalkRefusal::Unbounded)) => "unbounded",
    }
}

/// **Every kind reads a point by its distance**: half a zero band off
/// the carrier is on it, thirty bands off is off it, read at the foot
/// found from a seed a whole radian away. A thin ellipse (`a/b = 999`,
/// inside the session box) is the case the unit-coordinate angle alone
/// gets wrong.
#[test]
fn a_point_is_on_or_off_every_carrier_by_its_distance() {
    for (c, t) in [
        (circle(), 0.7),
        (ellipse(2.0, 1.0), 0.7),
        (ellipse(999.0, 1.0), 0.9),
        (ellipse(1.0, 1e-2), 2.1),
        (spiric(), 0.8),
        (spline(), 0.3),
        (spline(), 0.8),
    ] {
        let n = normal(&c, t);
        for (bands, want) in [(0.5, "on"), (30.0, "off")] {
            let q = c.eval(t) + n * (bands * ZERO);
            let got = name(c.on_carrier(q, t + 1.0, band()));
            assert_eq!(got, want, "{:?} at {t}, {bands} bands", c.kind());
        }
    }
    let line = Curve3::line(
        Point3::new(1.0, 2.0, 3.0),
        crate::stated_direction(Vec3::new(0.6, 0.0, 0.8)),
    );
    let q = line.eval(4.0) + Vec3::unit_y() * (0.5 * ZERO);
    assert_eq!(name(line.on_carrier(q, 0.0, band())), "on");
}

/// **Off needs the whole carrier clear.** An ellipse bending tighter
/// than the band (`b²/a = ε/100`) and a point `20ε` beyond its major
/// vertex: its gap at the vertex is `20ε`, past the band, while the
/// ellipse's lower bound there reads within the zero band, so the two
/// straddle the band and escalate typed, never `Off`.
#[test]
fn a_gap_past_the_band_with_the_bound_inside_it_straddles() {
    let b = (ZERO / 100.0).sqrt();
    let c = ellipse(1.0, b);
    let q = c.eval(0.0) + Vec3::unit_x() * (20.0 * ZERO);
    assert!(matches!(
        c.on_carrier(q, 0.0, band()),
        Err(CarrierRefusal::Escalated(CarrierEscalation::Straddle(_)))
    ));
}

#[test]
fn a_point_in_the_bands_gap_escalates() {
    for (c, t) in [(circle(), 0.7), (ellipse(3.0, 1.0), 1.2), (spiric(), 0.8)] {
        let q = c.eval(t) + normal(&c, t) * (5.0 * ZERO);
        assert_eq!(
            name(c.on_carrier(q, t, band())),
            "escalated",
            "{:?}",
            c.kind()
        );
    }
}

/// **The foot's gap is never worse than its seed's**, and on a thin
/// ellipse it is the point's distance where the unit-coordinate angle
/// reads it `a/b` times farther.
#[test]
fn a_thin_ellipses_foot_reads_the_distance_not_its_unit_image() {
    let c = ellipse(1e3, 1.0);
    let t = 0.9;
    let q = c.eval(t) + normal(&c, t) * ZERO;
    let foot = c.foot(q, 0.0, band());
    assert!(foot.gap() < 1.5 * ZERO, "{}", foot.gap());
    assert!((foot.seed() - t).abs() < 1e-6, "{}", foot.seed());
    assert!(foot.point().equals_exactly(q));
    assert!(
        foot.nearest().is_none(),
        "an ellipse's foot is a stationary point"
    );
}

/// **A foot's record holds none of its searches' admissions**, the kept
/// one's or a lost one's ([`Curve3::foot_within`]): points beside the seam
/// of an interval of a whole turn, each searched from its seed and from both
/// ends.
#[test]
fn a_foot_searched_from_its_ends_records_no_admission() {
    let c = ellipse(3.0, 0.5);
    let mut held = 0;
    for start in (0..60).map(|i| 0.05 + 0.1 * f64::from(i)) {
        let span = (start, start + core::f64::consts::TAU);
        let q = c.eval(start) + normal(&c, start) * (10.0 * ZERO);
        let (foot, verdicts, escalations) =
            recorded(|| c.foot_within(q, span, start + 1.0, band()));
        let admitted = matches!(foot.held, super::Standing::Admitted);
        assert!(verdicts.is_empty(), "{start}: {verdicts:?}");
        assert!(escalations.is_empty(), "{start}: {escalations:?}");
        held += usize::from(admitted);
    }
    assert!(held > 0, "some foot is admitted by its search");
}

/// **A closed spline's point across its seam is found from the other end**
/// ([`Curve3::foot`]): a point on the loop just short of the domain's end,
/// seeded at its start (the same point), and one just past the start
/// seeded at the end. The descent from the seed is held at the end it
/// stands on, which is as far from the point as the other end is, and the
/// foot is searched from that one too. Red where an end is searched from
/// only when it is decided nearer: the foot's gap is the seam's.
#[test]
fn a_closed_splines_point_across_its_seam_is_found_from_the_other_end() {
    let c = Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0],
                2,
            )
            .unwrap(),
            vec![
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(-1.0, 1.0, 0.0),
                Point3::new(-1.0, -1.0, 0.0),
                Point3::new(1.0, -1.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
            ],
            vec![1.0; 6],
        )
        .unwrap(),
    ));
    for (t, seed) in [(0.99, 0.0), (0.01, 1.0)] {
        let q = c.eval(t);
        let foot = c.foot(q, seed, band());
        assert!(
            foot.gap() < ZERO,
            "t {t} from {seed}: foot at {} gap {:e}",
            foot.seed(),
            foot.gap()
        );
        assert_eq!(
            name(c.on_carrier(q, seed, band())),
            "on",
            "t {t} from {seed}"
        );
    }
}

/// **A closed spline's point reads on from any seed**: two hundred closed
/// quadratic and cubic loops on uneven knots, twenty points each on the
/// loop within 0.03 of its seam, seeded at either end or anywhere: every
/// point reads on the carrier, from its seed's foot or from a piece the
/// Off's walk keeps (module docs, "Where the walk keeps a piece").
#[test]
fn a_closed_splines_point_reads_on_from_any_seed() {
    let mut s: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut rnd = || {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((s >> 11) as f64) / ((1u64 << 53) as f64)
    };
    let mut miss = 0;
    for case in 0..200 {
        let deg = 2 + case % 2;
        let n = 5 + (rnd() * 6.0) as usize;
        let mut pts: Vec<Point3<f64>> = (0..n)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / n as f64;
                let r = 0.5 + rnd();
                Point3::new(r * a.cos(), r * a.sin(), 0.3 * (rnd() - 0.5))
            })
            .collect();
        pts.push(pts[0]);
        let m = pts.len();
        let w: Vec<f64> = (0..m - deg - 1).map(|_| 0.2 + rnd()).collect();
        let tot = w.iter().sum::<f64>() + 0.2 + rnd();
        let mut ks = vec![0.0; deg + 1];
        let mut c = 0.0;
        for a in &w {
            c += a / tot;
            ks.push(c);
        }
        ks.extend(vec![1.0; deg + 1]);
        let kv = geom_core::spline::KnotVector::clamped(ks, deg).unwrap();
        let curve = Curve3::Nurbs(std::sync::Arc::new(
            crate::NurbsCurve3::new(kv, pts, vec![1.0; m]).unwrap(),
        ));
        for _ in 0..20 {
            let t = if rnd() < 0.5 {
                rnd() * 0.03
            } else {
                1.0 - rnd() * 0.03
            };
            let seed = [0.0, 1.0, rnd()][(rnd() * 3.0) as usize];
            if name(curve.on_carrier(curve.eval(t), seed, band())) != "on" {
                miss += 1;
            }
        }
    }
    assert_eq!(miss, 0, "{miss} points on a closed spline not read on");
}

/// A cubic hairpin with branches `h` apart, and the point on its near
/// branch at `t = 0.08`.
fn hairpin(h: f64) -> (Curve3<f64>, Point3<f64>) {
    let c = Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.4, 0.0, 0.0),
                Point3::new(1.4, h, 0.0),
                Point3::new(0.0, h, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap(),
    ));
    let p = c.eval(0.08);
    (c, p)
}

/// The point `p` widened to an `Interval` box of half-width `r`.
fn boxed(p: Point3<f64>, r: f64) -> Point3<geom_core::Interval> {
    let w = |x: f64| geom_core::Interval::from_bounds(x - r, x + r);
    Point3::new(w(p.x), w(p.y), w(p.z))
}

/// **A tie across a hairpin's branches is the certificate's to read**.
/// The hairpin's branches lie 0.2 apart. On an `Interval` box about a
/// point on the near branch, seeded on the far one, a box as wide as
/// half the branches' gap (±0.1) ties every polish candidate and the
/// polish keeps the seed's branch. That
/// pick is a heuristic's and stays out of the log (ledger row F32).
/// What a reader can hold is the certificate, and across the box ladder
/// it never says `On` at the far branch:
///
/// - ±0.05 and ±1e-3: an escalation, the walk stopping at the first
///   piece about the point that does not clear, where walking every such
///   piece to the budget refused;
/// - ±1e-6: an escalation in the band (`Escalated(InBand)`), the
///   driver's cue to refine;
/// - ±1e-11: `On` at the near branch, `t ≈ 0.08`.
#[test]
fn a_tie_across_a_hairpins_branches_is_the_certificates_to_read() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real, k_stats::detached};
    let (c, p) = hairpin(0.2);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let seed = Interval::from_f64(0.92);
    let (foot, rec) = detached(|| ci.foot(boxed(p, 0.1), seed, band()));
    assert!(
        foot.seed().lo() > 0.5,
        "the tie keeps the seed's branch: {:?}",
        foot.seed()
    );
    assert!(
        !rec.recorded()
            .escalations
            .iter()
            .any(|e| e.predicate() == FootRead::Nearer.erased()),
        "the polish's tie-break is a heuristic's and stays out of the log"
    );
    for r in [0.05, 1e-3] {
        let (read, rec) = detached(|| ci.on_carrier(boxed(p, r), seed, band()));
        assert_eq!(
            name(read),
            "escalated",
            "±{r}: the near piece escalates: {read:?}"
        );
        let left = &rec.recorded().escalations;
        assert_eq!(
            left.len(),
            1,
            "±{r}: the question's, and no level's: {left:?}"
        );
    }
    assert!(
        matches!(
            ci.on_carrier(boxed(p, 1e-6), seed, band()),
            Err(CarrierRefusal::Escalated(
                CarrierEscalation::Gap(_) | CarrierEscalation::InBand(_)
            ))
        ),
        "±1e-6: the certificate escalates in the band"
    );
    let narrow = ci.on_carrier(boxed(p, 1e-11), seed, band());
    assert!(
        matches!(narrow, Ok(OnCarrier::On { t: super::FootParam::Own(t) | super::FootParam::Restarted(t), .. }) if t.lo() > 0.08 - 1e-6 && t.hi() < 0.08 + 1e-6),
        "±1e-11: on at the near branch, not the seed's: {narrow:?}"
    );
}

/// **A box about a point reads `On` from a seed on the far branch**.
/// On the hairpin whose branches lie 0.2 apart, an `Interval` box of
/// ±1e-10 about the point at `t = 0.08`, seeded at `t = 0.92`: the
/// polish's iterates are points, so the gap at the foot carries the
/// box's width alone and reads in the zero. Red where an iterate is held
/// as an enclosure: the width compounds through the steps, the gap reads
/// past the zero and the reading escalates.
#[test]
fn a_box_reads_on_from_a_seed_on_the_far_branch() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    let (c, p) = hairpin(0.2);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let on = ci.on_carrier(boxed(p, 1e-10), Interval::from_f64(0.92), band());
    assert!(
        matches!(on, Ok(OnCarrier::On { t: super::FootParam::Own(t) | super::FootParam::Restarted(t), .. }) if (t.lo() - 0.08).abs() < 1e-9 && t.lo() == t.hi()),
        "on at the point's own branch, at a point parameter: {on:?}"
    );
}

/// **A box about a point reads `On` from a knot span's sample**: the
/// case of [`a_box_reads_on_from_a_seed_on_the_far_branch`] seeded at
/// `t = 0.125`, one of the spline's own samples, a few steps from the
/// point. Red where an iterate is held as an enclosure: those few steps
/// already widen the foot's parameter to ~8e-10 and its gap to ~3e-9,
/// past the zero.
#[test]
fn a_box_reads_on_from_a_knot_spans_sample() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    let (c, p) = hairpin(0.2);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let on = ci.on_carrier(boxed(p, 1e-10), Interval::from_f64(0.125), band());
    assert!(
        matches!(on, Ok(OnCarrier::On { t: super::FootParam::Own(t) | super::FootParam::Restarted(t), .. }) if (t.lo() - 0.08).abs() < 1e-9),
        "on at the point's own branch: {on:?}"
    );
}

/// **A carrier past the session box poses its foot against the box, on
/// a path that holds only a band**: the thin ellipse of `a = 1000` about
/// (0.2, −0.1, 0.4) reaches 1000.2 m from the origin, so its hull's
/// largest coordinate alone passes the box `Curve3::on_carrier` stands in
/// for the run's rounding reach `R` with, and its foot is posed shallow
/// (`geom::one_foot`'s `steep`). A shallow bracket's ends are decided past
/// the band, so its reach is about twice the escalation along the
/// carrier, and a point half a zero off reads not `On` but undecided: its
/// gap for every candidate within that reach is no one sign. The answer is
/// conservative, not wrong: posed against the run's `R` (about 5e6 m at
/// the default ε) the foot is steep and the point is `On`. `R` is owed to
/// this path (`work/scalar/the-run-s-rounding-reach-reaches-the-band-only-foot-readers.md`).
#[test]
fn a_carrier_past_the_box_reads_a_point_on_it_conservatively() {
    let c = ellipse(1e3, 1.0);
    let t = 0.9;
    let q = c.eval(t) + normal(&c, t) * (0.5 * ZERO);
    let got = c.on_carrier(q, t + 1.0, band());
    assert!(
        matches!(
            got,
            Err(CarrierRefusal::Escalated(CarrierEscalation::Gap(_)))
        ),
        "past the box, half a zero off: {got:?}"
    );
}

/// **A seed no search admitted certifies no parameter**: on the thin
/// ellipse past the box, a point exactly at a held interval's lower end
/// is posed shallow there, its residual reads in the band's zero, so the
/// held end is neither claimed nor bracketed and the foot is the seed,
/// admitted by nothing. Its gap reads zero, and that is refused
/// (`CarrierRead::Unadmitted`) rather than read `On`. Red under
/// `ONE_FOOT_MUTANT=seed-admitted`.
#[test]
fn a_seed_no_search_admitted_certifies_no_parameter() {
    let c = ellipse(1e3, 1.0);
    let (lo, hi) = (0.9, 1.4);
    let q = c.eval(lo);
    let foot = c.foot_within(q, (lo, hi), lo, band());
    assert!(
        foot.unsettled().is_some(),
        "the seed is unsettled: {foot:?}"
    );
    let got = foot.on_carrier(band());
    assert!(
        matches!(&got, Err(CarrierRefusal::Escalated(e)) if e.diag().predicate == Some(CarrierRead::Unadmitted.erased())),
        "{got:?}"
    );
}

/// **A box that ties two branches is on at neither alone**. A hairpin's
/// branches lie 4e-10 apart, inside the zero, and the foot is held to
/// `(0.01, 0.92)` from the near one. A member under the middle is on at the
/// near branch, one over it at the far one, and the box of both hands on no
/// place that a member does not have: it is not on at its own foot with a
/// reach short of the other. Red where the kept foot of a tie keeps its own
/// reach.
#[test]
fn a_box_that_ties_two_branches_covers_both() {
    use geom_core::{Interval, Real};
    let h = 4e-10;
    let (c, p) = hairpin(h);
    let held = |y: f64| {
        let q = Point3::new(p.x, y, 0.0);
        let on = c
            .foot_within(q, (0.01, 0.92), 0.08, band())
            .on_carrier(band());
        let Ok(OnCarrier::On { t, .. }) = on else {
            panic!("a member at {y:e} is on: {on:?}")
        };
        t.recorded()
    };
    assert!(held(1e-10) < 0.5, "a member under the middle");
    assert!(held(3e-10) > 0.5, "a member over the middle");
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let at = Interval::from_f64;
    let q = Point3::new(at(p.x), Interval::from_bounds(0.0, h), at(0.0));
    let foot = ci.foot_within(q, (at(0.01), at(0.92)), at(0.08), band());
    let on = foot.on_carrier(band());
    assert!(
        !matches!(
            on,
            Ok(OnCarrier::On {
                t: super::FootParam::Own(_),
                ..
            })
        ),
        "the box is on at one branch alone: {on:?}"
    );
}

/// **A box's foot stands for every member's**, where the box leaves open
/// which foot a member keeps, though its own two gaps are told apart. On a
/// hairpin narrower than the zero or about it:
/// - the search from the seed settles at each member, at the far end, and not
///   over the box, which then takes the near branch by a decided gap. Red
///   where an unsettled search is read as a place;
/// - the lower end is nearer than the seed's foot by the zero, or less, at
///   some members alone, and only those search from it and find the nearer
///   branch. Red where the pick between the two is read without that.
///
/// Each pose was drawn at random against its members, and pinned.
#[test]
fn a_boxs_foot_stands_for_every_members() {
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    for (what, h, (lo, hi), seed, [x, y], [wide, high]) in [
        (
            "a search left open",
            2.674653445084767e-10,
            (0.01, 0.92),
            0.7068665530330285,
            [0.3091199999748572, -8.526345960065088e-11],
            [2.5834569637243553e-11, 5.171069369552169e-12],
        ),
        (
            "an end left open",
            1.023308936832815e-9,
            (0.04122803699294699, 0.9631740470608379),
            0.9587719624376495,
            [0.16601880322065324, -1.231369851856175e-11],
            [8.523296161024618e-13, 4.0946940526711923e-10],
        ),
    ] {
        let (c, _) = hairpin(h);
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let across = |mid: f64, by: f64| Interval::from_bounds(mid - by, mid + by);
        let q = Point3::new(across(x, wide), across(y, high), at(0.0));
        let on = ci
            .foot_within(q, (at(lo), at(hi)), at(seed), band())
            .on_carrier(band());
        let mut branches = [false; 2];
        for k in 0..25 {
            let part = |i: i32| f64::from(i) * 0.45 - 0.9;
            let member = Point3::new(x + wide * part(k % 5), y + high * part(k / 5), 0.0);
            let read = c
                .foot_within(member, (lo, hi), seed, band())
                .on_carrier(band());
            if let Ok(OnCarrier::On {
                t: super::FootParam::Own(t),
                ..
            }) = read
            {
                branches[usize::from(t > 0.5)] = true;
            }
        }
        assert!(branches[1], "{what}: a member is on at the far branch");
        assert!(
            !matches!(
                on,
                Ok(OnCarrier::On {
                    t: super::FootParam::Own(_),
                    ..
                })
            ),
            "{what}: the box is on at one branch alone: {on:?}"
        );
    }
}

/// A cubic that runs back and forth along `x` in `[0, 1]`, straight at each of
/// `heights` in turn and round a bend between two, and each straight's
/// interval. Its speed on a straight is one over the interval's length.
fn zigzag(heights: &[f64]) -> (Curve3<f64>, Vec<(f64, f64)>) {
    let straight = |i: usize| -> [f64; 4] {
        let there = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
        if i.is_multiple_of(2) {
            there
        } else {
            there.map(|x| 1.0 - x)
        }
    };
    let mut points = Vec::new();
    for (i, &y) in heights.iter().enumerate() {
        if i > 0 {
            let past = if i % 2 == 1 { 1.3 } else { -0.3 };
            points.push(Point3::new(past, heights[i - 1], 0.0));
            points.push(Point3::new(past, y, 0.0));
        }
        points.extend(straight(i).map(|x| Point3::new(x, y, 0.0)));
    }
    let spans = 2 * heights.len() - 1;
    let at = |k: usize| k as f64 / spans as f64;
    let mut knots = vec![0.0];
    for k in 0..=spans {
        knots.extend([at(k); 3]);
    }
    knots.push(1.0);
    let c = Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
            points,
            vec![1.0; 3 * spans + 1],
        )
        .unwrap(),
    ));
    let straights = (0..heights.len())
        .map(|i| (at(2 * i), at(2 * i + 1)))
        .collect();
    (c, straights)
}

/// The parameter and reach of a foot that a point is on at, its own.
fn on_at<T: StoresFoot>(foot: &super::Foot<'_, T>) -> Option<(T, Option<Reach>)> {
    match foot.on_carrier(band()) {
        Ok(OnCarrier::On {
            t: super::FootParam::Own(t),
            reach,
            ..
        }) => Some((t, reach)),
        _ => None,
    }
}

/// `n` places in every order.
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    orders(n - 1)
        .into_iter()
        .flat_map(|order| {
            (0..n).map(move |at| {
                let mut order = order.clone();
                order.insert(at, n - 1);
                order
            })
        })
        .collect()
}

/// **Of three feet, a tie's other foot is not lost to a third**. Three
/// branches lie at 0, 6e-10 and 3e-10, all inside the zero. Over the box the
/// third is decided nearer than the first and not than the second, and some
/// members are on at each of the last two. So the box is on at none alone, in
/// every order, and folded from either side, as one foot that stands for two
/// is folded with a third. Red where a foot decided nearer than the kept one
/// drops what that one stands for.
#[test]
fn a_third_foot_keeps_what_a_tie_left_open() {
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    let (c, straights) = zigzag(&[0.0, 6e-10, 3e-10]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let branch = |y: f64| {
        let q = Point3::new(0.5, y, 0.0);
        let kept = straights
            .iter()
            .map(|&(lo, hi)| c.foot_within(q, (lo, hi), 0.5 * (lo + hi), band()))
            .reduce(super::Foot::least)
            .unwrap();
        let (t, _) = on_at(&kept).expect("a member is on");
        straights.iter().position(|&(lo, hi)| lo <= t && t <= hi)
    };
    assert_eq!([branch(4.9e-10), branch(2.3e-10)], [Some(1), Some(2)]);
    let q = Point3::new(at(0.5), Interval::from_bounds(2.2e-10, 5e-10), at(0.0));
    let foot = |i: usize| {
        let (lo, hi) = straights[i];
        ci.foot_within(q, (at(lo), at(hi)), at(0.5 * (lo + hi)), band())
    };
    for order in orders(3) {
        let [a, b, c] = [0, 1, 2].map(|k| foot(order[k]));
        for (how, kept) in [
            ("from the left", a.least(b).least(c)),
            ("from the right", a.least(b.least(c))),
        ] {
            assert!(
                on_at(&kept).is_none(),
                "{order:?} {how}: on at one branch alone: {kept:?}"
            );
        }
    }
}

/// **Beside a search left open the foot kept is on nowhere**, wherever in the
/// fold the search stands and however near the others are: a member's may
/// settle nearer. Red where a foot decided nearer than the kept one is taken
/// clean.
#[test]
fn a_search_left_open_stays_open_in_every_order() {
    use crate::curves::one_foot::FootUnsettled;
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    let (c, straights) = zigzag(&[0.0, 2e-9]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let q = Point3::new(at(0.5), at(1e-10), at(0.0));
    let found = |i: usize| {
        let (lo, hi) = straights[i];
        ci.foot_within(q, (at(lo), at(hi)), at(0.5 * (lo + hi)), band())
    };
    let open = super::Foot {
        held: super::Standing::Seed(Some(FootUnsettled::Unproved { last: 0.4 })),
        own: None,
        ..ci.foot_at(q, at(0.4))
    };
    let feet = [found(0), found(1), open];
    assert!(on_at(&feet[0].least(feet[1])).is_some(), "the two alone");
    for order in orders(3) {
        let [a, b, c] = [0, 1, 2].map(|k| feet[order[k]]);
        for kept in [a.least(b).least(c), a.least(b.least(c))] {
            assert!(on_at(&kept).is_none(), "{order:?}: {kept:?}");
        }
    }
}

/// **What a box's foot says of a member's** ([`super::Foot::own`]), or why it
/// is wrong: the member's gap lies in the bounds, and its place within the
/// reach, by chords, which are no longer than the way. Nothing is said where the bounds are
/// unknown, or of the place where nothing admitted the foot.
fn holds(
    of: &super::Foot<'_, geom_core::Interval>,
    member: &super::Foot<'_, f64>,
) -> Result<(), String> {
    use geom_core::test_support::RawEnds as _;
    let Some(own) = of.own else {
        return Ok(());
    };
    let within = |away: f64, by: Option<Reach>| {
        let room = by.unwrap_or(Reach::metres(0.0)).plus(Reach::metres(1e-15));
        away <= 0.0 || Reach::metres(away).larger(room) == room
    };
    let gap = member.gap;
    let ends = |held: geom_core::Held<_>| held.ends().expect("a gap over a box has ends");
    let under = ends(own.least).lo() - gap;
    if !within(under, None) || !within(gap - ends(own.most).hi(), None) {
        return Err(format!("a member's gap {gap:e} is outside {own:?}"));
    }
    let placed = !matches!(of.held, super::Standing::Seed(_));
    let chords = 40;
    let at = |k: u32| {
        let part = f64::from(k) / f64::from(chords);
        member
            .carrier
            .eval(of.t.lo() + part * (member.t - of.t.lo()))
    };
    let away = (0..chords).map(|k| at(k).distance(at(k + 1))).sum();
    if placed && !within(away, of.reach()) {
        return Err(format!(
            "a member's place {} is outside {} within {:?}",
            member.t,
            of.t.lo(),
            of.reach()
        ));
    }
    Ok(())
}

/// **A box's foot holds every member's**, over folds of three and four feet,
/// drawn: branches about as near as the zero, a box among them, some of the
/// pieces cut just short of it so that a foot is its piece's end, and the feet
/// in a drawn order, folded from the left or the right. A member folds the same
/// feet in the same way ([`holds`]). The draws are fixed. Red where the fold
/// keeps the kept foot's gap alone, and where two pieces' ends of one name are
/// one place.
#[test]
fn a_fold_of_three_and_four_feet_holds_every_members() {
    use geom_core::{Interval, Real};
    const DRAWS: usize = 40;
    let at = Interval::from_f64;
    let mut rng = test_utils::fuzz::Rng::from_seed(0x0f32);
    let mut on = 0;
    for draw in 0..DRAWS {
        let n = 3 + draw % 2;
        let heights: Vec<f64> = (0..n).map(|_| rng.range(0.0, 1.4e-9)).collect();
        let (c, mut straights) = zigzag(&heights);
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let wide = 10f64.powf(rng.range(-11.5, -9.2));
        let (x, y) = (rng.range(0.2, 0.8), rng.range(-1e-10, 1.5e-9));
        // Half the pieces are cut just short of the point, at either end.
        for (i, (lo, hi)) in straights.iter_mut().enumerate() {
            let part = if i.is_multiple_of(2) { x } else { 1.0 - x };
            let under = *lo + part * (*hi - *lo);
            let short = rng.range(0.0, 1e-12);
            match rng.below(4) {
                0 => *hi = under - short,
                1 => *lo = under + short,
                _ => {}
            }
        }
        let mut order: Vec<usize> = (0..n).collect();
        for k in (1..n).rev() {
            order.swap(k, rng.below(k + 1));
        }
        let left = rng.below(2) == 0;
        let q = Point3::new(at(x), Interval::from_bounds(y - wide, y + wide), at(0.0));
        let kept = folded(
            order.iter().map(|&i| {
                let (lo, hi) = straights[i];
                ci.foot_within(q, (at(lo), at(hi)), at(0.5 * (lo + hi)), band())
            }),
            left,
        );
        on += usize::from(on_at(&kept).is_some());
        for k in 0..5 {
            let m = Point3::new(x, y + wide * (f64::from(k) * 0.49 - 0.98), 0.0);
            let own = folded(
                order.iter().map(|&i| {
                    let (lo, hi) = straights[i];
                    c.foot_within(m, (lo, hi), 0.5 * (lo + hi), band())
                }),
                left,
            );
            if let Err(why) = holds(&kept, &own) {
                panic!("draw {draw}: {heights:?} in {order:?}, at {m:?}: {why}");
            }
        }
    }
    assert!(on > DRAWS / 10, "{on} of {DRAWS} boxes are on");
}

/// **An end that some members search from holds the others' feet**, on three
/// branches with the seed on the middle one:
/// - the lower end is about the zero farther than the seed's foot, so some
///   members never search from it and keep a foot farther than what it finds.
///   Red where the bound on a member's gap is taken from the end's foot too;
/// - the seed's and the lower end's feet tie, and the upper end is farther than
///   the one by less than the zero and than the other, at some members, by
///   more. Those do not search from it, though its foot is the nearest. Red
///   where the upper end is read against the kept foot's gap: the box is on at
///   it alone.
#[test]
fn an_end_that_some_members_search_from_holds_the_others() {
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    for (what, heights, [lower, upper], [wide, high]) in [
        (
            "the lower end",
            [1e-9, 1.8e-9, 1.4e-9],
            [-1.8e-9, 1e-10],
            [5e-11, 1e-12],
        ),
        (
            "the upper end",
            [1.35e-9, 4.5e-10, 1e-9],
            [-2e-10, 1.29e-9],
            [1e-12, 1.5e-10],
        ),
    ] {
        let (c, _) = zigzag(&heights);
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let (speed, y) = (5.0, 1e-9);
        let (lo, hi) = (0.1 + lower / speed, 0.9 + upper / speed);
        let across = |mid: f64, by: f64| Interval::from_bounds(mid - by, mid + by);
        let q = Point3::new(across(0.5, wide), across(y, high), at(0.0));
        let kept = ci.foot_within(q, (at(lo), at(hi)), at(0.5), band());
        assert!(kept.own.is_some(), "{what}: every search settles: {kept:?}");
        let mut on = [false; 2];
        for k in 0..25 {
            let part = |i: i32| f64::from(i) * 0.45 - 0.9;
            let m = Point3::new(0.5 + wide * part(k % 5), y + high * part(k / 5), 0.0);
            let own = c.foot_within(m, (lo, hi), 0.5, band());
            if let Err(why) = holds(&kept, &own) {
                panic!("{what}, at {m:?}: {why}");
            }
            if let Some((t, _)) = on_at(&own) {
                on[usize::from(t > 0.5)] = true;
            }
        }
        assert_eq!(
            on, [true; 2],
            "{what}: members are on at both ends' branches"
        );
    }
}

/// **A seed that a member may keep is within the reach**: over a box that
/// leaves open whether the admitted foot is farther than the seed by the zero,
/// the foot stands for both places, and the seed's gap can be the less. Red where
/// the admitted foot is taken alone, or either of the two gaps alone.
#[test]
fn a_foot_found_over_a_box_holds_the_seed_that_a_member_may_keep() {
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    let (c, _) = zigzag(&[0.0]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let seed = 0.5 + 1e-10;
    let found = |high: f64| {
        let q = Point3::new(at(0.5), Interval::from_bounds(0.0, high), at(0.0));
        ci.settle(q, ci.foot_at(q, at(seed)), None, band())
    };
    let away = Reach::metres(0.9e-10);
    let far = |foot: super::Foot<'_, Interval>| {
        let reach = foot.reach().unwrap_or(Reach::metres(0.0));
        reach.larger(away) == reach
    };
    assert!(
        !far(found(5e-10)),
        "no member keeps the seed: {:?}",
        found(5e-10)
    );
    assert!(far(found(3e-9)), "a member may: {:?}", found(3e-9));
    // A seed read nearer than the admitted foot, by the zero at some members.
    let q = Point3::new(at(0.5), at(3e-9), at(0.0));
    let near = super::Foot {
        own: Some(super::Own::lone(
            Interval::from_bounds(1.5e-9, 2.5e-9),
            None,
        )),
        ..ci.foot_at(q, at(seed))
    };
    let own = ci
        .settle(q, near, None, band())
        .own
        .expect("the search settles");
    let ends = |held: geom_core::Held<_>| held.ends().expect("a gap over a box has ends");
    let (least, most) = (ends(own.least).lo(), ends(own.most).hi());
    assert!(least <= 1.5e-9, "a member's gap is the seed's: {least:e}");
    assert!(
        most >= 3e-9,
        "a member's gap is its admitted foot's: {most:e}"
    );
}

/// **Two gaps nearer than an admission's reach leave both feet**: the kept
/// foot is decided nearer as read, and a member's own can be the other. Red
/// where a foot's bounds are its gap alone: the other is dropped.
#[test]
fn a_gap_admitted_within_a_reach_drops_no_foot_inside_it() {
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    let (c, _) = zigzag(&[0.0, 4e-10]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let foot = |t: f64, gap: f64, reach: f64| super::Foot {
        held: super::Standing::Admitted,
        gap: at(gap),
        own: Some(super::Own::lone(at(gap), Some(Reach::metres(reach)))),
        ..ci.foot_at(Point3::new(at(0.5), at(1e-10), at(0.0)), at(t))
    };
    for (reach, both) in [(1.5e-10, true), (0.5e-10, false)] {
        let kept = foot(1.0 / 6.0, 1e-10, reach).least(foot(5.0 / 6.0, 3e-10, reach));
        let far = kept.reach() != Some(Reach::metres(reach));
        assert_eq!(far, both, "a reach of {reach:e}: {kept:?}");
    }
}

/// **A member that does not read the other foot keeps its own gap**: at a tie
/// with a foot that only some members read, the bounds go up to the greater
/// gap. Red where they stop at the lesser, as for a foot that every member
/// reads.
#[test]
fn a_tie_that_some_members_read_keeps_the_greater_gap() {
    use super::ReadBy;
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    let (c, _) = zigzag(&[0.0]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let foot = |t: f64, lo: f64, hi: f64| {
        let gap = Interval::from_bounds(lo, hi);
        super::Foot {
            held: super::Standing::Admitted,
            gap,
            own: Some(super::Own::lone(gap, None)),
            ..ci.foot_at(Point3::new(at(0.5), at(0.0), at(0.0)), at(t))
        }
    };
    for (read, most) in [(ReadBy::Every, 3e-10), (ReadBy::Some, 4e-10)] {
        let kept = foot(0.5, 2e-10, 4e-10).nearer(foot(0.6, 1e-10, 3e-10), read);
        let own = kept.own.expect("both are known");
        let hi = own.most.ends().expect("a gap over a box has ends").hi();
        assert_eq!(hi, most, "read by {read:?}");
    }
}

/// **An end that some members read is dropped where every member keeps the
/// foot in hand**, as one that all read is: whether a member reads it or not, it
/// has the nearer. Red where only an end that all read is dropped.
#[test]
fn an_end_that_some_members_read_is_dropped_past_the_foot_in_hand() {
    use super::ReadBy;
    use geom_core::{Interval, Real, SpanLocate as _};
    let at = Interval::from_f64;
    let (c, _) = zigzag(&[0.0]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let foot = |t: f64, gap: f64| super::Foot {
        held: super::Standing::Admitted,
        gap: at(gap),
        own: Some(super::Own::lone(at(gap), None)),
        ..ci.foot_at(Point3::new(at(0.5), at(0.0), at(0.0)), at(t))
    };
    let (near, far) = (foot(0.5, 1e-10), foot(0.6, 5e-10));
    for (read, first, other, dropped) in [
        (ReadBy::Every, near, far, true),
        (ReadBy::Some, near, far, true),
        (ReadBy::Every, far, near, true),
        (ReadBy::Some, far, near, false),
    ] {
        let kept = first.nearer(other, read);
        assert_eq!(kept.gap.point_value(), Some(1e-10), "the nearer is kept");
        assert_eq!(kept.reach().is_none(), dropped, "{read:?}: {kept:?}");
    }
}

/// **A reach over two feet holds what each of them stands for**: a foot that
/// is kept beside another, each with a reach of its own, has the larger of its
/// own and of the way to the other with the other's. Red where either's own
/// reach is dropped.
#[test]
fn a_reach_over_two_feet_holds_each_ones_own() {
    let c = Curve3::line(Point3::origin(), crate::stated_direction(Vec3::unit_x()));
    let foot = |t: f64, reach: f64| {
        let foot = c.foot_at(Point3::origin(), t);
        super::Foot {
            own: Some(super::Own::lone(foot.gap, Some(Reach::metres(reach)))),
            ..foot
        }
    };
    let within = |reach: Option<Reach>, lo: f64, hi: f64| {
        let reach = reach.expect("two places have a reach");
        reach.larger(Reach::metres(hi)) == Reach::metres(hi)
            && reach.larger(Reach::metres(lo)) == reach
    };
    let over = foot(0.0, 0.5).reach_over(&foot(1.0, 0.25));
    assert!(within(over, 1.25, 1.26), "the other's own: {over:?}");
    let over = foot(0.0, 5.0).reach_over(&foot(1.0, 0.25));
    assert!(within(over, 5.0, 5.0), "the kept one's own: {over:?}");
}

/// A closed clamped cubic, its ends one stated point, its net and weights each
/// drawn about one shape.
fn closed_clamped(rng: &mut test_utils::fuzz::Rng) -> Curve3<f64> {
    let end = Point3::new(rng.range(-0.2, 0.2), rng.range(-0.2, 0.2), 0.3);
    let mut v =
        |x: f64, y: f64| Point3::new(x + rng.range(-0.1, 0.1), y + rng.range(-0.1, 0.1), 0.3);
    let mut knots = vec![0.0; 4];
    knots.extend([0.25, 0.5, 0.75]);
    knots.extend([1.0; 4]);
    let points = vec![
        end,
        v(0.4, 0.0),
        v(1.1, 0.6),
        v(0.3, 1.7),
        v(-0.9, 0.8),
        v(-0.4, 0.0),
        end,
    ];
    Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
            points,
            (0..7).map(|_| rng.range(0.7, 1.4)).collect(),
        )
        .unwrap(),
    ))
}

/// **A closed clamped spline is on at its join, however wide the box**. Net
/// and point move together with one parameter, so the point is the join at every
/// member, and the gap is zero in the expressions though its numbers have the
/// box's width. The join has two names, the domain's ends, a loop's length
/// apart. Red where the closure is read off the numbers, or not at all.
#[test]
fn a_closed_splines_join_is_on_over_a_wide_box() {
    use geom_core::sym::with_session;
    use geom_core::{Interval, ParamSymbol, Real, Sym, SymBudget};
    type Boxed = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let mut rng = test_utils::fuzz::Rng::from_seed(0x10f);
    for (draw, wide) in [1e-2, 1e-7, 1e-12].into_iter().enumerate() {
        let c = closed_clamped(&mut rng);
        let said = with_session(budget, || {
            let moves = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("join_moves")),
                Interval::from_bounds(0.5 - wide, 0.5 + wide),
                0.5 - wide,
                0.5 + wide,
            );
            let f = Boxed::from_f64;
            let by = Vec3::new(moves, f(0.0), f(0.0));
            let Curve3::Nurbs(net) = c.fixture_at::<Boxed>(geom_core::lift::Embed) else {
                unreachable!("a spline's fixture is one")
            };
            let c = Curve3::Nurbs(std::sync::Arc::new(net.map_points(|p| p + by)));
            let q = c.eval(f(0.0));
            let foot = c.foot_within(q, (f(0.0), f(1.0)), f(0.0), band());
            (
                on_at(&foot).is_some(),
                format!("{:?} {:?}", foot.held, foot.reach()),
            )
        })
        .0;
        assert!(
            said.0,
            "draw {draw}, a box of {wide:e}: not on at its foot: {}",
            said.1
        );
    }
}

/// **A search left open costs a loop's join its own foot**, today's answer and
/// not the wanted one
/// (`work/boxfinish/a-search-left-open-over-a-box-costs-a-foot-that-every-member-has.md`).
/// The loop is mirrored about its join, and stands still, with the point there
/// at no width: a member is on at its own foot whatever the seed. The box is
/// on by the walk where the seed is the farthest point, whose search does not
/// settle over a box, and where the two ends are stated a rounding apart, which
/// shows no closure.
#[test]
fn a_search_left_open_costs_a_joins_own_foot() {
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    for (off, seed, own) in [
        (0.0, 0.0, true),
        (0.0, 0.3, true),
        (0.0, 0.5, false),
        (0.0, 1.0, true),
        (1e-16, 0.0, false),
        (1e-16, 0.5, false),
    ] {
        let mut knots = vec![0.0; 4];
        knots.extend([0.25, 0.5, 0.75]);
        knots.extend([1.0; 4]);
        let net = [
            (0.0, 0.0),
            (0.0, -0.5),
            (0.7, -0.9),
            (1.6, 0.0),
            (0.7, 0.9),
            (0.0, 0.5),
            (off, 0.0),
        ];
        let c = Curve3::Nurbs(std::sync::Arc::new(
            crate::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
                net.map(|(x, y)| Point3::new(x, y, 0.3)).to_vec(),
                vec![1.0; 7],
            )
            .unwrap(),
        ));
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let p = c.eval(0.0);
        assert!(
            on_at(&c.foot(p, seed, band())).is_some(),
            "a member, the ends {off:e} apart, from {seed}"
        );
        let foot = ci.foot(Point3::new(at(p.x), at(p.y), at(p.z)), at(seed), band());
        assert_eq!(
            on_at(&foot).is_some(),
            own,
            "the ends {off:e} apart, from {seed}: {:?}",
            foot.held
        );
        assert!(foot.on_carrier(band()).is_ok(), "the walk answers");
    }
}

/// **Two intervals' ends of one name are two places**: pieces cut just short of
/// the point on each of two branches, so that each piece's foot is its own upper
/// end. The box ties them, and is on at neither alone, whether the two are
/// folded or the three pieces of a tube. Red where an end is known by its name.
#[test]
fn the_upper_ends_of_two_pieces_are_two_places() {
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    let short = 1e-12;
    let (c, _) = zigzag(&[0.0, 4e-10]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let cuts = [0.0, 0.5 / 3.0, 0.5, 2.0 / 3.0 + (0.5 - 2.0 * short) / 3.0];
    let x = 0.5 + short;
    let q = Point3::new(at(x), Interval::from_bounds(0.5e-10, 3.5e-10), at(0.0));
    let piece = |k: usize| {
        let (lo, hi) = (cuts[k], cuts[k + 1]);
        ci.foot_within(q, (at(lo), at(hi)), at(0.5 * (lo + hi)), band())
    };
    let ends = [piece(0), piece(2)];
    assert!(
        ends.iter().all(|f| matches!(
            f.held,
            super::Standing::End(crate::curves::one_foot::HeldEnd::Hi)
        )),
        "each piece's foot is its upper end: {ends:?}"
    );
    for (what, kept) in [
        ("two pieces", ends[0].least(ends[1])),
        ("three", ends[0].least(piece(1)).least(ends[1])),
    ] {
        assert!(
            on_at(&kept).is_none(),
            "{what}: on at one end alone: {kept:?}"
        );
    }
}

/// **An end found twice is one foot, however wide its parameter**: an interval
/// whose upper end has a width, the point beyond it, and the search from the
/// seed held at that end as the search from the end is. Red where the way
/// between the two is a reach.
#[test]
fn an_end_found_twice_is_one_foot() {
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    let (c, _) = zigzag(&[0.0]);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let hi = Interval::from_bounds(0.5 - 1e-3, 0.5 + 1e-3);
    let q = Point3::new(at(0.6), at(0.0), at(0.0));
    let foot = ci.foot_within(q, (at(0.1), hi), at(0.3), band());
    assert!(
        matches!(foot.held, super::Standing::End(_)),
        "{:?}",
        foot.held
    );
    assert_eq!(foot.reach(), None);
}

/// The fold of [`a_fold_of_three_and_four_feet_holds_every_members`]: each foot
/// into the one in hand, or each into what the rest of them come to.
fn folded<'c, T: Decide>(
    feet: impl DoubleEndedIterator<Item = super::Foot<'c, T>>,
    left: bool,
) -> super::Foot<'c, T> {
    if left {
        feet.reduce(super::Foot::least)
    } else {
        feet.rev().reduce(|rest, foot| foot.least(rest))
    }
    .unwrap()
}

/// **At a scalar that is a point, a foot beside a gap that is no number
/// keeps its own reach**: there is one member, and the foot is its own. Red
/// where the gap's own value is asked whether the scalar is a point, since a
/// gap that is no number has none.
#[test]
fn a_point_scalars_foot_beside_no_number_keeps_its_reach() {
    let c = ellipse(3.0, 0.5);
    let q = c.eval(1.1);
    let found = c.foot_within(q, (0.7, 1.5), 1.0, band());
    let lost = super::Foot {
        gap: f64::NAN,
        held: super::Standing::Seed(None),
        ..c.foot_at(q, 1.3)
    };
    let kept = found.least(lost);
    assert_eq!(kept.reach(), found.reach());
    let on = kept.on_carrier(band());
    assert!(
        matches!(
            on,
            Ok(OnCarrier::On {
                t: super::FootParam::Own(_),
                ..
            })
        ),
        "{on:?}"
    );
}

/// **A tie at one place stays on**: between the two ends of a whole turn,
/// which are one point, and between two pieces that both hold the foot. The
/// box is on there, as its members are. Red where the way to the other foot
/// is taken the long way round, and where the first foot is not on itself.
#[test]
fn a_tie_at_one_place_stays_on() {
    use crate::curves::one_foot::HeldEnd;
    use geom_core::{Interval, Real};
    let at = Interval::from_f64;
    let c = ellipse(3.0, 0.5);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let turn = core::f64::consts::TAU;
    for start in [0.3, 1.1, 2.0, 4.5] {
        let q = boxed(c.eval(start), 1e-12);
        let end = |end, t: f64| super::Foot {
            held: super::Standing::End(end),
            ..ci.foot_at(q, at(t))
        };
        let piece =
            |lo: f64, hi: f64| ci.foot_within(q, (at(lo), at(hi)), at(0.5 * (lo + hi)), band());
        for (what, one, other) in [
            (
                "a turn's ends",
                end(HeldEnd::Lo, start),
                end(HeldEnd::Hi, start + turn),
            ),
            (
                "two pieces",
                piece(start - 0.4, start + 0.1),
                piece(start - 0.1, start + 0.4),
            ),
        ] {
            let kept = one.least(other);
            let on = kept.on_carrier(band());
            assert!(
                matches!(
                    on,
                    Ok(OnCarrier::On {
                        t: super::FootParam::Own(_),
                        ..
                    })
                ),
                "{what} at {start}: {on:?}"
            );
        }
    }
}

/// **Below the band's zero, `On` certifies the point and not the
/// branch**. A hairpin whose branches lie 1e-10 apart, inside the 1e-9
/// zero, reads `On` at the seed's branch (`t = 0.92`, the reversed
/// tangent): at `Interval` on a ±1e-10 box, and at `f64` too, since the
/// foot is searched from its seed alone and its gap there, with the
/// reach its admission carries, is in the zero. Both are true of the
/// point: it lies within the band of the carrier at either parameter. A
/// reader of the branch (a tangent) rests on the boundary being embedded
/// at the band, which the at-rest gate certifies (`DESIGN.md`
/// `[topology.tiers]`), not on `On`. Red at `Interval` where the seed's
/// foot's reach grows past what its gap leaves of the zero (the walk's
/// kept piece then reads the other branch), or where the search leaves
/// the seed's branch.
#[test]
fn a_hairpin_closer_than_the_band_certifies_on_at_the_seeds_branch_at_interval() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    let (c, p) = hairpin(1e-10);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let on = ci.on_carrier(boxed(p, 1e-10), Interval::from_f64(0.92), band());
    assert!(
        matches!(on, Ok(OnCarrier::On { t: super::FootParam::Own(t) | super::FootParam::Restarted(t), .. }) if t.lo() > 0.5),
        "On's t is the seed's branch below the band at Interval: {on:?}"
    );
    assert!(
        matches!(c.on_carrier(p, 0.92, band()), Ok(OnCarrier::On { t: super::FootParam::Own(t) | super::FootParam::Restarted(t), .. }) if t > 0.5),
        "at f64 too, On at the seed's branch"
    );
}

/// **A spline's point reads on at its own branch from any seed**: on a
/// cubic spline of five knot spans, a point on the carrier at `t = 0.35`
/// lies 0.05 from a stationary point near `t = 0.03`. A seed in that
/// stationary point's basin polishes there, off the zero; the Off's walk
/// keeps the piece about `t = 0.35`, and the polish restarted there reads
/// `On` at `t = 0.35` (module docs, "Where the walk keeps a piece"), from
/// every seed.
#[test]
fn a_splines_point_reads_on_at_its_own_branch_from_any_seed() {
    let c = Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 0.2, 0.4, 0.6, 0.8, 1.0, 1.0, 1.0, 1.0],
                3,
            )
            .unwrap(),
            vec![
                Point3::new(0.25350192097619306, 1.366246580479202, 0.10734265927471985),
                Point3::new(
                    0.8036949878629633,
                    0.013067913669976727,
                    0.03308834410972377,
                ),
                Point3::new(1.480946409416911, 0.4537707418975514, 0.1764560519141859),
                Point3::new(0.03646373591417751, 1.0290841026582689, 0.07594285140734353),
                Point3::new(0.4630589620214056, 1.7067471422313527, 0.031091972942131577),
                Point3::new(1.1544836707277542, 0.48528073793130444, 0.01100075298321821),
                Point3::new(0.7893432608276867, 1.5915056214557455, 0.025122531729525922),
                Point3::new(1.2935210084059152, 1.3895124153536436, 0.08367157011772855),
            ],
            vec![1.0; 8],
        )
        .unwrap(),
    ));
    let p = c.eval(0.35);
    for seed in [0.0, 0.3, 0.5, 1.0] {
        let read = c.foot(p, seed, band()).on_carrier(band());
        assert!(
            matches!(read, Ok(OnCarrier::On { t: super::FootParam::Own(t) | super::FootParam::Restarted(t), .. }) if (t - 0.35).abs() < 1e-6),
            "seed {seed}: on at the point's own branch: {read:?}"
        );
    }
}

/// The reads of a foot's seed in `code` (comment- and string-blanked
/// text): each `.seed()` call, and each path from `Foot` to `::seed` in
/// any spelling (`Foot::seed`, `Foot::<f64>::seed`, the qualified
/// `<geom::Foot<'_, f64>>::seed`, a method reference `.map(Foot::seed)`),
/// the path ending at the first `(`, `)`, `;`, `{` or `}`.
fn seed_reads(code: &str) -> usize {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let calls = code.matches(".seed()").count();
    let paths = code
        .match_indices("Foot")
        .filter(|&(at, _)| !code[..at].ends_with(ident))
        .filter(|&(at, _)| {
            let rest = &code[at + 4..];
            let end = rest.find(['(', ')', ';', '{', '}']).unwrap_or(rest.len());
            rest[..end].trim_end().ends_with("::seed")
                || rest[..end]
                    .find("::seed")
                    .is_some_and(|k| !rest[k + 6..].starts_with(ident))
        })
        .count();
    calls + paths
}

/// **`seed_reads` sees every spelling**: a row a bug in the count could
/// break, on text, not on the tree.
#[test]
fn every_spelling_of_a_seed_read_is_counted() {
    for (code, n) in [
        ("f.seed()", 1),
        ("geom::Foot::seed(f)", 1),
        ("geom::Foot::<f64>::seed(f)", 1),
        ("<geom::Foot<'_, f64>>::seed(f)", 1),
        ("feet.map(Foot::seed)", 1),
        ("fn _v(f: Foot<'_, f64>) -> f64 { f.seed() }", 1),
        ("Foot::seed_of(f); BigFoot::seed(f); Foot::nearest(f)", 0),
        ("cell.seed(); a.seed()", 2),
    ] {
        assert_eq!(seed_reads(code), n, "{code}");
    }
}

/// **A foot's seed is read only where it seeds a search or a bound**
/// (module docs, "A foot has no bare parameter"). [`super::Foot::seed`]
/// returns the same field as [`OnCarrier::On`]'s `t`, so the type alone
/// cannot keep a verdict reader off it: every file under `crates/*/src`
/// that reads it ([`seed_reads`]) is listed here with the number of reads
/// and what they seed. A new read goes red here, in a listed file or not,
/// and owes either a certificate (`On`'s `t`, [`super::Foot::nearest`])
/// or its count raised with its reason.
///
/// Blind spots: `.seed()` is a method name, not a type, so another
/// type's `seed()` is counted too and listed as such; a `Foot` renamed on
/// import (`use geom::Foot as F`) is not seen; and `tests/`, `benches`
/// and `demos` are not scanned (only `crates/*/src`, where the
/// `#[cfg(test)]` rows are).
#[test]
fn a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound() {
    const READERS: &[(&str, usize, &str)] = &[
        (
            "geom/src/curves/on_carrier/rows.rs",
            11,
            "the foot's own rows",
        ),
        (
            "geom-brep/src/curve_pair/walk.rs",
            1,
            "the end and witness feet (`polished_feet`) name where a place lies along \
             the carrier, past the span too, not whether a point is on the span: they \
             seed `read_both`, which reads the span's certificate; the stop reads its \
             polished pair as a pair, no foot",
        ),
        (
            "geom-brep/src/curve_pair/pose.rs",
            1,
            "a candidate's parameters seed the pose's reading of the pair",
        ),
        (
            "geom-brep/src/curve_pair/pose/window.rs",
            1,
            "the bound along `b` reads the speed at the seed, anchored on the gap",
        ),
        (
            "geom-brep/src/curve_pair/span.rs",
            1,
            "`Span::beside` starts the closest pair's polish at it",
        ),
        (
            "topo/src/clearance/part_distance.rs",
            1,
            "a row's chord takes its ends at points of the edge, near the places it asks \
             for: any point of the edge will do",
        ),
        (
            "geom-brep/src/curve_pair/span_rows.rs",
            16,
            "the held-end row reads that the foot over the span stopped exactly at an \
             end, the far-foot rows that it stopped at a stationary point inside the \
             span, and the axis-point row that the chosen parameter is the seed: each \
             the premise of the place it pins",
        ),
        (
            "topo/src/boolean/edge_join.rs",
            2,
            "`walk` seeds each sample's foot from the last one's, in the turn nearest it \
             on a closed carrier, and its last is the far end's parameter on the kept \
             carrier: the foot's parameter taken as the end's, which no reading certifies \
             (`work/onehome/a-joins-periodic-far-end-is-read-off-a-foots-uncertified-parameter.md`)",
        ),
        (
            "topo/src/offset_derive.rs",
            2,
            "`passes_nearest` answers a place on a carrier near a point: a marched \
             section's component is chosen by its gap and its tangent there, the ends' \
             feet are sought from it, and a corner on two surfaces alone is put at it, \
             which lies on both wherever along the section it stopped",
        ),
        (
            "topo/src/solid_contain/curved_edges.rs",
            1,
            "the ray's foot iteration carries its point to the closest approach, which \
             `Span::read` reads",
        ),
        (
            "topo/src/spheroid_region.rs",
            1,
            "the point of an edge that its side is read at, near a query beside it: any \
             point of the edge will do, and what the side is read on is shown at it",
        ),
        (
            "topo/src/touch_arc.rs",
            2,
            "a corner's parameter on an edge that it is on, and the place on the other \
             carrier that an edge's end is measured to: both taken from the foot, which \
             no reading certifies \
             (`work/atrest/a-touchs-arc-is-read-from-feet-that-nothing-certifies.md`)",
        ),
        (
            "geom-brep/src/ssi/exhaust.rs",
            1,
            "a cell's own `seed()`, not a foot's",
        ),
        (
            "geom/src/curves/one_foot/exact_rows.rs",
            3,
            "the one foot's exact rows, which read the foot a dual stores against its base's",
        ),
        (
            "geom/src/curves/one_foot/rows.rs",
            4,
            "the one foot's rows, which read the admitted foot a dual stores against its \
             base's",
        ),
        (
            "viewer/src/placement.rs",
            1,
            "a field number's own `seed()` (`props::FieldNumber`, the text a keyboard \
             edit opens on), not a foot's",
        ),
        (
            "viewer/src/props.rs",
            2,
            "a field number's own `seed()` (`props::FieldNumber`, the text a keyboard \
             edit opens on), not a foot's",
        ),
        (
            "viewer/src/scene.rs",
            1,
            "a field number's own `seed()` (`props::FieldNumber`, the text a keyboard \
             edit opens on), not a foot's",
        ),
        (
            "viewer/src/test_support.rs",
            1,
            "a field number's own `seed()` (`props::FieldNumber`, the text a keyboard \
             edit opens on), not a foot's",
        ),
        (
            "viewer/src/widgets.rs",
            2,
            "a field number's own `seed()` (`props::FieldNumber`, the text a keyboard \
             edit opens on), not a foot's",
        ),
        (
            "viewer/src/session/range.rs",
            1,
            "a certified range's own `seed()` (`editor_core::CertifiedRange`, how far \
             its search looked), not a foot's",
        ),
        (
            "pncad-py/src/py/range.rs",
            1,
            "a certified range's own `seed()` (`editor_core::CertifiedRange`, how far \
             its search looked), not a foot's",
        ),
    ];
    let crates = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found: Vec<(String, usize)> = test_utils::source::rust_sources(&crates)
        .into_iter()
        .filter_map(|f| {
            let p = f
                .strip_prefix(&crates)
                .ok()?
                .to_string_lossy()
                .replace('\\', "/");
            if !p.contains("/src/") {
                return None;
            }
            let code = test_utils::source::code_only(&std::fs::read_to_string(&f).unwrap());
            let n = seed_reads(&code);
            (n > 0).then_some((p, n))
        })
        .collect();
    found.sort();
    let mut want: Vec<(String, usize)> =
        READERS.iter().map(|&(p, n, _)| (p.to_owned(), n)).collect();
    want.sort();
    assert_eq!(
        found, want,
        "a foot's seed read outside its list, or a listed count moved"
    );
}

#[test]
#[ignore = "measurement: cargo nextest run -p geom --cargo-profile release --run-ignored only -E 'test(measure_spline_foot_misses)' --no-capture"]
fn measure_spline_foot_misses() {
    let mut rng = test_utils::fuzz::Rng::from_seed(0x5eed_f007);
    let (mut misses, mut total) = (0usize, 0usize);
    let mut curves_missing = 0usize;
    let mut spent = std::time::Duration::ZERO;
    for _ in 0..300 {
        let ctrl: Vec<Point3<f64>> = (0..8)
            .map(|_| {
                Point3::new(
                    rng.range(0.0, 1.5),
                    rng.range(0.0, 1.8),
                    rng.range(0.0, 0.2),
                )
            })
            .collect();
        let c = Curve3::Nurbs(std::sync::Arc::new(
            crate::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(
                    vec![0.0, 0.0, 0.0, 0.0, 0.2, 0.4, 0.6, 0.8, 1.0, 1.0, 1.0, 1.0],
                    3,
                )
                .unwrap(),
                ctrl,
                vec![1.0; 8],
            )
            .unwrap(),
        ));
        let before = misses;
        for k in 1..100 {
            let p = c.eval(f64::from(k) / 100.0);
            for s in 0..21 {
                total += 1;
                let clock = std::time::Instant::now();
                let gap = c.foot(p, f64::from(s) / 20.0, band()).gap();
                spent += clock.elapsed();
                if gap > 1e-6 {
                    misses += 1;
                }
            }
        }
        curves_missing += usize::from(misses > before);
    }
    eprintln!(
        "MEASURE misses {misses} of {total}; curves with a miss {curves_missing} of 300; {:.2} us a foot",
        spent.as_secs_f64() * 1e6 / total as f64
    );
}

/// **A point's distance from a line's span or a circle's arc**, against
/// a dense walk of the interval as the oracle: on a segment past its end,
/// inside an arc (the circle's clearance), past an arc's end (the nearer
/// end), on the circle's axis (every point alike), an arc across the
/// seam and a reversed span. None on the kinds with no closed form.
#[test]
fn a_points_distance_within_a_span_is_the_dense_walks_least() {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
    let segment = Curve3::Line(crate::Line {
        origin: Point3::new(0.0, 0.0, 0.0),
        dir: crate::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
    });
    let dense = |c: &Curve3<f64>, q: Point3<f64>, (t0, t1): (f64, f64)| {
        (0..=20_000)
            .map(|k| (c.eval(t0 + (t1 - t0) * f64::from(k) / 20_000.0) - q).norm())
            .fold(f64::INFINITY, f64::min)
    };
    let cases = [
        (
            "a segment past its end",
            segment.clone(),
            Point3::new(2.0, 1.0, 0.0),
            (0.0, 1.0),
        ),
        (
            "a reversed span",
            segment,
            Point3::new(-1.0, 1.0, 0.0),
            (1.0, 0.0),
        ),
        (
            "inside an arc",
            circle(),
            Point3::new(3.0, 3.0, 1.5),
            (0.0, FRAC_PI_2),
        ),
        (
            "past an arc's end",
            circle(),
            Point3::new(-3.0, 0.0, 1.5),
            (0.0, FRAC_PI_2),
        ),
        (
            "on the circle's axis",
            circle(),
            Point3::new(0.0, 0.0, 3.0),
            (0.0, FRAC_PI_2),
        ),
        (
            "across the seam",
            circle(),
            Point3::new(1.0, -0.1, 1.0),
            (-FRAC_PI_4, FRAC_PI_4),
        ),
        (
            "past a seam arc's end",
            circle(),
            Point3::new(-1.0, -1.0, 1.0),
            (-FRAC_PI_4, FRAC_PI_4),
        ),
        (
            "a whole turn",
            circle(),
            Point3::new(-1.0, -1.0, 1.0),
            (0.0, 2.0 * PI),
        ),
    ];
    for (what, c, q, span) in cases {
        let got = c.distance_within(q, span).unwrap();
        let want = dense(&c, q, span);
        assert!(
            got <= want + 1e-12 && want - got < 1e-6,
            "{what}: distance_within {got} against the dense walk's {want}"
        );
    }
    for c in [ellipse(2.0, 1.0), spiric(), spline()] {
        assert!(
            c.distance_within(Point3::new(1.0, 1.0, 1.0), (0.0, 0.5))
                .is_none(),
            "no closed form on {c:?}"
        );
    }
}

/// **Whether a point's foot is in an arc is read as finely as the arc is
/// long** ([`Curve3::distance_within`]): arcs from twenty-five zeros to
/// that much short of a turn, half a turn among them, and points eleven
/// zeros of arc and more to either side of each end, off the circle and
/// off its plane, at the arc's middle and across from it too, and arcs of
/// more than a turn. Which side a foot is on is
/// known by construction: inside, the distance is the whole circle's, and
/// past an end the nearer end's. At `f64` it is that; over a box a
/// hundredth of a zero wide it encloses it, no wider than a tenth of one.
/// Red where the side is read off the cosine from the arc's middle, whose
/// slope at an end goes with the arc's length, or its gap's.
#[test]
fn an_arcs_distance_is_read_from_its_own_ends_at_every_length() {
    use core::f64::consts::{PI, TAU};
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let zero = ZERO / 2.0;
    let mut bad = Vec::new();
    let mut read = 0;
    for start in [0.0, 0.7, -2.9] {
        for long in [
            25.0 * zero,
            100.0 * zero,
            1e-3,
            1.0,
            PI - 30.0 * zero,
            PI,
            PI + 30.0 * zero,
            5.0,
            TAU - 1e-3,
            TAU - 100.0 * zero,
            TAU - 25.0 * zero,
            TAU.next_up() + 1e-12,
            7.0,
            5.0 * PI,
        ] {
            let span = (start, start + long);
            let mut feet = vec![
                (start + 0.5 * long, true),
                (start + 0.5 * long + PI, long >= TAU),
            ];
            for step in [11.0, 12.0, 40.0, 1e4, 1e7] {
                let by = step * zero;
                if by < 0.5 * long {
                    feet.extend([(start + by, true), (span.1 - by, true)]);
                }
                if by < 0.5 * (TAU - long) {
                    feet.extend([(start - by, false), (span.1 + by, false)]);
                }
            }
            for (at, inside) in feet {
                for (out, up) in [
                    (0.0, 0.0),
                    (11.0 * ZERO, 0.0),
                    (-0.5, 0.0),
                    (3.0, 0.0),
                    (0.0, 11.0 * ZERO),
                    (0.3, 1.0),
                ] {
                    let q =
                        c.eval(at) + Vec3::new(at.cos(), at.sin(), 0.0) * out + Vec3::unit_z() * up;
                    let want = if inside {
                        c.clearance(q).unwrap()
                    } else {
                        let ends = [span.0, span.1].map(|t| (q - c.eval(t)).norm());
                        ends[0].min(ends[1])
                    };
                    let got = c.distance_within(q, span).unwrap();
                    let of = |x: f64| Interval::from_bounds(x, x);
                    let boxed = ci
                        .distance_within(boxed(q, 0.01 * ZERO), (of(span.0), of(span.1)))
                        .unwrap();
                    read += 1;
                    if (got - want).abs() > 1e-3 * ZERO
                        || boxed.lo() > want
                        || boxed.hi() < want
                        || boxed.hi() - boxed.lo() > 0.1 * ZERO
                    {
                        bad.push(format!(
                            "{long} from {start}, foot {at}, {out} out, {up} up: \
                             {got:e}, {boxed:?} for {want:e}"
                        ));
                    }
                }
            }
        }
    }
    assert!(read > 2000, "{read} points");
    assert!(
        bad.is_empty(),
        "{} of {read}: {:#?}",
        bad.len(),
        &bad[..bad.len().min(8)]
    );
}

/// **Across the circle from a short arc, or from a short gap, a wide box
/// is still read on one side** ([`Curve3::distance_within`]): an arc of
/// twenty-five zeros and one that much short of a turn, and a box thirty
/// zeros wide each way about the point opposite the arc's middle, or the
/// middle opposite the gap. Both ends' sines straddle zero over such a box,
/// and which way it is turned from the middle does not. The first is a
/// diameter from the arc and the second is on it, to a few boxes' width.
/// Red where the turn from the middle is not read, on either.
#[test]
fn a_wide_box_across_from_a_short_arc_or_gap_is_read_on_one_side() {
    use core::f64::consts::{PI, TAU};
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let of = |x: f64| Interval::from_bounds(x, x);
    let short = 12.5 * ZERO;
    for start in [0.0, 0.7, -2.9] {
        for (long, at, want) in [
            (short, start + 0.5 * short + PI, 4.0),
            (TAU - short, start + 0.5 * (TAU - short), 0.0),
        ] {
            let q = boxed(c.eval(at), 30.0 * ZERO);
            let got = ci
                .distance_within(q, (of(start), of(start + long)))
                .unwrap();
            assert!(
                (got.lo() - want).abs() < 200.0 * ZERO && (got.hi() - want).abs() < 200.0 * ZERO,
                "{long} from {start}: {got:?} for {want}"
            );
        }
    }
}

/// **A box about the arc's end ray reads a floor under every point of
/// it, and never below the whole circle's clearance**: the box holds
/// points inside the arc and past it, and its reading encloses its
/// centre's distance with its low end at or above the clearance, which
/// bounds every point's distance from below. So does a box well inside
/// the arc. A box whose azimuth is named a
/// turn from the arc is `topo`'s `ring_path::arc_floor_rows`.
#[test]
fn a_box_about_the_arcs_end_ray_reads_a_floor_no_lower_than_the_clearance() {
    use core::f64::consts::FRAC_PI_2;
    use geom_core::test_support::RawEnds as _;
    let point = circle();
    let iv = |x: f64| geom_core::Interval::from_bounds(x, x);
    let c: Curve3<geom_core::Interval> = Curve3::circle(
        boxed(Point3::new(0.0, 0.0, 1.0), 0.0),
        Vec3::new(iv(0.0), iv(0.0), iv(1.0)),
        geom_core::Size::fixture(iv(2.0)),
        Vec3::new(iv(1.0), iv(0.0), iv(0.0)),
    );
    let span = (iv(0.0), iv(FRAC_PI_2));
    // On the ray of the arc's end at `π/2`, off the circle.
    let centre = Point3::new(0.0, 3.0, 1.5);
    let q = boxed(centre, 0.05);
    let got = c.distance_within(q, span).unwrap();
    let clear = c.clearance(q).unwrap();
    let truth = point.distance_within(centre, (0.0, FRAC_PI_2)).unwrap();
    assert!(
        got.lo() >= clear.lo() && got.lo() <= truth && truth <= got.hi(),
        "the reading encloses the box centre's distance {truth} and is no lower than the \
         clearance {clear:?}: {got:?}"
    );
    let inside = boxed(Point3::new(2.0, 2.0, 1.5), 0.05);
    let (read, clear) = (
        c.distance_within(inside, span).unwrap(),
        c.clearance(inside).unwrap(),
    );
    let truth = point
        .distance_within(Point3::new(2.0, 2.0, 1.5), (0.0, FRAC_PI_2))
        .unwrap();
    assert!(
        read.lo() >= clear.lo() && read.lo() <= truth && truth <= read.hi(),
        "a box well inside the arc reads its centre's distance {truth}, its low end the \
         clearance's {clear:?} or above: {read:?}"
    );
}

/// **A foot over an interval is no farther than the interval's ends**
/// (module docs, "The foot"): on an ellipse of a 60° pair of unit
/// cylinders, over the span `(−π/2, π/2 − 0.4)`, a point the pair's walk
/// read on its far side is seeded at the span's stop end. There the
/// distance grows into the span, so the held polish does not move, and
/// the start end is nearer. The foot is the least of the polish and the
/// ends. Red where the ends are not read: the foot stays at the stop
/// end, and the span reads the point past it by the wrong end (`sweep`'s
/// `bisector_nodes` rows went unsettled on that).
#[test]
fn a_foot_over_an_interval_is_no_farther_than_its_ends() {
    use core::f64::consts::FRAC_PI_2;
    let c = Curve3::Ellipse(crate::Ellipse::new(
        crate::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.866_025_403_784_438_5, -0.5),
            Vec3::new(0.0, 0.5, 0.866_025_403_784_438_5),
        ),
        geom_core::Size::fixture(2.0),
        geom_core::Size::fixture(1.0),
    ));
    let span = (-FRAC_PI_2, FRAC_PI_2 - 0.4);
    let q = Point3::new(
        0.198_669_330_795_061_2,
        -0.980_066_577_841_241_6,
        -1.697_525_107_621_187_7,
    );
    let foot = c.foot_within(q, span, span.1, band());
    let ends = [span.0, span.1].map(|t| (q - c.eval(t)).norm());
    assert!(
        foot.gap() <= ends[0].min(ends[1]),
        "the foot at {} ({:e}) is farther than an end ({:e}, {:e})",
        foot.seed(),
        foot.gap(),
        ends[0],
        ends[1]
    );
}

/// A periodic cubic through 23 points of a closed space curve, and its
/// base turn `(u₀, u₀ + T)`.
fn periodic_loop() -> (Curve3<f64>, (f64, f64)) {
    let points: Vec<Point3<f64>> = (0..23)
        .map(|i| {
            let a = core::f64::consts::TAU * f64::from(i) / 23.0;
            Point3::new(
                2.0 * a.cos(),
                a.sin() + 0.3 * (2.0 * a).cos(),
                0.5 * (3.0 * a).sin(),
            )
        })
        .collect();
    let net = crate::PeriodicNurbs3::interpolate(&points).unwrap();
    let turn = net.base_span();
    (Curve3::Periodic(std::sync::Arc::new(net)), turn)
}

/// **A periodic cubic's whole-carrier foot is free** (module docs, "The
/// foot"; [`Curve3::foot_within`]): the loop runs on past its base turn,
/// so the foot of its point a tenth of a turn past the turn's end, seeded
/// there, is found there, on the carrier. Red where the whole carrier's
/// foot is held to the base turn: held at its end, its gap is a tenth of
/// a turn's chord.
#[test]
fn a_periodic_cubics_whole_carrier_foot_runs_on_past_its_turn() {
    let (c, (u0, u1)) = periodic_loop();
    let t = u1 + 0.1 * (u1 - u0);
    let foot = c.foot(c.eval(t), t, band());
    assert!(
        foot.gap() < ZERO,
        "on the carrier past the turn: {:e}",
        foot.gap()
    );
    assert!(
        (foot.seed() - t).abs() < 1e-9,
        "the foot runs on: {} against {t}",
        foot.seed()
    );
}

/// **A periodic cubic's foot over a span is held to it** ([`Curve3::foot_within`]):
/// over the span a tenth to three tenths into the base turn, the foot of
/// the carrier's point six tenths in stays in the span, as a clamped
/// spline's does. Red where a periodic cubic's foot is free over a span
/// too: it polishes to the point's own parameter.
#[test]
fn a_periodic_cubics_foot_over_a_span_is_held_to_it() {
    let (c, (u0, u1)) = periodic_loop();
    let at = |f: f64| u0 + f * (u1 - u0);
    let span = (at(0.1), at(0.3));
    let t = c.foot_within(c.eval(at(0.6)), span, at(0.2), band()).seed();
    assert!(
        (span.0..=span.1).contains(&t),
        "the foot is held to the span: {t} in {span:?}"
    );
}

/// **A point on a circle's axis is read at a chosen parameter, alike at
/// every scalar**: its angle is undefined, so the foot's parameter is
/// chosen and its gap `|q − C(t)|` read there. At the centre, `f64` and a
/// zero-width `Interval` box record the same answer, and neither claims
/// the parameter nearest. Over
/// a wide box about the axis, the gap holds `|q − C(t)|` for each member
/// at the chosen `t`. Red where the chosen foot keeps the nearest claim,
/// and where the enclosure's whole turn is read as the parameter.
#[test]
fn a_point_on_a_circles_axis_is_read_at_a_chosen_parameter_alike_at_every_scalar() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real, k_stats::detached};
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let centre = Point3::new(0.0, 0.0, 1.0);
    let logged = |rec: &geom_core::k_stats::Detached| -> Vec<_> {
        rec.recorded()
            .verdicts
            .iter()
            .map(|v| (v.predicate, v.sign))
            .collect()
    };
    let (point, at_f64) = detached(|| c.on_carrier(centre, 0.3, band()));
    let (enclosed, at_box) =
        detached(|| ci.on_carrier(boxed(centre, 0.0), Interval::from_f64(0.3), band()));
    assert_eq!(name(point), "off", "the centre is off the circle at f64");
    assert_eq!(
        name(enclosed),
        "off",
        "the centre is off the circle at Interval"
    );
    let off = vec![(CarrierRead::On.erased(), geom_core::Sign::Positive)];
    assert_eq!(logged(&at_f64), off, "the answer, once, at f64");
    assert_eq!(logged(&at_box), off, "the answer, once, over a box");
    assert!(
        c.foot(centre, 0.3, band()).nearest().is_none(),
        "no nearest claim at f64"
    );
    let r = 1e-3;
    let foot = ci.foot(boxed(centre, r), Interval::from_f64(0.3), band());
    assert!(foot.nearest().is_none(), "no nearest claim over a wide box");
    let t = foot.seed();
    assert_eq!(t.lo(), t.hi(), "the chosen parameter is a point: {t:?}");
    let t = t.lo();
    let gap = foot.gap();
    let h = 0.5 * r;
    for (dx, dy, dz) in [(h, 0.0, 0.0), (0.0, -h, h), (-h, h, -h), (0.0, 0.0, 0.0)] {
        let member = (Point3::new(dx, dy, 1.0 + dz) - c.eval(t)).norm();
        assert!(
            gap.lo() <= member && member <= gap.hi(),
            "the member ({dx}, {dy}, {dz}) at {member} lies in the gap {gap:?}"
        );
    }
}

/// **At a dual the gap at a chosen parameter carries the distance's
/// derivative where the point moves along the axis**, the one motion that
/// has one there: read over intervals against `z/gap`, which no choice of
/// the parameter enters. Across the axis it does not
/// ([`at_a_dual_a_chosen_parameters_rate_across_the_axis_is_the_choices`]).
/// The parameter is claimed for nobody's (`Foot::nearest` is `None`).
#[test]
fn at_a_dual_a_chosen_parameters_gap_carries_the_rate_along_the_axis() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{DualInterval, Interval, Real};
    let l = DualInterval::from_f64;
    let c = Curve3::circle(
        Point3::new(l(0.0), l(0.0), l(1.0)),
        Vec3::unit_z(),
        geom_core::Size::fixture(l(2.0)),
        Vec3::unit_x(),
    );
    let near = Interval::from_bounds(-1e-12, 1e-12);
    let still = Interval::from_f64(0.0);
    let q = Point3::new(
        DualInterval::new(near, still),
        DualInterval::new(near, still),
        DualInterval::new(Interval::from_f64(2.5), Interval::from_f64(1.0)),
    );
    let foot = c.foot(q, DualInterval::from_f64(0.4), band());
    assert!(foot.nearest().is_none(), "no parameter is nearest there");
    let gap = foot.gap();
    // The circle is at z = 1 with radius 2, so the gap is 2.5.
    for (what, got, want) in [("gap", gap.value, 2.5), ("rate", gap.deriv, 1.5 / 2.5)] {
        assert!(
            got.lo() <= want && want <= got.hi() && got.hi() - got.lo() < 1e-9,
            "{what}: {got:?}, want {want}"
        );
    }
}

/// **At a dual a chosen parameter's gap carries no derivative of the
/// distance where the point moves across the axis**: the gap is one
/// number at two choices, and its rate is a different one at each, of
/// either sign (`-r cos t / gap`). So a reader takes the gap's value.
#[test]
fn at_a_dual_a_chosen_parameters_rate_across_the_axis_is_the_choices() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{DualInterval, Interval, Real};
    let l = DualInterval::from_f64;
    let c = Curve3::circle(
        Point3::new(l(0.0), l(0.0), l(1.0)),
        Vec3::unit_z(),
        geom_core::Size::fixture(l(2.0)),
        Vec3::unit_x(),
    );
    let near = Interval::from_bounds(-1e-12, 1e-12);
    let (still, moves) = (Interval::from_f64(0.0), Interval::from_f64(1.0));
    let q = Point3::new(
        DualInterval::new(near, moves),
        DualInterval::new(near, still),
        DualInterval::from_f64(2.5),
    );
    let gap = |t: f64| c.foot(q, l(t), band()).gap();
    let (a, b) = (gap(0.4), gap(2.4));
    for g in [a, b] {
        assert!(g.value.lo() <= 2.5 && 2.5 <= g.value.hi(), "{g:?}");
    }
    assert!(a.deriv.hi() < -0.5, "at t = 0.4: {:?}", a.deriv);
    assert!(b.deriv.lo() > 0.5, "at t = 2.4: {:?}", b.deriv);
}

/// **A point on a circle's axis names no nearest parameter, at every
/// scalar**: [`Curve3::nearest`] answers [`super::Nearest::Every`] with
/// the point's one distance, `√(r² + h²)`, as [`super::Foot::nearest`]
/// names none. `r = 3`, `h = 4`: the distance is `5`, exact. At `f64`,
/// on a thin box and on a ±1e-3 box reaching the axis, centres from the
/// origin out to `1e9`.
/// - The wide box's distance is a lower bound on its members' distances
///   (its low end at most the nearest member's, a corner of the box). Red
///   where the distance is read at a point of the circle
///   (`|q − C(near)|`). Its width here, on this z frame, is within `6r`:
///   that is this fixture's figure, not a bound on every frame (a tilted
///   frame's rounding widens it).
/// - A point a few ulps of the centre's own magnitude beside the axis is
///   directed, at `f64` and on its thin box, and reads its angle, `0`;
///   so is a box with width beside it that does not reach it. Red where
///   every enclosure reads undirected.
/// - A line reads its projection, whatever the seed, and an ellipse
///   nothing (its centre is not equidistant).
#[test]
fn a_point_on_a_circles_axis_names_no_nearest_parameter_at_every_scalar() {
    use super::Nearest;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real, lift::Embed};
    let thin = |p: Point3<f64>| {
        Point3::new(
            Interval::from_f64(p.x),
            Interval::from_f64(p.y),
            Interval::from_f64(p.z),
        )
    };
    for o in [0.0, 1e3, 1e6, 1e9] {
        let centre = Point3::new(o, -o, o);
        let c = Curve3::circle(
            centre,
            Vec3::unit_z(),
            geom_core::Size::fixture(3.0),
            Vec3::unit_x(),
        );
        let ci: Curve3<Interval> = c.fixture_at(Embed);
        let q = Point3::new(o, -o, o + 4.0);
        assert_eq!(
            c.nearest(q, 0.3),
            Nearest::Every { clearance: 5.0 },
            "{o:e}: every point, 5 from it, at f64"
        );
        let Nearest::Every { clearance: d } = ci.nearest(thin(q), Interval::from_f64(0.3)) else {
            panic!("{o:e}: every point on the thin box")
        };
        assert!(
            d.lo() <= 5.0 && 5.0 <= d.hi() && d.hi() - d.lo() <= 1e-12,
            "{o:e}: {d:?}"
        );
        let r = 1e-3;
        let Nearest::Every { clearance: d } = ci.nearest(boxed(q, r), Interval::from_f64(0.3))
        else {
            panic!("{o:e}: every point on the box reaching the axis")
        };
        // The box as it rounds, from its own bounds (each difference is
        // exact): its corner nearest the circle.
        let qb = boxed(q, r);
        let reach = |x: Interval, at: f64| (x.hi() - at).max(at - x.lo());
        let rho = reach(qb.x, o).hypot(reach(qb.y, -o));
        let h = qb.z.lo() - o;
        let nearest_member = (h.powi(2) + (3.0 - rho).powi(2)).sqrt() * (1.0 + 1e-15);
        assert!(
            d.lo() <= nearest_member && 5.0 <= d.hi() && d.hi() - d.lo() <= 6.0 * r,
            "{o:e} ±{r:e}: a lower bound no wider than the box: {d:?}, nearest member {nearest_member}"
        );
        let ulp = f64::EPSILON * o.abs().max(1.0);
        let beside = Point3::new(o + 4.0 * ulp, -o, o + 4.0);
        assert_eq!(
            c.nearest(beside, 0.3),
            Nearest::At(0.0),
            "{o:e}: 4 ulps beside the axis"
        );
        let Nearest::At(t) = ci.nearest(thin(beside), Interval::from_f64(0.3)) else {
            panic!("{o:e}: 4 ulps beside the axis on the thin box")
        };
        assert!(
            t.lo() <= 0.0 && 0.0 <= t.hi() && t.hi() - t.lo() < 1e-9,
            "{o:e}: {t:?}"
        );
        // A box with width, 64 ulps beside the axis and 16 wide: it does
        // not reach the axis, so it is directed.
        let wide = Point3::new(
            Interval::from_bounds(o + 56.0 * ulp, o + 72.0 * ulp),
            Interval::from_bounds(-o - 8.0 * ulp, -o + 8.0 * ulp),
            Interval::from_f64(o + 4.0),
        );
        assert!(
            matches!(ci.nearest(wide, Interval::from_f64(0.3)), Nearest::At(_)),
            "{o:e}: a box beside the axis is directed"
        );
    }
    let e = ellipse(2.0, 1.0);
    assert_eq!(
        e.nearest(Point3::new(0.2, -0.1, 0.4), 0.0),
        Nearest::Unread,
        "an ellipse's nearest point is not read in closed form"
    );
    let line = Curve3::Line(crate::Line {
        origin: Point3::new(0.0, 0.0, 0.0),
        dir: crate::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
    });
    for near in [0.0, 7.0, -3.25] {
        assert_eq!(
            line.nearest(Point3::new(0.5, 0.0, 3.0), near),
            Nearest::At(0.5),
            "a line's projection, whatever the seed ({near})"
        );
    }
}

/// **A direction is undirected only where neither component is held
/// apart from zero, at every scale and at both lanes**: one whose squares
/// underflow (`1e-170`) still has an angle, which `near` and
/// `principal_in` both read; and a point `ρ = 1e-300` beside a circle's
/// axis (the z frame at the origin) is directed at `f64` and on its
/// zero-width box alike, reading its angle `0`. Red where either arm
/// keys on the length (the box's squares underflow there).
///
/// At `ρ = 5e-324`, the subnormal floor, the lanes part honestly: the
/// circle's azimuth scales the offset by its radius, and the box's
/// outward rounding of `3·5e-324` reaches zero (`[0, 3.5e-323]`), so the
/// box cannot hold the direction apart from zero and reads every point,
/// with the distance `5` in its clearance, while `f64`'s nearest
/// rounding keeps it and reads its angle.
#[test]
fn a_direction_whose_squares_underflow_still_has_an_angle() {
    use super::Nearest;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real, lift::Embed};
    let tiny = crate::Azimuth::of(1e-170, 0.0);
    assert!(
        !tiny.is_undirected(),
        "an underflowing direction has an angle"
    );
    let t = tiny.near(0.0);
    assert!((t - core::f64::consts::FRAC_PI_2).abs() < 1e-15, "{t}");
    let p = tiny.principal_in(crate::Window::Angle, geom_core::Band::least());
    assert!(
        (p - core::f64::consts::FRAC_PI_2).abs() < 1e-15,
        "principal_in: {p}"
    );
    assert!(crate::Azimuth::of(0.0, -0.0).is_undirected(), "exact zero");
    let c = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(3.0),
        Vec3::unit_x(),
    );
    let ci: Curve3<Interval> = c.fixture_at(Embed);
    let thin = |rho: f64| {
        Point3::new(
            Interval::from_f64(rho),
            Interval::from_f64(0.0),
            Interval::from_f64(4.0),
        )
    };
    for rho in [1e-300, 5e-324] {
        let q = Point3::new(rho, 0.0, 4.0);
        assert_eq!(c.nearest(q, 0.3), Nearest::At(0.0), "{rho:e} at f64");
    }
    let Nearest::At(t) = ci.nearest(thin(1e-300), Interval::from_f64(0.3)) else {
        panic!("1e-300: directed on the zero-width box too")
    };
    assert!(t.lo() <= 0.0 && 0.0 <= t.hi(), "1e-300: {t:?}");
    let Nearest::Every { clearance } = ci.nearest(thin(5e-324), Interval::from_f64(0.3)) else {
        panic!("5e-324: the box's rounding reaches zero")
    };
    assert!(
        clearance.lo() <= 5.0 && 5.0 <= clearance.hi(),
        "5e-324: {clearance:?}"
    );
}

/// **A point on a line or a circle reads on its carrier over a box of
/// real width**, whichever of the two moves: its foot is in closed form,
/// so no other candidate lengthens its gap, and the gap is zero at every
/// member. A point held off the carrier reads off over the same box. Red
/// if the gap's reading takes the closed foot's reach as an unknown.
#[test]
fn a_point_on_a_closed_kind_reads_on_over_a_box() {
    use geom_core::sym::with_session;
    use geom_core::{Interval, ParamSymbol, Real, Size, Sym, SymBudget, UnitVec3};
    type Boxed = Sym<Interval>;
    let f = Boxed::from_f64;
    let at = |x: Boxed, y: f64, z: f64| Point3::new(x, f(y), f(z));
    let up = Vec3::new(f(0.0), f(0.0), f(1.0));
    let along = Vec3::new(f(1.0), f(0.0), f(0.0));
    let line = |origin, dir| {
        Curve3::line(
            origin,
            UnitVec3::new(dir, geom_core::test_support::StandIn::Reading, band()).unwrap(),
        )
    };
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    for w in [1e-6, 1e-4, 1e-2] {
        let read = |case: &str| {
            with_session(budget, || {
                let r = Sym::param_over(
                    ParamSymbol::new(test_utils::symbol_id("closed_foot_radius")),
                    Interval::from_bounds(0.5 - w, 0.5 + w),
                    0.5 - w,
                    0.5 + w,
                );
                let origin = at(f(0.0), 0.0, 0.0);
                let (carrier, q, near) = match case {
                    "a point slides on a line" => (line(origin, along), at(r, 0.0, 0.0), 0.5),
                    "a line moves with its point" => {
                        (line(at(r, 0.0, 0.0), up), at(r, 0.0, 0.5), 0.5)
                    }
                    "a circle grows with its point" => (
                        Curve3::circle(origin, up, Size::fixture(r), along),
                        at(r, 0.0, 0.0),
                        0.0,
                    ),
                    "off the line" => (line(at(r, 0.0, 0.0), up), at(r, 1e-3, 0.5), 0.5),
                    _ => unreachable!("a named case"),
                };
                name(carrier.on_carrier(q, f(near), band()))
            })
            .0
        };
        for case in [
            "a point slides on a line",
            "a line moves with its point",
            "a circle grows with its point",
        ] {
            assert_eq!(read(case), "on", "{case}, box ±{w:e}");
        }
        assert_eq!(read("off the line"), "off", "off the line, box ±{w:e}");
    }
}

/// **A point at a spline's held end reads on over a box**: the end is the
/// model's own parameter, with no reach as a closed form's has none, and
/// where the net moves with the point its gap is zero at every member. Red
/// if its gap is read under a bound that is an unknown over the box.
#[test]
fn a_point_at_a_held_spline_end_reads_on_over_a_box() {
    use geom_core::sym::with_session;
    use geom_core::{Interval, ParamSymbol, Real, Sym, SymBudget};
    type Boxed = Sym<Interval>;
    let f = Boxed::from_f64;
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    for w in [1e-6, 1e-4, 1e-2] {
        for off in [0.0, 1e-3] {
            let got = with_session(budget, || {
                let r = Sym::param_over(
                    ParamSymbol::new(test_utils::symbol_id("held_end_slide")),
                    Interval::from_bounds(-w, w),
                    -w,
                    w,
                );
                let c: Curve3<Boxed> = spline().fixture_at(geom_core::lift::Embed);
                let Curve3::Nurbs(net) = c else {
                    unreachable!("a spline")
                };
                let slide = Vec3::new(r, f(0.0), f(0.0));
                let c = Curve3::Nurbs(std::sync::Arc::new(net.map_points(|p| p + slide)));
                // Beyond the start, against the end's tangent.
                let q = Point3::new(r - f(off), f(0.0), f(0.0));
                let foot = c.foot_within(q, (f(0.0), f(1.0)), f(0.0), band());
                assert!(
                    matches!(foot.held, super::Standing::End(_)),
                    "{:?}",
                    foot.held
                );
                name(foot.on_carrier(band()))
            })
            .0;
            let want = if off == 0.0 { "on" } else { "off" };
            assert_eq!(got, want, "off {off:e}, box ±{w:e}");
        }
    }
}

/// A line and a circle turned by an angle, each with a point of its own
/// turned with it, the point's gap to the carrier read at `S`.
fn turned_gap<S: geom_core::Decide + super::StoresFoot>(
    circle: bool,
    turn: S,
) -> Result<OnCarrier<S>, super::CarrierRefusal> {
    let (s, c) = turn.sin_cos();
    let f = S::from_f64;
    let (x, z) = (Vec3::new(c, s, f(0.0)), Vec3::new(f(0.0), f(0.0), f(1.0)));
    let origin = Point3::new(f(0.0), f(0.0), f(0.0));
    let (carrier, near) = if circle {
        (
            Curve3::circle(origin, z, geom_core::Size::fixture(f(0.5)), x),
            f(0.0),
        )
    } else {
        (
            Curve3::line(
                origin,
                geom_core::UnitVec3::new(x, geom_core::test_support::StandIn::Reading, band())
                    .unwrap(),
            ),
            f(0.5),
        )
    };
    carrier.on_carrier(origin + x * f(0.5), near, band())
}

/// **A point turned with its line or circle reads on over a wide turn**:
/// the gap is zero by `sin² + cos² = 1`, which the identity test proves at
/// any width and an enclosure of the gap does not. Red where the closed
/// foot's gap is read under a bound of zero: a circle's escalates from a
/// turn of ±1e-4.
#[test]
fn a_point_turned_with_its_carrier_reads_on_over_a_box() {
    use geom_core::sym::with_session;
    use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 64,
    };
    let mut got = Vec::new();
    for circle in [false, true] {
        for w in [1e-9, 1e-6, 1e-4, 1e-2, 1e-1] {
            let read = with_session(budget, || {
                let turn = Sym::param_over(
                    ParamSymbol::new(test_utils::symbol_id("carrier_turn")),
                    Interval::from_bounds(0.3 - w, 0.3 + w),
                    0.3 - w,
                    0.3 + w,
                );
                name(turned_gap(circle, turn))
            })
            .0;
            got.push((circle, w, read));
        }
    }
    assert!(got.iter().all(|(_, _, read)| *read == "on"), "{got:?}");
}

/// **A closed foot's gap at rest is proven where it is zero in the
/// symbols**: a deferring session at `Sym<f64>`, as the coincidence door
/// runs one, discharges it. Red where the closed foot's gap is read under
/// a bound of zero, over which nothing is proven.
#[test]
#[allow(clippy::panic)]
fn a_closed_foots_gap_discharges_in_a_deferring_session() {
    use geom_core::sym::deferred::{discharge_or_why, with_deferred_session};
    use geom_core::{ParamSymbol, Sym, SymBudget, SymRetry, SymRules};
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 64,
    };
    for circle in [false, true] {
        let got = with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), || {
            let turn = Sym::<f64>::param(ParamSymbol::new(test_utils::symbol_id("turn")), 0.3);
            match turned_gap(circle, turn) {
                Ok(OnCarrier::On { margin, .. }) => discharge_or_why(margin),
                other => panic!("on its carrier at f64: {other:?}"),
            }
        })
        .0;
        assert_eq!(got, Ok(()), "circle: {circle}");
    }
}

/// What a reading of a point on a carrier records: its verdicts, then its
/// escalations' names.
fn recorded<R>(
    work: impl FnOnce() -> R,
) -> (
    R,
    Vec<(geom_core::Predicate, geom_core::Sign)>,
    Vec<geom_core::Predicate>,
) {
    let (got, run) = geom_core::k_stats::detached(work);
    let log = run.recorded();
    (
        got,
        log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        log.escalations.iter().map(|e| e.predicate()).collect(),
    )
}

/// **A point's place on its carrier is recorded once, whichever reading
/// answered** ([`super::Foot::on_carrier`]): on, off, and undecided,
/// where the record is one escalation under the question's name. Over a
/// box about a point eleven zeros off a slanted line the gap is undecided
/// and the clearance decides: the point is off, and the gap's escalation
/// is not left on the record. Red where a reading of the
/// question stays on it.
#[test]
fn a_points_place_on_its_carrier_is_recorded_once() {
    use geom_core::{Interval, Sign};
    let line = Curve3::line(
        Point3::new(0.0, 0.0, 0.0),
        crate::stated_direction(Vec3::unit_x()),
    );
    let on = vec![(CarrierRead::On.erased(), Sign::Zero)];
    let off = vec![(CarrierRead::On.erased(), Sign::Positive)];
    for (bands, answer, escalates) in [(0.5, on, 0), (30.0, off, 0), (5.0, vec![], 1)] {
        let q = Point3::new(2.0, bands * ZERO, 0.0);
        let (_, verdicts, escalations) = recorded(|| line.on_carrier(q, 0.0, band()));
        assert_eq!(verdicts, answer, "{bands} zeros off");
        assert_eq!(
            escalations,
            vec![CarrierRead::On.erased(); escalates],
            "{bands} zeros off"
        );
    }
    let slant = Curve3::line(
        Point3::new(0.0, 0.0, 0.0),
        crate::stated_direction(Vec3::new(0.6, 0.8, 0.0)),
    );
    let boxed_slant: Curve3<Interval> = slant.fixture_at(geom_core::lift::Embed);
    let q = slant.eval(2.0) + Vec3::new(-0.8, 0.6, 0.0) * (11.0 * ZERO);
    let zero = Interval::from_bounds(0.0, 0.0);
    let foot = boxed_slant.foot(boxed(q, 0.5 * ZERO), zero, band());
    let gap = geom_core::Margin::of(foot.gap());
    assert!(
        geom_core::k_stats::decide(geom_core::test_support::StandIn::Reading, gap, band()).is_err(),
        "the gap is undecided over the box: {:?}",
        foot.gap()
    );
    let (got, verdicts, escalations) = recorded(|| foot.on_carrier(band()));
    assert_eq!(name(got), "off");
    assert_eq!(verdicts, vec![(CarrierRead::On.erased(), Sign::Positive)]);
    assert_eq!(
        escalations,
        Vec::<geom_core::Predicate>::new(),
        "no reading's escalation"
    );
}

/// **Two restarts of one question answer at one place, whatever pieces
/// their walks keep** ([`Curve3::restart`]). The hairpin's branches
/// lie about `11.5` zeros apart, so the walk clears the near one at `f64`
/// and, over a wide enough box, keeps a piece of it. Points of the far
/// branch are read from a seed on the near one, whose foot is past the
/// band: a restart alone answers. Over every point and box width, a
/// restart that answers in both lanes answers at one place and records
/// alike; and a box that keeps the near branch's piece never answers
/// there. The sweep holds both cases: walks that keep different pieces of
/// one branch, and walks that keep pieces of different branches.
#[test]
fn two_restarts_answer_at_one_place_whatever_pieces_their_walks_keep() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let (c, _) = hairpin(12.0 * ZERO);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let (mut apart, mut across, mut both) = (0, 0, 0);
    for step in 0..12 {
        let q = c.eval(0.915 + 1e-9 * f64::from(step));
        let kept = c
            .walk_kept(q, c.domain(), super::Clear::Point, band(), |p| p.mid)
            .unwrap()
            .1
            .expect("the point is on the carrier");
        assert!(kept > 0.5, "f64 clears the near branch: {kept}");
        let (at_f64, f64_log, _) = recorded(|| c.on_carrier(q, 0.08, band()));
        let Ok(OnCarrier::On {
            t: super::FootParam::Restarted(t),
            ..
        }) = at_f64
        else {
            panic!("a restart answers at f64: {at_f64:?}");
        };
        assert_eq!(
            f64_log,
            [
                (CarrierRead::On.erased(), geom_core::Sign::Zero),
                (CarrierRead::OnRestarted.erased(), geom_core::Sign::Positive),
            ],
            "the record says a restart answered"
        );
        for width in [0.05, 0.2, 0.4, 0.9] {
            let over = boxed(q, width * ZERO);
            let boxed_kept = ci
                .walk_kept(over, ci.domain(), super::Clear::Point, band(), |p| p.mid)
                .unwrap()
                .1
                .expect("the point is on the carrier");
            let (got, log, _) =
                recorded(|| ci.on_carrier(over, Interval::from_bounds(0.08, 0.08), band()));
            let near = boxed_kept.hi() < 0.5;
            across += usize::from(near);
            if let Ok(OnCarrier::On { t: boxed_t, .. }) = got {
                let super::FootParam::Restarted(boxed_t) = boxed_t else {
                    panic!("the seed's own foot is on the near branch: {boxed_t:?}");
                };
                assert!(!near, "answered from the near branch's piece");
                let arc = crate::carrier_speed::length_hi(&c, t, boxed_t.lo())
                    .max(crate::carrier_speed::length_hi(&c, t, boxed_t.hi()));
                assert!(arc < 3.0 * ZERO, "one place: {t} against {boxed_t:?}");
                assert_eq!(log, f64_log, "one record");
                both += 1;
                apart += usize::from(boxed_kept.lo() > kept || boxed_kept.hi() < kept);
            }
        }
    }
    assert!(
        apart > 0 && across > 0 && both > 0,
        "the sweep holds each case: {apart} on different pieces, {across} across branches, \
         {both} answered in both lanes"
    );
}

/// A piece of `c` of which `mid` is the middle, from `start`, as
/// [`Curve3::point_walk`] reads it from `q`.
fn piece(c: &Curve3<f64>, q: Point3<f64>, (start, mid): (f64, f64)) -> super::PieceRead<f64> {
    super::PieceRead {
        span: (start, 2.0 * mid - start),
        mid,
        gap: (c.eval(mid) - q).norm(),
        reach: ZERO,
    }
}

/// **A restart the carrier turns before is no answer**
/// ([`Curve3::restart`]): the hairpin's point on the near branch, settled
/// from a piece's middle a tenth of the domain along, is found and is on,
/// and is not taken, since the carrier's velocity changes by more than a
/// quarter on the way; settled from beside it, it is. Red without
/// `CarrierRead::OneWay`.
#[test]
fn a_restart_the_carrier_turns_before_is_no_answer() {
    let (c, p) = hairpin(0.2);
    for (start, mid, taken) in [(0.07, 0.18, false), (0.08 - 1e-8, 0.08 + 1e-8, true)] {
        assert!(
            c.foot(p, mid, band()).gap() < ZERO,
            "the search from {mid} finds the point"
        );
        let got = c.restart(p, piece(&c, p, (start, mid)), band());
        assert_eq!(got.is_some(), taken, "from {mid}");
    }
}

/// **A restart is held to the carrier from its piece's start on**
/// ([`Curve3::restart`]): a piece that starts past the point's foot has
/// none to settle, though the search finds the point close behind it.
#[test]
fn a_restart_does_not_run_back_past_its_piece() {
    let (c, p) = hairpin(0.2);
    let step = 5.0 * ZERO / c.deriv(0.08).norm();
    let from = |start: f64| {
        c.restart(p, piece(&c, p, (start, start + step)), band())
            .is_some()
    };
    assert!(from(0.08 - step), "the foot is ahead of the start");
    assert!(!from(0.08 + step), "the foot is behind the start");
}

/// **A restart that ends at the carrier's held end is taken, and hands on
/// no reach** ([`Curve3::restart`]): a point half a zero past the
/// hairpin's far end, settled from a piece just before it. The end is the
/// model's own parameter, so nothing admitted it, and its gap certifies
/// it. Red where a restart is taken only at a foot with a reach.
#[test]
fn a_restart_that_ends_at_the_carriers_end_is_taken() {
    let (c, _) = hairpin(0.2);
    let (step, out) = (
        5.0 * ZERO / c.deriv(1.0).norm(),
        c.deriv(1.0).normalize() * (0.5 * ZERO),
    );
    let p = c.eval(1.0) + out;
    let got = c.restart(p, piece(&c, p, (1.0 - 2.0 * step, 1.0 - step)), band());
    assert!(
        matches!(got, Some((t, _, super::FootReach(None))) if t == 1.0),
        "{:?}",
        got.map(|(t, margin, super::FootReach(reach))| (t, margin, reach))
    );
}

/// **A restart is taken where the carrier turns by up to a quarter on the
/// way** ([`Curve3::one_way`]): on an ellipse near a circle, a point a
/// fifth of a radian past its piece's start is taken, and one three tenths
/// past is not. Red where the check is made much stricter than its proof
/// needs, or looser.
#[test]
fn a_restart_is_taken_up_to_a_quarter_turned() {
    let c = ellipse(1.01, 1.0);
    for (along, taken) in [(0.05, true), (0.2, true), (0.3, false)] {
        let p = c.eval(1.0 + along);
        let got = c.restart(p, piece(&c, p, (1.0, 1.0 + 0.5 * along)), band());
        assert_eq!(got.is_some(), taken, "{along} along");
    }
}

/// **A foot over a whole turn is found from either end**
/// ([`Curve3::foot_within`]): points ten zeros beside an ellipse, by the
/// two ends of an interval of a whole turn. The angle a point is seeded at
/// is not its foot's, so the two can fall on either side of the seam, and
/// the search is then held at an end though the foot is just inside the
/// other, the same point. The foot is no farther than the one found over a
/// turn whose seam is elsewhere. Red where an end is searched from only
/// when it is decided nearer.
#[test]
fn a_foot_over_a_whole_turn_is_found_from_either_end() {
    let c = ellipse(3.0, 0.5);
    let turn = core::f64::consts::TAU;
    for start in (0..60).map(|i| 0.05 + 0.1 * f64::from(i)) {
        let zero = ZERO / c.deriv(start).norm();
        for along in [-20.0, -5.0, -1.0, 1.0, 5.0, 20.0] {
            for side in [-10.0, 10.0] {
                let t = start + along * zero;
                let q = c.eval(t) + normal(&c, t) * (side * ZERO);
                let least = c.foot_within(q, (start - 1.0, start - 1.0 + turn), start, band());
                for near in [start, start + 0.5 * turn, start + turn] {
                    let foot = c.foot_within(q, (start, start + turn), near, band());
                    assert!(
                        foot.gap() < least.gap() + 0.01 * ZERO,
                        "{along} along and {side} beside {start}, from {near}: {:e} for {:e}",
                        foot.gap(),
                        least.gap()
                    );
                }
            }
        }
    }
}

/// **A carrier no walk can read says so on the record**
/// ([`super::Foot::on_carrier`]): a spline all of whose points are one,
/// whose greatest speed is zero, refuses, and the record holds that and
/// not nothing.
#[test]
fn a_carrier_no_walk_can_read_says_so_on_the_record() {
    let c = Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![Point3::new(1.0, 0.0, 0.0); 2],
            vec![1.0; 2],
        )
        .unwrap(),
    ));
    let (got, verdicts, escalations) =
        recorded(|| c.on_carrier(Point3::new(2.0, 0.0, 0.0), 0.5, band()));
    assert!(
        matches!(
            got,
            Err(CarrierRefusal::Unwalked(super::PieceWalkRefusal::Unbounded))
        ),
        "{got:?}"
    );
    assert_eq!(
        verdicts,
        [(
            geom_core::k_stats::DoorRead::Unanswered.erased(),
            geom_core::Sign::Zero
        )]
    );
    assert!(escalations.is_empty(), "{escalations:?}");
}

/// **The search for a point's foot is part of the question**
/// ([`Curve3::on_carrier`]): on an ellipse, a spiric oval and a spline,
/// whose foot is searched and admitted by a logged decision, a point on
/// and a point off each record the answer alone, and alike over a box of
/// no width. Red where the foot is found before the question is asked:
/// `FootRead::On` is on the record.
#[test]
fn the_search_for_a_foot_leaves_nothing_on_the_record() {
    use geom_core::{Interval, Sign};
    let on = [(CarrierRead::On.erased(), Sign::Zero)];
    let off = [(CarrierRead::On.erased(), Sign::Positive)];
    for (c, t) in [(ellipse(3.0, 1.0), 1.2), (spiric(), 0.8), (spline(), 0.35)] {
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        for (bands, want) in [(0.2, on), (30.0, off)] {
            let q = c.eval(t) + normal(&c, t) * (bands * ZERO);
            let (_, at_f64, _) = recorded(|| c.on_carrier(q, t + 0.01, band()));
            assert_eq!(at_f64, want, "{:?}, {bands} zeros, f64", c.kind());
            let seed = Interval::from_bounds(t + 0.01, t + 0.01);
            let (_, boxed, _) = recorded(|| ci.on_carrier(boxed(q, 0.0), seed, band()));
            assert_eq!(boxed, want, "{:?}, {bands} zeros, a box", c.kind());
        }
    }
}

/// **What a foot's search leaves on the record is what its caller asked
/// for**. A foot sought as a place ([`Curve3::foot`],
/// [`Curve3::foot_within`], [`Curve3::seek_foot`]) leaves nothing, and one
/// asked for as the answer ([`Curve3::settle_foot`]) that a foot was found,
/// once: on an ellipse, a spiric oval and a spline, at `f64` and over a box
/// of no width, and where the span's end is the foot as where a foot inside
/// it is. Red where an admission or a held end's proof is on the record.
#[test]
fn a_foot_sought_as_a_place_records_nothing_and_one_asked_for_that_it_was_found() {
    use geom_core::Interval;
    fn at<T: crate::StoresFoot>(c: &Curve3<f64>, t: f64, what: &str) {
        let ct: Curve3<T> = c.fixture_at(geom_core::lift::Embed);
        let f = T::from_f64;
        let q = c.eval(t).map(f);
        let reach = geom_core::tolerance::SESSION_BOX_EXTENT;
        let nothing = (vec![], vec![]);
        let found = (
            vec![(FootRead::Found.erased(), geom_core::Sign::Zero)],
            vec![],
        );
        let log = |work: &dyn Fn()| {
            let ((), verdicts, escalations) = recorded(work);
            (verdicts, escalations)
        };
        // The foot stands inside the first span, and past the second's stop.
        for (span, end) in [((t - 0.2, t + 0.2), false), ((t - 0.2, t - 0.1), true)] {
            let label = format!("{what}, at {t} over {span:?}");
            let (lo, hi) = (f(span.0), f(span.1));
            let near = f(0.5 * (span.0 + span.1));
            let whole = log(&|| {
                let _ = ct.foot(q, near, band());
            });
            assert_eq!(whole, nothing, "{label}: the whole carrier's");
            let held = log(&|| {
                let _ = ct.foot_within(q, (lo, hi), near, band());
            });
            assert_eq!(held, nothing, "{label}: held to the span");
            let hold = Some((lo, hi));
            let sought = log(&|| {
                let foot = ct.seek_foot(q, near, hold, band(), reach);
                assert!(foot.is_ok(), "{label}: {foot:?}");
            });
            assert_eq!(sought, nothing, "{label}: sought");
            let settled = log(&|| {
                let foot = ct.settle_foot(q, near, hold, band(), reach);
                let at_end = matches!(foot, Ok(crate::one_foot::Settled::End(_)));
                assert!(foot.is_ok() && at_end == end, "{label}: {foot:?}");
            });
            assert_eq!(settled, found, "{label}: settled");
        }
    }
    for (c, t) in [(ellipse(3.0, 1.0), 1.2), (spiric(), 0.8), (spline(), 0.35)] {
        at::<f64>(&c, t, &format!("{:?} at f64", c.kind()));
        at::<Interval>(&c, t, &format!("{:?} over a box", c.kind()));
    }
}

/// **A gap is an upper bound on the distance, and the walk says from below**
/// ([`super::Foot::gap`], [`Curve3::clear_by_or`]). A point just off an
/// ellipse's centre along its major axis is searched to a farthest point,
/// whose gap is twice the distance; asked of a ball a tenth short of the
/// distance the ellipse is clear, and a tenth past it a parameter comes back
/// where the ellipse is in the ball, or within the band's escalation of it.
/// A line and a circle answer in closed
/// form alike. A settled foot refused at the farthest point leaves on
/// the record that the question went unanswered, and no more. Red where a closed form's distance is not read.
#[test]
fn a_carrier_is_clear_of_a_ball_short_of_its_distance() {
    let c = ellipse(2.0, 1.0);
    let q = c.eval(0.0) + Vec3::unit_x() * (0.01 - 2.0);
    let far = c.foot(q, 0.0, band());
    assert!(far.unsettled().is_some() && far.gap() > 1.9, "{far:?}");
    let (refused, verdicts, escalations) = recorded(|| {
        c.settle_foot(
            q,
            0.0,
            None,
            band(),
            geom_core::tolerance::SESSION_BOX_EXTENT,
        )
    });
    assert!(refused.is_err(), "{refused:?}");
    assert!(escalations.is_empty(), "{escalations:?}");
    let unanswered = geom_core::k_stats::DoorRead::Unanswered.erased();
    assert_eq!(verdicts, [(unanswered, geom_core::Sign::Zero)]);
    let line = Curve3::line(q + Vec3::unit_y(), crate::stated_direction(Vec3::unit_x()));
    let round = Curve3::circle(
        q + Vec3::unit_z() * 0.8,
        Vec3::unit_z(),
        geom_core::Size::fixture(0.6),
        Vec3::unit_x(),
    );
    for (c, near) in [(c, true), (line, false), (round, false)] {
        let read = |radius: f64| c.clear_by_or(q, None, radius, band(), |t| t).unwrap();
        assert_eq!(read(0.9), (super::Clearance::Clear, None), "{:?}", c.kind());
        let (past, kept) = read(1.1);
        assert!(
            matches!(past, super::Clearance::Near(_)),
            "{:?}: {past:?}",
            c.kind()
        );
        assert_eq!(kept.is_some(), near, "{:?}", c.kind());
        if let Some(t) = kept {
            assert!((c.eval(t) - q).norm() < 1.1 + 12.0 * ZERO, "{t}");
        }
    }
}

/// **Two restarts on a closed spline answer at one place** ([`Curve3::restart`]'s
/// argument). A figure eight whose seam stands about ten zeros past its
/// crossing: at the crossing, `f64` clears the seam's piece and restarts
/// on the other pass, while a box a tenth of a zero wide keeps the seam's
/// piece. Red where a restart on a closed carrier is held to nothing: the
/// seam piece's foot runs back past the seam, and the two answer half a
/// turn apart under one record.
#[test]
fn two_restarts_on_a_closed_spline_answer_at_one_place() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let mut apart = Vec::new();
    for k in 0..15 {
        let d = (10.16 + 0.02 * f64::from(k)) * ZERO;
        let points: Vec<Point3<f64>> = (0..24)
            .map(|i| {
                let a = d / 5.0_f64.sqrt() + core::f64::consts::TAU * f64::from(i) / 24.0;
                Point3::new(a.sin(), (2.0 * a).sin(), 0.0)
            })
            .collect();
        let net = crate::PeriodicNurbs3::interpolate(&points).unwrap();
        let (u0, u1) = net.base_span();
        let c = Curve3::Periodic(std::sync::Arc::new(net));
        let (mut lo, mut hi) = (u0 - 1e-6 * (u1 - u0), u0);
        for _ in 0..80 {
            let m = 0.5 * (lo + hi);
            if c.eval(m).x < 0.0 {
                lo = m;
            } else {
                hi = m;
            }
        }
        let (p, seed) = (c.eval(lo), u0 + 0.27 * (u1 - u0));
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let (at, log, _) = recorded(|| c.on_carrier(p, seed, band()));
        let over = boxed(p, 0.1 * ZERO);
        let (got, boxed_log, _) =
            recorded(|| ci.on_carrier(over, Interval::from_bounds(seed, seed), band()));
        if let (Ok(OnCarrier::On { t, .. }), Ok(OnCarrier::On { t: boxed_t, .. })) = (at, got)
            && (boxed_t.recorded().lo() - t.recorded()).abs() > 0.1 * (u1 - u0)
            && log == boxed_log
        {
            apart.push((d / ZERO, t.recorded(), boxed_t.recorded().lo()));
        }
    }
    assert!(apart.is_empty(), "two places, one record: {apart:?}");
}

/// **A right restart by a slow end is not refused**: a spline whose
/// doubled end point slows it there, and a point of it at `t = 1e-3`,
/// about ten zeros of arc from the kept piece's middle. Red where the arc
/// between them is charged the greatest speed of the net's whole first
/// piece ([`crate::carrier_speed::length_hi`]).
#[test]
fn a_right_restart_by_a_slow_end_is_taken() {
    let points = [
        (0.0, 0.0),
        (0.0, 0.0),
        (1.0, 1.0),
        (0.0, 2.0),
        (1.0, 3.0),
        (2.0, 0.5),
        (2.5, 0.0),
    ];
    let mut knots = vec![0.0; 4];
    knots.extend([0.25, 0.5, 0.75]);
    knots.extend([1.0; 4]);
    let c = Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
            points.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
            vec![1.0; 7],
        )
        .unwrap(),
    ));
    let q = c.eval(1e-3);
    let lost: Vec<_> = (0..20)
        .map(|s| f64::from(s) / 19.0)
        .filter(|&seed| name(c.on_carrier(q, seed, band())) != "on")
        .collect();
    assert!(lost.is_empty(), "seeds not read on: {lost:?}");
}

/// **A point on a spline is read on where its foot stands by the kept
/// piece**, however fast the spline runs elsewhere in the speed bound's
/// piece. At each point the first foot is off, and the foot settled from
/// the walk's kept piece is on, its chord to the piece about 1.1
/// escalations. The speed there changes several-fold within one of the
/// speed bound's pieces, and the carrier runs one way over the stretch
/// itself. Red where the stretch is charged that piece's greatest speed.
#[test]
fn a_restart_by_its_piece_is_taken_where_the_speed_changes_fast() {
    let slow = Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.4, 0.0, 0.0),
                Point3::new(0.0, 0.2, 0.0),
                Point3::new(0.0, 0.2, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap(),
    ));
    for (what, c, t, seed) in [
        ("by a hairpin's tip", hairpin(1e-3).0, 0.4977356, 1.0),
        ("by an end of no speed", slow, 0.9975930, 0.0),
    ] {
        let q = c.eval(t);
        assert!(
            c.foot(q, seed, band()).gap() > band().escalate(),
            "{what}: a restart alone answers"
        );
        let mid = c
            .walk_kept(q, c.domain(), super::Clear::Point, band(), |p| p.mid)
            .unwrap()
            .1
            .expect("the point is on the carrier");
        let foot = c.foot(q, mid, band());
        assert!(foot.gap() < ZERO, "{what}: the piece's foot is on");
        let chord = (c.eval(mid) - c.eval(foot.seed())).norm();
        assert!(
            chord < 2.0 * band().escalate(),
            "{what}: and stands by the piece"
        );
        assert_eq!(name(c.on_carrier(q, seed, band())), "on", "{what}");
    }
}

/// **A restart that leaves its piece is no answer on a loop run back, nor
/// past a loop's seam** ([`Curve3::restart`]): on a periodic cubic, on the
/// same loop reversed, and from the end of a turn to a point past the
/// seam. Red where the stretch is read in the base opening's stored
/// parameter, which a reversed loop's is not.
#[test]
fn a_loops_restart_that_leaves_its_piece_is_no_answer() {
    let (forward, _) = periodic_loop();
    let back = forward.reversed();
    let mut taken = Vec::new();
    for (what, c, at, from) in [
        ("forward", &forward, 0.4, 0.45),
        ("reversed", &back, 0.4, 0.45),
        ("past the seam", &forward, 0.02, 1.0),
    ] {
        let (a, b) = c.domain();
        let of = |f: f64| a + f * (b - a);
        let q = c.eval(of(at));
        let from_piece = piece(c, q, (a, of(from)));
        if let Some((t, ..)) = c.restart(q, from_piece, band()) {
            let chord = (c.eval(of(from)) - c.eval(t)).norm();
            taken.push(format!("{what}: taken {chord:.3} m from its piece"));
        }
    }
    assert!(taken.is_empty(), "{taken:#?}");
}

/// **A walk's record is its answer, whatever pieces it took**: a point and
/// a box about it, cleared over a span through pieces their own (the box's
/// reach is wider), leave one verdict each, the same one; and a walk that
/// stops leaves the reading of the piece it stopped at and no other's.
#[test]
fn a_walks_record_is_its_answer_and_none_of_its_pieces() {
    use geom_core::{Interval, Real, Sign, k_stats::detached};
    let c = ellipse(2.0, 1.0);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let out = |by: f64| c.eval(0.7) + normal(&c, 0.7) * by;
    let span = (0.0, 1.5);
    let boxed_span = (Interval::from_f64(span.0), Interval::from_f64(span.1));
    let clear = out(0.01);
    let mut answers = Vec::new();
    for (row, radius) in [
        (CarrierRead::PieceClear, None),
        (CarrierRead::PieceClearBy, Some(1e-3)),
    ] {
        let (at, point) = detached(|| match radius {
            None => c.clear_of(clear, span, band()),
            Some(r) => c.clear_by(clear, span, r, band()),
        });
        let (over, wide) = detached(|| match radius {
            None => ci.clear_of(boxed(clear, 2e-3), boxed_span, band()),
            Some(r) => ci.clear_by(
                boxed(clear, 2e-3),
                boxed_span,
                Interval::from_f64(r),
                band(),
            ),
        });
        assert!(matches!(at, Ok(super::Clearance::Clear)), "{at:?}");
        assert!(matches!(over, Ok(super::Clearance::Clear)), "{over:?}");
        assert_eq!(point.recorded(), wide.recorded(), "one answer, one record");
        answers.extend(
            point
                .recorded()
                .verdicts
                .iter()
                .map(|v| (v.predicate, v.sign)),
        );
        assert_eq!(answers.last(), Some(&(row.erased(), Sign::Positive)));
    }
    assert_eq!(answers.len(), 2);

    let (near, rec) = detached(|| ci.clear_of(boxed(out(0.0), 1e-3), boxed_span, band()));
    let Ok(super::Clearance::Near(Err(stopped))) = near else {
        panic!("a box about a point of the span is not placed: {near:?}");
    };
    assert_eq!(rec.recorded().verdicts, []);
    let kept: Vec<_> = rec
        .recorded()
        .escalations
        .iter()
        .map(|e| e.source)
        .collect();
    assert_eq!(
        kept,
        [stopped],
        "the piece the walk stopped at, and no other"
    );
}

/// **A walk that runs out over a span known only to a width leaves what it
/// ran out on**: its pieces' reach never narrows below the ends' width, so
/// no piece is shown clear or within the band, and a narrower box reads it.
#[test]
fn a_walk_that_ran_out_on_undecided_pieces_leaves_one() {
    use geom_core::{Interval, k_stats::detached};
    let c = ellipse(2.0, 1.0);
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let q = c.eval(0.7);
    for w in [1e-9, 1e-8, 1e-7, 1e-6, 1e-3] {
        let end = |t: f64| Interval::from_bounds(t - w, t + w);
        let (got, rec) = detached(|| ci.clear_of(boxed(q, 0.0), (end(0.1), end(1.5)), band()));
        let r = rec.recorded();
        assert!(
            got.is_ok() || !r.escalations.is_empty(),
            "±{w}: {got:?}, and nothing undecided on the record"
        );
    }
}

/// Fuzz: a box's `Clear` is every member's, with one record.
#[test]
fn a_boxs_clearance_is_every_members() {
    use geom_core::{Interval, k_stats::detached};
    let mut s = 0x1234_5678_9abc_def1u64;
    let mut unit = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let on = |x: f64| Interval::from_bounds(x, x);
    let mut clear = 0;
    for c in [ellipse(2.0, 1.0), spline(), spiric()] {
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        for _ in 0..150 {
            let (a, b) = (unit() * 0.5, 0.5 + unit() * 0.5);
            let t = unit();
            let by = [2e-9, 9e-9, 1.2e-8, 5e-8, 1e-3][(unit() * 5.0) as usize] * (0.5 + unit());
            let q = c.eval(t) + normal(&c, t) * by;
            let r = by * [0.01, 0.3, 1.0][(unit() * 3.0) as usize];
            let radius = by * unit() * 0.9;
            let ball = unit() < 0.5;
            let (over, rec) = detached(|| {
                let span = (on(a), on(b));
                if ball {
                    ci.clear_by(boxed(q, r), span, on(radius), band())
                } else {
                    ci.clear_of(boxed(q, r), span, band())
                }
            });
            for _ in 0..4 {
                let mut d = || (2.0 * unit() - 1.0) * r;
                let p = q + Vec3::new(d(), d(), d());
                let (own, at) = detached(|| {
                    if ball {
                        c.clear_by(p, (a, b), radius, band())
                    } else {
                        c.clear_of(p, (a, b), band())
                    }
                });
                if rec.recorded() == at.recorded() {
                    let same = matches!(
                        (&over, &own),
                        (Ok(super::Clearance::Clear), Ok(super::Clearance::Clear))
                            | (Ok(super::Clearance::Near(_)), Ok(super::Clearance::Near(_)))
                    );
                    assert!(same, "{over:?} against {own:?}");
                }
                if matches!(over, Ok(super::Clearance::Clear)) {
                    clear += 1;
                    assert!(matches!(own, Ok(super::Clearance::Clear)), "{own:?}");
                    assert_eq!(rec.recorded(), at.recorded());
                }
            }
        }
    }
    assert!(clear > 100, "{clear}");
}

/// The distance of `q` from the circle about `o`, spelled by hand off the
/// centre: a height along the axis, and a radial defect off `q`'s
/// projection (`projected`) or its cross product with the axis.
fn hand_distance<S: geom_core::Real>(
    (o, axis, r): (Point3<S>, Vec3<S>, S),
    q: Point3<S>,
    projected: bool,
) -> S {
    let w = q - o;
    let h = w.dot(axis);
    let rho = if projected {
        (w - axis * h).norm()
    } else {
        w.cross(axis).norm()
    };
    ((rho - r).powi(2) + h.powi(2)).sqrt()
}

/// Where the hand-spelled distance puts `q`, in [`name`]'s words.
fn hand_reads<S: geom_core::Decide>(
    circle: (Point3<S>, Vec3<S>, S),
    q: Point3<S>,
    projected: bool,
) -> &'static str {
    use geom_core::{Margin, Sign, k_stats::decide};
    let off = Margin::of(hand_distance(circle, q, projected));
    match decide(CarrierRead::Clear, off, band()) {
        Ok(Sign::Zero) => "on",
        Ok(_) => "off",
        Err(_) => "escalated",
    }
}

/// **A circle's on-carrier reading answers as the distance spelled by hand
/// does**, over slanted circles from a millimetre to a hundred metres, the
/// point set off in the circle's plane, along its axis and between: on at
/// half a zero, undecided at five, off past the band, at `f64` and over a
/// box of a thousandth of the zero. A line's reading answers as
/// [`crate::Line::distance`] does.
#[test]
fn a_circle_reads_a_point_as_its_distance_spelled_by_hand_does() {
    use geom_core::{Interval, Real as _};
    let thin = |x: f64| Interval::from_bounds(x - 1e-3 * ZERO, x + 1e-3 * ZERO);
    let axis = Vec3::new(0.3, -0.5, 0.8).normalize();
    let u = axis.cross(Vec3::unit_x()).normalize();
    let v = axis.cross(u);
    for r in [1e-3, 1.0, 1e2] {
        let o = Point3::new(0.3 * r, -0.2 * r, 0.7 * r);
        let c = Curve3::circle(o, axis, geom_core::Size::fixture(r), u);
        for turn in [0.0_f64, 0.7, 2.0, 3.1, -1.3] {
            let out = u * turn.cos() + v * turn.sin();
            for lean in [0.0_f64, 0.8, core::f64::consts::FRAC_PI_2, 2.5] {
                for (zeros, want) in [(0.0, "on"), (0.5, "on"), (5.0, "escalated"), (20.0, "off")] {
                    let q = c.eval(turn) + (out * lean.cos() + axis * lean.sin()) * (zeros * ZERO);
                    let at = format!("r {r}, turn {turn}, lean {lean}, {zeros} zeros off");
                    let read = name(c.on_carrier(q, 0.0, band()));
                    assert_eq!(read, want, "{at}");
                    for projected in [false, true] {
                        assert_eq!(hand_reads((o, axis, r), q, projected), read, "{at}");
                    }
                    let line = crate::Line {
                        origin: q + axis * (zeros * ZERO),
                        dir: geom_core::UnitVec3::squared(out),
                    };
                    let off = geom_core::Margin::of(line.distance(q));
                    let hand = match geom_core::k_stats::decide(CarrierRead::Clear, off, band()) {
                        Ok(geom_core::Sign::Zero) => "on",
                        Ok(_) => "off",
                        Err(_) => "escalated",
                    };
                    let read_line = name(Curve3::Line(line).on_carrier(q, 0.0, band()));
                    assert_eq!((read_line, hand), (want, want), "a line: {at}");
                    let point = |p: Point3<f64>| Point3::new(thin(p.x), thin(p.y), thin(p.z));
                    let vector = |d: Vec3<f64>| d.map(Interval::from_f64);
                    let (bo, ba, br) = (point(o), vector(axis), Interval::from_f64(r));
                    let boxed = Curve3::circle(bo, ba, geom_core::Size::fixture(br), vector(u));
                    let read = name(boxed.on_carrier(point(q), Interval::from_f64(0.0), band()));
                    assert_eq!(read, want, "boxed: {at}");
                    for projected in [false, true] {
                        assert_eq!(hand_reads((bo, ba, br), point(q), projected), read, "{at}");
                    }
                }
            }
        }
    }
}

/// **Over an interval box a tenth of the zero wide, a point on by its
/// distance is on by the circle's reading**, though the gap at its foot is
/// a wider enclosure and often leaves it undecided. The gap's enclosure
/// holds every member's distance, so it reaches the zero wherever the
/// distance is in it.
#[test]
fn a_point_on_by_its_distance_over_a_box_is_on_where_its_foots_gap_is_undecided() {
    use geom_core::{Interval, Margin, Real as _, Sign, k_stats::decide};
    let about = |x: f64| Interval::from_bounds(x - 0.1 * ZERO, x + 0.1 * ZERO);
    let point = |p: Point3<f64>| Point3::new(about(p.x), about(p.y), about(p.z));
    let exact = |d: Vec3<f64>| d.map(Interval::from_f64);
    let axis = Vec3::new(0.3, -0.5, 0.8).normalize();
    let u = axis.cross(Vec3::unit_x()).normalize();
    let mut by_the_distance = 0;
    for r in [1e-3, 1.0, 1e2] {
        let o = Point3::new(0.3 * r, -0.2 * r, 0.7 * r);
        let of = |s| Curve3::circle(o, axis, geom_core::Size::fixture(s), u);
        let datum = (point(o), exact(axis), Interval::from_f64(r));
        let size = geom_core::Size::fixture(datum.2);
        let boxed = Curve3::circle(datum.0, datum.1, size, exact(u));
        for k in 0..64 {
            let turn = f64::from(k) * 0.1;
            for zeros in [0.0, 0.3, 0.5] {
                let q = point(of(r + zeros * ZERO).eval(turn));
                let at = format!("r {r}, turn {turn}, {zeros} zeros off");
                let near = Interval::from_f64(0.0);
                let gap = boxed.foot(q, near, band()).gap();
                let by_gap = decide(CarrierRead::Gap, Margin::of(gap), band());
                let by_distance = hand_reads(datum, q, false) == "on";
                let read = name(boxed.on_carrier(q, near, band()));
                let on = by_distance || matches!(by_gap, Ok(Sign::Zero));
                assert_eq!(read, if on { "on" } else { "escalated" }, "{at}");
                by_the_distance += usize::from(by_distance && by_gap.is_err());
            }
        }
    }
    assert!(by_the_distance > 100, "{by_the_distance}");
}

/// **A parameter answers only where its own point is on**: a seed so far
/// off that its foot's rounding puts the foot's point past the zero (a few
/// zeros at `r = 1` and 1e8), or whose foot is no number (1e12 and the two
/// that are none), answers nothing, though the point is on the circle.
#[test]
fn a_circles_point_is_not_on_at_a_parameter_that_misses_it() {
    let mut on_past_the_zero = Vec::new();
    for r in [1.0, 1e2, 1e3] {
        let c = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        );
        let q = c.eval(0.7);
        assert_eq!(name(c.on_carrier(q, 0.0, band())), "on", "r {r}");
        for seed in [1e8, 1e12, f64::NAN, f64::INFINITY] {
            let gap = c.foot(q, seed, band()).gap();
            let missed = gap.is_nan() || gap > ZERO;
            assert!(missed, "r {r}, seed {seed:e}: the gap is {gap:e}");
            let read = name(c.on_carrier(q, seed, band()));
            if read != "escalated" {
                on_past_the_zero.push(format!("r {r}, seed {seed:e}, gap {gap:e}: {read}"));
            }
        }
    }
    assert!(on_past_the_zero.is_empty(), "{on_past_the_zero:#?}");
}

/// **Over a box of real width, a circle's reading answers wherever its
/// distance does, and past it**: a point that rolls along a fixed circle,
/// by its angle or by `√(r² − x²)`, is on by the distance, which its foot
/// leaves undecided (the angle and back), red where the exact distance's
/// zero is no answer; one on a circle that grows with it is on by its foot,
/// which the distance leaves undecided (`√(r²) − r`). Each held off by a
/// millimetre is off by both.
#[test]
fn a_circle_reads_on_over_a_box_by_whichever_of_its_two_distances_is_shown_zero() {
    use geom_core::sym::with_session;
    use geom_core::{Interval, ParamSymbol, Real, Size, Sym, SymBudget};
    type Boxed = Sym<Interval>;
    let f = Boxed::from_f64;
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 64,
    };
    let read = |case: &str, off: f64, w: f64| {
        let middle = match case {
            "rolls by its angle" => 0.7,
            "rolls by its root" => 0.0,
            _ => 0.5,
        };
        with_session(budget, || {
            let x = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("circle_distance")),
                Interval::from_bounds(middle - w, middle + w),
                middle - w,
                middle + w,
            );
            let half = f(0.5);
            let (r, q) = match case {
                "rolls by its angle" => (half, Point3::new(x.cos() * half, x.sin() * half, f(off))),
                "rolls by its root" => (
                    half,
                    Point3::new(x, (half.powi(2) - x.powi(2)).sqrt(), f(off)),
                ),
                _ => (x, Point3::new(x, f(0.0), f(off))),
            };
            let origin = Point3::new(f(0.0), f(0.0), f(0.0));
            let axis = Vec3::new(f(0.0), f(0.0), f(1.0));
            let u = Vec3::new(f(1.0), f(0.0), f(0.0));
            let c = Curve3::circle(origin, axis, Size::fixture(r), u);
            (
                hand_reads((origin, axis, r), q, false),
                hand_reads((origin, axis, r), q, true),
                name(c.on_carrier(q, f(0.0), band())),
            )
        })
        .0
    };
    for w in [1e-4, 1e-2] {
        for case in ["rolls by its angle", "rolls by its root"] {
            assert_eq!(read(case, 0.0, w), ("on", "on", "on"), "{case}, ±{w:e}");
            assert_eq!(read(case, 1e-3, w), ("off", "off", "off"), "{case}, ±{w:e}");
        }
        let grows = "grows with its circle";
        let hand = "escalated";
        assert_eq!(read(grows, 0.0, w), (hand, hand, "on"), "{grows}, ±{w:e}");
        assert_eq!(
            read(grows, 1e-3, w),
            ("off", "off", "off"),
            "{grows}, ±{w:e}"
        );
    }
}
