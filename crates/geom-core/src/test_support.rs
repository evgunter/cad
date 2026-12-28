//! Test vocabulary over this crate's types, for the suites downstream.

pub mod members;

use crate::k_stats::Kept;
use crate::{
    Affine3, Band, Decide, ErrorTextReading, Indeterminate, Margin, MarginDiag, MotionPart, Point3,
    Real, RigidMotion, Sign, Tol, Told, Vec3,
};

/// **A value's two ends as a row reads them**, whether or not the value
/// certifies, `NaN` at poison. For assertions alone: production reads
/// [`Bounds::ends`](crate::Bounds::ends), which answers the refusal.
pub trait RawEnds: crate::SpanLocate {
    /// The lower end.
    fn lo(self) -> f64 {
        raw_ends(self).0
    }

    /// The upper end.
    fn hi(self) -> f64 {
        raw_ends(self).1
    }
}

impl<T: crate::SpanLocate> RawEnds for T {}

fn raw_ends<T: crate::SpanLocate>(x: T) -> (f64, f64) {
    #[expect(
        clippy::disallowed_methods,
        reason = "place: a row states what it reads, a clamped value's ends among them"
    )]
    let ends = x.unasked_ends();
    ends.unwrap_or((f64::NAN, f64::NAN))
}

/// Every cap times `factor`, for a row that states a factor.
///
/// # Panics
///
/// At a factor of 0, which is no factor.
#[must_use]
pub fn work_factor(factor: u32) -> crate::WorkAllowance {
    assert!(factor > 0, "a work factor is at least 1");
    crate::WorkAllowance::times(
        core::num::NonZeroU32::new(factor).unwrap_or(core::num::NonZeroU32::MIN),
    )
}

/// **A reached cap that no loop reached**, for a row that reads or prints
/// a refusal carrying one: `cap` at `factor`, with `spent` of it used. A
/// loop's own comes out of its [`Descent`](crate::descent::Descent).
#[must_use]
pub fn sample_capped_for_a_refusals_text(
    cap: crate::work::Cap,
    factor: u32,
    spent: usize,
) -> crate::descent::Capped {
    match crate::descent::Capped::of(work_factor(factor).of(cap).ran_out(spent)) {
        Some(capped) => capped,
        None => unreachable!("a call's allowance states a factor"),
    }
}

/// The upper end of a reporting margin: the point margin, or the
/// enclosure's upper end; `NaN` for a poisoned reading, which no bound
/// comparison passes. The rows that pin a refusal's bound against a
/// planted miss read it here.
#[must_use]
pub fn upper(margin: MarginDiag) -> f64 {
    match margin.diagnostic_f64_for_error_text() {
        ErrorTextReading::Value(m) | ErrorTextReading::Enclosure { hi: m, .. } => m,
        ErrorTextReading::Invalid => f64::NAN,
    }
}

/// **Whether the witness band is the one the carrier-frame cost rows
/// pin**, ε ≤ 1e-12 (PR 7131, Ev approved 2026-11-20): there each cost
/// row pins the refusal it gives, and at ε 1e-9 and 1e-6, where the
/// suites run it too, it builds. The causes such a refusal can have,
/// where its row names one:
///
/// - **polar**: a stored frame read as its polar enclosure (decision 1).
///   A frame stored at `f64` a rounding off rigid reads at `Interval`
///   about an ulp wide per entry, and a read levered by a far extent
///   carries that past the 1e-12 band. Mutant **A** (the read answers
///   the stored entries as points) removes it.
/// - **bracket**: a frame built at `Interval` from bracket inputs, a
///   rigid-motion claim (fork 274). Squaring the brackets carries the
///   squaring's width, which main's raw, unsquared frame did not. The
///   width is the build's alone: check 4 reads the stored enclosure and
///   does not square it again.
///   Mutant **F1X** (that squaring, at an `Exact` kind off the
///   stated-point path, stores the stated vectors raw) removes it.
/// - **f64 squaring**: a frame squared at `f64` from stated directions,
///   the same claim, where main stored them raw: a rounding move of the
///   frame, read across a band's edge. Mutant **F1F** (squaring at an
///   `Inexact` kind stores the stated vectors raw) removes it.
/// - **both, jointly**: polar and bracket, each alone under the band, so
///   A alone and F1X alone each remove it.
///
/// The mutants are a patch in PR 7131's body.
#[must_use]
pub fn at_the_frame_cost_band(tol: Tol) -> bool {
    tol.eps() <= least_eps()
}

/// **The least ε the tree's rows run at**, read from
/// `.config/least-eps`, the one place it is named (test-utils'
/// `least_eps` reads the same file). Read here rather than through
/// test-utils, which this module's normal edge would put in the wheel's
/// build graph.
///
/// # Panics
///
/// Where `.config/least-eps` does not hold one number.
#[must_use]
#[allow(clippy::panic)]
fn least_eps() -> f64 {
    const TEXT: &str = include_str!("../../../.config/least-eps");
    TEXT.trim()
        .parse()
        .unwrap_or_else(|e| panic!(".config/least-eps holds {TEXT:?}, not a number: {e}"))
}

crate::decisions! {
    /// **A fixture's stand-in decision**: what a row hands a door, or
    /// writes in a hand-built cause, where which decision it is does not
    /// matter. No production site decides under it.
    pub enum StandIn {
        /// A reading.
        Reading,
        /// A second reading, told from the first.
        Another,
    }
}

/// **Whether `cause` escalated `predicate` with its margin's upper end in
/// `(lo, hi]`**: the window a frame-cost row
/// ([`at_the_frame_cost_band`]) pins its refusal to.
#[must_use]
pub fn escalated(
    cause: &Indeterminate,
    predicate: impl crate::decision::Names,
    (lo, hi): (f64, f64),
) -> bool {
    let m = upper(cause.margin);
    cause.predicate == predicate.predicate() && m > lo && m <= hi
}

/// The lower end of a reporting margin: the point margin, or the
/// enclosure's lower end; `NaN` for a poisoned reading. A measured
/// miss's floor reads here: at an enclosure scalar limb 2 refuses on
/// the enclosure `[floor, upper]` of the carrier's distance, whose
/// lower end is the floor.
#[must_use]
pub fn lower(margin: MarginDiag) -> f64 {
    match margin.diagnostic_f64_for_error_text() {
        ErrorTextReading::Value(m) | ErrorTextReading::Enclosure { lo: m, .. } => m,
        ErrorTextReading::Invalid => f64::NAN,
    }
}

/// The number a told quantity was built from, where it is one value;
/// `NaN` for an enclosure with two ends and for an unreadable reading.
/// The rows that pin a refusal's payload against the scalar its door
/// computed read it here.
#[must_use]
pub fn told(told: &Told) -> f64 {
    match told.pinned_ends() {
        (lo, hi) if lo == hi => lo,
        _ => f64::NAN,
    }
}

/// Whether `offered`, a tolerance read off a refusal's sentence, is the
/// deciding tolerance `exact` (`|m|/K`) told as an offered bound: at
/// most it, and within the four-figure grid of it. A suite bounds an
/// offer by this rather than by the offer rule's own answer.
#[must_use]
pub fn is_told_offer_of(offered: f64, exact: f64) -> bool {
    offered <= exact && exact - offered <= OFFER_GRID_STEP * exact
}

/// The band at tolerance `eps` and the default `K`: the band an
/// executed-offer case's first raise runs at (`test_utils::offer::DESIGN_EPS`),
/// whatever the running process's own tolerance is. Panics where `eps`
/// forms no band.
#[must_use]
#[allow(clippy::panic)]
pub fn default_k_band(eps: f64) -> Band {
    match Band::new(eps, crate::tolerance::DEFAULT_K * eps) {
        Ok(band) => band,
        Err(e) => panic!("the default-K band at {eps:e}: {e:?}"),
    }
}

/// **What a claim on a bound answers** (DESIGN `[verdicts.bound]`),
/// written out over the two ends of how far inside its bound the value
/// is, in metres and negative past it; `None` where it is undecided. The
/// rule the rows of [`decide_bound`](crate::k_stats::decide_bound) and of
/// its readers are held to.
#[must_use]
pub fn claim_on_a_bound((lo, hi): (f64, f64), band: Band) -> Option<Kept> {
    if lo >= -band.zero() {
        Some(Kept::Holds)
    } else if hi <= -band.escalate() {
        Some(Kept::Fails)
    } else {
        None
    }
}

/// The widest relative step of the grid an offered bound is told on:
/// four significant figures.
const OFFER_GRID_STEP: f64 = 1e-3;

/// Whether `offered`, a tolerance read off a refusal's sentence, is the
/// offer `band` makes for a margin known only to within `slack` of
/// `margin`, by two checks that answer apart:
///
/// - **against the margin itself**, as [`is_told_offer_of`] is: at most
///   `(|m| + slack)/K`, and no more than the grid's step below
///   `(|m| − slack)/K`. A rule that rounds up, drops a figure or
///   misplaces a decade fails here whatever the sentence says.
/// - **against the rule's own answer** ([`Band::offer_deciding`]) at
///   the window's two ends: no lower than its offer at the low end and
///   no higher than its offer at the high end, so a sentence that does
///   not quote the rule fails here. A quote between two grid points
///   inside the window passes this half.
#[must_use]
pub fn is_offer_of_a_margin_within(band: Band, offered: f64, margin: f64, slack: f64) -> bool {
    let k = band.k();
    let (lo, hi) = (margin.abs() - slack, margin.abs() + slack);
    let independent =
        offered > 0.0 && offered <= hi / k && offered >= (1.0 - OFFER_GRID_STEP) * lo / k;
    let rule = band.offer_deciding(lo).is_none_or(|y| y <= offered)
        && band.offer_deciding(hi).is_some_and(|y| offered <= y);
    independent && rule
}

/// The tolerance a refusal's sentence offers to tighten below, where it
/// ends in one: the number after "tighten the tolerance below ", in
/// metres.
#[must_use]
pub fn offered_tolerance(text: &str) -> Option<f64> {
    text.rsplit_once("tighten the tolerance below ")?
        .1
        .strip_suffix(" m")?
        .parse()
        .ok()
}

/// **A test's number, at the scalar the test states it at**: the door
/// a fixture's coordinate, radius or parameter enters by (the crate
/// README, DL5.2, the table's last row). The number at `f64`, its point
/// at an enclosure scalar, a literal at [`Sym`](crate::Sym), a zero
/// tangent at a dual: true because a test is the author of its fixture
/// and has no document unknown to move it.
///
/// It takes an `f64` and checks nothing, so only test builds compile
/// it: this module stands behind `cfg(any(test, feature =
/// "test-support"))`, no non-dev dependency edge enables that feature
/// (`scripts/gates/test-features-dev-only.sh`), and the constant gate
/// holds the `cfg` (`scripts/gates/from-f64-allowlist.sh`). It enters
/// numbers: a claim built on them (a frame, a unit direction, a rigid
/// motion) is built at `T` through that claim's own door ([`rigid`]).
#[must_use]
pub fn fixture<T: Real>(x: f64) -> T {
    // from_f64: door — the test door's one step: a test's number, in a module only test builds
    //   compile
    T::from_f64(x)
}

/// **A turn of `angle` off every axis**, about a line that passes by the
/// origin: the pose a row stands a fixture in to catch a reading that decides
/// only square to the axes, where a sum over coordinates happens to cancel.
#[must_use]
pub fn askew(angle: f64) -> Affine3<f64> {
    let axis = crate::Vec3::new(0.3, -0.5, 0.8).normalize();
    Affine3::rotation_about_axis(crate::Point3::new(0.4, -0.7, 0.2), axis, angle)
}

crate::decisions! {
    /// **The seven rigidity margins** of a matrix, in the order the
    /// suites' door ([`rigid`]) asks them.
    pub enum RigidCheck {
        /// The first column's squared length less one.
        Col0Unit,
        /// The second column's squared length less one.
        Col1Unit,
        /// The third column's squared length less one.
        Col2Unit,
        /// The first two columns' dot product.
        Col01Orth,
        /// The last two columns' dot product.
        Col12Orth,
        /// The first and third columns' dot product.
        Col02Orth,
        /// The determinant less one.
        DetPlusOne,
    }
}

/// Why the suites' door ([`try_rigid`]) refuses a matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NotAdmitted {
    /// An entry is not a finite number, or its square overflows.
    NonFinite(MotionPart),
    /// A margin decided nonzero: the map scales an axis, shears or
    /// mirrors.
    NotRigid(RigidCheck),
    /// A margin the band does not decide.
    Undecided(RigidCheck, Indeterminate),
}

/// **A matrix a suite holds, taken as the rigid motion it states** at
/// `tol`'s linear band: the question a suite that builds its map as
/// twelve numbers, at any scalar, asks before it moves a body by it. Each
/// rigidity margin is read as the distance it moves a point a metre from
/// the map's origin, and must be `Zero` at the band; what is stored is
/// the rotation nearest the columns, as every mint stores one, so the
/// motion is rigid however far inside the band the numbers stood.
///
/// **The lever is one metre and not the session box**, since the question
/// is whether the suite meant a rigid motion, and not how far its numbers
/// may carry a body: the numbers carry nothing, the rotation stored in
/// their place does. Over the box's reach the least ε is a defect of
/// about `1e-15`, a few roundings, so the door would refuse an ordinary
/// rotation for how a suite rounded it.
///
/// A test door: production makes a motion by a construction. Panics,
/// naming the refusal, when the map is not admitted.
#[must_use]
#[allow(clippy::panic)]
pub fn rigid<T: Decide>(map: &Affine3<T>, tol: Tol) -> RigidMotion<T> {
    try_rigid(map, tol)
        .unwrap_or_else(|e| panic!("the map is not admitted as a rigid motion: {e:?}"))
}

/// [`rigid`]'s answer, the refusal returned rather than panicked on: for
/// a suite asking which margin a map that is no rigid motion fails.
///
/// # Errors
///
/// The refusal, naming the margin.
#[allow(clippy::panic)]
pub fn try_rigid<T: Decide>(map: &Affine3<T>, tol: Tol) -> Result<RigidMotion<T>, NotAdmitted> {
    let band =
        Band::linear(tol).unwrap_or_else(|e| panic!("the run's tolerance forms no band: {e}"));
    try_rigid_at(map, band)
}

/// [`try_rigid`] at a band the suite states.
///
/// At `f64` what is stored is the rotation nearest the columns. At a box
/// scalar it is the columns stepped once as computed, so a suite that
/// hands in a matrix off rigid there holds one that is off rigid.
///
/// # Errors
///
/// The refusal, naming the margin.
pub fn try_rigid_at<T: Decide>(
    map: &Affine3<T>,
    band: Band,
) -> Result<RigidMotion<T>, NotAdmitted> {
    let finite = |v: Vec3<T>, part| {
        if v.to_array().iter().all(|x| x.is_bounded()) {
            Ok(())
        } else {
            Err(NotAdmitted::NonFinite(part))
        }
    };
    let l = map.linear;
    let one = T::one();
    let margins = [
        (RigidCheck::Col0Unit, l.c0.dot(l.c0) - one),
        (RigidCheck::Col1Unit, l.c1.dot(l.c1) - one),
        (RigidCheck::Col2Unit, l.c2.dot(l.c2) - one),
        (RigidCheck::Col01Orth, l.c0.dot(l.c1)),
        (RigidCheck::Col12Orth, l.c1.dot(l.c2)),
        (RigidCheck::Col02Orth, l.c0.dot(l.c2)),
        (RigidCheck::DetPlusOne, l.determinant() - one),
    ];
    for column in [l.c0, l.c1, l.c2] {
        finite(column, MotionPart::Linear)?;
    }
    for (check, margin) in margins {
        if !margin.is_bounded() {
            return Err(NotAdmitted::NonFinite(MotionPart::Linear));
        }
        let at_a_metre = Margin::levered(margin, crate::predicate::fixture_lever(one));
        match crate::k_stats::decide(check, at_a_metre, band) {
            Ok(Sign::Zero) => {}
            Ok(Sign::Positive | Sign::Negative) => return Err(NotAdmitted::NotRigid(check)),
            Err(source) => return Err(NotAdmitted::Undecided(check, source.erased())),
        }
    }
    finite(map.translation, MotionPart::Translation)?;
    Ok(RigidMotion::decided_for_a_suite(
        l,
        Point3::origin() + map.translation,
    ))
}

/// **The frame a mint could have stored with these very bits**: `map`'s
/// columns kept as given where each stands within the mint invariant
/// (`linalg::rigid_motion`'s `MINT_UNITS`) of the rotation nearest them,
/// and `None` where one does not. For a row whose reading is pinned to a
/// stored frame's last places, which no choice of a mint's inputs gives.
#[must_use]
pub fn stated(map: &Affine3<f64>) -> Option<RigidMotion<f64>> {
    let motion = RigidMotion::as_given(map.linear, Point3::origin() + map.translation);
    let reach = f64::from(crate::linalg::MINT_UNITS) * crate::UNIT_ROUNDOFF;
    polar_distances(&motion)
        .iter()
        .all(|&off| off <= reach)
        .then_some(motion)
}

/// The Bernstein row on `[a, b] ⊆ [0, 1]` of a `[0, 1]` row, by the
/// arithmetic the retired `restrict_bernstein` ran: the oracle for the
/// trim bisection's bit-identity row against the door it moved to,
/// [`crate::spline::restrict_segment`] on `[0, 1]`.
///
/// # Errors
///
/// As the retired door: an empty row, or an end outside `[0, 1]`.
pub fn bernstein_restriction_as_retired(
    row: &[crate::Interval],
    ends: (crate::Interval, crate::Interval),
) -> Result<Vec<crate::Interval>, crate::spline::BlossomError> {
    crate::spline::blossom::bernstein_restriction_as_retired(row, ends)
}

/// **A refused point bracket at `x`**: both ends exactly `x`, its
/// decoration below `Def` (`√[-1, 1]·0 + x`). The plant a census row
/// reads to show a site asks [`crate::Interval::is_certified`] rather
/// than trusting ordinary ends.
#[must_use]
pub fn refused_point(x: f64) -> crate::Interval {
    use crate::Real as _;
    let p = crate::Interval::from_bounds(-1.0, 1.0).sqrt() * crate::Interval::from_bounds(0.0, 0.0)
        + crate::Interval::from_bounds(x, x);
    assert!(
        !p.is_certified() && p.lo() == x && p.hi() == x,
        "the plant must be a refused point bracket at {x:e}: {p:?}"
    );
    p
}

pub use crate::predicate::fixture_lever;

/// **The least turn's conditioning edge at `arm`**: the chord from the
/// pole, `2·arm/R`, below which [`RigidMotion::least_turn`] refuses
/// ill-conditioned, `R` the run's rounding reach read through its one
/// door ([`Tol::rounding_reach`]). Near the pole the chord is the tilt
/// from backwards, so a row tilts by a fraction or a multiple of it. The
/// suites' one spelling of the edge.
#[must_use]
pub fn least_turn_band_edge(tol: Tol, arm: f64) -> f64 {
    2.0 * arm / tol.rounding_reach().get()
}

/// **The reading of a scale twin's margin streams**: one body at two
/// model scales, each run's [`MarginSample`](crate::k_stats::MarginSample)s
/// grouped by predicate in recording order, and the two read side by side.
/// A twin compares verdict streams sample for sample, and pairs only the
/// decisive margins that have a scale
/// ([`Twins::decisive_pairs`](twins::Twins::decisive_pairs)).
#[cfg(feature = "probe")]
pub mod twins {
    use crate::Sign;
    use crate::decision::Predicate;
    use crate::k_stats::{MarginSample, SampleOutcome};
    use std::collections::BTreeMap;

    /// One run's samples by predicate, each list in recording order.
    pub type Streams = BTreeMap<Predicate, Vec<MarginSample>>;

    /// `samples` grouped by predicate, in recording order.
    #[must_use]
    pub fn streams(samples: impl IntoIterator<Item = MarginSample>) -> Streams {
        let mut out = Streams::new();
        for s in samples {
            out.entry(s.predicate).or_default().push(s);
        }
        out
    }

    /// How [`Twins::decisive_pairs`] pairs the twins' decisive margins.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Pairing {
        /// By rank, each list sorted: for a predicate that fires on
        /// several entities, where recording order pairs unrelated sites.
        Rank,
        /// By site, in recording order: for a fixture whose decisions are
        /// made in the same order at both scales, where a swap of two
        /// sites' margins is a divergence rank pairing would pass.
        Site,
    }

    /// One predicate's streams in the smaller twin and the larger.
    #[derive(Clone, Copy, Debug)]
    pub struct Twins<'a> {
        /// The predicate both streams are of, for the messages.
        pub predicate: Predicate,
        /// The smaller twin's samples, in recording order.
        pub small: &'a [MarginSample],
        /// The larger twin's samples, in recording order.
        pub large: &'a [MarginSample],
    }

    impl<'a> Twins<'a> {
        /// `predicate`'s streams in both runs; an empty stream where a run
        /// did not fire it.
        #[must_use]
        pub fn of(predicate: Predicate, small: &'a Streams, large: &'a Streams) -> Self {
            let read = |s: &'a Streams| s.get(&predicate).map_or(&[][..], Vec::as_slice);
            Twins {
                predicate,
                small: read(small),
                large: read(large),
            }
        }

        /// Each twin's verdict stream, in recording order.
        #[must_use]
        pub fn outcomes(&self) -> (Vec<SampleOutcome>, Vec<SampleOutcome>) {
            let read = |l: &[MarginSample]| l.iter().map(|s| s.outcome).collect();
            (read(self.small), read(self.large))
        }

        /// **The decisive margins with a scale, paired**: each twin's
        /// definite nonzero samples not decided on their sign alone
        /// ([`MarginSample::reads_sign_only`]), as `|margin|`, those
        /// `keep` admits, paired `(small, large)` as `pairing` says.
        ///
        /// # Panics
        ///
        /// When the twins' sign-only masks differ (a sample read on its
        /// sign in one twin and against the band in the other), or the
        /// two decisive lists differ in length: pairing them would drop
        /// the excess unread.
        #[must_use]
        pub fn decisive_pairs(
            &self,
            pairing: Pairing,
            keep: impl Fn(f64) -> bool,
        ) -> Vec<(f64, f64)> {
            let mask = |l: &[MarginSample]| {
                l.iter()
                    .map(MarginSample::reads_sign_only)
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                mask(self.small),
                mask(self.large),
                "{}: the twins read different samples on their sign alone",
                self.predicate
            );
            let decisive = |l: &[MarginSample]| {
                let mut v: Vec<f64> = l
                    .iter()
                    .filter(|s| {
                        matches!(
                            s.outcome,
                            SampleOutcome::Definite(Sign::Positive | Sign::Negative)
                        ) && !s.reads_sign_only()
                    })
                    .map(|s| s.margin.abs())
                    .filter(|m| keep(*m))
                    .collect();
                if pairing == Pairing::Rank {
                    v.sort_by(f64::total_cmp);
                }
                v
            };
            let (small, large) = (decisive(self.small), decisive(self.large));
            assert_eq!(
                small.len(),
                large.len(),
                "{}: the twins hold different numbers of decisive margins ({small:?} against \
                 {large:?})",
                self.predicate
            );
            small.into_iter().zip(large).collect()
        }
    }

    #[cfg(test)]
    #[allow(clippy::panic)]
    mod tests {
        use super::*;
        use crate::Band;

        crate::decisions! {
            /// What these samples were taken under.
            enum SupportAsked {
                P,
            }
        }

        fn sample(margin: f64, band: (f64, f64), outcome: SampleOutcome) -> MarginSample {
            MarginSample {
                predicate: SupportAsked::P.erased(),
                margin,
                band_zero: band.0,
                band_escalate: band.1,
                outcome,
            }
        }

        const POS: SampleOutcome = SampleOutcome::Definite(Sign::Positive);

        fn least() -> (f64, f64) {
            (Band::least().zero(), Band::least().escalate())
        }

        #[test]
        fn the_pairs_are_the_decisive_margins_with_a_scale_by_rank() {
            let linear = (1e-9, 1e-6);
            let small = [
                sample(-2e-3, linear, SampleOutcome::Definite(Sign::Negative)),
                sample(5e-7, least(), POS),
                sample(1e-3, linear, POS),
                sample(0.0, linear, SampleOutcome::Definite(Sign::Zero)),
            ];
            let large = [
                sample(1.0, linear, POS),
                sample(9.0, least(), POS),
                sample(-2.0, linear, SampleOutcome::Definite(Sign::Negative)),
                sample(0.0, linear, SampleOutcome::Definite(Sign::Zero)),
            ];
            let twins = Twins {
                predicate: SupportAsked::P.erased(),
                small: &small,
                large: &large,
            };
            assert_eq!(
                twins.decisive_pairs(Pairing::Rank, |_| true),
                [(1e-3, 1.0), (2e-3, 2.0)],
                "sign-only and zero samples drop out, and the rest pair by rank"
            );
        }

        /// Site pairing catches two sites whose margins swapped between
        /// the twins, which rank pairing passes.
        #[test]
        fn site_pairing_keeps_recording_order() {
            let linear = (1e-9, 1e-6);
            let small = [sample(1e-3, linear, POS), sample(2e-3, linear, POS)];
            let large = [sample(2.0, linear, POS), sample(1.0, linear, POS)];
            let twins = Twins {
                predicate: SupportAsked::P.erased(),
                small: &small,
                large: &large,
            };
            assert_eq!(
                twins.decisive_pairs(Pairing::Site, |_| true),
                [(1e-3, 2.0), (2e-3, 1.0)],
                "by site"
            );
            assert_eq!(
                twins.decisive_pairs(Pairing::Rank, |_| true),
                [(1e-3, 1.0), (2e-3, 2.0)],
                "by rank"
            );
        }

        #[test]
        #[should_panic(expected = "read different samples on their sign alone")]
        fn twins_whose_sign_only_masks_differ_are_refused() {
            let linear = (1e-9, 1e-6);
            let small = [sample(1e-3, linear, POS), sample(5e-7, least(), POS)];
            let large = [sample(1.0, linear, POS), sample(9.0, linear, POS)];
            let _ = Twins {
                predicate: SupportAsked::P.erased(),
                small: &small,
                large: &large,
            }
            .decisive_pairs(Pairing::Rank, |_| true);
        }

        #[test]
        #[should_panic(expected = "different numbers of decisive margins")]
        fn twins_with_unequal_decisive_lists_are_refused() {
            let linear = (1e-9, 1e-6);
            let small = [sample(1e-3, linear, POS), sample(2e-3, linear, POS)];
            let large = [sample(1.0, linear, POS), sample(2.0, linear, POS)];
            let _ = Twins {
                predicate: SupportAsked::P.erased(),
                small: &small,
                large: &large,
            }
            .decisive_pairs(Pairing::Rank, |m| m < 1.5);
        }
    }
}

/// **A fixture's value, exactly** ([`crate::exact::Dyadic`]): the one
/// door a row's `f64` enters the exact dyadic by.
///
/// # Panics
///
/// Where `x` is not finite: a fixture states a finite value.
#[must_use]
#[allow(clippy::panic)]
pub fn exact(x: f64) -> crate::exact::Dyadic {
    crate::exact::Dyadic::of(x).unwrap_or_else(|| panic!("a fixture's value is finite: {x}"))
}

/// **How the line through `p` along `a` passes the one through `q` along
/// `b`**, by the stored numbers in exact arithmetic: `f64` bounds, signed, on
/// the lines' gap along `a × b`, on how far `p` stands off the second line
/// and on how far the second's point at `t` stands off the first, each across
/// the common normal and positive on the crossing's side of a line that runs
/// away from it.
///
/// It is the oracle where an enclosure is none: a stored direction read at
/// [`Interval`](crate::Interval) is every unit vector within a roundoff of
/// it, and near parallel their gaps spread by a roundoff over the sine.
///
/// # Panics
///
/// Where a number is not finite or the directions are parallel.
#[must_use]
#[allow(clippy::expect_used)]
pub fn exact_pass(
    (p, a): ([f64; 3], [f64; 3]),
    (q, b): ([f64; 3], [f64; 3]),
    t: f64,
) -> [(f64, f64); 3] {
    use crate::exact::Dyadic;
    type W = [Dyadic; 3];
    let cross = |a: &W, b: &W| -> W {
        [(1, 2), (2, 0), (0, 1)].map(|(i, j)| a[i].times(&b[j]).minus(&a[j].times(&b[i])))
    };
    let dot = |a: &W, b: &W| {
        let [x, y, z] = [0, 1, 2].map(|i| a[i].times(&b[i]));
        x.plus(&y).plus(&z)
    };
    // `w`'s part along `m`, in metres.
    let along = |w: &W, m: &W| {
        let part = dot(w, m);
        let (lo, hi) = Dyadic::ratio_bounds(&part.times(&part), &dot(m, m)).expect("not parallel");
        let (lo, hi) = (lo.sqrt().next_down().max(0.0), hi.sqrt().next_up());
        if part.sign().is_lt() {
            (-hi, -lo)
        } else {
            (lo, hi)
        }
    };
    let (p, a, q, b) = (p.map(exact), a.map(exact), q.map(exact), b.map(exact));
    let t = exact(t);
    let w = [0, 1, 2].map(|i| q[i].minus(&p[i]));
    let end = [0, 1, 2].map(|i| w[i].plus(&b[i].times(&t)));
    let n = cross(&a, &b);
    [
        along(&w, &n),
        along(&w, &cross(&b, &n)),
        along(&end, &cross(&a, &n)),
    ]
}

/// **The belly of a stored first harmonic across a plane, decided
/// exactly** ([`crate::Real::harmonic_belly`]'s oracle). The terms are
/// formed here from the stored data alone, and not by the body that both
/// exact readings share (`exact::ring::harmonic_terms`). The arithmetic is
/// exact dyadic values ([`crate::exact::Dyadic`]), not the expansions
/// [`crate::exact::harmonic_belly`] sums; the reading past their range
/// ([`crate::exact::harmonic_belly_dyadic`]) is made of the same dyadics,
/// so a defect in their arithmetic is in both, and what checks it is
/// `Dyadic`'s own rows, against `i128`. The
/// across-seam direction is `axis × u_ref` crossed exactly, never a
/// rounded `v_ref`. The curve is `x + u·a·(cos θ − c₀) + (w × u)·b·(sin θ − s₀)`,
/// so its height over the plane through `o` with normal `n` is
/// `D + A cos θ + B sin θ`, and its belly is `β = √(A² + B²) − |D|`.
/// No square root is taken: for `t ≥ −|D|`, `β > t` exactly where
/// `(t + |D|)² < A² + B²`.
pub mod stored_belly {
    use crate::StoredHarmonic;
    use crate::exact::{Dyadic, cross, dot};

    use super::exact as of;

    /// `(A, B, D)`, exactly.
    fn terms(curve: StoredHarmonic<f64>, o: [f64; 3], n: [f64; 3]) -> [Dyadic; 3] {
        let v3 = |p: [f64; 3]| p.map(of);
        let (x, w, u, o, n) = (v3(curve.at), v3(curve.axis), v3(curve.u_ref), v3(o), v3(n));
        let v = cross(&w, &u);
        let big_a = of(curve.semi.0).times(&dot(&u, &n));
        let big_b = of(curve.semi.1).times(&dot(&v, &n));
        let offset = [0, 1, 2].map(|i| x[i].plus(&o[i].negated()));
        let d = dot(&offset, &n)
            .plus(&of(curve.phase.0).times(&big_a).negated())
            .plus(&of(curve.phase.1).times(&big_b).negated());
        [big_a, big_b, d]
    }

    /// **Whether the belly exceeds `t`**, exactly.
    #[must_use]
    pub fn exceeds(curve: StoredHarmonic<f64>, o: [f64; 3], n: [f64; 3], t: f64) -> bool {
        let [big_a, big_b, d] = terms(curve, o, n);
        let lift = of(t).plus(&d.abs());
        if lift.sign() == core::cmp::Ordering::Less {
            return true;
        }
        let gap = lift
            .times(&lift)
            .plus(&big_a.times(&big_a).negated())
            .plus(&big_b.times(&big_b).negated());
        gap.sign() == core::cmp::Ordering::Less
    }

    /// **Whether the belly lies in `[lo, hi]`**, exactly.
    #[must_use]
    pub fn within(
        curve: StoredHarmonic<f64>,
        o: [f64; 3],
        n: [f64; 3],
        (lo, hi): (f64, f64),
    ) -> bool {
        !exceeds(curve, o, n, hi) && !below(curve, o, n, lo)
    }

    /// **Whether the belly lies below `t`**, exactly.
    #[must_use]
    pub fn below(curve: StoredHarmonic<f64>, o: [f64; 3], n: [f64; 3], t: f64) -> bool {
        let [big_a, big_b, d] = terms(curve, o, n);
        let lift = of(t).plus(&d.abs());
        if lift.sign() == core::cmp::Ordering::Less {
            return false;
        }
        let gap = lift
            .times(&lift)
            .plus(&big_a.times(&big_a).negated())
            .plus(&big_b.times(&big_b).negated());
        gap.sign() == core::cmp::Ordering::Greater
    }
}

/// **How far a motion's `f64` axes are from their polar factor**, the
/// rotation a frame means, the oracle of the mint invariant
/// (`rigid_motion`'s module docs): `(‖w − Rẑ‖, ‖u − Rx̂‖)`. The Gram defect
/// `G = MᵀM − I` of the stored columns `M = [u v w]` is read exactly
/// ([`crate::exact::Expansion`]) and rounded once per entry. Then
/// `(M − R)eⱼ = R·S·eⱼ` with `S = (I + G)^½ − I`, summed as its series
/// `G/2 − G²/8 + G³/16`. Each answer is within a few ulps of its own
/// size, the series' remainder `5‖G‖⁴/128` below that wherever
/// `‖G‖ ≤ 10⁻⁶`. A frame farther from rigid panics: the series is no
/// oracle there.
#[must_use]
pub fn polar_distance(m: &RigidMotion<f64>) -> (f64, f64) {
    let [u, _, w] = polar_distances(m);
    (w, u)
}

/// **How far each of a motion's three `f64` columns is from its polar
/// factor's**, `[‖u − Rx̂‖, ‖v − Rŷ‖, ‖w − Rẑ‖]`: [`polar_distance`]'s
/// oracle for all three, `v` the stored column (the frame holds it), not
/// `w × u`.
#[must_use]
pub fn polar_distances(m: &RigidMotion<f64>) -> [f64; 3] {
    use crate::exact::Expansion;
    let columns = [m.linear().c0, m.linear().c1, m.linear().c2];
    let gram = |i: usize, j: usize| {
        let (x, y) = (columns[i], columns[j]);
        let mut e = Expansion::product(x.x, y.x);
        e.add_expansion(&Expansion::product(x.y, y.y));
        e.add_expansion(&Expansion::product(x.z, y.z));
        if i == j {
            e.add(-1.0);
        }
        e.components().iter().sum::<f64>()
    };
    let g: [[f64; 3]; 3] = core::array::from_fn(|i| core::array::from_fn(|j| gram(i, j)));
    let norm = g.iter().flatten().map(|x| x.powi(2)).sum::<f64>().sqrt();
    assert!(
        norm <= 1e-6,
        "polar_distance: ‖G‖ = {norm:e}, past the series oracle's reach"
    );
    let product = |a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]| -> [[f64; 3]; 3] {
        core::array::from_fn(|i| core::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
    };
    let g2 = product(&g, &g);
    let g3 = product(&g2, &g);
    let s: [[f64; 3]; 3] = core::array::from_fn(|i| {
        core::array::from_fn(|j| g[i][j] / 2.0 - g2[i][j] / 8.0 + g3[i][j] / 16.0)
    });
    let column = |j: usize| (0..3).map(|i| s[i][j].powi(2)).sum::<f64>().sqrt();
    [column(0), column(1), column(2)]
}

/// **The exact sign of `x² + y² − 1`**, from an error-free expansion:
/// whether a stated `f64` pair is a unit as numbers, and which side of
/// one it lies on where it is not.
#[must_use]
pub fn unit_gram_sign(x: f64, y: f64) -> f64 {
    let mut e = crate::exact::Expansion::product(x, x);
    e.add_expansion(&crate::exact::Expansion::product(y, y));
    e.add(-1.0);
    e.compressed().estimate()
}

/// **Whether the box `[x] × [y]` holds a point at distance one** from
/// the origin: its nearest point lies within one and its farthest does
/// not, each read exactly ([`unit_gram_sign`]).
#[must_use]
pub fn box_holds_a_unit(x: crate::Interval, y: crate::Interval) -> bool {
    let near = |i: crate::Interval| {
        if i.lo() <= 0.0 && 0.0 <= i.hi() {
            0.0
        } else {
            i.lo().abs().min(i.hi().abs())
        }
    };
    let far = |i: crate::Interval| i.lo().abs().max(i.hi().abs());
    unit_gram_sign(near(x), near(y)) <= 0.0 && unit_gram_sign(far(x), far(y)) >= 0.0
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod offer_tests {
    use super::{Band, is_offer_of_a_margin_within};

    /// **The offer check answers false on a quote the margin does not
    /// make**, and true on the one the rule makes. A margin of 5.5e-9 at
    /// the design band (ε 1e-9, K 10) offers 5.5e-10; one of 5.756955e-10
    /// offers 5.756e-11.
    #[test]
    fn the_offer_check_refuses_a_quote_the_margin_does_not_make() {
        let band = Band::new(1e-9, 1e-8).expect("the design band");
        let at = |v: f64, m: f64| is_offer_of_a_margin_within(band, v, m, 0.0);
        // The rule's own offer passes at every scale the suites raise at:
        // a quote equal to the rule's answer, so only the bound by |m|/K
        // can refuse it.
        for m in [
            3.0000000000031634e-10,
            9.999999999999951e-11,
            5.5e-9,
            1.234567e-7,
            4.2e-6,
        ] {
            let offered = band.offer_deciding(m).expect("an offer above the floor");
            assert!(at(offered, m), "the rule's offer {offered:e} for {m:e}");
        }
        assert!(at(5.5e-10, 5.5e-9), "the told offer of 5.5e-9");
        assert!(
            at(5.756e-11, 5.756955e-10),
            "the told offer of 5.756955e-10"
        );
        assert!(!at(5.757e-11, 5.756955e-10), "rounded up, above |m|/K");
        assert!(!at(5.75e-11, 5.756955e-10), "a figure dropped");
        assert!(!at(5.756e-12, 5.756955e-10), "a tenth");
        assert!(!at(5.756e-10, 5.756955e-10), "ten times");
        assert!(
            !at(5.7565e-11, 5.756955e-10),
            "off the grid, between two points"
        );
        // A margin known to a slack accepts either grid point it straddles.
        let straddle = 1.1e-12 * 3e-10;
        assert!(is_offer_of_a_margin_within(band, 3e-11, 3e-10, straddle));
        assert!(is_offer_of_a_margin_within(
            band, 2.999e-11, 3e-10, straddle
        ));
        assert!(
            !is_offer_of_a_margin_within(band, 2.998e-11, 3e-10, straddle),
            "a step below both"
        );
    }
}

/// **An enclosure a test states** ([`crate::solved::Encloses`]): the
/// parameters `over` and the carrier's length `length` over them, as a
/// search would have proved them. The test door for an enclosure, as
/// [`fixture`] is for a number: a test is the author of the root it
/// encloses, and it stands behind the `test-support` feature, which no
/// non-dev dependency edge enables.
#[must_use]
pub const fn enclosure(over: (f64, f64), length: f64) -> Stated {
    Stated { over, length }
}

/// What [`enclosure`] states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stated {
    over: (f64, f64),
    length: f64,
}

impl crate::solved::Encloses for Stated {
    fn over(&self) -> (f64, f64) {
        self.over
    }

    fn length(&self) -> Option<f64> {
        Some(self.length)
    }
}

/// **A reach's metres, for a row to compare**: zero where there is no
/// other candidate. Production has no such door
/// ([`Reach`](crate::solved::Reach)).
#[must_use]
pub fn metres_of(reach: Option<crate::solved::Reach>) -> f64 {
    reach.map_or(0.0, crate::solved::Reach::get)
}

/// **A test's certificate for [`crate::solved::admit_net`]**: a bound a
/// row states, standing for what a certificate would have measured. Only
/// test builds compile it, so a production caller of the entry still has
/// to return a certificate's own result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TestCertificate {
    bound: f64,
}

impl TestCertificate {
    /// A certificate that bounded `bound`, as the row states it.
    #[must_use]
    pub const fn bounding(bound: f64) -> Self {
        Self { bound }
    }

    /// The bound the row stated.
    #[must_use]
    pub const fn bound(self) -> f64 {
        self.bound
    }
}

impl crate::solved::net_certificate_roster::Listed for TestCertificate {}

/// **A rigid placement of a fixture's base frame**: a turn by `angle`
/// about the unit `axis` through the origin, then a shift by `by`. The
/// plane × cone rows read each pose as written and again
/// [`Placed::oblique`], so an axis-aligned frame hides nothing.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    /// The unit axis the turn is about, through the origin.
    pub axis: crate::Vec3<f64>,
    /// The turn, in radians.
    pub angle: f64,
    /// The shift after the turn.
    pub by: crate::Vec3<f64>,
}

impl Placed {
    /// The base frame itself.
    #[must_use]
    pub fn identity() -> Self {
        Self {
            axis: crate::Vec3::unit_z(),
            angle: 0.0,
            by: crate::Vec3::zero(),
        }
    }

    /// Turned `0.9` about the oblique `(0.3, −0.5, 0.8)`, then shifted by
    /// `(0.7, −1.3, 2.1)`: an oblique axis and a moved origin.
    #[must_use]
    pub fn oblique() -> Self {
        Self {
            axis: crate::Vec3::new(0.3, -0.5, 0.8).normalize(),
            angle: 0.9,
            by: crate::Vec3::new(0.7, -1.3, 2.1),
        }
    }

    /// `v` turned ([`Affine3::rotation_about_axis`]).
    #[must_use]
    pub fn vec(self, v: crate::Vec3<f64>) -> crate::Vec3<f64> {
        Affine3::rotation_about_axis(crate::Point3::origin(), self.axis, self.angle).linear * v
    }

    /// `p` turned and shifted.
    #[must_use]
    pub fn point(self, p: crate::Point3<f64>) -> crate::Point3<f64> {
        crate::Point3::origin() + self.vec(p - crate::Point3::origin()) + self.by
    }
}

/// **Whether a change between any two of `answers` turns a verdict**
/// ([`crate::k_stats::Answer`]'s second duty): the first verdict two of
/// them state differently is one name with two signs. The first pair whose
/// records part instead, and so also any two that state the same.
#[must_use]
pub fn first_parting<A: crate::k_stats::Answer>(answers: &[A]) -> Option<(A, A)> {
    let said = |a: A| {
        let says = a.says();
        core::iter::once((None, says.sign))
            .chain(says.beside.into_iter().flatten().map(|(p, s)| (Some(p), s)))
            .collect::<Vec<_>>()
    };
    let turns = |a: A, b: A| {
        let (a, b) = (said(a), said(b));
        let first = a.iter().zip(&b).find(|(x, y)| x != y);
        first.is_some_and(|(x, y)| x.0 == y.0)
    };
    answers.iter().enumerate().find_map(|(i, &a)| {
        let later = answers[i + 1..].iter();
        later.copied().find(|&b| !turns(a, b)).map(|b| (a, b))
    })
}
