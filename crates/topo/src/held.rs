//! **A point its caller holds on a face's carrier**, and what holds it
//! there.
//!
//! A placement reads a point against a face's region; whether the point
//! is on the face's carrier at all is a separate question, decided where
//! the caller does not already know it (`contain`'s
//! `face_placement`, and the unheld placement beside it, where an
//! `OffCarrier` is a reading). A [`Held`] point is one the caller
//! knows: its construction put it there, the caller decided it, or a
//! reading leaves it not definitely off. Each constructor names that
//! premise, and the placement checks it where debug assertions are on
//! (this workspace's release profile included).
//!
//! **What is settled is not measured again**: a point its construction or a
//! decision put on the carrier is placed on a curved face by the face's
//! region alone ([`Held::settled`], [`Held::is_settled`]). Its offset is
//! asked only whether the premise is broken, the point definitely off
//! ([`Held::is_off`]): that finds a defect and decides nothing. A point whose
//! own offset is all that speaks for it, and did not decide, is not settled
//! ([`Held::in_band`]): a curved face reads its carrier, and refuses in
//! band. A plane reads no offset of either
//! (`work/onecopy/a-point-held-on-a-carrier-is-placed-without-reading-its-offset.md`).
//!
//! A premise with a margin has a second reader, in every build: the
//! record of the point on the face stores that margin ([`Held::cited`]).

use geom::Surface;
use geom_core::{Band, Decide, Escalation, Margin, MarginDiag, MarginKind, Point3, Sign};

geom_core::decisions! {
    /// Whether a face held in place is still on its carrier.
    pub enum HeldRead {
        /// A point of the face is on the carrier.
        OnCarrier,
    }
}

/// **A point held on a face's carrier**, with the premise that holds it
/// ([`Held::constructed`], [`Held::decided`], [`Held::settled`],
/// [`Held::in_band`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Held<T: geom_core::Real> {
    at: Point3<T>,
    premise: Premise,
}

/// What holds a [`Held`] point on its face's carrier.
#[derive(Clone, Copy, Debug)]
enum Premise {
    /// The caller's construction, named.
    Constructed(&'static str),
    /// The caller decided the point's margin from the carrier `Zero`.
    Decided(MarginDiag),
    /// The caller decided another quantity, or reads a record that did: its
    /// margin, where a record of the point cites one.
    Settled(Option<MarginDiag>),
    /// The point's own offset, read, did not decide.
    InBand,
}

impl<T: Decide> Held<T> {
    /// A point the caller's construction put on the face's carrier:
    /// `by` names that construction ("a station of the face's own chart",
    /// "the foot of the ball on the face's carrier"). Not for a point found
    /// near the face, which is not held, nor for a point of another cell
    /// that touches it, or of a curve read lying on it, or a stored vertex
    /// of the face, each on the carrier only as closely as a reading put it
    /// ([`Held::settled`]).
    pub(crate) fn constructed(at: Point3<T>, by: &'static str) -> Self {
        Self {
            at,
            premise: Premise::Constructed(by),
        }
    }

    /// A point whose implicit residual against the face's own carrier, the
    /// one [`Held::check`] reads, the caller decided `Zero` at `margin`,
    /// which the point's record stores ([`Held::cited`]) and the check's
    /// message names. Not for a margin decided on another quantity, a
    /// levered offset or another face's plane ([`Held::settled_by`]).
    pub(crate) fn decided(at: Point3<T>, margin: MarginDiag) -> Self {
        Self {
            at,
            premise: Premise::Decided(margin),
        }
    }

    /// A point put on the face's carrier by another quantity than the
    /// implicit residual [`Held::check`] reads, decided `Zero` by the caller
    /// or by a record it reads: the gap to another cell, one carrier against
    /// another, a glue, a curve's pose on the carrier, a root's slack along
    /// its curve.
    ///
    /// At the zero edge the two part on their last bits or by the residual's
    /// curvature (`g² / 2r` at a gap `g` off a wall of radius `r`), so the
    /// residual need not read `Zero`; it stands a few `ε` off at most, short
    /// of the escalate edge `k·ε` where `k` is well above those few, as at
    /// the ratified `K = 10`. So a placement does not ask it
    /// ([`Held::is_settled`]).
    ///
    /// Not for a point whose other quantity was only read in band: at the
    /// escalate edge the same excess carries the residual definitely off.
    /// Such a point is placed unheld, its `OffCarrier` a reading.
    ///
    /// The point's record on the face stores no margin: for a point whose
    /// decision left one, [`Held::settled_by`] keeps it.
    pub(crate) fn settled(at: Point3<T>) -> Self {
        Self {
            at,
            premise: Premise::Settled(None),
        }
    }

    /// [`Held::settled`], by a quantity decided `Zero` at `margin`, which
    /// the point's record on the face stores ([`Held::cited`]).
    pub(crate) fn settled_by(at: Point3<T>, margin: MarginDiag) -> Self {
        Self {
            at,
            premise: Premise::Settled(Some(margin)),
        }
    }

    /// A point held only because its own implicit residual, the one
    /// [`Held::check`] reads, is not definitely off: the caller read it in
    /// band, or built the point to within the band and no closer. That
    /// settles nothing, so a curved face reads its carrier
    /// ([`Held::is_settled`]), and its record stores no margin.
    pub(crate) fn in_band(at: Point3<T>) -> Self {
        Self {
            at,
            premise: Premise::InBand,
        }
    }

    /// Whether a construction or a decision put the point on the carrier,
    /// so that a placement does not measure it again.
    pub(crate) const fn is_settled(&self) -> bool {
        match self.premise {
            Premise::Constructed(_) | Premise::Decided(_) | Premise::Settled(_) => true,
            Premise::InBand => false,
        }
    }

    /// The margin a record of the point on the face stores: the one the
    /// caller decided, where the premise carries one.
    pub(crate) fn cited(self) -> Option<MarginDiag> {
        match self.premise {
            Premise::Constructed(_) | Premise::InBand => None,
            Premise::Decided(margin) => Some(margin),
            Premise::Settled(margin) => margin,
        }
    }

    /// The point.
    pub(crate) fn point(self) -> Point3<T> {
        self.at
    }

    /// The point on the value channel, its premise kept.
    pub(crate) fn value(self) -> Held<T::Value> {
        Held {
            at: self.at.map(T::without_tangent),
            premise: self.premise,
        }
    }

    /// **The premise, checked where debug assertions are on**: the point's
    /// implicit residual against `surface`
    /// ([`geom_brep::implicit_residual`]), classified at `band` outside the
    /// log (F38), places the point within the zero band of the carrier for
    /// a constructed or decided point, and never definitely off it for one
    /// settled by another decision or held in band. Skipped only where there is
    /// no residual to read ([`Held::read`]).
    ///
    /// **What each read can show.** The residual is a length, the point's
    /// offset from the carrier (linearized on a curved one), read against
    /// the band's own lengths, so no angular arm scales it. The true offset
    /// of a constructed point is its construction's rounding, and of a
    /// decided one inside the zero band; the two kinds of read stand for it
    /// differently.
    ///
    /// - A point margin (`f64`) is the offset to within the residual's
    ///   rounding, which grows with the coordinates and is bounded by the
    ///   session box (D4 ¶4, [`geom_core::tolerance::SESSION_BOX_EXTENT`],
    ///   1e3 m) at about `1e3 · 2⁻⁵²` m, 2e-13, below the zero band at
    ///   every ratified ε, so it reads `Zero`. A decided point's residual
    ///   is its caller's, re-read bit for bit up to its sign.
    /// - An enclosure (`Interval`) holds the true offset, but its width is
    ///   not that rounding. The point and the carrier are enclosures of one
    ///   construction (a station is the carrier's own frame carried through
    ///   its chart), and the residual's evaluation forgets that they move
    ///   together, so the width grows with the coordinates and with the
    ///   carrier's own enclosure, past the zero band inside the box (a
    ///   station of the void's wall on `sweep`'s plate built
    ///   `(100, 100, 100)` off the origin, measured in
    ///   `work/charttail/a-station-far-from-the-origin-reads-indeterminate-on-its-own-carrier-and-panics.md`).
    ///   So an enclosure holds the premise where it meets `[−zero, zero]`,
    ///   read at the band whose zero and escalate edges are both `zero`:
    ///   one that lies wholly past it, however near, does not.
    ///
    /// An uncertified read ([`geom_core::MarginKind::Invalid`] on a residual
    /// that is not poison, a domain violation in its evaluation) does not
    /// hold a constructed or decided premise, which its point should meet
    /// exactly; the other two only ask not to be definitely off,
    /// and an uncertified read is not.
    ///
    /// # Panics
    ///
    /// With debug assertions on, where the premise does not hold: a
    /// construction that no longer puts its point on the carrier, a defect.
    #[track_caller]
    pub(crate) fn check(self, surface: &Surface<T>, band: Band) {
        if !cfg!(debug_assertions) {
            return;
        }
        let Some(read) = self.read(surface, band) else {
            return;
        };
        let holds = match (self.premise, &read) {
            (_, Ok(Sign::Positive | Sign::Negative)) => false,
            (_, Ok(Sign::Zero)) | (Premise::Settled(_) | Premise::InBand, Err(_)) => true,
            (Premise::Constructed(_) | Premise::Decided(_), Err(undecided)) => {
                // The kind stands for what the read's distance from the
                // true offset is: a rounding bound below the zero band
                // (`Value`, which had to read `Zero`), or an enclosure of
                // any width holding it, which holds where it meets the band.
                match undecided.source().margin.kind() {
                    MarginKind::Enclosure => !matches!(
                        self.read(surface, zero_edge(band)),
                        Some(Ok(Sign::Positive | Sign::Negative))
                    ),
                    MarginKind::Value | MarginKind::Invalid => false,
                }
            }
        };
        if !holds {
            let premise = match self.premise {
                Premise::Constructed(by) => format!("constructed as {by}"),
                Premise::Decided(margin) => format!("decided Zero at {margin:?}"),
                Premise::Settled(_) => "settled by another decision".to_string(),
                Premise::InBand => "read in band".to_string(),
            };
            debug_assert!(
                holds,
                "a point held on its face's carrier ({premise}) reads {read:?} against it"
            );
        }
    }

    /// Whether the point reads definitely off `surface`, which no premise
    /// allows ([`Held::check`]). A placement asks it of a settled point in
    /// every build, before the check and by its reading, so that a broken
    /// premise is a fault and not a place. It finds a defect and decides nothing: a
    /// reading short of that says nothing against what settled the point.
    pub(crate) fn is_off(self, surface: &Surface<T>, band: Band) -> bool {
        matches!(
            self.read(surface, band),
            Some(Ok(Sign::Positive | Sign::Negative))
        )
    }

    /// The point's implicit residual against `surface`, classified at
    /// `band` outside the log; `None` where there is none to read: a carrier
    /// with no implicit form, a spline or an approximated one (not
    /// [`geom_brep::is_analytic`]), or a poison residual.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, assertion (ledger row F38): a held point's premise, which only a defect fails; what it reads in band decides nothing"
    )]
    fn read(self, surface: &Surface<T>, band: Band) -> Option<Result<Sign, Escalation<HeldRead>>> {
        if !geom_brep::is_analytic(surface) {
            return None;
        }
        let residual = geom_brep::implicit_residual(surface, self.at);
        if residual.is_poison() {
            return None;
        }
        // Under a frame of its own: inside an attempt of the reader door an
        // undecided check goes to the frame around it, and a build with this
        // reading would refuse a leaf that one without it certifies.
        Some(geom_core::k_stats::unlogged("F38", || {
            geom_core::k_stats::check_unlogged(
                HeldRead::OnCarrier,
                Margin::of(residual).value(),
                band,
                "F38",
            )
        }))
    }
}

/// The band whose zero and escalate edges both stand at `band`'s zero:
/// a read is definite at it exactly where it lies wholly outside
/// `[−zero, zero]`.
fn zero_edge(band: Band) -> Band {
    match Band::new(band.zero(), band.zero().next_up()) {
        Ok(edge) => edge,
        // A valid band's zero is finite and positive, so its next float
        // is finite and above it: the constructor cannot refuse.
        Err(_) => unreachable!("a valid band's zero edge makes a band"),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::Held;
    use geom::Surface;
    use geom_core::k_stats::check_unlogged;
    use geom_core::{Band, Interval, Margin, Point3, Real, Sign, Tol};

    /// The band at ε = 1e-12, the row whose zero band a far station's
    /// enclosure outgrows.
    fn band() -> Band {
        Band::linear_at(Tol::witness(), 1e-12).unwrap()
    }

    /// A wall of the void of `sweep`'s plate built `o` off the origin: a
    /// Newell plane through an apex and two base corners, copied from
    /// `void_touching_plate_at`
    /// (`crates/sweep/tests/self_intersection_proves_injectivity.rs`),
    /// which points back here.
    fn wall_at<T: geom_core::Decide>(o: f64) -> Surface<T> {
        let corners = [[1.9, 0.9, 0.5], [1.4, 1.3, 0.5], [1.5, 1.0, 1.0]].map(|[x, y, z]| {
            Point3::new(T::from_f64(x + o), T::from_f64(y + o), T::from_f64(z + o))
        });
        geom_brep::newell_plane(&corners, corners[1] - corners[0], band()).unwrap()
    }

    /// The wall of the plate built `(800, 800, 800)` off the origin, where
    /// its frame's enclosure is wide enough that four of the five
    /// [`STATIONS`] read undecided at 1e-12 and none definite (so from 700
    /// off to 900, measured). From 600 off in, with its normal read tight
    /// (`geom_brep::newell_plane`), every station reads `Zero`.
    /// `sweep`'s `the_plate_built_far_off_the_origin_is_told_a_finding_at_interval`
    /// builds its plate as far off.
    fn wall<T: geom_core::Decide>() -> Surface<T> {
        wall_at(800.0)
    }

    const STATIONS: [(f64, f64); 5] = [
        (0.0, 0.0),
        (0.3, 0.1),
        (-0.2, 0.25),
        (0.15, -0.3),
        (-0.3, -0.2),
    ];

    /// **A station of a far wall's own chart holds at `Interval` where its
    /// enclosure is too wide to read `Zero`.** Red where the check asks a
    /// constructed point's enclosure for `Zero`, or to lie inside the zero
    /// band: the stations that read undecided at 1e-12 panic.
    #[test]
    fn a_far_station_whose_enclosure_straddles_the_zero_band_holds() {
        let wall = wall::<Interval>();
        let mut undecided = 0;
        for (u, v) in STATIONS {
            let station = wall.eval_at(u, v);
            let residual = geom_brep::implicit_residual(&wall, station);
            let read = check_unlogged(
                geom_core::test_support::StandIn::Reading,
                Margin::of(residual).value(),
                band(),
                "F38",
            );
            assert!(
                !matches!(read, Ok(Sign::Positive | Sign::Negative)),
                "station ({u}, {v}) reads definitely off its own carrier: {read:?}"
            );
            undecided += usize::from(read.is_err());
            Held::constructed(station, "a station of the wall's own chart").check(&wall, band());
        }
        assert!(
            undecided >= 4,
            "four stations read undecided, so the row asks the enclosure arm: {undecided}"
        );
    }

    /// **An `Interval` point definitely off its carrier still fails the
    /// check**: the far wall's station moved 1e-10 along the normal, past
    /// the escalate band and its own enclosure. Green where the check
    /// passes any undecided read and a definite one alike.
    #[test]
    #[cfg_attr(
        debug_assertions,
        should_panic(expected = "(constructed as a point off the wall) reads Ok")
    )]
    fn an_interval_point_off_its_carrier_fails_the_check() {
        let wall = wall::<Interval>();
        let Surface::Plane { frame, .. } = wall else {
            unreachable!("a Newell wall is a plane")
        };
        let off = wall.eval_at(0.3, 0.1) + frame.axis() * Interval::from_f64(1e-10);
        Held::constructed(off, "a point off the wall").check(&wall, band());
    }

    /// **An `f64` point that reads undecided fails a constructed
    /// premise**: a point margin is the residual's rounding, below the
    /// zero band in the session box, so a constructed point 3e-12 off the
    /// wall at ε = 1e-12 is a defect. Green where an undecided point margin
    /// passes as an enclosure does.
    #[test]
    #[cfg_attr(
        debug_assertions,
        should_panic(expected = "(constructed as a point near the wall) reads Err")
    )]
    fn an_f64_point_that_reads_undecided_fails_the_check() {
        let wall = wall::<f64>();
        let Surface::Plane { frame, .. } = wall else {
            unreachable!("a Newell wall is a plane")
        };
        let near = wall.eval_at(0.3, 0.1) + frame.axis() * 3e-12;
        Held::constructed(near, "a point near the wall").check(&wall, band());
    }

    /// **An `Interval` point a few ε off its carrier fails the check
    /// though it reads undecided**: a station of the wall built at the
    /// origin, whose enclosure is tight, moved 3e-12 along the normal
    /// reads inside the sliver `(zero, escalate)`, wholly past the zero
    /// band. Green where any undecided enclosure passes.
    #[test]
    #[cfg_attr(
        debug_assertions,
        should_panic(expected = "(constructed as a point a few eps off the wall) reads Err")
    )]
    fn an_interval_point_a_few_eps_off_its_carrier_fails_the_check() {
        let wall = wall_at::<Interval>(0.0);
        let Surface::Plane { frame, .. } = wall else {
            unreachable!("a Newell wall is a plane")
        };
        let off = wall.eval_at(0.3, 0.1) + frame.axis() * Interval::from_f64(3e-12);
        let residual = geom_brep::implicit_residual(&wall, off);
        let read = check_unlogged(
            geom_core::test_support::StandIn::Reading,
            Margin::of(residual).value(),
            band(),
            "F38",
        );
        assert!(
            read.is_err(),
            "the point reads undecided, not definite: {read:?}"
        );
        Held::constructed(off, "a point a few eps off the wall").check(&wall, band());
    }

    /// A station of the far wall whose `x` carries a domain violation (a
    /// square root clamped at zero, decoration `Trv`): its residual is not
    /// poison, and reads uncertified.
    fn uncertified_station() -> (Surface<Interval>, Point3<Interval>) {
        let wall = wall::<Interval>();
        let at = wall.eval_at(0.3, 0.1);
        let violated = Interval::from_bounds(-1.0, 4.0).sqrt().powi(0) - Interval::from_f64(1.0);
        (wall, Point3::new(at.x + violated, at.y, at.z))
    }

    /// **An uncertified read does not hold a constructed premise.** Green
    /// where an uncertified enclosure passes as an undecided one does.
    #[test]
    #[cfg_attr(
        debug_assertions,
        should_panic(expected = "(constructed as an uncertified station) reads Err")
    )]
    fn an_uncertified_read_fails_a_constructed_premise() {
        let (wall, at) = uncertified_station();
        Held::constructed(at, "an uncertified station").check(&wall, band());
    }

    /// **An uncertified read holds a point held in band**: it is not
    /// definitely off. Red where the in-band premise asks for a certified
    /// read.
    #[test]
    fn an_uncertified_read_holds_a_point_held_in_band() {
        let (wall, at) = uncertified_station();
        Held::in_band(at).check(&wall, band());
    }

    /// **An `f64` point past the zero band and short of the escalate edge
    /// holds in band.** Red where the in-band premise asks for `Zero`.
    #[test]
    fn an_f64_point_that_reads_undecided_holds_in_band() {
        let wall = wall::<f64>();
        let Surface::Plane { frame, .. } = wall else {
            unreachable!("a Newell wall is a plane")
        };
        let near = wall.eval_at(0.3, 0.1) + frame.axis() * 3e-12;
        Held::in_band(near).check(&wall, band());
    }

    /// **A point definitely off its carrier fails the in-band premise.**
    /// Green where the in-band premise passes every read.
    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "(read in band) reads Ok"))]
    fn a_point_definitely_off_its_carrier_fails_the_in_band_premise() {
        let wall = wall::<f64>();
        let Surface::Plane { frame, .. } = wall else {
            unreachable!("a Newell wall is a plane")
        };
        let off = wall.eval_at(0.3, 0.1) + frame.axis() * 1e-10;
        Held::in_band(off).check(&wall, band());
    }
}
