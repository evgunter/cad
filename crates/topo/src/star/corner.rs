//! **Whether a direction lies inside a corner, as the cut reads it**: a
//! direction out of a vertex against a face's corner there, taken by the
//! cut's fate (`boolean::fate`) and its overlap's half-turns
//! ([`corner_holds`]). Tier 3's pinch corners, the split's cone corners
//! and the census's corners read the wedge's reading instead
//! ([`crate::validate::wedge_holds_named`]): first order only, each side
//! at its own reach, as the merge base did.

use geom_brep::EdgeReach;
use geom_brep::PlacedReach;
use geom_brep::sector_shape::CornerArm;
use geom_core::{Band, Decide, Real, Sign, UnitVec3, Vec3, k_stats};

use crate::rows::WedgeNames;

use super::Departure;

/// **A direction leaving a vertex, as a corner reads it**: an edge's
/// ([`Self::of_departure`]), a piece of an edge's or a secant's, its
/// reach `R` known; or, as a [`Aim`], one with no edge behind it (a
/// sector's divider), whose reach is `None`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Leaving<T: Real, R = EdgeReach<T>> {
    /// The unit direction: the edge's tangent, or its secant.
    dir: UnitVec3<T>,
    /// How far the edge reaches from the vertex.
    reach: R,
    /// The edge's curvature vector where `dir` is its tangent: a line's
    /// zero, a circle's or an ellipse's. `None` for a secant, for a
    /// spiric or a spline edge, whose curvature carries no bound
    /// ([`geom_brep::BendBounds`]), and for a direction with
    /// no edge behind it. What tells a direction apart from a bound it
    /// leaves along at first order ([`corner_holds`]).
    bend: Option<Vec3<T>>,
}

impl<T: Real, R: Copy> Leaving<T, R> {
    /// The unit direction.
    pub(crate) fn dir(&self) -> UnitVec3<T> {
        self.dir
    }

    /// How far the edge reaches from the vertex.
    pub(crate) fn reach(&self) -> R {
        self.reach
    }

    /// The edge's curvature vector where `dir` is its tangent.
    pub(crate) fn bend(&self) -> Option<Vec3<T>> {
        self.bend
    }
}

/// A direction read against a corner ([`corner_holds`]): an edge's
/// [`Leaving`], or one with no edge behind it, which has no reach.
pub(crate) type Aim<T> = Leaving<T, AimReach<T>>;

/// What a direction read against a corner reaches.
#[derive(Debug, Clone, Copy)]
pub(crate) enum AimReach<T: Real> {
    /// An edge's reach from the vertex.
    Edge(EdgeReach<T>),
    /// An edge's reach from another point, read for its ray placed at the
    /// corner's ([`Aim::placed_at`]).
    Shifted(PlacedReach<T>),
    /// A direction with neither: a divider of a sector that does not yet
    /// carry its corner's arm (the boolean's, until
    /// `work/lever/the-bound-side-reading-takes-the-departure-record.md`),
    /// read at the bound's reach alone.
    Bare,
}

impl<T: Real> Leaving<T> {
    /// How an edge leaves its vertex, as its departure record says.
    pub(crate) fn of_departure(d: &Departure<T>) -> Self {
        Self {
            dir: d.dir(),
            reach: d.reach(),
            bend: d.bend(),
        }
    }

    /// **The straight corner at a point inside an edge**: the half ahead,
    /// along `ahead`, and the half behind, back along it, each with the
    /// edge's curvature vector there, `bend`, and its own half's reach
    /// (`reaches`, toward the carrier's `t1` then its `t0`, as
    /// [`crate::cover::halves_reach`] reads them), `forward` where ahead
    /// runs toward `t1`.
    pub(crate) fn halves(
        ahead: UnitVec3<T>,
        bend: Option<Vec3<T>>,
        (to_t1, to_t0): (EdgeReach<T>, EdgeReach<T>),
        forward: bool,
    ) -> (Self, Self) {
        let (a, b) = if forward {
            (to_t1, to_t0)
        } else {
            (to_t0, to_t1)
        };
        (
            Self {
                dir: ahead,
                reach: a,
                bend,
            },
            Self {
                dir: ahead.reversed(),
                reach: b,
                bend,
            },
        )
    }

    /// **An edge's secant out of its vertex**: the unit chord `dir` to a
    /// point of the edge, read at the edge's reach from its departure
    /// record, with no bend (a secant carries none).
    pub(crate) fn secant(d: &Departure<T>, dir: UnitVec3<T>) -> Self {
        Self {
            dir,
            reach: d.reach(),
            bend: None,
        }
    }

    /// As a direction read against a corner, its reach its own.
    pub(crate) fn ray(self) -> Aim<T> {
        Leaving {
            dir: self.dir,
            reach: AimReach::Edge(self.reach),
            bend: self.bend,
        }
    }
}

#[cfg(test)]
impl<T: Real> Leaving<T> {
    /// A row's direction `dir`, squared to unit, reaching `reach`, with
    /// curvature vector `bend`.
    pub(crate) fn fixture(
        dir: Vec3<T>,
        reach: geom_brep::LeverBounds<T>,
        bend: Option<Vec3<T>>,
    ) -> Self {
        Self {
            dir: UnitVec3::along(dir),
            reach: EdgeReach::fixture(reach),
            bend,
        }
    }

    /// [`Self::fixture`], its reach read from `from` (a vertex of its
    /// own, as a corner at a band-coincident vertex has).
    pub(crate) fn fixture_from(
        dir: Vec3<T>,
        reach: geom_brep::LeverBounds<T>,
        from: geom_core::Point3<T>,
    ) -> Self {
        Self {
            dir: UnitVec3::along(dir),
            reach: EdgeReach::fixture_at(reach, from),
            bend: None,
        }
    }
}

#[cfg(test)]
impl<T: Real> Aim<T> {
    /// A row's direction `dir`, squared to unit, reaching `reach`, with
    /// curvature vector `bend`.
    pub(crate) fn aim_fixture(dir: Vec3<T>, reach: AimReach<T>, bend: Option<Vec3<T>>) -> Self {
        Leaving {
            dir: UnitVec3::along(dir),
            reach,
            bend,
        }
    }
}

impl<T: Real> Aim<T> {
    /// This direction placed at `at`, a corner's point: an edge's reach
    /// read for its ray placed there, the gap between its ray and the
    /// corner's carried into every sign ([`EdgeReach::placed_at`]).
    #[must_use]
    pub(crate) fn placed_at(self, at: geom_core::Point3<T>) -> Self {
        Leaving {
            reach: match self.reach {
                AimReach::Edge(r) => AimReach::Shifted(r.placed_at(at)),
                other => other,
            },
            ..self
        }
    }

    /// A direction with no edge behind it.
    pub(crate) fn bare(d: UnitVec3<T>) -> Self {
        Leaving {
            dir: d,
            reach: AimReach::Bare,
            bend: None,
        }
    }
}

/// **The arm a direction's side of a bound is read at**: the corner the
/// two make, the lesser of their reaches ([`CornerArm::of`]); the
/// bound's own reach where the direction has none.
fn pair_arm<T: Real>(bound: EdgeReach<T>, own: AimReach<T>) -> CornerArm<T> {
    match own {
        AimReach::Edge(own) => CornerArm::of(bound, own),
        AimReach::Shifted(own) => CornerArm::of(bound, own),
        AimReach::Bare => CornerArm::of_one(bound),
    }
}

/// Where [`corner_holds`] reads a direction against one corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Holds {
    /// Strictly inside it.
    In,
    /// Not strictly inside it: outside its turn, or along one of its
    /// bounds at first order and bending away from the corner one order
    /// down.
    Out,
    /// Along its first bound at first order, with no bend on one side
    /// to read it by one order down.
    Along,
    /// Along one of its bounds at first order, and their parting one
    /// order down read Zero: `(κ − κ_b)·û·l²/2`, the two curvature
    /// vectors at the vertex differenced along `û` and levered at the
    /// arm, within the band. A Zero of that second-order term alone, not
    /// a reading that the two coincide: two arcs of one circle, or two
    /// lines, never part, but an ellipse against its osculating circle
    /// parts at third order, by any amount over the arm, and is Tied
    /// too. `along_out` where that bound is the first, the face's own
    /// edge leaving with the direction.
    ///
    /// Its consumers act on it as two bounds that never part: the
    /// overlap's corners meet where a direction is Tied to the bound of
    /// its own rank (`boolean::overlap::corners_meet`), and the cut's
    /// `places` marks the chord Tied and places it along its first bound
    /// (`boolean::fate`). Neither reads the third order.
    Tied {
        /// Whether the bound is the corner's first.
        along_out: bool,
    },
}

/// **Where unit `d.dir` lies against the corner swept counterclockwise
/// about `n` from `out` to `back`**, every sign under `names`. Where the
/// two bounds leave along one ray, `wraps` says whether the face wraps
/// round it, the corner then the whole turn but the ray itself, or the
/// cusp between them.
///
/// Every sign is a verdict on the turn between two directions out of
/// the vertex, used over the part where both run, so each is levered at
/// the arm of the two ([`CornerArm`]): `d`'s side of each bound at the
/// lesser of that bound's reach and `d`'s own (the bound's alone where
/// `d` has none), and the bounds' turn against each other at the lesser
/// of theirs, each decided through the arm's both-bounds door: a verdict
/// only where the two bounds agree, their straddle refused.
///
/// **The corner's turn is asked only for what hangs on it.** Inside both bounds,
/// `d` is inside however the corner turns. Outside both, it is inside only where
/// the bounds leave along one ray, which either of the two readings that say so
/// can decide against. Two edges that carry on along one line in band turn by
/// next to nothing at the vertex between them, which has no bearing on a
/// direction square to both.
///
/// Where `d` leaves along a bound at first order, its side of that bound
/// is read one order down off the two bends
/// ([`geom_brep::parting`], with `û` the unit in-plane direction square
/// to the bound into the corner), at the same arm.
///
/// **Where the rule stops.** Along a bound with no bend to read on
/// either side (a spline or spiric edge, a divider, a secant), `d` is
/// [`Holds::Along`] at `out`, and at `back` leaves `s2` Zero: the corner
/// then holds it only as its turn holds a direction on that bound, a
/// convex corner not and a reflex one by `s1` alone. Along either bound
/// with bends that read equal, `d` is [`Holds::Tied`]. Both answer
/// before `wraps` is asked.
///
/// **A side left undecided refuses only where the answer rests on it**
/// ([`by_one_side`]): a short edge that runs almost straight on from one bound
/// is in the band of that bound's line, and the other bound still puts it out
/// of a corner under a half turn.
///
/// # Errors
///
/// The escalation of a sign, or the straddle of its two readings, as
/// `refuse` makes it; or `wraps`' own.
#[allow(clippy::too_many_arguments)]
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: each side is read detached, and an undecided one the answer does not rest on is superseded"
)]
pub(crate) fn corner_holds<N: geom_core::decision::Names, T: Decide, E>(
    names: &WedgeNames<N>,
    d: Aim<T>,
    (out, back): (Leaving<T>, Leaving<T>),
    wraps: impl FnOnce() -> Result<bool, E>,
    refuse: impl Fn(N::Escalation) -> E,
    n: Vec3<T>,
    band: Band,
) -> Result<Holds, E> {
    let read =
        |name: N, x: T, arm: CornerArm<T>| arm.decide_levered((name, names.straddle()), x, band);
    let sign = |name: N, x: T, arm: CornerArm<T>| read(name, x, arm).map_err(&refuse);
    // `d`'s side of bound `b` it leaves along, read one order down at
    // `arm`, `u` square to the bound into the corner.
    let past = |b: Leaving<T>, arm: CornerArm<T>, u: Vec3<T>| {
        let (Some(k), Some(kb)) = (d.bend, b.bend) else {
            return Ok(None);
        };
        arm.decide_parting((names.bend(), names.bend_straddle()), (k - kb, u), band)
            .map(Some)
            .map_err(&refuse)
    };
    let (dd, od, bd) = (d.dir.get(), out.dir.get(), back.dir.get());
    let at_out = pair_arm(out.reach, d.reach);
    let beside_out = || {
        let side = sign(names.after_leaving(), n.dot(od.cross(dd)), at_out)?;
        if side != Sign::Zero || sign(names.straight(), od.dot(dd), at_out)? != Sign::Positive {
            return Ok(Beside::Side(side));
        }
        Ok(match past(out, at_out, n.cross(od))? {
            None => Beside::On(Holds::Along),
            Some(Sign::Zero) => Beside::On(Holds::Tied { along_out: true }),
            Some(side) => Beside::Side(side),
        })
    };
    let at_back = pair_arm(back.reach, d.reach);
    let beside_back = || {
        let side = sign(names.before_arriving(), n.dot(dd.cross(bd)), at_back)?;
        if side != Sign::Zero || sign(names.straight(), bd.dot(dd), at_back)? != Sign::Positive {
            return Ok(Beside::Side(side));
        }
        Ok(match past(back, at_back, bd.cross(n))? {
            None => Beside::Side(side),
            Some(Sign::Zero) => Beside::On(Holds::Tied { along_out: false }),
            Some(side) => Beside::Side(side),
        })
    };
    let turn = || {
        let arm = CornerArm::of(out.reach, back.reach);
        sign(names.turn(), n.dot(od.cross(bd)), arm)
    };
    let (first, at_first) = k_stats::detached(beside_out);
    if let Ok(Beside::On(holds)) = first {
        k_stats::splice(at_first);
        return Ok(holds);
    }
    let (second, at_second) = k_stats::detached(beside_back);
    let (s1, s2) = match (first, second) {
        (Ok(Beside::Side(s1)), Ok(Beside::Side(s2))) => {
            k_stats::splice(at_first);
            k_stats::splice(at_second);
            (s1, s2)
        }
        (Ok(Beside::On(holds)), _) | (Ok(_), Ok(Beside::On(holds))) => {
            k_stats::splice(at_first);
            k_stats::splice(at_second);
            return Ok(holds);
        }
        // One side is undecided. The other may answer without it.
        (first, second) => {
            let (turned, at_turn) = k_stats::detached(turn);
            let alone = match (&first, &second, turned) {
                (Ok(Beside::Side(s)), Err(_), Ok(turn))
                | (Err(_), Ok(Beside::Side(s)), Ok(turn)) => by_one_side(turn, *s),
                _ => None,
            };
            let keep = |undecided: bool, log| match alone {
                Some(_) if undecided => k_stats::splice_superseded(log),
                _ => k_stats::splice(log),
            };
            keep(first.is_err(), at_first);
            keep(second.is_err(), at_second);
            k_stats::splice(at_turn);
            return match (alone, first, second) {
                (Some(holds), ..) => Ok(holds),
                (None, Err(why), _) | (None, _, Err(why)) => Err(why),
                (None, Ok(_), Ok(_)) => unreachable!("one of the two sides is undecided"),
            };
        }
    };
    let arm = CornerArm::of(out.reach, back.reach);
    let (turn, ahead) = (n.dot(od.cross(bd)), od.dot(bd));
    let holds = match (s1 == Sign::Positive, s2 == Sign::Positive) {
        (true, true) => true,
        // Outside both, it is inside only a corner round one ray.
        (false, false) => {
            let one_ray = [
                (names.turn(), turn, Sign::Zero),
                (names.straight(), ahead, Sign::Positive),
            ];
            // any-climb: pin — a_direction_asks_the_corners_turn_only_where_its_sides_differ
            geom_core::ladder::climb_every(
                names.turn(),
                one_ray,
                |(name, x, owed)| read(name, x, arm).map(|sign| sign == owed),
                |e| Ok(geom_core::ladder::Refusal::Margin(N::erase(*e))),
            )
            .map_err(&refuse)?
                && wraps()?
        }
        _ => match sign(names.turn(), turn, arm)? {
            Sign::Positive => false,
            Sign::Negative => true,
            Sign::Zero => sign(names.straight(), ahead, arm)? != Sign::Positive || wraps()?,
        },
    };
    Ok(if holds { Holds::In } else { Holds::Out })
}

/// How a direction stands to one bound of a corner ([`corner_holds`]).
enum Beside {
    /// To this side of it, Positive into the corner.
    Side(Sign),
    /// Along it, which answers.
    On(Holds),
}

/// **What one side alone says of a direction in a corner turning by `turn`**,
/// `side` its side of either bound, not along it: a corner under a half turn
/// holds what is inside both its bounds, and one over a half turn what is
/// inside either, so one bound can put it out of the first and into the
/// second. `None` where the other bound's side is needed.
fn by_one_side(turn: Sign, side: Sign) -> Option<Holds> {
    match (turn, side) {
        (Sign::Positive, Sign::Zero | Sign::Negative) => Some(Holds::Out),
        (Sign::Negative, Sign::Positive) => Some(Holds::In),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use geom_brep::{EdgeReach, LeverBounds};
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Escalation, Point3, UnitVec3, Vec3};

    use super::{Holds, Leaving, corner_holds};
    use crate::rows::FateRead;

    fn exact(l: f64) -> LeverBounds<f64> {
        LeverBounds::Exact(fixture_lever(l))
    }

    /// **A direction placed at another point is read with the gap
    /// between the two carried** (the review's probe of the departure
    /// unit). A corner at `O` (+x, +y, reaching 1); a line `d` leaving
    /// `A` at `sin t = 1.6e-9` below +x, reaching 1, placed at `O`. From
    /// `O` itself it stands `1.6e-9` outside at its reach, past the
    /// band's escalation: Out. From `A = O + 1e-9·ŷ` every point of it
    /// stands within `1e-9` of the +x bound (`1e-9 − 1.6e-9·x` over
    /// `[0, 1]`), so the reading at `O` is off by up to the gap, `1e-9`,
    /// and stands neither past the band by more than the gap nor within
    /// it by more: in band, refused.
    #[test]
    fn a_placed_direction_is_read_with_its_gap() {
        let band = Band::new(1e-9, 1.5e-9).unwrap();
        let s = 1.6e-9_f64;
        let t = s.asin();
        let out = Leaving::fixture(Vec3::new(1.0, 0.0, 0.0), exact(1.0), Some(Vec3::zero()));
        let back = Leaving::fixture(Vec3::new(0.0, 1.0, 0.0), exact(1.0), Some(Vec3::zero()));
        let read = |origin: Point3<f64>| {
            let d = Leaving {
                dir: UnitVec3::along(Vec3::new(t.cos(), -t.sin(), 0.0)),
                reach: EdgeReach::fixture_at(exact(1.0), origin),
                bend: Some(Vec3::zero()),
            };
            corner_holds(
                &crate::rows::FATE_CORNER,
                d.ray().placed_at(Point3::origin()),
                (out, back),
                || Ok::<bool, Escalation<FateRead>>(false),
                |e| e,
                Vec3::new(0.0, 0.0, 1.0),
                band,
            )
        };
        assert_eq!(read(Point3::origin()), Ok(Holds::Out));
        assert!(
            read(Point3::new(0.0, 1e-9, 0.0)).is_err(),
            "in band: the gap is in the decision"
        );
    }

    /// **A side in band refuses only where the answer rests on it**, for
    /// either bound, in a corner of 120° and in one of 240°. A direction that
    /// runs almost straight on from a bound is in the band's gap of that
    /// bound's line, and the other bound answers: out of the corner under a half
    /// turn, in the one over it. One almost along the bound itself is in band of
    /// both answers, and refuses.
    ///
    /// Red, the first four, where each side is decided before the other is read;
    /// the rest where an undecided side is read as either of its answers.
    #[test]
    fn a_side_in_band_refuses_only_where_the_answer_rests_on_it() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let gap = 3e-9_f64.to_degrees();
        let leaving = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            Leaving::fixture(Vec3::new(c, s, 0.0), exact(1.0), Some(Vec3::zero()))
        };
        for (turn, d, want) in [
            // Straight on from the leaving bound, then from the arriving one.
            (120.0, 180.0, Some(Holds::Out)),
            (240.0, 180.0, Some(Holds::In)),
            (120.0, 300.0, Some(Holds::Out)),
            (240.0, 60.0, Some(Holds::In)),
            // Along the leaving bound, then the arriving one.
            (120.0, 0.0, None),
            (240.0, 0.0, None),
            (120.0, 120.0, None),
            (240.0, 240.0, None),
        ] {
            for off in [gap, -gap] {
                let got = corner_holds(
                    &crate::rows::FATE_CORNER,
                    leaving(d + off).ray(),
                    (leaving(0.0), leaving(turn)),
                    || Ok::<bool, Escalation<FateRead>>(false),
                    |e| e,
                    Vec3::new(0.0, 0.0, 1.0),
                    band,
                );
                assert_eq!(got.as_ref().ok(), want.as_ref(), "{turn}, {d}: {got:?}");
            }
        }
    }

    /// **A direction asks the corner's turn only where its sides differ.** Two
    /// bounds along -x and +x that turn by `1.2ε` at their reach: straight down is
    /// inside both, and straight up outside both of a corner that is plainly no
    /// ray's. Two bounds that leave along +x, as far apart, hold straight up by the
    /// one and not by the other, so the turn tells, and it refuses.
    #[test]
    fn a_direction_asks_the_corners_turn_only_where_its_sides_differ() {
        let band = Band::new(1e-9, 1.5e-9).unwrap();
        let line = |x, y| Leaving::fixture(Vec3::new(x, y, 0.0), exact(1.0), Some(Vec3::zero()));
        let read = |out, up: f64| {
            corner_holds(
                &crate::rows::FATE_CORNER,
                line(0.0, up).ray(),
                (line(out, 1.2e-9), line(1.0, 0.0)),
                || Ok::<bool, Escalation<FateRead>>(false),
                |e| e,
                Vec3::new(0.0, 0.0, 1.0),
                band,
            )
        };
        assert_eq!(read(-1.0, -1.0), Ok(Holds::In));
        assert_eq!(read(-1.0, 1.0), Ok(Holds::Out));
        let refused = read(1.0, 1.0).unwrap_err();
        assert_eq!(refused.decision(), FateRead::WedgeTurn);
    }

    /// **The cut's corner reading decides a jet in two readings, a row at
    /// today's outcome, which is false** (the review's probe of the
    /// departure unit; `work/lever/the-bound-side-reading-takes-the-departure-record.md`
    /// carries it). A corner of two line bounds (+x, +y) reaching 1e-3; a
    /// circle arc `d` leaving `a·l = 0.9e-9` below +x, inside the band's
    /// zero, and bending toward +y, `κ·l²/2 = 1.6e-9`, past its
    /// escalation. The tilt reads Zero, then the parting alone Positive:
    /// In. The arc stands off the +x line by `−a·x + κx²/2`, within the
    /// band's zero over all of `[0, l]`: the truth is along the bound in
    /// band, not In. The sum `s·l + b·l²/2` is not decided as one reading.
    #[test]
    fn a_jet_is_decided_in_two_readings() {
        let band = Band::new(1e-9, 1.5e-9).unwrap();
        let l = 1e-3;
        let a = 0.9e-9 / l;
        let kappa = 2.0 * 1.6e-9 / (l * l);
        let out = Leaving::fixture(Vec3::new(1.0, 0.0, 0.0), exact(l), Some(Vec3::zero()));
        let back = Leaving::fixture(Vec3::new(0.0, 1.0, 0.0), exact(l), Some(Vec3::zero()));
        let d = Leaving::fixture(
            Vec3::new(a.cos(), -a.sin(), 0.0),
            exact(l),
            Some(Vec3::new(0.0, kappa, 0.0)),
        );
        let worst = (0..=1000)
            .map(|k| {
                let x = l * f64::from(k) / 1000.0;
                (-a * x + kappa * x * x / 2.0).abs()
            })
            .fold(0.0_f64, f64::max);
        assert!(worst < 1e-9, "every point within the zero: {worst:e}");
        let got = corner_holds(
            &crate::rows::FATE_CORNER,
            d.ray(),
            (out, back),
            || Ok::<bool, Escalation<FateRead>>(false),
            |e| e,
            Vec3::new(0.0, 0.0, 1.0),
            band,
        );
        assert_eq!(got, Ok(Holds::In), "today: In");
    }
}
