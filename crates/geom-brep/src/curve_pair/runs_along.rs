//! **The run of two spans of one line or conic, read by its length.** Once
//! the pose has read two carriers as one curve, what is left to ask is whether
//! the spans lie along each other for a length, and where. One reader asks it
//! ([`read`]): the joints first, then the length of what they leave. Two lines
//! overlap once, and the pose measures it ([`Overlap`]). Two arcs' copies are
//! laid here ([`copies`]).
//!
//! **A length is read where it is metered.** The two carriers are one only
//! within the band. On an ellipse of semi-axes `a > b`, two parameters of one
//! place can then stand `δ/b` apart at the slow vertex, which is `δ·a/b` of
//! length at the fast one. So a copy of the second arc over the first is
//! bounded by its ends' nearest points ([`end_along`]), each off by about `δ`,
//! and metered at the speeds between them. Over a box each end is on every
//! member's own copy.
//!
//! **Two spirics read as one** ([`super::one_spiric`]) name each place by one
//! parameter, turned over where the two run opposite ways. An end's place on
//! the other is that parameter, and no foot is asked. They are cut and metered
//! as two arcs are.
//!
//! **The copies.** The second arc can overlap the first on up to two of its
//! copies a turn apart, each with its own length. A run is one copy past the
//! band's escalation at every member of a box; its middle is then inside both
//! arcs at every member. A box and its member may name different copies. There
//! is none where every copy is short of the escalation at every member: by
//! C5's stretch rule (`crates/geom-brep/README.md`) an overlap's two ends are
//! then one meeting, and the ends are read already. Neither refuses, as
//! `EdgePairPose::RunsAlong`.
//!
//! **At a joint** (an end of one met at an end of the other, the two running
//! on from it opposite ways) the copy there is that meeting, which is all that
//! two lines share. Of two arcs the one left is
//! the next, between the two far ends. The angle at the joint is not read:
//! over a wide box its remainder would leave the joint open. Two joints are
//! the turn's two, and leave none.

use geom::{Curve3, CurveKind, StoresFoot, carrier_speed};
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    Answer, Answered, AttemptEnd, Says, Value, ask, decide_reported, step, straddle,
};
use geom_core::period::Period;
use geom_core::solved::Reach;
use geom_core::{
    Allowance, Band, Decide, Decided, Indeterminate, Margin, MarginDiag, Point3, Real, Sign,
};

use super::pose::{Candidate, EdgePairPose, Overlap, Root, Sense, conic_of, speeds_within};
use super::{BandEdge, Hit, MeetFault, Meeting, Members, Span, SpanEnd};

/// Whether `found`, the meetings of two spans' ends, holds the joint at the
/// first span's `end` (module docs).
fn joint<T: Real>(found: &[Meeting<T>], sense: Sense, end: SpanEnd) -> bool {
    found.iter().any(|m| match (m.on_a, m.on_b) {
        (Hit::End(x), Hit::End(y)) => x == end && (x == y) == (sense == Sense::Opposite),
        (Hit::On { .. }, _) | (_, Hit::On { .. }) => false,
    })
}

/// Whether two spans share a run (`EdgePairPose::RunsAlong`), as it is
/// recorded.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shares {
    /// A run, which carries its length.
    Run,
    /// Their ends alone.
    Ends,
}

impl Answer for Shares {
    fn says(self) -> Says {
        match self {
            Self::Run => Sign::Positive,
            Self::Ends => Sign::Zero,
        }
        .says()
    }

    fn carries(self) -> bool {
        matches!(self, Self::Run)
    }
}

/// Which copy the run is, and its length: which one is named is no part of
/// the answer (module docs).
struct Named(usize, MarginDiag);

impl Value for Named {}

/// **A copy of the second arc over the first**: where the stretch that they
/// have in common starts and stops on one carrier, the stop before the start
/// where there is none, and how far along the two could be off.
#[derive(Clone, Copy)]
struct Common<T> {
    lo: T,
    hi: T,
    off: Off<T>,
}

/// **How far along, in metres, a place could be off**: a charge formed at `T`,
/// which can be proven zero, and a foot's own reach, `None` where the place has
/// no other candidate.
#[derive(Clone, Copy, Debug)]
struct Off<T> {
    charge: T,
    reach: Option<Reach>,
}

impl<T: StoresFoot> Off<T> {
    fn none() -> Self {
        Self::by(None)
    }

    fn by(reach: Option<Reach>) -> Self {
        let charge = T::zero();
        Self { charge, reach }
    }

    fn and(self, other: Self) -> Self {
        Self {
            charge: self.charge + other.charge,
            reach: Reach::both(self.reach, other.reach),
        }
    }

    /// Where a member's own place lies.
    fn members(self) -> Members {
        Members::Within(Reach::of(self.charge)).and(Members::of_search(self.reach))
    }
}

/// A stretch's length from below and from above, each true of every member,
/// and how far off its ends' feet could put either.
#[derive(Clone, Copy, Debug)]
pub(super) struct Length<T> {
    pub(super) below: T,
    pub(super) above: T,
    pub(super) reach: Option<Reach>,
}

impl<T: StoresFoot> Common<T> {
    /// The whole of an arc, on its own carrier.
    fn whole((lo, hi): (T, T)) -> Self {
        let off = Off::none();
        Self { lo, hi, off }
    }

    fn middle(&self) -> T {
        geom::mid_param(self.lo, self.hi)
    }

    /// Its length from below and from above on the carrier `on`, at the speeds
    /// between its ends, negative where it has none.
    fn length(&self, way: Way, on: &Curve3<T>) -> Result<Length<T>, MeetFault> {
        let over = self.hi - self.lo;
        let (slow, fast) = way.speeds(on, self)?;
        let (x, y) = (over * slow, over * fast);
        let Off { charge, reach } = self.off;
        Ok(Length {
            below: x.min(y) - charge,
            above: x.max(y) + charge,
            reach,
        })
    }
}

/// **Which copy is a run, and its length** (module docs), from each one's
/// length from below and from above; `None` where none is.
///
/// # Errors
///
/// No copy past the band's escalation at every member of a box, and one not
/// short of it at every member. A smaller box may decide it, and none does
/// where what spans the escalation is no width of the box's: a length that is
/// one number at every member, within its own rounding of it, or an ellipse's
/// arc within what the speeds between its ends leave open.
fn run_of<T: Decide>(
    lengths: &[Length<T>],
    band: Band,
) -> Result<Option<(usize, MarginDiag)>, Indeterminate> {
    let row = EdgePairPose::Overlap;
    // A signed length, at the nearest candidate for its ends and the farthest.
    let read = |margin: Margin<T>, reach: Option<Margin<T, Allowance>>| {
        match reach {
            None => decide_reported(row, margin, band),
            Some(moved) => decide_reported(row, moved, band),
        }
        .map_err(Escalation::erased)
    };
    let below = |length: &Length<T>| {
        let over = Margin::of(length.below);
        read(over, length.reach.map(|reach| over.less_reach(reach)))
    };
    let above = |length: &Length<T>| {
        let over = Margin::of(length.above);
        read(over, length.reach.map(|reach| over.plus_reach(reach)))
    };
    let past = |read: Result<Decided, Indeterminate>| BandEdge::Far.parts(read.map(|r| r.sign));
    let readings = || {
        for (which, length) in lengths.iter().enumerate() {
            if let Ok(length) = below(length)
                && length.sign == Sign::Positive
            {
                return Ok(Answered::with(Shares::Run, Named(which, length.margin)));
            }
        }
        for length in lengths {
            let above = above(length);
            if past(above) == Ok(false) {
                continue;
            }
            // Never said to be final: the length from above reaches past the
            // escalation, or it would be short, and whether either bound moves
            // on a smaller box is not read.
            return Err(match (below(length), above) {
                (Err(open), _) | (_, Err(open)) => open,
                (Ok(below), Ok(above)) => straddle(row, below, above, band).erased(),
            }
            .a_split_may_decide());
        }
        Ok(Answered::bare(Shares::Ends))
    };
    let why = "one copy past the escalation is a run at every member, and all short of it none";
    ask(
        EdgePairPose::RunsAlong,
        || step(why, readings, Result::is_ok),
        |&open| AttemptEnd::Undecided(open),
    )
    .map(|shares| shares.value.map(|Named(which, length)| (which, length)))
}

/// **Where the point of `of` at `t` lies along `on`**, and how far along it
/// could be off: its nearest point, a circle's angle and an ellipse's the one
/// foot admits.
///
/// A box of the point that reaches the circle's axis holds every angle, and
/// reads as the whole turn about `near`. A point on the axis has none to give,
/// and none comes here: it is within the zero of the circle, so the circle is
/// no larger than that, and the pose refuses the pair (`EdgePairPose::Sense`,
/// levered by the two circles' reach, reads zero).
///
/// Where no foot is admitted, over a box, it is the point's azimuth. The point
/// is within the two carriers' gap `d` of `on`, so in `on`'s unit coordinates
/// within `d/b` of the point meant, and the two angles are within `π·d/b`,
/// metered at the greatest speed. A gap proven zero charges nothing.
///
/// A length is read off the place, so it is on every member's copy: the one
/// beside `near` ([`geom_core::period::Period::beside`]), or over a box that
/// does not say which that is, half a turn to either side.
fn end_along<T: StoresFoot>(
    (on, of): (&Span<'_, T>, &Span<'_, T>),
    (t, near): (T, T),
    band: Band,
) -> Result<(T, Off<T>), MeetFault> {
    let q = of.carrier().eval(t);
    let k = conic_of(on.carrier())?;
    let azimuth = angle_beside(on.carrier(), q, near);
    if on.carrier().foot_is_nearest() {
        return Ok((azimuth, Off::none()));
    }
    // A pose holds only a band: the session box stands for the run's `R`.
    let reach = geom_core::tolerance::SESSION_BOX_EXTENT;
    Ok(
        match on.carrier().seek_foot(q, azimuth, None, band, reach) {
            Ok(foot) => foot.read_by(|t, along| (beside(on.carrier(), t, near), Off::by(along))),
            Err(_) => {
                let gap = k.pairing_gap(conic_of(of.carrier())?);
                let charge = T::pi() * gap / k.speed_lo() * k.speed_hi();
                (
                    azimuth,
                    Off {
                        charge,
                        reach: None,
                    },
                )
            }
        },
    )
}

/// **How a place of one carrier is named on the other, and metered** (module
/// docs), by the two carriers' kind.
#[derive(Clone, Copy)]
enum Way {
    /// Two conics': by the point's nearest place.
    Feet,
    /// Two spirics', read as one that run so: by the parameter itself.
    Named(Sense),
}

impl Way {
    /// The way of two carriers of `on`'s kind that run as `sense` says.
    fn of<T: Decide>(on: &Curve3<T>, sense: Sense) -> Self {
        if on.kind() == CurveKind::Spiric {
            Self::Named(sense)
        } else {
            Self::Feet
        }
    }

    /// Where `of`'s place `t` lies along `on`, on the copy beside `near`, and
    /// how far along it could be off ([`end_along`]).
    fn place<T: StoresFoot>(
        self,
        (on, of): (&Span<'_, T>, &Span<'_, T>),
        (t, near): (T, T),
        band: Band,
    ) -> Result<(T, Off<T>), MeetFault> {
        let t = match self {
            Self::Feet => return end_along((on, of), (t, near), band),
            Self::Named(Sense::Same) => t,
            Self::Named(Sense::Opposite) => T::zero() - t,
        };
        Ok((beside(on.carrier(), t, near), Off::none()))
    }

    /// [`Self::place`] of a place that names a copy and enters no length: a
    /// conic's azimuth, with no foot asked.
    fn mark<T: StoresFoot>(
        self,
        (on, of): (&Span<'_, T>, &Span<'_, T>),
        (t, near): (T, T),
        band: Band,
    ) -> Result<T, MeetFault> {
        match self {
            Self::Feet => {
                let q = of.carrier().eval(t);
                Ok(conic_of(on.carrier())?.azimuth(q).near(near))
            }
            Self::Named(_) => self.place((on, of), (t, near), band).map(|(at, _)| at),
        }
    }

    /// The least and the greatest speed of `on` over `common`.
    fn speeds<T: StoresFoot>(
        self,
        on: &Curve3<T>,
        common: &Common<T>,
    ) -> Result<(T, T), MeetFault> {
        let (lo, hi) = (common.lo, common.hi);
        Ok(match self {
            Self::Feet => {
                let half = geom::mid_param(T::zero(), hi - lo).abs();
                speeds_within(conic_of(on)?, common.middle(), half)
            }
            Self::Named(_) => (
                carrier_speed::speed_inf_between(on, lo, hi).get(),
                carrier_speed::speed_sup_between(on, lo, hi).get(),
            ),
        })
    }
}

/// `q`'s angle on a conic, on the copy beside `near`.
fn angle_beside<T: StoresFoot>(on: &Curve3<T>, q: Point3<T>, near: T) -> T {
    on.param_beside(q, near)
        .unwrap_or_else(|| unreachable!("a conic's parameter is an angle"))
}

/// The parameter `t` on the copy beside `near`.
fn beside<T: StoresFoot>(on: &Curve3<T>, t: T, near: T) -> T {
    on.period().map_or(t, |turn| turn.beside(t, near))
}

/// **Where two spans of one curve run along each other** (module docs),
/// `overlap` what the pose measured of two lines ([`Overlap`]) and `found` the
/// meetings of their ends: a point inside both and the run's length, or `None`
/// where they share no more than those meetings. Over a box the point's
/// parameter can be boxed wider than the run it is inside.
///
/// # Errors
///
/// [`run_of`]'s.
pub(super) fn read<T: StoresFoot>(
    spans: (&Span<'_, T>, &Span<'_, T>),
    sense: Sense,
    overlap: Option<Overlap<T>>,
    found: &[Meeting<T>],
    band: Band,
) -> Result<Option<(Candidate<T>, MarginDiag)>, MeetFault> {
    let joints = [SpanEnd::Start, SpanEnd::Stop].map(|end| joint(found, sense, end));
    let Some(Overlap { middle, length }) = overlap else {
        return read_arcs(spans, sense, joints, band);
    };
    // Two lines overlap once, and at a joint that is the joint.
    let past_joints = match joints {
        [false, false] => &[length][..],
        [true, _] | [_, true] => &[],
    };
    Ok(run_of(past_joints, band)?.map(|(_, margin)| (middle, margin)))
}

/// [`read`] of two arcs of one conic or spiric, `joints` whether the two meet at a joint
/// at the first's start and at its stop.
fn read_arcs<T: StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    sense: Sense,
    joints: [bool; 2],
    band: Band,
) -> Result<Option<(Candidate<T>, MarginDiag)>, MeetFault> {
    // Where one is the whole turn the run is all of the other, on its own
    // carrier.
    let way = Way::of(a.carrier(), sense);
    let (on_b, copies) = match (a.ended(), b.ended()) {
        (true, true) => (false, copies((a, b), sense, joints, band)?),
        (false, true) => (true, vec![Common::whole(b.params())]),
        (_, false) => (false, vec![Common::whole(a.params())]),
    };
    let (on, other) = if on_b { (b, a) } else { (a, b) };
    let lengths = copies.iter().map(|copy| copy.length(way, on.carrier()));
    let lengths = lengths.collect::<Result<Vec<_>, _>>()?;
    let Some((which, length)) = run_of(&lengths, band)? else {
        return Ok(None);
    };
    let t = copies[which].middle();
    let point = on.carrier().eval(t);
    // The run is inside the other too, so within half a turn of its middle.
    let (s0, s1) = other.params();
    let (s, off) = way.place((other, on), (t, geom::mid_param(s0, s1)), band)?;
    // A foot moves by no more than twice what its point does, where the curve
    // bends no tighter than twice its gap from the other.
    let mine = copies[which].off.members();
    let others = off.members().and(mine).and(mine);
    let (ta, tb) = if on_b { (s, t) } else { (t, s) };
    let members = if on_b { [others, mine] } else { [mine, others] };
    let at = Candidate {
        point,
        ta,
        tb,
        bound: None,
        root: Root::Own,
        members,
    };
    Ok(Some((at, length)))
}

/// The copies of the second arc that can overlap the first (module docs), past
/// the `joints` at the first's start and stop.
fn copies<T: StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    sense: Sense,
    joints: [bool; 2],
    band: Band,
) -> Result<Vec<Common<T>>, MeetFault> {
    let ((a0, a1), (b0, b1)) = (a.params(), b.params());
    // The second's end that comes first along the first, and the other.
    let (first, last) = match sense {
        Sense::Same => (b0, b1),
        Sense::Opposite => (b1, b0),
    };
    let way = Way::of(a.carrier(), sense);
    let along = |t: T, near: T| way.place((a, b), (t, near), band);
    let width = b1 - b0;
    Ok(match joints {
        [true, true] => vec![],
        [false, true] => {
            let (hi, off) = along(last, a1 + width - T::tau())?;
            vec![Common { lo: a0, hi, off }]
        }
        [true, false] => {
            let (lo, off) = along(first, a0 - width + T::tau())?;
            vec![Common { lo, hi: a1, off }]
        }
        [false, false] => {
            // The middles name a copy to begin from, and enter no length.
            // Within one turn of the first's middle, it and the copies a
            // turn to either side are all that can overlap: the next is a
            // turn or more away, and the two spans reach half a turn each.
            // Over a box that is asked, on a period of two turns. `near`
            // names it half a turn from the first's middle at most, and this
            // mark is a whole one away, so naming it again moves no point.
            let middle = geom::mid_param(b0, b1);
            let from = geom::mid_param(a0, a1);
            let at = way.mark((a, b), (middle, from), band)?;
            let at = Period::new(T::tau() + T::tau()).beside(at, from);
            let half = geom::mid_param(T::zero(), width);
            let (lo, off_lo) = along(first, at - half)?;
            let (hi, off_hi) = along(last, at + half)?;
            let turns = [T::zero(), T::zero() - T::tau(), T::tau()];
            turns
                .map(|turn| Common {
                    lo: a0.max(lo + turn),
                    hi: a1.min(hi + turn),
                    off: off_lo.and(off_hi),
                })
                .to_vec()
        }
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rows {
    use super::{Common, Length, Off, Span, end_along, run_of};
    use geom_core::solved::Reach;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Margin, Point3, Size, Vec3};

    /// Where the point at `t` of an ellipse moved `off` along its minor axis
    /// lies on the one not moved.
    fn place<T: geom::StoresFoot>(
        t: T,
        (long, short): (f64, f64),
        off: f64,
        band: Band,
    ) -> (T, Off<T>) {
        let k = T::from_f64;
        let on = |y: f64| {
            let (up, along) = (
                Vec3::new(k(0.0), k(0.0), k(1.0)),
                Vec3::new(k(1.0), k(0.0), k(0.0)),
            );
            let frame = geom::Frame::new(Point3::new(k(0.0), k(y), k(0.0)), up, along);
            let [a, b] = [long, short].map(|x| Size::fixture(k(x)));
            geom::Curve3::Ellipse(geom::Ellipse::new(frame, a, b))
        };
        let (one, other) = (on(0.0), on(off));
        let whole = (k(0.0), k(3.0));
        let spans = (&Span::new(&one, whole), &Span::new(&other, whole));
        end_along(spans, (t, t), band).unwrap()
    }

    /// **Where no foot is admitted, a point's place is charged for the gap of
    /// the two carriers**: on an ellipse `15` by `0.5` and the same one moved
    /// `1e-3` along its minor axis, a point over a box has no foot, and its
    /// azimuth lies clear of every member's nearest point. The charge reaches
    /// them, and is nothing where the two are one curve. Red without it.
    #[test]
    fn an_azimuth_is_charged_for_the_two_carriers_gap() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (lo, hi) = (1.0 - 1e-6, 1.0 + 1e-6);
        for off in [1e-3, -1e-3] {
            let (t, Off { charge, .. }) =
                place(Interval::from_bounds(lo, hi), (15.0, 0.5), off, band);
            for member in [lo, 1.0, hi] {
                let apart = [t.lo(), t.hi()]
                    .map(|t| (place(member, (15.0, 0.5), off, band).0 - t).abs())
                    .into_iter()
                    .fold(f64::INFINITY, f64::min);
                assert!(apart > 1e-4, "the azimuth is no foot: {apart}");
                assert!(apart * 15.0 < charge.lo(), "{apart} against {charge:?}");
            }
        }
        let (_, Off { charge, .. }) = place(Interval::from_bounds(lo, hi), (15.0, 0.5), 0.0, band);
        assert!(charge.hi() < 1e-12, "{charge:?}");
    }

    /// **A foot found over a box is one place, and its reach holds every
    /// member's**: on an ellipse `1.5` by `0.5` and the same one moved `0.6 ε`,
    /// a point boxed by `ε` along it has members' nearest points `0.8 ε` from
    /// the place handed on. Red where the reach is dropped.
    #[test]
    fn a_foots_reach_holds_every_members_nearest_point() {
        for eps in [1e-9, 1e-6, 1.37e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let (lo, hi) = (1.0 - eps / 1.5, 1.0 + eps / 1.5);
            let read = |t| place(t, (1.5, 0.5), 0.6 * eps, band);
            let boxed = Interval::from_bounds(lo, hi);
            let (t, off) = place(boxed, (1.5, 0.5), 0.6 * eps, band);
            let speed = (1.5 * 1.0_f64.sin()).hypot(0.5 * 1.0_f64.cos());
            for member in [lo, hi] {
                let foot = read(member).0;
                let apart = speed * (foot - t.hi()).max(t.lo() - foot);
                assert!(apart > 0.8 * eps, "{apart:e} at {eps:e}");
                let left = Margin::<f64>::of(apart).less_reach(off.reach.unwrap());
                assert!(left.at_f64() < 0.0, "{apart:e} against {off:?}");
            }
        }
    }

    /// **A box that reaches a circle's axis is placed on no one angle**: it
    /// reads as the whole turn about the place asked near, uncharged.
    #[test]
    fn a_box_that_reaches_the_axis_is_the_whole_turn() {
        let [zero, three, near] = [0.0, 3.0, 1.5].map(|x| Interval::from_bounds(x, x));
        let c = still(false);
        let whole = Span::new(&c, (zero, three));
        let t = Interval::from_bounds(0.0, 6.0);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (place, off) = end_along((&whole, &whole), (t, near), band).unwrap();
        let pi = core::f64::consts::PI;
        assert!(
            place.lo() <= 1.5 - pi && 1.5 + pi <= place.hi(),
            "{place:?}"
        );
        assert!(place.hi() - place.lo() < 2.0 * pi + 1e-9, "{place:?}");
        assert!(off.charge.hi() == 0.0 && off.reach.is_none(), "{off:?}");
    }

    /// **A length in the band from below and past it from above is refused, and
    /// not finally**: a smaller box can raise the one out of the band, or lower
    /// the other into it. One in the band from both sides is short of the
    /// escalation at every member, which is no run and no refusal. Red where
    /// the bound from below is handed on as it was refused, which alone is
    /// final.
    #[test]
    fn a_length_past_the_band_from_above_alone_is_not_refused_finally() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let eps = |lo: f64, hi: f64| Interval::from_bounds(lo * 1e-9, hi * 1e-9);
        let read = |below, above| {
            let length = Length {
                below,
                above,
                reach: None,
            };
            run_of(&[length], band).map(|run| run.is_some())
        };
        let refusal = read(eps(8.0, 9.0), eps(11.0, 14.0)).unwrap_err();
        assert!(!refusal.terminal_sliver && refusal.in_band(), "{refusal:?}");
        assert_eq!(read(eps(3.0, 4.0), eps(8.0, 9.0)), Ok(false));
        assert_eq!(read(eps(11.0, 12.0), eps(13.0, 14.0)), Ok(true));
    }

    /// The unit circle, or the ellipse `1.5` by `0.5`, over intervals.
    fn still(thin: bool) -> geom::Curve3<Interval> {
        let [zero, half, one, long] = [0.0, 0.5, 1.0, 1.5].map(|x| Interval::from_bounds(x, x));
        let (up, along) = (Vec3::new(zero, zero, one), Vec3::new(one, zero, zero));
        let at = Point3::new(zero, zero, zero);
        if thin {
            let frame = geom::Frame::new(at, up, along);
            let [a, b] = [long, half].map(Size::fixture);
            geom::Curve3::Ellipse(geom::Ellipse::new(frame, a, b))
        } else {
            geom::Curve3::circle(at, up, Size::fixture(one), along)
        }
    }

    /// **The three copies hold every one that a member has, however far the
    /// first is moved**: an arc `6.2` long moved by `± 3.3`, and one that
    /// stands. At the far member the copy they share a stretch on is two turns
    /// from the one named nearest the first's own place in the box. Red where
    /// that name stands as `near` gives it.
    #[test]
    fn the_copies_hold_every_one_a_member_has() {
        let c = still(false);
        let (zero, moved) = (
            Interval::from_bounds(0.0, 0.0),
            Interval::from_bounds(-3.3, 3.3),
        );
        let about = |mid: Interval, half: f64| {
            let half = Interval::from_bounds(half, half);
            (mid - half, mid + half)
        };
        let (at, tau) = (-3.1, core::f64::consts::TAU);
        let a = Span::new(&c, about(zero + moved, 3.1));
        let b = Span::new(&c, about(Interval::from_bounds(at, at), 3.1));
        let band = Band::new(1e-9, 1e-8).unwrap();
        let copies = super::copies((&a, &b), super::Sense::Same, [false; 2], band).unwrap();
        for member in [-3.3, 0.0, 3.3] {
            for turns in [-2.0, -1.0, 0.0, 1.0, 2.0] {
                let mid = at + turns * tau;
                let lo = (member - 3.1_f64).max(mid - 3.1);
                let hi = (member + 3.1_f64).min(mid + 3.1);
                if hi < lo {
                    continue;
                }
                let holds = |x: Interval, t: f64| x.lo() <= t + 1e-9 && t - 1e-9 <= x.hi();
                let held = copies.iter().any(|c| holds(c.lo, lo) && holds(c.hi, hi));
                assert!(held, "at {member}, {turns} turns on: {lo}..{hi}");
            }
        }
    }

    /// **A foot is on every member's copy**: an ellipse's foot is one place,
    /// and where the place it is asked near is boxed by a whole turn, one
    /// member's copy is a turn from another's. Red where the foot is named by
    /// [`geom_core::period::Period::near`].
    #[test]
    fn a_foot_asked_near_a_box_of_a_turn_is_on_every_members_copy() {
        let c = still(true);
        let point = |t: f64| Interval::from_bounds(t, t);
        let whole = Span::new(&c, (point(0.0), point(3.0)));
        let tau = core::f64::consts::TAU;
        let near = Interval::from_bounds(1.0, 1.0 + tau);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let read = |near| end_along((&whole, &whole), (point(1.0), near), band).unwrap();
        let (foot, _) = read(point(1.0));
        assert!(foot.hi() - foot.lo() < 1e-9, "a foot is found: {foot:?}");
        let (place, _) = read(near);
        assert!(place.lo() <= 1.0 && 1.0 + tau <= place.hi(), "{place:?}");
    }

    /// **How far an end could be off is taken from the length below and added
    /// to it above**: on a unit circle a length two bands past the escalation
    /// or short of it answers, and neither does with its ends three bands off.
    /// Red where it is charged on one side alone, or on neither.
    #[test]
    fn a_length_whose_ends_could_be_off_answers_past_that_alone() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (up, along) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let at = Point3::new(0.0, 0.0, 0.0);
        let unit = geom::Curve3::circle(at, up, Size::fixture(1.0), along);
        let read = |hi: f64, off: Off<f64>| {
            let copy = Common { lo: 0.0, hi, off };
            run_of(&[copy.length(super::Way::Feet, &unit).unwrap()], band).map(|run| run.is_some())
        };
        for (length, run) in [(12e-9, true), (8e-9, false)] {
            assert_eq!(read(length, Off::none()), Ok(run));
            let (charge, reach) = (3e-9, Some(Reach::metres(3e-9)));
            assert!(
                read(
                    length,
                    Off {
                        charge,
                        reach: None
                    }
                )
                .is_err()
            );
            assert!(read(length, Off::by(reach)).is_err());
        }
    }
}
