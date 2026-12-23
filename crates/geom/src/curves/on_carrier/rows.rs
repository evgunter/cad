//! [`Curve3::foot`] and [`Curve3::on_carrier`] on every kind: a point a
//! stated number of zero bands off the carrier, read at its foot.

use crate::curves::on_carrier::CarrierRead;
use crate::curves::one_foot::FootRead;
use geom_core::{Band, Point3, Vec3};

use super::{CarrierEscalation, CarrierRefusal, OnCarrier, PieceWalkRefusal};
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

fn ellipse(a: f64, b: f64) -> Curve3<f64> {
    Curve3::Ellipse(crate::Ellipse::new(
        crate::Frame::new(Point3::new(0.2, -0.1, 0.4), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    ))
}

fn spiric() -> Curve3<f64> {
    Curve3::Spiric {
        frame: crate::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        ring: crate::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        offset: 0.5,
    }
}

fn spline() -> Curve3<f64> {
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

/// **A foot's record holds the admission of the foot that is kept, and of
/// no other** ([`Curve3::foot_within`]): points beside the seam of an
/// interval of a whole turn, each searched from its seed and from both
/// ends. Red where a search that lost leaves its admission.
#[test]
fn a_kept_foots_record_holds_one_admission() {
    let c = ellipse(3.0, 0.5);
    let mut held = 0;
    for start in (0..60).map(|i| 0.05 + 0.1 * f64::from(i)) {
        let span = (start, start + core::f64::consts::TAU);
        let q = c.eval(start) + normal(&c, start) * (10.0 * ZERO);
        let (foot, verdicts, escalations) =
            recorded(|| c.foot_within(q, span, start + 1.0, band()));
        let admitted = matches!(foot.held, super::Held::Admitted(_));
        assert_eq!(
            verdicts.len(),
            usize::from(admitted),
            "{start}: {verdicts:?}"
        );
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
///   piece about the point that does not clear: one descent, a reading a
///   level, where walking every such piece to the budget refused;
/// - ±1e-6: an escalation in the band (`Escalated(InBand)`), the
///   driver's cue to refine;
/// - ±1e-11: `On` at the near branch, `t ≈ 0.08`.
#[test]
fn a_tie_across_a_hairpins_branches_is_the_certificates_to_read() {
    use geom_core::{Bounds, Interval, Real, k_stats::detached};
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
            .any(|e| e.predicate() == FootRead::Nearer.key()),
        "the polish's tie-break is a heuristic's and stays out of the log"
    );
    for r in [0.05, 1e-3] {
        let (read, rec) = detached(|| ci.on_carrier(boxed(p, r), seed, band()));
        let walk = rec
            .recorded()
            .escalations
            .iter()
            .filter(|e| e.predicate().starts_with(CarrierRead::Piece.key()))
            .count();
        assert_eq!(
            name(read),
            "escalated",
            "±{r}: the near piece escalates: {read:?} walk {walk}"
        );
        assert!(
            walk <= 64,
            "±{r}: the walk stops at its first near piece, one escalation a level: {walk}"
        );
    }
    assert!(
        matches!(
            ci.on_carrier(boxed(p, 1e-6), seed, band()),
            Err(CarrierRefusal::Escalated(CarrierEscalation::InBand(_)))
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
    use geom_core::{Bounds, Interval, Real};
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
    use geom_core::{Bounds, Interval, Real};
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
/// carrier, and a point half a zero off reads not `On` but the straddle
/// of its gap and reach against the lower bound. The answer is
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
            Err(CarrierRefusal::Escalated(CarrierEscalation::Straddle(_)))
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
        matches!(&got, Err(CarrierRefusal::Escalated(e)) if e.diag().predicate == Some(CarrierRead::Unadmitted.key())),
        "{got:?}"
    );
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
    use geom_core::{Bounds, Interval, Real};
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
            "topo/src/solid_contain/curved_edges.rs",
            1,
            "the ray's foot iteration carries its point to the closest approach, which \
             `Span::read` reads",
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
    use geom_core::{Bounds as _, Interval};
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
    use geom_core::{Bounds as _, Interval};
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
    use geom_core::Bounds as _;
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
    use geom_core::{Bounds, Interval, Real, k_stats::detached};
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
    let off = vec![(CarrierRead::On.key(), geom_core::Sign::Positive)];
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
#[allow(clippy::panic)]
fn a_point_on_a_circles_axis_names_no_nearest_parameter_at_every_scalar() {
    use super::Nearest;
    use geom_core::{Bounds, Interval, Real, lift::Embed};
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
#[allow(clippy::panic)]
fn a_direction_whose_squares_underflow_still_has_an_angle() {
    use super::Nearest;
    use geom_core::{Bounds, Interval, Real, lift::Embed};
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
    let line = |origin, dir| Curve3::line(origin, UnitVec3::new(dir, "rows", band()).unwrap());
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
/// model's own parameter, so its gap is read alone as a closed form's is,
/// and where the net moves with the point it is zero at every member. Red
/// if only a line's and a circle's foot is read alone.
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
                assert!(matches!(foot.held, super::Held::Model), "{:?}", foot.held);
                name(foot.on_carrier(band()))
            })
            .0;
            let want = if off == 0.0 { "on" } else { "off" };
            assert_eq!(got, want, "off {off:e}, box ±{w:e}");
        }
    }
}

/// What a reading of a point on a carrier records: its verdicts, then its
/// escalations' names.
fn recorded<R>(
    work: impl FnOnce() -> R,
) -> (R, Vec<(&'static str, geom_core::Sign)>, Vec<&'static str>) {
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
    let on = vec![(CarrierRead::On.key(), Sign::Zero)];
    let off = vec![(CarrierRead::On.key(), Sign::Positive)];
    for (bands, answer, escalates) in [(0.5, on, 0), (30.0, off, 0), (5.0, vec![], 1)] {
        let q = Point3::new(2.0, bands * ZERO, 0.0);
        let (_, verdicts, escalations) = recorded(|| line.on_carrier(q, 0.0, band()));
        assert_eq!(verdicts, answer, "{bands} zeros off");
        assert_eq!(
            escalations,
            vec![CarrierRead::On.key(); escalates],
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
        geom_core::k_stats::decide("test_gap", gap, band()).is_err(),
        "the gap is undecided over the box: {:?}",
        foot.gap()
    );
    let (got, verdicts, escalations) = recorded(|| foot.on_carrier(band()));
    assert_eq!(name(got), "off");
    assert_eq!(verdicts, vec![(CarrierRead::On.key(), Sign::Positive)]);
    assert_eq!(escalations, Vec::<&str>::new(), "no reading's escalation");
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
    use geom_core::{Bounds, Interval};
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
                (CarrierRead::On.key(), geom_core::Sign::Zero),
                (CarrierRead::OnRestarted.key(), geom_core::Sign::Positive),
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
        [(CarrierRead::Unwalked.key(), geom_core::Sign::Zero)]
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
    let on = [(CarrierRead::On.key(), Sign::Zero)];
    let off = [(CarrierRead::On.key(), Sign::Positive)];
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

/// **Two restarts on a closed spline answer at one place** ([`Curve3::restart`]'s
/// argument). A figure eight whose seam stands about ten zeros past its
/// crossing: at the crossing, `f64` clears the seam's piece and restarts
/// on the other pass, while a box a tenth of a zero wide keeps the seam's
/// piece. Red where a restart on a closed carrier is held to nothing: the
/// seam piece's foot runs back past the seam, and the two answer half a
/// turn apart under one record.
#[test]
fn two_restarts_on_a_closed_spline_answer_at_one_place() {
    use geom_core::{Bounds, Interval};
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
    let back = forward.reversed().unwrap();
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

// Review row of PR 9931 at 35cc1a0fe, never merged from this branch.

/// **A box across from a short arc, or from a short gap, reads one
/// distance** ([`Curve3::distance_within`]): both sines round to nothing
/// there, or straddle over the box, and only which way the box lies from
/// the arc's middle tells. Forty zeros either way, across from an arc, and
/// from a gap, of twenty-five: a diameter off the one, and on the other.
/// Red where an arc of half a turn or less is not asked whether the point
/// is turned from its middle, and where a longer one is not asked whether
/// it is turned toward it.
#[test]
fn a_box_across_from_a_short_arc_or_gap_reads_one_distance() {
    use core::f64::consts::{PI, TAU};
    use geom_core::{Bounds as _, Interval};
    let c = circle();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let of = |x: f64| Interval::from_bounds(x, x);
    let long = 25.0 * ZERO / 2.0;
    for i in 0..12 {
        let t0 = 0.5 * f64::from(i);
        let read = |span: (f64, f64)| {
            let q = c.eval(0.5 * (span.0 + span.1) + if span.1 - span.0 < PI { PI } else { 0.0 });
            ci.distance_within(boxed(q, 40.0 * ZERO), (of(span.0), of(span.1)))
                .unwrap()
        };
        let far = read((t0, t0 + long));
        assert!(far.lo() > 3.9, "across from the arc at {t0}: {far:?}");
        let on = read((t0, t0 + TAU - long));
        assert!(on.hi() < 1e-6, "across from the gap at {t0}: {on:?}");
    }
}

fn probe_band() -> (f64, Band) {
    let z: f64 = std::env::var("EPS").map_or(1e-9, |e| e.parse().unwrap());
    (z, Band::new(z, 10.0 * z).unwrap())
}
fn probe_rng(mut s: u64) -> impl FnMut() -> f64 {
    move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    }
}
fn probe_bez(p: Vec<Point3<f64>>) -> Curve3<f64> {
    Curve3::Nurbs(std::sync::Arc::new(
        crate::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap(),
            p,
            vec![1.0; 4],
        )
        .unwrap(),
    ))
}
/// A box and its members, over kinds, seeds, seams and widths.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_lanes2() {
    use geom_core::{Bounds, Interval};
    let (z, band) = probe_band();
    let mut rnd = probe_rng(std::env::var("SEED").map_or(77, |s| s.parse().unwrap()));
    let start = std::time::Instant::now();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut bad: Vec<String> = Vec::new();
    let mut far = Vec::new();
    while start.elapsed().as_secs() < 45 {
        let h = [0.5, 3.0, 9.8, 10.2, 11.0, 12.0, 30.0, 1e5][(rnd() * 8.0) as usize] * z;
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let (what, c) = match (rnd() * 9.0) as usize {
            0 => ("ellipse", ellipse(3.0, 1.0)),
            1 => ("spiric", spiric()),
            2 | 3 => ("hairpin", hairpin(h).0),
            4 => (
                "slow",
                probe_bez(vec![p(0.0, 0.0), p(1.4, 0.0), p(0.0, 0.2), p(0.0, 0.2)]),
            ),
            5 => {
                let c = probe_bez(vec![p(0.0, 0.0), p(1.0, 1.0), p(0.0, 1.0), p(1.0, 0.0)]);
                ("cusp", c)
            }
            6 | 7 => {
                let d = (rnd() * 14.0) * z;
                let points: Vec<_> = (0..24)
                    .map(|i| {
                        let a = d / 5.0_f64.sqrt() + core::f64::consts::TAU * f64::from(i) / 24.0;
                        Point3::new(a.sin(), (2.0 * a).sin(), 0.0)
                    })
                    .collect();
                let c = Curve3::Periodic(std::sync::Arc::new(
                    crate::PeriodicNurbs3::interpolate(&points).unwrap(),
                ));
                if rnd() < 0.5 {
                    ("eight", c)
                } else {
                    ("eight-rev", c.reversed().unwrap())
                }
            }
            _ => {
                // clamped and closed, its ends one point crossing at an angle
                (
                    "closed",
                    probe_bez(vec![p(0.0, 0.0), p(1.0, 1.0), p(-1.0, 1.0), p(0.0, 0.0)]),
                )
            }
        };
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let (a, b) = c.domain();
        for _ in 0..12 {
            let f = match (rnd() * 5.0) as usize {
                0 => rnd() * 3e-8 * (z / 1e-9),
                1 => 1.0 - rnd() * 3e-8 * (z / 1e-9),
                2 => 0.5 + (rnd() - 0.5) * 3e-8 * (z / 1e-9),
                _ => rnd(),
            };
            let t = a + f * (b - a);
            let seed = a + [0.0, 1.0, 0.27, 0.73, rnd()][(rnd() * 5.0) as usize] * (b - a);
            let off = [0.0, 0.0, 0.5, 0.9, 5.0, 10.0, 11.0][(rnd() * 7.0) as usize] * z;
            let q = c.eval(t) + normal(&c, t) * off;
            let w = [0.02, 0.1, 0.3, 0.7, 2.0][(rnd() * 5.0) as usize] * z;
            let i = |x: f64| Interval::from_bounds(x - w, x + w);
            let e = |x: f64| Interval::from_bounds(x, x);
            let over = Point3::new(i(q.x), i(q.y), if rnd() < 0.5 { i(q.z) } else { e(q.z) });
            let (x, xlog, xesc) = recorded(|| ci.on_carrier(over, e(seed), band));
            let kind = |r: bool| if r { "restart" } else { "own" };
            let of = |r: &Result<OnCarrier<f64>, CarrierRefusal>| match r {
                Ok(OnCarrier::On {
                    t: super::FootParam::Own(_),
                    ..
                }) => "on own",
                Ok(OnCarrier::On { .. }) => "on restart",
                Ok(OnCarrier::Off) => "off",
                Err(_) => "refused",
            };
            let _ = kind;
            let xn = match &x {
                Ok(OnCarrier::On {
                    t: super::FootParam::Own(_),
                    ..
                }) => "on own",
                Ok(OnCarrier::On { .. }) => "on restart",
                Ok(OnCarrier::Off) => "off",
                Err(_) => "refused",
            };
            if x.is_err() && xesc.is_empty() && xlog.is_empty() {
                bad.push(format!("{what}: a refusal with nothing on the record"));
            }
            if x.is_err() {
                *tally.entry("box refused".into()).or_default() += 1;
                continue;
            }
            for k in 0..5 {
                let j = |x: f64, r: f64| if k == 0 { x } else { x + (2.0 * r - 1.0) * w };
                let m = Point3::new(j(q.x, rnd()), j(q.y, rnd()), q.z);
                let (g, glog, _) = recorded(|| c.on_carrier(m, seed, band));
                *tally
                    .entry(format!(
                        "box {xn}{} / member {}",
                        if xesc.is_empty() { "" } else { " +esc" },
                        of(&g)
                    ))
                    .or_default() += 1;
                if glog != xlog && xesc.is_empty() {
                    bad.push(format!("{what} CERTIFIED box {xn}, member {}: t {t} seed {seed} off {off:e} w {w:e} h {h:e}", of(&g)));
                }
                if glog == xlog {
                    if let (Ok(OnCarrier::On { t: gt, .. }), Ok(OnCarrier::On { t: xt, .. })) =
                        (&g, &x)
                    {
                        let (gt, xt) = (gt.recorded(), xt.recorded().lo());
                        let period = c.period().map_or(f64::INFINITY, |p| p.length());
                        let d = (gt - xt).abs();
                        if d > 1e-4 {
                            far.push((d, (d - period).abs() < 1e-4, format!("{what} {xn} t {gt} box {xt} seed {seed} off {off:e} w {w:e} h {h:e} esc {}", xesc.len())));
                        }
                    }
                }
            }
        }
    }
    for (k, v) in &tally {
        println!("PROBE {v:6} {k}");
    }
    println!(
        "PROBE bad {}, far {} ({} a turn)",
        bad.len(),
        far.len(),
        far.iter().filter(|f| f.1).count()
    );
    for b in bad.iter().take(8) {
        println!("PROBE BAD {b}");
    }
    let mut kinds = std::collections::BTreeMap::<String, (usize, String)>::new();
    for (_, turn, s) in far {
        let k = s.split(" t ").next().unwrap().to_owned() + if turn { " a turn" } else { "" };
        let e = kinds.entry(k).or_insert((0, s));
        e.0 += 1;
    }
    for (k, (n, s)) in kinds {
        println!("PROBE FAR {n} {k}: {s}");
    }
}

/// An arc's distance at any frame, length and box, against its members'.
#[test]
#[ignore = "a generator of the review of PR 9931, run by hand"]
fn probe_arc_distance() {
    use core::f64::consts::{PI, TAU};
    use geom_core::{Bounds as _, Interval};
    let mut rnd = probe_rng(91);
    let (mut n, mut bad, mut wide) = (0, Vec::new(), 0);
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 30 {
        let r = [0.01, 1.0, 2.0, 100.0][(rnd() * 4.0) as usize];
        let axis = Vec3::new(rnd() - 0.5, rnd() - 0.5, rnd() - 0.5).normalize();
        let u = axis.cross(Vec3::new(rnd(), rnd(), 1.0)).normalize();
        let o = Point3::new(rnd() * 5.0, rnd() * 5.0, 0.0);
        let c = Curve3::circle(o, axis, geom_core::Size::fixture(r), u);
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let e = |z: f64| z * ZERO / r;
        let long = [
            e(5.0),
            e(25.0),
            e(100.0),
            1e-3,
            1.0,
            PI - e(20.0),
            PI,
            PI + e(20.0),
            5.0,
            TAU - 1e-3,
            TAU - e(100.0),
            TAU - e(25.0),
            TAU - e(1.0),
            TAU - e(1e-3),
            TAU,
            TAU.next_up(),
            TAU.next_down(),
            7.0,
            9.0,
        ][(rnd() * 19.0) as usize];
        let t0 = rnd() * 12.0 - 6.0;
        let mid = t0 + 0.5 * long;
        let near = [t0, t0 + long, mid, mid + PI, t0 + rnd() * TAU][(rnd() * 5.0) as usize];
        let t = near + (rnd() - 0.5) * [e(1.0), e(40.0), e(1e4), 0.1][(rnd() * 4.0) as usize];
        let rho = [r, r, r + 11.0 * ZERO, 0.5 * r, 3.0 * r, 1e-9, 0.0][(rnd() * 7.0) as usize];
        let up = [0.0, 0.0, 11.0 * ZERO, 1.0][(rnd() * 4.0) as usize];
        let q = o + (u * t.cos() + axis.cross(u) * t.sin()) * rho + axis * up;
        let w = [0.0, 0.01, 1.0, 40.0, 1e5, 1e8][(rnd() * 6.0) as usize] * ZERO;
        let of = |x: f64| Interval::from_bounds(x, x);
        let truth = |m: Point3<f64>| {
            let v = m - o;
            let a = v.dot(axis.cross(u)).atan2(v.dot(u));
            let x = (a - mid + PI).rem_euclid(TAU) - PI;
            let ends = (m - c.eval(t0)).norm().min((m - c.eval(t0 + long)).norm());
            // beside an end the two readings are one distance
            if long >= TAU || x.abs() <= 0.5 * long {
                c.clearance(m).unwrap()
            } else {
                ends
            }
        };
        let boxed = ci
            .distance_within(boxed(q, w), (of(t0), of(t0 + long)))
            .unwrap();
        for k in 0..8 {
            let j = |x: f64, on: bool| {
                if w == 0.0 || k == 0 {
                    x
                } else if on {
                    x + w
                } else {
                    x - w
                }
            };
            let m = Point3::new(j(q.x, k & 1 > 0), j(q.y, k & 2 > 0), j(q.z, k & 4 > 0));
            let (want, got) = (truth(m), c.distance_within(m, (t0, t0 + long)).unwrap());
            n += 1;
            let tol = 1e-5 * ZERO + 1e-13 * (r + up);
            if (got - want).abs() > tol {
                bad.push(format!("f64 {got:e} for {want:e}"));
            }
            if boxed.lo() > want + tol || boxed.hi() < want - tol {
                bad.push(format!("box {boxed:?} misses {want:e}"));
            }
            if bad.len() > 0 && bad.len() < 9 {
                let l = bad.len() - 1;
                if !bad[l].contains(" r ") {
                    bad[l] += &format!(
                        " r {r} long {long} (short of a turn {:.2} zeros) foot {:.3} zeros from t0, rho {rho} up {up} w {:.2}",
                        (TAU - long) * r / ZERO,
                        (t - t0) * r / ZERO,
                        w / ZERO
                    );
                }
            }
        }
        wide += usize::from(
            w > 0.0 && w < 2.0 * ZERO && boxed.hi() - boxed.lo() > 10.0 * w + 1e-3 * ZERO,
        );
    }
    println!(
        "PROBE arc distance: {} bad of {n}, {wide} small boxes read wide",
        bad.len()
    );
    for b in bad.iter().take(8) {
        println!("PROBE BAD {b}");
    }
}
