//! **How far a ray passes an edge, sorted against the band once for
//! every arm** (D10, Booleans). A ray within the band of an edge meets
//! it, half a crossing for each face the edge bounds
//! ([`super::ray_crossings`]); one definitely past the band passes it
//! clear. Each reading of such a distance (a line edge's gap between
//! the two lines, a curved edge's carrier reading at the ray's closest
//! approach, the offset of a carrier crossing from a passage, a root's
//! reach margin) is one of three ([`Reach`]):
//!
//! - **past** the band, at every member;
//! - **within** it ([`Gap`]), at every member, wherever in it each lies;
//! - **unplaced**: anything else. An enclosure across the band's edge
//!   holds members that pass the edge and members that meet it, and a
//!   poisoned margin says nothing. No reading stands for a crossing, so
//!   the ray is set aside where the edge could be met ([`set_aside`]).
//!
//! **Which it is** is one decision, asked as that question
//! ([`geom_core::k_stats::decide_past`]). A distance known by a lower and
//! an upper bound asks it of each, and one function reads both
//! ([`Reach::between`], which states the rule; a line edge's two are one
//! question on the record, [`Reach::of_line`]).
//!
//! **What the types hold.** A [`Gap`] has no constructor outside this
//! file: an arm gets one only as this file's sorting of that decision
//! ([`Reach`]), whose answer the deciding door alone makes, or for a point
//! its carrier read as on it ([`Gap::ON_CARRIER`]). So an arm cannot write
//! an edge met of its own. It can still hand [`Reach::of`] one bound as if
//! it were the distance; no type here forbids that, and the rows that go
//! red under it are what hold it (`curved_edges::straddle_rows`,
//! `near_parallel_rows`, `review_rows`, `topo`'s
//! `an_aimed_ray_beside_a_boxed_cylinders_moving_rim`).

use geom_core::k_stats::{Answer, Answered, AttemptEnd, BandSide, InBandSign, Says, Value};
use geom_core::{Band, Decide, Decided, Indeterminate, Margin, MarginDiag, Sign};

use super::{Mark, PointInSolidError, RayRows};
use crate::entity::FaceKey;
use crate::ray_walk::RayFault;

/// How far the ray passes an edge it meets: within the band. Its sign is
/// what a wedge's mark reads; `None` where the carrier read the point as
/// on it.
#[derive(Clone)]
pub(super) struct Gap(Option<InBandSign>);

/// A line edge's question hands its gap on off the record
/// ([`Reach::of_line`]). No answer rests on whether its sign is there: a
/// zero and an open sign are met alike, and a wedge stops the ray on
/// either, putting an open one on the record ([`Gap::mark`]).
impl Value for Gap {}

/// What the question of an edge's distance answers ([`Reach::of_line`],
/// and a curved edge's, `curved_edges::met`): which side of the band's
/// edge, as [`geom_core::k_stats::decide_past`] records it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Placed {
    Past,
    Within,
}

impl Answer for Placed {
    fn says(self) -> Says {
        match self {
            Self::Past => Sign::Positive.says(),
            Self::Within => Sign::Zero.says(),
        }
    }

    fn carries(self) -> bool {
        self == Self::Within
    }
}

impl Gap {
    /// The mark two met edges of one face read: a wedge where either gap
    /// is in band, else a graze.
    pub(super) fn mark(&self, other: &Self) -> Mark {
        [self, other]
            .into_iter()
            .filter_map(|gap| gap.0.clone())
            .find(|sign| !sign.is_zero())
            .map_or(Mark::Graze, Mark::Wedge)
    }

    /// The gap of a point its carrier's reading decided on it.
    pub(super) const ON_CARRIER: Self = Self(None);

    /// The gap as the answer of a question of the reader door: an edge met,
    /// the gap beside it.
    pub(super) const fn answered(self) -> Answered<Placed, Self> {
        Answered::with(Placed::Within, self)
    }

    /// Whether the gap is decided Zero.
    pub(super) fn is_zero(&self) -> bool {
        self.0.as_ref().is_none_or(InBandSign::is_zero)
    }
}

/// What one reading of a distance says against the band (module docs).
pub(super) enum Reach {
    /// Definitely past the band.
    Past,
    /// Within it.
    Within(Gap),
    /// Not placed against it: no reading.
    Unplaced(Indeterminate),
}

impl Reach {
    /// The reach a length's decision states.
    pub(super) fn of(read: Result<BandSide, Indeterminate>) -> Self {
        match read {
            Ok(BandSide::Past) => Self::Past,
            Ok(BandSide::Within(sign)) => Self::Within(Gap(Some(sign))),
            Err(diag) => Self::Unplaced(diag),
        }
    }

    /// **A distance known only by its bounds, `lower` read and `upper` to
    /// read, against the band**: the one statement of the rule, for a line
    /// edge's enclosed gap and a curved edge's two bounds alike.
    ///
    /// - A lower bound past the band shows the edge passed, and shows
    ///   nothing else: not past it, it does not say how near the edge is.
    /// - An upper bound within the band shows the edge met, and shows
    ///   nothing else: past it, it does not say how far.
    /// - Otherwise the distance is unplaced, on the upper bound's escalation
    ///   where it has one, else on the lower's: its refusal, its open sign,
    ///   or where it is a zero the two bounds' `straddle` of the band.
    ///
    /// So over a box the edge is passed where the lower bound is past the
    /// band at every member, and met where the upper is within it at every
    /// one. Neither leaves an escalation where the lower bound is on one side
    /// of the band's edge.
    ///
    /// The census reads the same enclosure by `census::enclosure_reading`,
    /// which this cannot be built on: an upper bound in the band's gap is
    /// undecided there, since it asks whether two edges are at most ε apart,
    /// and met here, and its refusal does not say which bound refused.
    pub(super) fn between(
        lower: Result<(BandSide, MarginDiag), Indeterminate>,
        upper: impl FnOnce() -> Result<(BandSide, MarginDiag), Indeterminate>,
        straddle: impl FnOnce(Decided, Decided) -> Indeterminate,
    ) -> Self {
        if matches!(lower, Ok((BandSide::Past, _))) {
            return Self::Past;
        }
        let far = match upper() {
            Ok((BandSide::Past, far)) => far,
            read => return Self::of(read.map(|(side, _)| side)),
        };
        Self::Unplaced(match lower {
            Err(refused) => refused,
            Ok((BandSide::Past, _)) => unreachable!("returned above"),
            Ok((BandSide::Within(sign), near)) => sign.escalate().unwrap_or_else(|| {
                let [near, far] = [(Sign::Zero, near), (Sign::Positive, far)]
                    .map(|(sign, margin)| Decided { sign, margin });
                straddle(near, far)
            }),
        })
    }

    /// **A line edge's distance from its enclosure `[near, far]`**, by
    /// [`Self::between`], asked as one question under the edge's row: the
    /// record holds the one answer, or the one escalation of a distance
    /// left unplaced.
    ///
    /// Over a box the lower bound can be read loosely where the upper one
    /// shows the edge met at every member. The answer does not rest on it
    /// then, so its escalation is superseded: left beside the answer, it
    /// would keep every leaf from certifying.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, superseded: the lower bound's run, where the upper bound shows the edge met, else spliced whole"
    )]
    pub(super) fn of_line<N: geom_core::decision::Names, T: Decide>(
        [near, far]: [T; 2],
        rows: RayRows<N>,
        band: Band,
    ) -> Self {
        let read = |bound| {
            geom_core::k_stats::decide_past_reported(rows.edge(), Margin::of(bound), band)
                .map_err(N::erase)
        };
        let straddle = |near, far| {
            N::erase(geom_core::k_stats::straddle(
                rows.edge_straddle(),
                near,
                far,
                band,
            ))
        };
        let asked = geom_core::k_stats::ask(
            rows.edge(),
            || {
                let (lower, run) = geom_core::k_stats::detached(|| read(near));
                let reach = Self::between(lower, || read(far), straddle);
                if reach.within() {
                    geom_core::k_stats::supersede(
                        run,
                        "the distance is at most its upper bound, whatever the lower one says",
                    );
                } else {
                    geom_core::k_stats::splice(run);
                }
                match reach {
                    Self::Past => Ok(Answered::bare(Placed::Past)),
                    Self::Within(gap) => Ok(gap.answered()),
                    Self::Unplaced(diag) => Err(diag),
                }
            },
            |diag| AttemptEnd::Undecided(*diag),
        );
        match asked {
            Ok(Answered { value: None, .. }) => Self::Past,
            Ok(Answered {
                value: Some(gap), ..
            }) => Self::Within(gap),
            Err(diag) => Self::Unplaced(diag),
        }
    }

    /// Whether the distance is read within the band.
    pub(super) const fn within(&self) -> bool {
        matches!(self, Self::Within(_))
    }
}

/// **Whether a signed margin shows its claim**, the claim standing on
/// Negative or Zero (a root reached in band of its carrier): shown,
/// not shown (decided Positive, or in band, which decides nothing), or
/// unplaced (`Err`), which sets the ray aside as an unplaced gap does.
///
/// # Errors
///
/// The escalation, where it is not in the band.
pub(super) fn shown(read: Result<Sign, Indeterminate>) -> Result<bool, Indeterminate> {
    match read {
        Ok(sign) => Ok(sign != Sign::Positive),
        Err(diag) if crate::validate::in_band(&diag) => Ok(false),
        Err(diag) => Err(diag),
    }
}

/// **The ray's refusal where it passes an edge of `face` by a distance
/// nothing placed**: a met edge stands for its faces' crossings, so one
/// met on such a distance would count for every member of a box what
/// only some cross. The fault is the ray's own escalation
/// ([`RayFault::InBand`]), its diagnostics saying which kind, and never
/// final: where the escalation is a lower bound's in the band at every
/// member, the distance is still unplaced, and a narrower box may place it.
pub(super) fn set_aside(face: FaceKey, diag: Indeterminate) -> RayFault<PointInSolidError> {
    RayFault::InBand(PointInSolidError::Escalated { face, diag }).beside_unsettled()
}

/// Where a passage of the ray lies against its start ([`start`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Start {
    /// Wholly behind it, decided: the ray is nearest the edge at its
    /// start, which lies clear of both the edge's faces (point
    /// containment's by its boundary pre-pass, an aimed ray's by lying
    /// beyond every face), so the passage reads nothing.
    Behind,
    /// Its near end decided behind and its far end not: the ray may pass
    /// the edge at its start, before anything it crosses, or not at all, and
    /// a narrower box may say which. So the ray ends unsettled
    /// ([`RayFault::Unsettled`]) wherever it could meet the edge there. A
    /// mark along the passage could lie behind the start and be dropped, or
    /// past where the count turns.
    Straddles,
    /// Not decided behind at either end.
    Ahead,
}

/// **Where the passage spanning `(lo, hi)` along `ray` lies against the
/// ray's start**: the one statement of the rule for every edge arm.
pub(super) fn start<N: geom_core::decision::Names, T: Decide>(
    ray: &geom::Ray<T>,
    (lo, hi): (T, T),
    rows: RayRows<N>,
    band: Band,
) -> Start {
    let behind = |s: T| {
        ray.ahead(s, rows.advance(), band)
            .is_ok_and(|s| s == Sign::Negative)
    };
    if behind(hi) {
        Start::Behind
    } else if behind(lo) {
        Start::Straddles
    } else {
        Start::Ahead
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rows {
    use super::{Reach, shown};
    use geom_core::k_stats::{decide_past, decide_past_reported};
    use geom_core::test_support::StandIn;
    use geom_core::{Band, Indeterminate, Interval, Margin, MarginDiag, Sign};

    const ZERO: f64 = 1e-9;

    fn escalation(margin: MarginDiag, terminal_sliver: bool) -> Indeterminate {
        Indeterminate {
            margin,
            band: Band::new(ZERO, 10.0 * ZERO).unwrap(),
            predicate: None,
            terminal_sliver,
        }
    }

    /// **A length is a gap wherever in the band it lies, and unplaced
    /// where its members lie on both sides of the band's edge.** An
    /// enclosure from inside the zero band to short of the escalation is
    /// within, though its sign is open; one wholly in the sliver band is,
    /// and no Zero. An enclosure that reaches the escalation, and a
    /// poisoned length, are unplaced. Red where the gap is asked for its
    /// sign (0.5 ε to 9 ε is unplaced).
    #[test]
    fn a_length_across_the_bands_edge_is_unplaced() {
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let sort = |lo: f64, hi: f64| {
            Reach::of(
                decide_past(
                    StandIn::Reading,
                    Margin::of(Interval::from_bounds(lo * ZERO, hi * ZERO)),
                    band,
                )
                .map_err(geom_core::Escalation::erased),
            )
        };
        for (lo, hi, zero) in [(0.0, 1.0, true), (0.5, 9.0, false), (2.0, 5.0, false)] {
            let met = sort(lo, hi);
            assert!(
                matches!(met, Reach::Within(gap) if gap.is_zero() == zero),
                "{lo} to {hi}"
            );
        }
        assert!(matches!(sort(10.0, 20.0), Reach::Past));
        for (lo, hi) in [(0.6, 20.0), (5.0, 10.0), (0.0, f64::INFINITY)] {
            assert!(matches!(sort(lo, hi), Reach::Unplaced(_)), "{lo} to {hi}");
        }
        let poisoned = decide_past(StandIn::Reading, Margin::of(f64::NAN), band);
        assert!(matches!(
            Reach::of(poisoned.map_err(geom_core::Escalation::erased)),
            Reach::Unplaced(_)
        ));
    }

    /// **A wedge leaves its gap's sign on the record only where the ray
    /// stops on it**: marking one leaves nothing, and the count that
    /// reaches the mark reads the wedge with the escalation the gap's sign
    /// ends in, logged once. Two edges on the ray are a graze. Red where
    /// the mark is made with an escalation already logged.
    #[test]
    fn a_wedge_is_on_the_record_only_where_the_ray_stops_on_it() {
        use crate::side_reader::MarkKind;
        use geom_core::k_stats::Bracket;
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let gap = |k: f64| {
            let read = decide_past(StandIn::Reading, Margin::of(k * ZERO), band);
            let Reach::Within(gap) = Reach::of(read.map_err(geom_core::Escalation::erased)) else {
                panic!("{k} ε is within the band")
            };
            gap
        };
        let frame = Bracket::open();
        let wedge = gap(0.5).mark(&gap(5.0));
        assert!(matches!(gap(0.0).mark(&gap(0.5)), super::Mark::Graze));
        assert!(frame.finish().escalations.is_empty(), "marked, not reached");

        let faces = [crate::entity::FaceKey::default(); 2];
        let hit = crate::solid_contain::RayHit::marked(faces, 1.0_f64, wedge);
        let frame = Bracket::open();
        let read = crate::solid_contain::RayHit::unread(&[&hit], |kind, _, diag| (kind, diag));
        let logged = frame.finish().escalations;
        let crate::ray_walk::RayFault::InBand((MarkKind::Wedge, diag)) = read else {
            panic!("a wedge reads in band");
        };
        assert_eq!(logged.iter().map(|e| e.source).collect::<Vec<_>>(), [diag]);
        assert_eq!(diag.margin, MarginDiag::value(5.0 * ZERO));
    }

    /// **A crossing is near a passage where it lies within the band of it
    /// at every member**, wherever in the band, and the reading leaves
    /// nothing undecided. A box across the band's edge is not near it: at
    /// some member the edge does not stand for the crossing. Red where the
    /// offset is asked for its sign (0.5 ε to 9 ε is not near), and where a
    /// straddle of the band's edge is read as near.
    #[test]
    fn a_crossing_is_near_a_passage_only_within_the_band_at_every_member() {
        use geom_core::k_stats::Bracket;
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        for (lo, hi, near, open) in [
            (0.0, 0.0, true, 0),
            (0.5, 9.0, true, 0),
            (2.0, 5.0, true, 0),
            (5.0, 15.0, false, 1),
            (12.0, 15.0, false, 0),
        ] {
            let off = Interval::from_bounds(lo * ZERO, hi * ZERO);
            let frame = Bracket::open();
            let got = crate::solid_contain::near_passage(off, band, crate::rows::AIMED_RAY);
            assert_eq!(
                (got, frame.finish().escalations.len()),
                (near, open),
                "{lo} ε to {hi} ε"
            );
        }
    }

    /// **A point its carrier refused is met by an upper bound within the
    /// band, and by nothing else**: under one past the band it is unplaced
    /// on the carrier's refusal, though that lies in the band, and under
    /// one across the band's edge on the bound's own.
    #[test]
    fn a_refused_point_is_met_only_under_a_bound_within_the_band() {
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let refused = escalation(MarginDiag::value(5.0 * ZERO), false);
        let under = |lo: f64, hi: f64| {
            let upper = Interval::from_bounds(lo * ZERO, hi * ZERO);
            let read = decide_past_reported(StandIn::Reading, Margin::of(upper), band);
            let read = read.map_err(geom_core::Escalation::erased);
            match Reach::between(Err(refused), || read, |_, _| refused) {
                Reach::Past => panic!("no lower bound shows it passed"),
                Reach::Within(gap) => Ok(gap.is_zero()),
                Reach::Unplaced(diag) => Err(diag),
            }
        };
        assert_eq!(under(0.0, 1.0), Ok(true));
        assert_eq!(under(0.5, 9.0), Ok(false));
        assert_eq!(under(80.0, 80.0), Err(refused));
        assert_eq!(
            under(5.0, 80.0).unwrap_err().margin,
            MarginDiag::enclosure(5.0 * ZERO, 80.0 * ZERO)
        );
    }

    /// **A distance nothing placed is never the end of the question**: a
    /// lower bound in the band at every member of a box, a sliver that no
    /// split decides, sets the ray aside on its margin and is a sliver no
    /// more. Red where it is handed on as it is.
    #[test]
    fn an_unplaced_distance_is_not_final() {
        use crate::ray_walk::RayFault;
        use crate::solid_contain::PointInSolidError;
        let sliver = escalation(MarginDiag::enclosure(2.0 * ZERO, 5.0 * ZERO), true);
        let fault = super::set_aside(crate::entity::FaceKey::default(), sliver);
        assert!(
            matches!(
                fault,
                RayFault::InBand(PointInSolidError::Escalated { diag, .. })
                    if !diag.terminal_sliver
            ),
            "{fault:?}"
        );
    }

    /// **A signed margin shows its claim on Negative or Zero alone**:
    /// Positive and an escalation in the band show nothing, and an
    /// escalation past the band's edge is unplaced. Red where every
    /// escalation is sorted within the band (the last reads "not shown"
    /// where it refuses).
    #[test]
    fn a_signed_margin_is_shown_not_shown_or_unplaced() {
        assert_eq!(shown(Ok(Sign::Negative)), Ok(true));
        assert_eq!(shown(Ok(Sign::Zero)), Ok(true));
        assert_eq!(shown(Ok(Sign::Positive)), Ok(false));
        assert_eq!(
            shown(Err(escalation(MarginDiag::value(5.0 * ZERO), false))),
            Ok(false)
        );
        let wide = escalation(MarginDiag::enclosure(-0.1, 0.3), false);
        assert_eq!(shown(Err(wide)), Err(wide));
    }
}
