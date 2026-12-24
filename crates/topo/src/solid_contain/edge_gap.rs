//! **How far a ray passes an edge, sorted against the band once for
//! every arm** (D10, Booleans). A ray within the band of an edge meets
//! it, half a crossing for each face the edge bounds
//! ([`super::ray_crossings`]); one definitely past the band passes it
//! clear. Each reading of such a distance (a line edge's gap between
//! the two lines, a curved edge's carrier reading at the ray's closest
//! approach, the offset of a carrier crossing from a passage, a root's
//! reach margin) is one of three ([`Reach`]):
//!
//! - **past** the band;
//! - **within** it ([`Gap`]), Zero or in the band's gap;
//! - **unplaced**: neither. No reading stands for a crossing, so the ray is
//!   set aside where the edge could be met ([`set_aside`]).
//!
//! A distance known by a lower and an upper bound is read by one function
//! over both ([`Reach::between`], which states the rule).
//!
//! **Which escalation is in the band** is the classifier's word, read
//! here and nowhere else in the ray's edge arms
//! ([`crate::validate::in_band`]): a point margin is (at `f64` the
//! classifier escalates only inside the sliver), an enclosure is where
//! the classifier flagged it a terminal sliver (it set the flag on an
//! enclosure wholly inside the sliver; the bounds are not read again
//! here), and a poisoned margin is not.
//!
//! **What the types hold.** A [`Gap`] has no constructor outside this
//! file: an arm gets one only from [`Reach`], or for a point its carrier
//! read as on it ([`Gap::ON_CARRIER`]). So an arm cannot write an edge met of
//! its own. It can still hand [`Reach::of`] one bound as if it were the
//! distance; no type here forbids that, and the rows that go red under it
//! are what hold it (`curved_edges::straddle_rows`, `near_parallel_rows`,
//! `review_rows`, `topo`'s `an_aimed_ray_beside_a_boxed_cylinders_moving_rim`).

use geom_core::k_stats::{Magnitude, OneSided, one_sided};
use geom_core::{Band, Decide, Decided, Indeterminate, Margin, Sign};

use super::{Mark, PointInSolidError, RayRows};
use crate::entity::FaceKey;
use crate::ray_walk::RayFault;

/// How far the ray passes an edge it meets, as a wedge's mark reads it:
/// decided Zero, or in the band's gap.
#[derive(Clone, Copy)]
pub(super) struct Gap(Within);

#[derive(Clone, Copy)]
enum Within {
    Zero,
    InBand(Indeterminate),
}

impl Gap {
    /// The mark two met edges of one face read: a wedge where either gap
    /// is in band, else a graze.
    pub(super) const fn mark(self, other: Self) -> Mark {
        match (self.0, other.0) {
            (Within::InBand(gap), _) | (Within::Zero, Within::InBand(gap)) => {
                Mark::SetAside(crate::side_reader::MarkKind::Wedge, gap)
            }
            (Within::Zero, Within::Zero) => Mark::Graze,
        }
    }

    /// The gap of a point its carrier's reading decided on it.
    pub(super) const ON_CARRIER: Self = Self(Within::Zero);

    /// Whether the gap is decided Zero.
    pub(super) const fn is_zero(self) -> bool {
        matches!(self.0, Within::Zero)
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
    /// The reach a magnitude's decision states.
    pub(super) fn of(read: Result<Magnitude, Indeterminate>) -> Self {
        match read {
            Ok(Magnitude::Positive) => Self::Past,
            Ok(Magnitude::Zero) => Self::Within(Gap(Within::Zero)),
            Err(diag) => Self::escalated(diag),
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
    ///   where it has one that is not in the band, else on the lower's, or
    ///   where both are decided on their `straddle` of the band.
    ///
    /// So over a box the edge is passed where the lower bound is past the
    /// band at every member, and met where the upper is within it at every
    /// one.
    ///
    /// The census reads the same enclosure by `census::enclosure_reading`,
    /// which this cannot be built on: an upper bound in the band's gap is
    /// undecided there, since it asks whether two edges are at most ε apart,
    /// and met here, and its refusal does not say which bound refused.
    pub(super) fn between(
        lower: Result<Decided, Indeterminate>,
        upper: impl FnOnce() -> Result<Decided, Indeterminate>,
        straddle: impl FnOnce(Decided, Decided) -> Indeterminate,
    ) -> Self {
        if lower.is_ok_and(|lower| lower.sign == Sign::Positive) {
            return Self::Past;
        }
        match upper() {
            Ok(upper) if upper.sign == Sign::Positive => Self::Unplaced(match lower {
                Ok(lower) => straddle(lower, upper),
                Err(refused) => refused,
            }),
            Ok(_) => Self::Within(Gap(Within::Zero)),
            Err(diag) => Self::escalated(diag),
        }
    }

    /// The one sorting of an escalation: within the band where the
    /// classifier says it lies in it, unplaced otherwise.
    fn escalated(diag: Indeterminate) -> Self {
        if crate::validate::in_band(&diag) {
            Self::Within(Gap(Within::InBand(diag)))
        } else {
            Self::Unplaced(diag)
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
        Err(diag) => match Reach::escalated(diag) {
            Reach::Unplaced(diag) => Err(diag),
            Reach::Past | Reach::Within(_) => Ok(false),
        },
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
#[derive(Debug)]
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
    /// Not decided behind at either end, and how far its near end lies past
    /// the start.
    Ahead(OneSided),
}

/// **Where the passage spanning `(lo, hi)` along `ray` lies against the
/// ray's start** ([`behind`]).
pub(super) fn start<N: geom_core::decision::Names, T: Decide>(
    ray: &geom::Ray<T>,
    (lo, hi): (T, T),
    rows: RayRows<N>,
    band: Band,
) -> Start {
    let far = behind(ray, hi, rows, band);
    if far.shows() == Some(Sign::Negative) {
        return Start::Behind;
    }
    let near = behind(ray, lo, rows, band);
    if near.shows() == Some(Sign::Negative) {
        Start::Straddles
    } else {
        Start::Ahead(near)
    }
}

/// **How far advance `at` lies past `ray`'s start**, shown negative where
/// it is behind it: the one reading of "behind the start", for an edge's
/// passage and for a place that waits ([`super::Waiting`]). What is not
/// shown behind is read as ahead, and a crossing or a mark there is decided
/// ahead before it counts.
pub(super) fn behind<N: geom_core::decision::Names, T: Decide>(
    ray: &geom::Ray<T>,
    at: T,
    rows: RayRows<N>,
    band: Band,
) -> OneSided {
    one_sided(
        rows.advance(),
        Margin::of(ray.past_start(at)),
        band,
        "what is not shown behind the start is read as ahead of it",
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rows {
    use super::{Reach, shown};
    use geom_core::k_stats::Magnitude;
    use geom_core::{Band, Indeterminate, MarginDiag, Sign};

    const ZERO: f64 = 1e-9;

    fn escalation(margin: MarginDiag, terminal_sliver: bool) -> Indeterminate {
        Indeterminate {
            margin,
            band: Band::new(ZERO, 10.0 * ZERO).unwrap(),
            predicate: None,
            terminal_sliver,
        }
    }

    /// **Only an escalation the classifier placed in the band is a gap
    /// in band.** A point margin in the sliver is within the band, and
    /// so is an enclosure the classifier flagged a terminal sliver. The
    /// same enclosure without the flag is unplaced: the door reads the
    /// classifier's flag, never the bounds. An enclosure from on the
    /// edge to far past it (a box some of whose members meet the edge
    /// and others pass it), one from inside the zero band to past the
    /// escalation (a carrier's straddle) and a poisoned margin are
    /// unplaced. Red under `Reach::escalated` sorting every escalation
    /// within the band, where all four are within.
    #[test]
    fn an_escalation_reaching_past_the_band_is_unplaced() {
        let sort = |margin, flag| Reach::of(Err(escalation(margin, flag)));
        assert!(matches!(Reach::of(Ok(Magnitude::Zero)), Reach::Within(gap) if gap.is_zero()));
        assert!(matches!(Reach::of(Ok(Magnitude::Positive)), Reach::Past));
        let sliver = sort(MarginDiag::value(5.0 * ZERO), false);
        assert!(
            matches!(sliver, Reach::Within(gap) if !gap.is_zero()),
            "a point margin in the sliver"
        );
        let inside = MarginDiag::enclosure(2.0 * ZERO, 5.0 * ZERO);
        assert!(sort(inside, true).within(), "flagged a terminal sliver");
        for (what, margin) in [
            ("the same bounds, not flagged", inside),
            (
                "a box from on the edge to far past it",
                MarginDiag::enclosure(0.0, 0.4),
            ),
            (
                "a straddle's bracket",
                MarginDiag::enclosure(0.6 * ZERO, 20.0 * ZERO),
            ),
            ("a poisoned margin", MarginDiag::INVALID),
        ] {
            let reach = sort(margin, false);
            assert!(matches!(reach, Reach::Unplaced(_)), "{what}");
            assert!(!reach.within(), "{what}");
        }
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
    /// escalation past the band's edge is unplaced. Red under
    /// `Reach::escalated` sorting every escalation within the band (the
    /// last reads "not shown" where it refuses).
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
