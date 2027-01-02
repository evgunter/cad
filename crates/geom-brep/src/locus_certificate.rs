//! **A locus certificate**: C2's limbs over a curve of two surfaces'
//! intersection, held with the support they were proved over; and the
//! one rule every certificate read by its support follows
//! ([`read_or_derive`]).
//!
//! The edge certificate reads two kinds of data. Its locus part (the
//! carrier over its interval lies within the band of both surfaces, and
//! is the only branch of their section there) reads the carrier, the
//! interval, the surface pair and the band, and nothing else.
//! Its placement part (the ends on their vertices, the witness at
//! mid-parameter, the contact over the edge's own reach, the
//! description) reads the topology around the edge; the contact reads of it
//! the faces' reach alone, and is held with that
//! ([`crate::contact_certificate`]). A door that restates, copies, rebases,
//! grafts, splits or cuts an edge changes the second and keeps the first,
//! so the locus part is held apart, as a fact about its support
//! (`[topology.tiers]`), and read by whatever it covers.
//!
//! **It holds for any piece of the span it was proved over** (O5): limb 2
//! at every point of it, and limb 3 because the boxes that cover the piece
//! hold a piece of the one arc proved for the whole. So a chord of a
//! carried section component reads the component's, and a split child its
//! parent's. What is about the piece's own ends or size is asked of the
//! piece, by the edge door's other checks, and on a spline wall by the
//! edge's crossing angle over its own extent, read through the images the
//! certificate holds ([`LocusCertificate::of_spline_edge`]).
//!
//! **What it covers is decided here, never on a door's word**
//! ([`LocusCertificate::covers`]): the carrier and each surface by every
//! number they store ([`Curve3::same_numbers_by`],
//! [`Surface::same_numbers_by`], a spline side by its chart's own values),
//! each value through [`Real::same_value`], the interval by containment of its
//! outer ends, and the band exactly. `same_value` is the knob: a scalar
//! whose values are never the same (a dual, `Sym`, `Probe`) reads no
//! certificate and derives each where it is asked. A curve run back is
//! the same curve, since the reversal rounds none of the numbers that
//! state it ([`Curve3::reversed`]); a clamped piece of a spline, or a
//! loop's opening, is another one, and reads nothing. A plane run back is
//! the same plane to a proof on a spline wall, for the same reason. **No
//! reader compares two planes by how near they are**: a search that read a
//! plane a rounding off the one it was asked of charges that shift itself,
//! once, and its proof names the plane it was asked of
//! ([`LocusCertificate::naming`]), and a line from a pole is proved again in
//! the plane as it is stated ([`LocusCertificate::restated`]).
//!
//! **Only a proof makes one**: a certificate stands only beside the curve
//! that its proof is about. Its fields are private, and a constructor
//! either runs the limbs on the curve it then holds, as the edge door's
//! ([`LocusCertificate::of_edge`], and on a spline wall
//! [`LocusCertificate::of_spline_edge`]), a search's
//! ([`LocusCertificate::searched`]) and a known line's
//! ([`LocusCertificate::of_row`], [`LocusCertificate::of_column`]) do, or moves a proof and its whole
//! support by a translation that rounds none of their numbers
//! ([`LocusCertificate::chart_proof_moved`]), or shows of the plane beside
//! the one that was read what the limbs had shown of that
//! ([`LocusCertificate::naming`]).
//!
//! **The agreement pin.** In every test build — this crate's, and every
//! dependent's, whose dev-dependencies turn on this crate's
//! `read-pins-testing` feature — a certificate that is read is derived
//! again and the two must agree. A locus certificate is proved again on
//! the support it holds and not on the reader's, since a proof of the piece
//! alone may stop at a limit the whole's did not, by the routine that first
//! proved it, once however often it is read. So the pin says that the proof
//! stands, and nothing of whether the reader's support is the one held:
//! that is [`LocusCertificate::covers`]' alone, in a test build as in any. A release build (the
//! viewer's, debug assertions and all) carries no pin, so a read costs
//! the comparison and the replay of its record there. The replay and the
//! pin are [`k_stats::replay_or_prove`]'s.
//!
//! **A read records what the proof it rests on recorded.** A certificate
//! keeps those decisions and a read replays them ([`k_stats::relog`]), so
//! every lane's verdict and escalation logs are the same whether a door
//! read or derived on one support, and the same at a value scalar as over
//! a box for one piece: the subdivision driver certifies a leaf on that
//! equality.

use std::sync::Arc;

use geom::surfaces::screw_fit::ScrewNet;
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::interval::{Interval, certified_hi, certified_lo};
use geom_core::k_stats::{self, Replayable};
use geom_core::predicate::Band;
use geom_core::{CertifiedBounds, Certifies, Lever, Real, Witness};

use crate::CarrierOff;
use crate::certify::{NurbsLane, reading_of};
use crate::edge_nurbs::{AnalyticRung3Refusal, ChartImages, PlaneNurbsRefusal, Run, SplinePair};
use crate::ssi::SsiError;
use crate::ssi::certify::{
    ChainBox, Lane, Limbs, Located, Refused, SsiCertificate, SsiTube, certify_branch,
    certify_located, chart_tube_holds, narrow_rung,
};
use crate::ssi::enclose::Box3;
use crate::ssi::known_line::{AboutAxis, Flat, KnownLine};
use crate::ssi::pose::Anchor;
use crate::ssi::residual::ImplicitForm;

/// **C2's limbs over one support** (module docs): a curve, the span of it
/// they were proved over, the surface pair and the band. It stands only
/// beside the curve that its proof is about: its fields are private, and a
/// constructor either runs the limbs on the curve it then holds, or moves a
/// proof and its whole support by a translation that rounds none of their
/// numbers. What a reader may take from one is what [`Self::covers`]
/// answers of the reader's own curve. Cheap to clone: the proof is shared.
#[derive(Clone, Debug)]
pub struct LocusCertificate<T: Real>(Arc<Proof<T>>);

/// What the limbs read, and which ran.
#[derive(Debug)]
struct Proof<T: Real> {
    /// The carrier as an edge stores it: a periodic one whole, whose view
    /// over the span is a function of the two.
    carrier: Curve3<T>,
    /// The span first proved.
    span: (T, T),
    pair: [Surface<T>; 2],
    band: Band,
    /// What proved it, with what that proof reads past its support.
    by: Prover<T>,
    /// The decisions the limbs recorded, which a read replays.
    recorded: Replayable,
    /// Whether the pin has proved this certificate again.
    #[cfg(any(test, feature = "read-pins-testing"))]
    proved_again: ProvedAgain,
}

impl<T: Real> Proof<T> {
    /// How far the curve lies from each surface of the pair, in its order.
    ///
    /// The door's limbs say it of each. A search's say one number, the wider
    /// of its two ([`SsiCertificate::hull_sup`]), an upper end of
    /// certification arithmetic over the whole span, so it bounds each; and
    /// it is read off the limbs the proof holds, so a proof that is moved, or
    /// that names another plane and charges the shift to them, says what is
    /// true of the support it then stands beside. A known line's is a pass:
    /// no reader asks one.
    fn off(&self) -> CarrierOff {
        match &self.by {
            Prover::Door { off } => *off,
            Prover::March { limbs, .. } | Prover::Charts { limbs, .. } => {
                [crate::OffBy::at_most(limbs.hull_sup); 2]
            }
            Prover::Line { .. } => [crate::OffBy::Pass; 2],
        }
    }
}

/// The pin's mark that it has proved a certificate again. It says nothing
/// of the certificate, so its text is the same before and after: a held
/// certificate is compared with one derived again by their `Debug` text
/// (`topo::kept_reading`).
#[cfg(any(test, feature = "read-pins-testing"))]
#[derive(Default)]
// kept-result: instrument — a mark that a test build sets
pub(crate) struct ProvedAgain(std::sync::OnceLock<()>);

#[cfg(any(test, feature = "read-pins-testing"))]
impl core::fmt::Debug for ProvedAgain {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("ProvedAgain")
    }
}

/// What proved a certificate, and what the proof holds past its support:
/// enough to run it again without the door or the search it came from.
#[derive(Clone, Debug)]
enum Prover<T: Real> {
    /// The edge door, between two analytic surfaces
    /// ([`NurbsLane::analytic_limbs`]).
    Door {
        /// Its limb 2's reading against each surface of the pair, in its
        /// order: all that its limbs return.
        off: CarrierOff,
    },
    /// An ℝ³ march of two analytic surfaces.
    March {
        /// What its limbs left.
        limbs: SsiCertificate,
        /// What its limb 3 was cut to.
        region: SearchRegion,
    },
    /// The limbs on a pair with a spline side, a chart search's or the
    /// edge door's: one proof
    /// ([`crate::ssi::certify::certify_branch`]), cut to the knot
    /// rectangle its pair states.
    Charts {
        /// What its limbs left.
        limbs: SsiCertificate,
        /// The images its limbs read the carrier through, one a chart of
        /// the pair in its order.
        images: ChartImages,
        /// The extent its tube was levered by.
        extent: T,
    },
    /// The limbs on a line of a wall's chart that is its whole section by a
    /// plane or a cylinder (`ssi::known_line`).
    Line {
        /// What its limbs left.
        limbs: SsiCertificate,
        /// What they read, as it was read: a section is found at `f64`.
        read: Arc<LineRead>,
    },
}

/// What a known line's limbs read ([`LocusCertificate::of_row`],
/// [`LocusCertificate::of_column`]).
#[derive(Clone, Debug)]
struct LineRead {
    line: KnownLine,
    wall: Arc<geom::NurbsSurface<f64>>,
    on: LineOn,
    extent: geom_core::Lever<geom_core::Interval>,
}

/// The partner of a known line's wall, as its limbs read it.
#[derive(Clone, Debug)]
enum LineOn {
    /// The plane that a row lies in.
    Plane(geom::Frame<f64>),
    /// The cylinder about the axis that a column lies on, and the wall as
    /// its screw's net.
    Cylinder {
        net: Arc<ScrewNet>,
        about: AboutAxis,
    },
    /// The plane that a line from a pole lies in.
    ThroughPole {
        plane: Flat,
        /// Below the sine that the wall crosses it at beside the line.
        across: f64,
        /// The line's one image, the chart's own line. An edge that reads the
        /// certificate asks its crossing angle at the image's feet: near the
        /// pole a foot search tells no two lines apart.
        images: ChartImages,
    },
}

impl LineRead {
    /// The limbs, and how far the wall's points on the partner stand from
    /// the line.
    fn limbs(&self, band: Band) -> Result<(SsiCertificate, f64), SsiError> {
        use crate::ssi::known_line::{column_limbs, pole_line_limbs, row_limbs};
        let (line, wall, extent) = (&self.line, &*self.wall, self.extent);
        match &self.on {
            LineOn::Plane(plane) => row_limbs(line, (wall, plane), extent, band),
            LineOn::Cylinder { net, about } => column_limbs(line, (wall, net, about), extent, band),
            LineOn::ThroughPole { plane, across, .. } => {
                pole_line_limbs(line, wall, (plane, *across), extent, band)
            }
        }
    }
}

/// **The region an ℝ³ march's limb 3 was cut to**: the march's box, and
/// the extent its tube was levered by. The certificate holds the two, so
/// the proof is run again without the search (C2: nothing only a search
/// knew may be needed).
///
/// **What limb 3 claims of an edge that reads such a certificate** is
/// one arc in each box of the tube *within the box searched*, where the edge's own
/// door cuts its boxes to nothing. The surfaces' crossing angle is
/// enclosed over each whole box, in the box searched or past it
/// (`ssi::certify`'s cover); that box cuts the count alone. So past
/// it a box may hold another arc, and none that meets this one.
///
/// That is enough for what reads it. An edge rests on limb 3 for its
/// curve being *the* branch through its witness, asked at points of the
/// carrier, which the arc runs the length of within it. How far off
/// the next branch is no edge reads: the edge door's limbs return no
/// distance, and a tube's radius is read by the carry alone
/// ([`LocusCertificate::limbs`]), of the section the march was cut to.
#[derive(Clone, Copy, Debug)]
struct SearchRegion {
    searched: Box3,
    extent: f64,
}

#[cfg(any(test, feature = "test-support"))]
impl<T: Real> LocusCertificate<T> {
    /// Whether `other` holds the same proof, every field: the carrier,
    /// the span and the pair by their stored numbers, the rest by
    /// equality or `Debug`.
    pub(crate) fn stored_numbers_equal<U: Real>(&self, other: &LocusCertificate<U>) -> bool {
        use geom_core::scalar_map::stored_numbers as n;
        let (ours, theirs) = (&*self.0, &*other.0);
        n(&ours.carrier) == n(&theirs.carrier)
            && n(&ours.span) == n(&theirs.span)
            && n(&ours.pair) == n(&theirs.pair)
            && ours.band == theirs.band
            && ours.off() == theirs.off()
            && format!("{:?}", self.limbs()) == format!("{:?}", other.limbs())
            && format!("{:?}", self.images()) == format!("{:?}", other.images())
            && ours.recorded == theirs.recorded
    }
}

impl<T: Real> LocusCertificate<T> {
    fn of(
        carrier: Curve3<T>,
        span: (T, T),
        pair: [Surface<T>; 2],
        band: Band,
        by: Prover<T>,
        recorded: Replayable,
    ) -> Self {
        Self(Arc::new(Proof {
            carrier,
            span,
            pair,
            band,
            by,
            recorded,
            #[cfg(any(test, feature = "read-pins-testing"))]
            proved_again: ProvedAgain::default(),
        }))
    }

    /// The curve it certifies.
    #[must_use]
    pub fn carrier(&self) -> &Curve3<T> {
        &self.0.carrier
    }

    /// The span of [`Self::carrier`] it was proved over.
    #[must_use]
    pub fn span(&self) -> (T, T) {
        self.0.span
    }

    /// The band it was proved at.
    #[must_use]
    pub fn band(&self) -> Band {
        self.0.band
    }

    /// What its limbs left; `None` where the edge door proved it between
    /// two analytic surfaces, whose limbs return only what
    /// [`Self::off_in_order`] reads.
    #[must_use]
    pub fn limbs(&self) -> Option<&SsiCertificate> {
        match &self.0.by {
            Prover::Door { .. } => None,
            Prover::March { limbs, .. }
            | Prover::Charts { limbs, .. }
            | Prover::Line { limbs, .. } => Some(limbs),
        }
    }

    /// The images its limbs read the carrier through, on a pair with a
    /// spline side.
    fn images(&self) -> Option<&ChartImages> {
        match &self.0.by {
            Prover::Door { .. } | Prover::March { .. } => None,
            Prover::Charts { images, .. } => Some(images),
            Prover::Line { read, .. } => match &read.on {
                LineOn::ThroughPole { images, .. } => Some(images),
                LineOn::Plane(_) | LineOn::Cylinder { .. } => None,
            },
        }
    }

    /// The two surfaces of its support, in its order.
    #[must_use]
    pub fn pair(&self) -> &[Surface<T>; 2] {
        &self.0.pair
    }

    /// **How far the curve lies from each of `asked`**, the two surfaces
    /// of its pair, in their order, as limb 2 read it over the span proved
    /// ([`CarrierOff`]): a bound over the whole of it, so over every piece,
    /// run either way.
    ///
    /// `asked` is the pair it was derived over or one that it covers
    /// ([`Self::covers`]), so it is this pair as held or turned. It is read
    /// as held unless the numbers show it turned and not as held: a scalar
    /// that reads no value of its own reads no held certificate either, and
    /// asks of one it derived in this order.
    /// A plane run back is this pair on a spline wall alone, whose limbs say
    /// one number of both.
    fn off_in_order(&self, [s1, s2]: [&Surface<T>; 2]) -> CarrierOff {
        let [h1, h2] = &self.0.pair;
        let [a, b] = self.0.off();
        let held = one_surface(h1, s1) && one_surface(h2, s2);
        if !held && one_surface(h1, s2) && one_surface(h2, s1) {
            [b, a]
        } else {
            [a, b]
        }
    }

    /// Whether a march proved it against a whole double cone, which is
    /// more than the nappe the edge door's limb 2 reads between two
    /// analytic surfaces: such an edge owes the nearer claim, so it reads
    /// no such certificate. On a spline wall the door's limbs are a
    /// search's and read the double cone too, so one stands for the other.
    fn reads_both_nappes(&self) -> bool {
        matches!(self.0.by, Prover::March { .. })
            && self.0.pair.iter().any(|s| matches!(s, Surface::Cone(_)))
    }
}

/// Whether two surfaces are one to a proof's limbs: an analytic one by every
/// number it stores, and a spline side by its chart's values, which are all the
/// limbs read of it (an approximating surface's is its fit's chart).
fn one_surface<T: Real>(a: &Surface<T>, b: &Surface<T>) -> bool {
    let one_chart = |x: &NurbsSurface<T>, y: &NurbsSurface<T>| x.same_values(y, T::same_value);
    match (a.spline_chart(), b.spline_chart()) {
        (Some(x), Some(y)) => one_chart(x, y),
        (None, None) => a.same_numbers_by(b, T::same_value),
        _ => false,
    }
}

/// Whether `b` is the plane `a` run back: its frame
/// [`geom::Frame::reversed`], by every number.
fn one_plane_back<T: Real>(a: &Surface<T>, b: &Surface<T>) -> bool {
    let (Surface::Plane { frame }, Surface::Plane { .. }) = (a, b) else {
        return false;
    };
    let back = Surface::Plane {
        frame: frame.reversed(),
    };
    back.same_numbers_by(b, T::same_value)
}

/// How far the origin of the plane `read` stands over the plane `stated`,
/// certified, where the two stored frames are one but for their origins;
/// `None` where they are not, or a side is no plane.
fn height_between(read: &Surface<f64>, stated: &Surface<f64>) -> Option<Interval> {
    let (Surface::Plane { frame: at }, Surface::Plane { frame }) = (read, stated) else {
        return None;
    };
    let there = Surface::Plane {
        frame: frame.with_origin(at.origin()),
    };
    there
        .shares_content_by(read, f64::same_value)
        .then(|| crate::ssi::residual::stored_height(frame, at.origin()))
}

impl<T: CertifiedBounds> LocusCertificate<T> {
    /// **Whether this certificate proves an edge's locus**: `carrier` over
    /// `params` between `pair` at `band`. Its curve is `carrier` bit for
    /// bit, or `carrier` run back; `params` lies within the span proved
    /// ([`Self::covers_curve`]); the two surfaces are its pair, in either
    /// order, since what it proves of them names no first; and the band is
    /// its own exactly.
    ///
    /// **On a spline wall a plane is itself run back**, as a subtraction
    /// turns its tool's faces. A plane's stored frame and that frame reversed
    /// have one polar factor but for the signs of two columns, so the two
    /// are one set of points, and what the limbs prove is of that set: how
    /// far the carrier stands from it, and that the wall meets it in one arc
    /// of the tube. What a proof holds for a reader keeps no sign of the
    /// normal either: the residuals are distances, the clearance is a
    /// magnitude, the images and the tube are the wall's own, and each
    /// recorded decision is of one of those.
    ///
    /// A line from a pole on the plane is one of those too, and what it proves
    /// of the plane under another spelling is proved there
    /// ([`LocusCertificate::restated`]). Any other known line's proof is asked
    /// for the plane as it was read: it holds no image, so no edge on a spline
    /// wall reads it.
    ///
    /// A march's certificate against a cone answers no: its limb 2 reads
    /// the double cone, and the edge door's the one nappe its face lies on.
    #[must_use]
    pub fn covers(
        &self,
        carrier: &Curve3<T>,
        params: (T, T),
        [s1, s2]: [&Surface<T>; 2],
        band: Band,
    ) -> bool {
        let [h1, h2] = &self.0.pair;
        let same = |a: &Surface<T>, b: &Surface<T>| {
            one_surface(a, b) || self.images().is_some() && one_plane_back(a, b)
        };
        self.0.band == band
            && !self.reads_both_nappes()
            && self.covers_curve(carrier, params)
            && (same(h1, s1) && same(h2, s2) || same(h1, s2) && same(h2, s1))
    }

    /// **Whether this proves `params` of `carrier` on `chart`**, through images
    /// an edge's crossing angle can be read at: what an edge stated as a line
    /// of `chart` keeps, since it names the one surface.
    pub(crate) fn holds_on(&self, chart: &Surface<T>, carrier: &Curve3<T>, params: (T, T)) -> bool {
        self.images().is_some()
            && self.0.pair.iter().any(|held| one_surface(held, chart))
            && self.covers_curve(carrier, params)
    }

    /// **Whether `params` of `carrier` is a piece of what was proved**:
    /// the curve held, or that curve run back over the negated interval,
    /// with the interval's outer ends (`carrier_net::outer_ends`, which
    /// the limbs read) within the span proved. An interval that does not
    /// run forward is no piece of anything, and is refused here; over a
    /// box, one that decidedly does not.
    ///
    /// A loop's certificate over its whole base turn proves every point of
    /// the loop, so it covers any interval a clamped view is cut over
    /// ([`geom::PeriodicNurbs3::admits_view`]: at most a turn long) within
    /// the two turns a view is cut from. A
    /// view past the base turn stands on knots rounded apart from the
    /// base opening's, so that is a reading at a scalar whose own numbers
    /// round ([`Witness::Inexact`]) and not at an enclosure, where an
    /// interval past the turn is no piece of what was proved.
    #[must_use]
    pub fn covers_curve(&self, carrier: &Curve3<T>, params: (T, T)) -> bool {
        self.run_of(carrier, params).is_some()
    }

    /// Which way `params` of `carrier` runs along [`Self::carrier`], where
    /// it is a piece of what was proved ([`Self::covers_curve`]).
    fn run_of(&self, carrier: &Curve3<T>, params: (T, T)) -> Option<Run> {
        // The interval as stated, its start's low end to its end's high one:
        // `outer_ends` covers it in either order, so it says nothing of
        // which way it runs. An end that does not certify bounds nothing.
        let (from, to) = params.0.ends().zip(params.1.ends())?;
        let stated = (from.lo(), to.hi());
        // At an enclosure the proved span bounds the interval by the turn
        // (`Self::proved_over`).
        let read = match (carrier, T::WITNESS) {
            (Curve3::Periodic(turn), Witness::Inexact) => turn.admits_view(stated),
            _ => stated.0 < stated.1,
        };
        if !read {
            return None;
        }
        let (lo, hi) = crate::carrier_net::outer_ends(params);
        let held = &self.0.carrier;
        let run = |back| Run {
            back,
            turn: self.whole_turn(),
        };
        if held.same_numbers_by(carrier, T::same_value) {
            return self.proved_over((lo, hi)).then_some(run(false));
        }
        (held.reversed().same_numbers_by(carrier, T::same_value) && self.proved_over((-hi, -lo)))
            .then_some(run(true))
    }

    /// A loop's base turn, where the span proved holds the whole of it.
    fn whole_turn(&self) -> Option<(f64, f64)> {
        let Curve3::Periodic(turn) = &self.0.carrier else {
            return None;
        };
        let (p0, p1) = crate::carrier_net::outer_ends(self.0.span);
        let (o0, o1) = crate::carrier_net::outer_ends(turn.base_span_in());
        (p0 <= o0 && o1 <= p1).then_some((o0, o1))
    }

    /// Whether the interval `[lo, hi]` of [`Self::carrier`] is a piece of
    /// what was proved ([`Self::covers_curve`]).
    fn proved_over(&self, (lo, hi): (f64, f64)) -> bool {
        let (p0, p1) = crate::carrier_net::outer_ends(self.0.span);
        let inside = p0 <= lo && hi <= p1;
        let Curve3::Periodic(turn) = &self.0.carrier else {
            return inside;
        };
        let (b0, b1) = turn.base_span_in();
        match T::WITNESS {
            Witness::Inexact => {
                let (w0, w1) = turn.view_window();
                inside || self.whole_turn().is_some() && w0 <= lo && hi <= w1
            }
            Witness::Exact => {
                let (s0, s1) = self.0.span;
                let on_the_base_turn = s0.same_value(b0) && s1.same_value(b1)
                    || b0
                        .ends()
                        .zip(b1.ends())
                        .is_some_and(|(b0, b1)| b0.hi() <= p0 && p1 <= b1.lo());
                inside && on_the_base_turn
            }
        }
    }
}

// bounds: limbs — C2, a certificate's constructors run the limbs on the curve they hold
impl<T: Certifies + CertifiedBounds> LocusCertificate<T> {
    /// **The edge door's certificate of `stored` over `params`**: its
    /// limbs run on `read`, the carrier as the door's every check reads it
    /// over that interval (a periodic loop's clamped view, any other as it
    /// is stored: `certify::reading_of`).
    ///
    /// # Errors
    ///
    /// The limbs' refusal.
    fn at_the_door(
        (stored, read): (&Curve3<T>, &Curve3<T>),
        params: (T, T),
        pair: [&Surface<T>; 2],
        band: Band,
        lane: NurbsLane<T>,
    ) -> Result<Self, AnalyticRung3Refusal> {
        let [a, b] = pair;
        let (proved, recorded) =
            k_stats::run_replayable(|| lane.analytic_limbs(read, params, a, b, band));
        proved.map(|off| {
            let pair = pair.map(Surface::clone);
            Self::of(
                stored.clone(),
                params,
                pair,
                band,
                Prover::Door { off },
                recorded,
            )
        })
    }

    /// **The proof run again on its own span, by the routine that first
    /// ran it**: what is amiss with it, or nothing. The curve is read as
    /// that routine read it ([`reading_of`]).
    fn prove_again(&self, lane: NurbsLane<T>) -> Option<String> {
        let Proof {
            carrier,
            span,
            pair,
            band,
            by,
            ..
        } = &*self.0;
        let view = match reading_of(carrier, *span) {
            Ok(view) => view,
            Err(e) => return Some(format!("{e:?}")),
        };
        let read = view.as_ref().unwrap_or(carrier);
        match by {
            Prover::Door { off } => lane
                .analytic_limbs(read, *span, &pair[0], &pair[1], *band)
                .map_or_else(
                    |e| Some(format!("{e:?}")),
                    |again| (again != *off).then(|| format!("{off:?}, and {again:?} again")),
                ),
            Prover::March { region, .. } => self
                .limbs_over(region, read)
                .err()
                .map(|e| format!("{e:?}")),
            Prover::Charts { images, extent, .. } => lane
                .spline_limbs(read, *span, sides(pair.each_ref()), images, *extent, *band)
                .err()
                .map(|e| format!("{e:?}")),
            Prover::Line { read, .. } => read.limbs(*band).err().map(|e| format!("{e:?}")),
        }
    }

    /// The march's three limbs, run on `read`, the certificate's curve as
    /// its proof reads it, over `region`.
    fn limbs_over(
        &self,
        region: &SearchRegion,
        read: &Curve3<T>,
    ) -> Result<SsiCertificate, SsiError> {
        let Proof {
            span,
            pair: [a, b],
            band,
            ..
        } = &*self.0;
        let lane = Lane::Spatial {
            pair: (a, b),
            searched: region.searched,
        };
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — the
        //   extent the march's tube was levered by, a stated length
        let extent = T::from_f64(region.extent);
        let mut refused = Refused::default();
        certify_branch(read, *span, lane, extent, *band, Limbs::All, &mut refused)
    }

    /// **An edge's locus certificate**: the first of `held` that covers
    /// the edge, or one its door's limbs prove ([`read_or_derive`]), over
    /// the carrier as `stored` and as the door's checks `read` it; with the
    /// carrier's distance from each surface of `pair`, in its order.
    ///
    /// # Errors
    ///
    /// The limbs' refusal, where nothing held covers the edge.
    pub(crate) fn of_edge(
        held: &[&Self],
        (stored, read): (&Curve3<T>, &Curve3<T>),
        params: (T, T),
        pair: [&Surface<T>; 2],
        band: Band,
        lane: NurbsLane<T>,
    ) -> Result<(Self, CarrierOff), AnalyticRung3Refusal> {
        read_or_derive(
            Certified::Locus,
            held.iter()
                .filter(|c| c.covers(stored, params, pair, band))
                .map(|c| Held::locus(c)),
            || Self::at_the_door((stored, read), params, pair, band, lane),
            |held| held.prove_again(lane),
        )
        .map(|locus| {
            let off = locus.off_in_order(pair);
            (locus, off)
        })
    }
}

/// The pair of a proof its limbs read through chart images: a spline side
/// is what makes one.
fn sides<T: Real>(pair: [&Surface<T>; 2]) -> SplinePair<'_, T> {
    SplinePair::of(pair).unwrap_or_else(|| unreachable!("a chart proof's pair has a chart"))
}

/// [`crate::FittedLane::proved_line`]'s body.
// bounds: limbs — C2, what an edge's certificate proved of it, read back
pub(crate) fn proved_line<T: Certifies + CertifiedBounds>(
    edge: &crate::EdgeCurve<T>,
    chart: &Surface<T>,
) -> Option<crate::Pcurve<T>> {
    let locus = T::held(edge.certificate()).locus()?;
    let (stored, params) = (edge.stored_carrier(), edge.params());
    let Prover::Line { read, .. } = &locus.0.by else {
        return None;
    };
    if !locus.holds_on(chart, stored, params) {
        return None;
    }
    let (t0, t1) = params;
    let along = if locus.run_of(stored, params)?.runs_back() {
        (-t0, -t1)
    } else {
        params
    };
    let (fixed, at) = read.line.at();
    // from_f64: owed(a-screw-walls-certified-bounds-enter-as-t) — where the line stands on
    // the chart, as the section's own certificate holds it
    let at = T::from_f64(at);
    Some(match fixed {
        crate::ssi::ChartAxis::U => crate::Pcurve::iso_column(at, along, (t0, t1)),
        crate::ssi::ChartAxis::V => crate::Pcurve::iso_row(at, along, (t0, t1)),
    })
}

// bounds: limbs — C2, a certificate's constructors run the limbs on the curve they hold
impl<T: Certifies + CertifiedBounds> LocusCertificate<T> {
    /// **An edge's locus certificate on a spline wall**: the first of
    /// `held` that covers the edge, or one its door's limbs prove
    /// ([`read_or_derive`]), as [`Self::of_edge`].
    ///
    /// **What is the edge's own is asked of it here, whichever is read**:
    /// the angle its surfaces cross at over its own `params`, levered at
    /// its own `extent` ([`crate::edge_nurbs::spline_crossing`]), at the
    /// feet of the images the certificate holds. It is asked before the
    /// limbs are read or run, so an edge that does not cross refuses on
    /// that angle.
    ///
    /// **A proof made here is a function of its support alone**: over the
    /// whole of a net, however short the piece of it the edge is, and with
    /// its tube levered by that whole's extent. So every piece reads it.
    ///
    /// # Errors
    ///
    /// The crossing's refusal, and where nothing held covers the edge the
    /// images' and the limbs'.
    pub(crate) fn of_spline_edge(
        held: &[&Self],
        (stored, read): (&Curve3<T>, &Curve3<T>),
        params: (T, T),
        pair: [&Surface<T>; 2],
        extent: Lever<T>,
        band: Band,
        lane: NurbsLane<T>,
    ) -> Result<Self, PlaneNurbsRefusal> {
        // The ladder of tube radii in it climbs until one certifies.
        let _question = geom_core::work::Search::open();
        let found = first_read(
            held.iter()
                .filter(|c| c.covers(stored, params, pair, band))
                .filter_map(|c| {
                    let read = (
                        sides(c.0.pair.each_ref()),
                        c.images()?,
                        c.run_of(stored, params)?,
                    );
                    Some((Held::locus(c), read))
                }),
        );
        if let Some((.., (sides, images, run))) = found {
            lane.spline_crossing((params, run), sides, images, extent, band)?;
        }
        read_or_derive(
            Certified::Locus,
            found.map(|(held, ..)| held),
            || {
                if let Some((line, run)) =
                    (held.iter()).find_map(|c| c.restated((stored, params), pair, band))
                {
                    if let (sides, Some(images)) = (sides(pair), line.images()) {
                        lane.spline_crossing((params, run), sides, images, extent, band)?;
                    }
                    return Ok(line);
                }
                let [a, b] = pair;
                let sides = SplinePair::of([a, b]).ok_or(PlaneNurbsRefusal::WrongLane {
                    expected: "a pair with a spline side",
                })?;
                let span = match stored {
                    Curve3::Nurbs(net) => net.knot_values().domain(),
                    _ => params,
                };
                let whole = crate::edge_extent_inf(read, span.0, span.1).length();
                let ((images, recorded), limbs) =
                    lane.spline_door(read, span, sides, whole, band, &|images| {
                        lane.spline_crossing((params, Run::FORWARD), sides, images, extent, band)
                    })?;
                let by = Prover::Charts {
                    limbs,
                    images,
                    extent: whole,
                };
                let pair = pair.map(Surface::clone);
                Ok(Self::of(stored.clone(), span, pair, band, by, recorded))
            },
            |held| held.prove_again(lane),
        )
    }
}

// bounds: limbs — C2, a certificate's constructors run the limbs on the curve they hold
impl<T: Certifies + CertifiedBounds> LocusCertificate<T> {
    /// **This proof made again of `pair`**, whose plane is another statement
    /// of the one that the line from the pole was proved in: another origin,
    /// other axes, or the same numbers turned about with a body. It is of the
    /// whole line held here, which `params` of `carrier` is a piece of, run
    /// the way that is returned with it.
    ///
    /// **No nearness of the two planes is taken for sameness.** The limbs run
    /// on the plane stated: how far each control point of the line stands off
    /// it is read, and charged, and the sine that the wall crosses it at is
    /// what was proved less the angle between the two normals, since a line
    /// lies in planes at every angle about it.
    ///
    /// `None` for any other proof, another wall or curve, and a plane that
    /// the limbs refuse: the edge then proves its own.
    fn restated(
        &self,
        (carrier, params): (&Curve3<T>, (T, T)),
        pair: [&Surface<T>; 2],
        band: Band,
    ) -> Option<(Self, Run)> {
        let Prover::Line { read, .. } = &self.0.by else {
            return None;
        };
        let LineOn::ThroughPole {
            plane,
            across,
            images,
        } = &read.on
        else {
            return None;
        };
        let (stated, wall) = match pair {
            [Surface::Plane { frame }, wall] | [wall, Surface::Plane { frame }] => (frame, wall),
            _ => return None,
        };
        let one_wall = self.0.pair.iter().any(|held| one_surface(held, wall));
        if self.0.band != band || !one_wall {
            return None;
        }
        let run = self.run_of(carrier, params)?;
        let stated = Flat::of(stated);
        let turned = Interval::from_certified(stated.turned_from(plane));
        let on = LineOn::ThroughPole {
            plane: stated,
            across: certified_lo(Interval::from_certified(*across) - turned),
            images: images.clone(),
        };
        let read = LineRead {
            on,
            ..LineRead::clone(read)
        };
        let (proved, recorded) = k_stats::step(
            "a plane that the line is not shown to lie in is the door's own to read",
            || k_stats::run_replayable(|| read.limbs(band)),
            |(proved, _)| proved.is_err(),
        );
        let (limbs, _) = proved.ok()?;
        let by = Prover::Line {
            limbs,
            read: Arc::new(read),
        };
        let (carrier, span) = (self.0.carrier.clone(), self.0.span);
        let pair = pair.map(Surface::clone);
        Some((Self::of(carrier, span, pair, band, by, recorded), run))
    }
}

impl LocusCertificate<f64> {
    /// **A search's certificate of the `carrier` it fitted**, over the
    /// carrier's whole domain (a loop's base turn): the three limbs on its
    /// clamped net there, in the search's `lane`.
    ///
    /// # Errors
    ///
    /// The limbs' refusal, located on the carrier.
    pub(crate) fn searched(
        carrier: Curve3<f64>,
        lane: Lane<'_, f64>,
        extent: f64,
        band: Band,
    ) -> Result<Self, Located> {
        let span = fitted_span(&carrier);
        let net = net_over(&carrier, span);
        let nurbs =
            |s: &crate::ssi::ChartedNurbs<'_, f64>| Surface::Nurbs(Arc::new(s.surface().clone()));
        /// What a search hands its limbs past the carrier and the pair.
        enum Past {
            Region(SearchRegion),
            Images(ChartImages),
        }
        let (pair, past) = match &lane {
            Lane::Spatial {
                pair: (a, b),
                searched,
            } => (
                [(*a).clone(), (*b).clone()],
                Past::Region(SearchRegion {
                    searched: *searched,
                    extent,
                }),
            ),
            Lane::Chart {
                partner,
                wall,
                pcurve,
            } => (
                [(*partner).clone(), nurbs(wall)],
                Past::Images(vec![(*pcurve).clone()]),
            ),
            Lane::Pair {
                a,
                b,
                pcurve_a,
                pcurve_b,
            } => (
                [nurbs(a), nurbs(b)],
                Past::Images(vec![(*pcurve_a).clone(), (*pcurve_b).clone()]),
            ),
            Lane::AtRest { .. } => unreachable!("a search names the region it is cut to"),
        };
        let (proved, recorded) =
            k_stats::run_replayable(|| certify_located(&net, lane, extent, band, Limbs::All));
        let limbs = proved?;
        let by = match past {
            Past::Region(region) => Prover::March { limbs, region },
            Past::Images(images) => Prover::Charts {
                limbs,
                images,
                extent,
            },
        };
        Ok(Self::of(carrier, span, pair, band, by, recorded))
    }

    /// **A chart search's proof moved from `anchor` to the world with its
    /// whole support** (`ssi::pose`), by a translation that rounds none of
    /// its numbers: the carrier moved, between `world`, the pair that was
    /// proved as it stands in the world, and the span, the band, the limbs
    /// and the recorded decisions as they are. A door hands its own operands,
    /// or the plane at the pivot it read; a reader's own pair is
    /// [`Self::covers`]' to compare. The images stay as they are too: they
    /// are in the charts' own parameters, which a translation leaves.
    ///
    /// The limbs read the curve and the surfaces by their differences from
    /// each other, and a translation that rounds none of the numbers either
    /// is stated by leaves every difference as it was, so what they proved
    /// of the support they read is true of this one.
    ///
    /// `None` where a number rounds or the pair is not `world`'s
    /// ([`Anchor::curve_moved`], [`Anchor::moves_onto`]), and for any other
    /// proof: an ℝ³ search's holds a box that stands in the world too, and
    /// an edge door's was never read about an anchor.
    pub(crate) fn chart_proof_moved(
        &self,
        anchor: Anchor,
        world: [Surface<f64>; 2],
    ) -> Option<Self> {
        let Proof {
            carrier,
            span,
            pair: [a, b],
            band,
            by: by @ Prover::Charts { .. },
            recorded,
            ..
        } = &*self.0
        else {
            return None;
        };
        if !(anchor.moves_onto(a, &world[0]) && anchor.moves_onto(b, &world[1])) {
            return None;
        }
        let carrier = anchor.curve_moved(carrier)?;
        Some(Self::of(
            carrier,
            *span,
            world,
            *band,
            by.clone(),
            recorded.clone(),
        ))
    }

    /// **This proof naming `stated`, the plane it was asked of, at `band`**,
    /// where the limbs read that plane from another origin (a search reads it
    /// at its pivot, `SplineImplicitPose::pivot`). The two stored frames are
    /// one but for the origin, and the origin read stands `s` off the stated
    /// plane, along its normal: certified here and not taken on a caller's
    /// word.
    ///
    /// **Where `s` is zero they are one plane**, and what was proved of the
    /// one is proved of the other, at the band it was proved at, which is
    /// `band`.
    ///
    /// **Where it is not**, the search proved the plane it read, at `band`
    /// padded by the shift, and what that says of the stated plane at `band`
    /// is shown limb by limb:
    ///
    /// - **Limb 2** bounds the distance at every point of the curve, from the
    ///   plane and from the wall. No point's distance from the plane moves by
    ///   more than `s`, and none from the wall at all. So its bound and `s`
    ///   together are within `band`'s zero, or nothing is said.
    /// - **Limb 1** rests on that. What it holds against a plane is a floor
    ///   of the distance at its samples ([`SsiCertificate::on_locus`]),
    ///   which bounds nothing. The floor and `s` are held to `band` too,
    ///   since the limb's verdict there is one of the certificate's.
    /// - **Limb 3** is read once more, of the stated plane, at the rung and
    ///   the pads that proved it
    ///   ([`certify::chart_tube_holds`](crate::ssi::certify::chart_tube_holds)):
    ///   the chain is one arc of the stated plane's section too. Its clearance
    ///   is of the plane's normal and the wall's partials, which the shift
    ///   leaves, and it was past the escalation of the band it was proved at,
    ///   which is asked to be no less than `band`'s.
    ///
    /// So the verdicts at `band` are those the search recorded at the wider
    /// one, each a residual that is zero or a clearance that is not, and its
    /// record is the record of this proof.
    ///
    /// The search padded its band by the shift that it worked out for itself
    /// (`Pivot::shift`), which let it decide on the plane it read. This is
    /// where the shift is charged to the plane that is named, from the two
    /// stored frames alone.
    ///
    /// `None` where any of it does not hold, for a proof whose first side is
    /// no plane, and for a known line's, which was read of the stated plane:
    /// the certificate then covers the plane that was read, and an edge on
    /// the stated one proves its own.
    pub(crate) fn naming(&self, stated: &Surface<f64>, band: Band) -> Option<Self> {
        let Proof {
            carrier,
            span,
            pair: [read, wall],
            band: proved_at,
            by:
                Prover::Charts {
                    limbs,
                    images,
                    extent,
                },
            recorded,
            ..
        } = &*self.0
        else {
            return None;
        };
        let height = height_between(read, stated)?;
        let shift = certified_hi(height.abs());
        let limbs = if shift == 0.0 && *proved_at == band {
            *limbs
        } else {
            let moved = |x: f64| {
                certified_hi(Interval::from_certified(x) + Interval::from_certified(shift))
            };
            let limbs = SsiCertificate {
                on_locus: limbs.on_locus.map(|limb| crate::ssi::OnLocus {
                    max: moved(limb.max),
                    ..limb
                }),
                hull_sup: moved(limbs.hull_sup),
                ..*limbs
            };
            let within = |x: f64| x <= band.zero();
            let (Some(chart), [pcurve]) = (wall.spline_chart(), &images[..]) else {
                return None;
            };
            let form = ImplicitForm::of(stated).ok()?;
            if !(limbs.on_locus.is_none_or(|limb| within(limb.max))
                && within(limbs.hull_sup)
                && band.escalate() <= proved_at.escalate()
                && chart_tube_holds(&self.net(), (chart, pcurve), &form, &limbs.tube, band))
            {
                return None;
            }
            limbs
        };
        let by = Prover::Charts {
            limbs,
            images: images.clone(),
            extent: *extent,
        };
        Some(Self::of(
            carrier.clone(),
            *span,
            [stated.clone(), wall.clone()],
            band,
            by,
            recorded.clone(),
        ))
    }

    /// **The certificate of a wall's row in a plane that the whole wall
    /// climbs through** (`ssi::known_line`): the row, over its whole
    /// domain, and how far the wall's points in the plane stand from it.
    ///
    /// # Errors
    ///
    /// The limbs' refusal.
    pub(crate) fn of_row(
        row: KnownLine,
        (wall, plane): (&geom::NurbsSurface<f64>, &geom::Frame<f64>),
        extent: geom_core::Lever<geom_core::Interval>,
        band: Band,
    ) -> Result<(Self, f64), SsiError> {
        let partner = Surface::Plane { frame: *plane };
        Self::of_line(row, (wall, partner), LineOn::Plane(*plane), extent, band)
    }

    /// **The certificate of a screw's wall's column on a cylinder about its
    /// axis** (`ssi::known_line`): the column, over its whole domain, and
    /// how far the wall's points on the cylinder stand from it.
    ///
    /// # Errors
    ///
    /// The limbs' refusal.
    pub(crate) fn of_column(
        column: KnownLine,
        (wall, net): (&geom::NurbsSurface<f64>, Arc<ScrewNet>),
        (cylinder, about): (&Surface<f64>, AboutAxis),
        extent: geom_core::Lever<geom_core::Interval>,
        band: Band,
    ) -> Result<(Self, f64), SsiError> {
        let on = LineOn::Cylinder { net, about };
        Self::of_line(column, (wall, cylinder.clone()), on, extent, band)
    }

    /// **The certificate of a line of `wall`'s chart that runs from a pole on
    /// `plane` and lies in it**, `across` below the sine that the wall crosses
    /// it at beside the line, and how far the wall's points in the plane there
    /// stand from it.
    ///
    /// # Errors
    ///
    /// The limbs' refusal.
    pub(crate) fn of_pole_line(
        line: KnownLine,
        (wall, (plane, across)): (&geom::NurbsSurface<f64>, (&geom::Frame<f64>, f64)),
        extent: geom_core::Lever<geom_core::Interval>,
        band: Band,
    ) -> Result<(Self, f64), SsiError> {
        let partner = Surface::Plane { frame: *plane };
        let image = line.image().map_err(|_| SsiError::UnsupportedCertificate {
            what: "a line of the wall's chart has no image over its own knots",
        })?;
        let on = LineOn::ThroughPole {
            plane: Flat::of(plane),
            across,
            images: vec![image],
        };
        Self::of_line(line, (wall, partner), on, extent, band)
    }

    /// The certificate of a known line of `wall` on `partner`, whose limbs
    /// read it as `on`.
    fn of_line(
        line: KnownLine,
        (wall, partner): (&geom::NurbsSurface<f64>, Surface<f64>),
        on: LineOn,
        extent: geom_core::Lever<geom_core::Interval>,
        band: Band,
    ) -> Result<(Self, f64), SsiError> {
        let carrier = Curve3::Nurbs(Arc::new(line.curve().clone()));
        let read = LineRead {
            line,
            wall: Arc::new(wall.clone()),
            on,
            extent,
        };
        let (proved, recorded) = k_stats::run_replayable(|| read.limbs(band));
        let (limbs, pad) = proved?;
        let pair = [partner, Surface::Nurbs(Arc::clone(&read.wall))];
        let span = fitted_span(&carrier);
        let by = Prover::Line {
            limbs,
            read: Arc::new(read),
        };
        let held = Self::of(carrier, span, pair, band, by, recorded);
        Ok((held, pad))
    }

    /// The clamped net the limbs were proved on: the carrier over its
    /// span, a loop's base opening.
    pub(crate) fn net(&self) -> Arc<NurbsCurve3<f64>> {
        net_over(&self.0.carrier, self.0.span)
    }

    /// **This certificate with its narrow rung asked** (C2): the carry is
    /// the reader of that rung, so the carry asks it
    /// (`ssi::certify::narrow_rung`), over the march's own box, extent and
    /// band. A search nobody carries, and an edge at rest, never pay for
    /// it. `None` for a certificate no ℝ³ march proved.
    pub(crate) fn narrowed(&self) -> Option<Narrowed> {
        let Proof {
            carrier,
            span,
            pair: [a, b],
            band,
            by,
            recorded,
            ..
        } = &*self.0;
        let &Prover::March { limbs, region } = by else {
            return None;
        };
        let SearchRegion { searched, extent } = region;
        let SsiTube::Spatial { radius, nodes, .. } = limbs.tube else {
            return None;
        };
        let net = self.net();
        let (narrow, chain) = narrow_rung(
            &net,
            (a, b),
            (searched, extent, *band),
            (radius, limbs.tube_boxes),
            nodes,
        );
        let limbs = SsiCertificate {
            tube: SsiTube::Spatial {
                radius,
                narrow: Some(narrow),
                nodes,
            },
            ..limbs
        };
        let locus = Self::of(
            carrier.clone(),
            *span,
            [a.clone(), b.clone()],
            *band,
            Prover::March { limbs, region },
            recorded.clone(),
        );
        Some(Narrowed { locus, net, chain })
    }

    /// The boxes of a wider tube than this certificate's, where limb 3
    /// proves one ([`crate::ssi::certify::wider_chain`]). `None` for a
    /// certificate no ℝ³ march proved.
    pub(crate) fn wider_tube(&self) -> Option<Vec<crate::ssi::enclose::Box3>> {
        let Proof {
            pair: [a, b],
            band,
            by: Prover::March { limbs, region },
            ..
        } = &*self.0
        else {
            return None;
        };
        let SsiTube::Spatial { radius, nodes, .. } = limbs.tube else {
            return None;
        };
        crate::ssi::certify::wider_chain(
            &self.net(),
            (a, b),
            (region.searched, *band),
            (radius, nodes),
        )
        .map(|(_, chain)| chain)
    }
}

/// **A march's certificate with its narrow rung asked, and the chain that
/// rung was proved over**, for the carry to read without deriving it again.
/// Made only by [`LocusCertificate::narrowed`], which proves the rung on the
/// certificate's own net and pair and keeps the chain that proof read, so
/// the chain is that branch's and no other's; its fields are private, so none
/// can be put together with another's. Its reader checks the count that the
/// certificate recorded.
#[derive(Debug)]
pub(crate) struct Narrowed {
    locus: LocusCertificate<f64>,
    net: Arc<NurbsCurve3<f64>>,
    chain: Option<Vec<ChainBox<f64>>>,
}

impl Narrowed {
    /// The certificate, its narrow rung in its tube.
    pub(crate) fn locus(&self) -> &LocusCertificate<f64> {
        &self.locus
    }

    /// The net the limbs and both chains were proved on.
    pub(crate) fn net(&self) -> &NurbsCurve3<f64> {
        &self.net
    }

    /// The narrow rung's chain; `None` where no rung narrower than the
    /// tube's proved, so that the tube's chain is the narrow one too.
    pub(crate) fn chain(&self) -> Option<&[ChainBox<f64>]> {
        self.chain.as_deref()
    }

    /// The certificate alone.
    pub(crate) fn into_locus(self) -> LocusCertificate<f64> {
        self.locus
    }
}

/// The whole span of a fitted carrier: a net's domain, a loop's base turn.
pub(crate) fn fitted_span(carrier: &Curve3<f64>) -> (f64, f64) {
    match carrier {
        Curve3::Periodic(p) => p.base_span(),
        Curve3::Nurbs(net) => net.domain(),
        _ => unreachable!("a search's carrier is a fitted spline (C1 rung 3)"),
    }
}

/// A search's fitted `carrier` as a clamped net over `span`, cut as the
/// edge door cuts it ([`reading_of`]).
pub(crate) fn net_over(carrier: &Curve3<f64>, span: (f64, f64)) -> Arc<NurbsCurve3<f64>> {
    let view = reading_of(carrier, span)
        .unwrap_or_else(|e| unreachable!("a search's carrier over its own span: {e}"));
    match view.as_ref().unwrap_or(carrier) {
        Curve3::Nurbs(net) => Arc::clone(net),
        _ => unreachable!("a search's carrier is a fitted spline (C1 rung 3)"),
    }
}

#[cfg(test)]
impl<T: Real> LocusCertificate<T> {
    /// **A row's stand-in**: a certificate of `carrier` over `span`
    /// between `pair` at `band` that no limbs ran for, for a row on what a
    /// certificate covers. The door's where `limbs` is `None`, a march's
    /// that left them otherwise.
    pub(crate) fn stand_in(
        carrier: Curve3<T>,
        span: (T, T),
        pair: [&Surface<T>; 2],
        band: Band,
        limbs: Option<SsiCertificate>,
    ) -> Self {
        let door = Prover::Door {
            off: [crate::OffBy::Pass; 2],
        };
        let by = limbs.map_or(door, |limbs| Prover::March {
            limbs,
            region: SearchRegion {
                searched: Box3::around(geom_core::Point3::origin(), 1.0),
                extent: 1.0,
            },
        });
        let pair = pair.map(Surface::clone);
        Self::of(carrier, span, pair, band, by, Replayable::default())
    }

    /// [`Self::stand_in`] of a chart search's proof, which `limbs` stand
    /// for; it holds no image.
    pub(crate) fn chart_stand_in(
        carrier: Curve3<T>,
        span: (T, T),
        pair: [&Surface<T>; 2],
        band: Band,
        limbs: SsiCertificate,
    ) -> Self {
        let by = Prover::Charts {
            limbs,
            images: Vec::new(),
            extent: T::one(),
        };
        let pair = pair.map(Surface::clone);
        Self::of(carrier, span, pair, band, by, Replayable::default())
    }
}

/// Which certificate [`read_or_derive`] is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Certified {
    /// An edge's locus certificate (check 6).
    Locus,
    /// A pcurve row's certificate.
    Row,
    /// An edge's contact ([`crate::contact_certificate`]).
    Contact,
}

/// **How often each certificate was read and derived on this thread**,
/// at [`read_or_derive`], in a test build: the witness a row reads to tell
/// that the doors read what they keep (`(reads, derivations)` per
/// [`Certified`]).
#[cfg(any(test, feature = "read-pins-testing"))]
pub mod counts {
    use super::Certified;
    use core::cell::Cell;

    std::thread_local! {
        static COUNTS: Cell<[(u64, u64); 3]> = const { Cell::new([(0, 0); 3]) };
    }

    pub(super) fn tally(kind: Certified, read: bool) {
        COUNTS.with(|c| {
            let mut all = c.get();
            let slot = &mut all[kind as usize];
            if read {
                slot.0 += 1;
            } else {
                slot.1 += 1;
            }
            c.set(all);
        });
    }

    /// This thread's `(reads, derivations)` of `kind` so far.
    #[must_use]
    pub fn of(kind: Certified) -> (u64, u64) {
        COUNTS.with(|c| c.get()[kind as usize])
    }
}

/// A certificate a reader's comparison found: it, the decisions its
/// proof recorded, and, for one many readers share, whether the pin has
/// proved it.
pub(crate) struct Held<'a, R> {
    certificate: R,
    recorded: &'a Replayable,
    #[cfg(any(test, feature = "read-pins-testing"))]
    proved_again: Option<&'a ProvedAgain>,
}

impl<'a, R> Held<'a, R> {
    /// A certificate its one reader holds, which the pin derives again at
    /// each read.
    pub(crate) fn own(certificate: R, recorded: &'a Replayable) -> Self {
        Self {
            certificate,
            recorded,
            #[cfg(any(test, feature = "read-pins-testing"))]
            proved_again: None,
        }
    }
}

impl<'a, T: Real> Held<'a, LocusCertificate<T>> {
    /// A locus certificate, one proof every piece of its curve reads,
    /// which the pin proves again once.
    fn locus(certificate: &'a LocusCertificate<T>) -> Self {
        Self {
            certificate: certificate.clone(),
            recorded: &certificate.0.recorded,
            #[cfg(any(test, feature = "read-pins-testing"))]
            proved_again: Some(&certificate.0.proved_again),
        }
    }
}

/// **The one a reader reads** of the certificates its comparison found, in
/// the order it is read, each beside what the reader has of it: the first
/// whose record can be replayed in this scope ([`Replayable::here`]). A
/// record that does not state here what its derivation would (one taken in
/// a check scope, read in a choice scope) is no read.
fn first_read<'a, R: 'a, X>(
    held: impl IntoIterator<Item = (Held<'a, R>, X)>,
) -> Option<(Held<'a, R>, k_stats::Recorded, X)> {
    held.into_iter()
        .find_map(|(held, beside)| held.recorded.here().map(|here| (held, here, beside)))
}

/// **A certificate read by its support, or derived** (module docs): the
/// one rule for every kind.
///
/// `held` is what a reader's comparison found, in the order it is read.
/// The one it reads ([`first_read`]) is returned, and its record is
/// replayed in the derivation's place ([`k_stats::replay_or_prove`]), so
/// the frame holds exactly what the proof it rests on left. Where there is
/// none, `derive` runs, and records its decisions where the caller's go.
///
/// In a test build a certificate that is read is derived `again`,
/// detached from the decision record: `again` says what is amiss, and
/// the decisions must be the same.
///
/// # Errors
///
/// `derive`'s, where nothing is read.
///
/// # Panics
///
/// In a test build, where the certificate derived again refuses, does
/// not agree with the held one, or records other decisions: a door read
/// a certificate its support does not give.
#[cfg_attr(not(any(test, feature = "read-pins-testing")), allow(unused_variables))]
pub(crate) fn read_or_derive<'a, R: 'a, E>(
    kind: Certified,
    held: impl IntoIterator<Item = Held<'a, R>>,
    derive: impl FnOnce() -> Result<R, E>,
    again: impl FnOnce(&R) -> Option<String>,
) -> Result<R, E> {
    let read = first_read(held.into_iter().map(|held| (held, ())));
    #[cfg(any(test, feature = "read-pins-testing"))]
    counts::tally(kind, read.is_some());
    let Some((held, here, ())) = read else {
        return derive();
    };
    #[cfg(any(test, feature = "read-pins-testing"))]
    if held.proved_again.is_some_and(|once| once.0.get().is_some()) {
        k_stats::relog(&here);
        held.recorded.charge();
        return Ok(held.certificate);
    }
    // What is held of the proof is that nothing is amiss with it.
    k_stats::replay_or_prove(
        Some((None, held.recorded)),
        || again(&held.certificate),
        |_, amiss| {
            assert!(
                amiss.is_none(),
                "a certificate read by its support differs from the one derived again: {amiss:?}"
            );
            true
        },
    );
    #[cfg(any(test, feature = "read-pins-testing"))]
    if let Some(once) = held.proved_again {
        once.0.get_or_init(|| ());
    }
    Ok(held.certificate)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::sync::Arc;

    use geom::{Curve3, NurbsCurve3, NurbsSurface, PeriodicNurbs3, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Interval, Point3, Real, Sym, Vec3};

    use super::{
        Box3, Certified, ImplicitForm, Lane, LocusCertificate, Prover, chart_tube_holds, counts,
        sides,
    };
    use crate::certify::NurbsLane;
    use crate::edge_nurbs::{PlaneNurbsRefusal, Run};
    use crate::ssi::{SsiCertificate, SsiOperand, SsiTube};

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    fn plane(z: f64) -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
        }
    }

    fn cylinder(radius: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        }
    }

    fn net() -> Curve3<f64> {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let points = vec![Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0)];
        Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(kv, points, vec![1.0, 1.0]).unwrap(),
        ))
    }

    fn circle(r: f64) -> Curve3<f64> {
        Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        )
    }

    /// **Limb 2's distances go with their surfaces, whichever is asked
    /// first** ([`LocusCertificate::off_in_order`]), and a search's one
    /// number, the wider of its two, bounds each. Red if the pair asked the
    /// other way round reads them as held, or if a search's hands on none.
    #[test]
    fn a_distance_is_read_against_its_own_surface() {
        let (p, c) = (plane(0.0), cylinder(1.0));
        let by = |x: f64| crate::OffBy::enclosed(Interval::from_bounds(0.0, x));
        let (near, far) = (by(1e-10), by(6e-10));
        let pair = [p.clone(), c.clone()];
        let held = LocusCertificate::of(
            net(),
            (0.0, 1.0),
            pair,
            band(),
            Prover::Door { off: [near, far] },
            geom_core::k_stats::Replayable::default(),
        );
        assert_eq!(held.off_in_order([&p, &c]), [near, far], "as held");
        assert_eq!(held.off_in_order([&c, &p]), [far, near], "turned");

        let limbs = SsiCertificate {
            on_locus: None,
            hull_sup: 6e-10,
            tube: SsiTube::Spatial {
                radius: 1.0,
                narrow: None,
                nodes: [None; 2],
            },
            tube_transversality: 1.0,
            tube_boxes: 1,
        };
        let searched = LocusCertificate::stand_in(net(), (0.0, 1.0), [&p, &c], band(), Some(limbs));
        assert_eq!(searched.off_in_order([&p, &c]), [far; 2], "a search's");
    }

    /// A loop of eight knots about the z axis.
    fn a_loop() -> PeriodicNurbs3<f64> {
        let points: Vec<_> = (0..8)
            .map(|i| {
                let a = f64::from(i) * core::f64::consts::FRAC_PI_4;
                Point3::new(a.cos(), a.sin(), 0.1 * (2.0 * a).sin())
            })
            .collect();
        PeriodicNurbs3::interpolate(&points).unwrap()
    }

    /// `1` less an ulp, and `1` plus one.
    fn beside_one() -> (f64, f64) {
        let bits = 1.0_f64.to_bits();
        (f64::from_bits(bits - 1), f64::from_bits(bits + 1))
    }

    /// **What no clamped view is cut over is no piece of a loop**: an
    /// interval reversed, empty, longer than a turn, or a turn and an ulp
    /// is not covered, though it lies in the two turns a view is cut from,
    /// and a whole turn begun anywhere in the base turn is, on the loop and
    /// on it run back: covered is what the view's own cut admits. A net's
    /// certificate refuses an interval reversed or empty the same. Red
    /// under a containment read off the ends alone.
    #[test]
    fn an_interval_no_view_is_cut_over_is_not_covered() {
        let (p, c) = (plane(0.0), cylinder(1.0));
        let ring = Curve3::Periodic(Arc::new(a_loop()));
        let back = ring.reversed();
        let (b0, b1) = a_loop().base_span();
        let period = a_loop().period();
        let held = LocusCertificate::stand_in(ring.clone(), (b0, b1), [&p, &c], band(), None);
        let at = |share: f64| b0 + share * period;
        for (span, covered) in [
            ((at(0.25), at(0.25) + period), true),
            ((b0, b1), true),
            ((at(0.5), at(1.25)), true),
            ((at(0.25), at(1.65)), false),
            ((at(0.25), (at(0.25) + period).next_up()), false),
            ((at(0.75), at(0.25)), false),
            ((at(0.5), at(0.5)), false),
        ] {
            for (curve, span) in [(&ring, span), (&back, (-span.1, -span.0))] {
                assert_eq!(held.covers_curve(curve, span), covered, "{span:?}");
                let view = curve.clamped_net(span).expect("a loop has a view");
                assert_eq!(view.is_ok(), covered, "the view over {span:?}");
            }
        }
        let held = LocusCertificate::stand_in(net(), (0.0, 1.0), [&p, &c], band(), None);
        for span in [(0.75, 0.25), (0.5, 0.5)] {
            assert!(!held.covers_curve(&net(), span), "a net over {span:?}");
        }
    }

    /// **A curve run back twice is the curve, bit for bit, but for a knot
    /// stored `-0.0`**, which comes back `0.0`: one value and other bits,
    /// so its certificate is not read. Red under a reversal that rounds.
    #[test]
    fn a_curve_run_back_twice_is_itself_but_for_a_negative_zero_knot() {
        let twice = |c: &Curve3<f64>| c.reversed().reversed();
        let plain = net();
        assert!(twice(&plain).same_content_by(&plain, f64::same_value));
        let kv = KnotVector::clamped(vec![-0.0, -0.0, 1.0, 1.0], 1).unwrap();
        let points = vec![Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0)];
        let signed = Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(kv, points, vec![1.0, 1.0]).unwrap(),
        ));
        let again = twice(&signed);
        assert!(again.same_content(&signed), "one value");
        assert!(
            !again.same_content_by(&signed, f64::same_value),
            "not its bits"
        );
    }

    /// **A certificate covers its own support, and misses each changed
    /// input**: the same support reads, and so do a twin allocation of its
    /// net and the pair in its other order; each input changed alone
    /// misses — a control point, a closed form's radius, a surface's
    /// scalar, one of the two surfaces named twice, the band. Red under a
    /// comparison that leaves out an input the limbs read, or one that
    /// takes a twin allocation for another curve.
    #[test]
    fn a_certificate_covers_its_own_support_and_misses_each_changed_input() {
        let (p, c) = (plane(0.0), cylinder(1.0));
        let params = (0.0, 1.0);
        let spline = net();
        let held = LocusCertificate::stand_in(spline.clone(), params, [&p, &c], band(), None);
        let asked = |curve: &Curve3<f64>, pair, band| held.covers(curve, params, pair, band);
        assert!(asked(&spline, [&p, &c], band()), "its own support");
        assert!(asked(&spline, [&c, &p], band()), "the pair's other order");
        assert!(asked(&net(), [&p, &c], band()), "a twin allocation");
        let other = {
            let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let points = vec![Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 1e-12)];
            Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(kv, points, vec![1.0, 1.0]).unwrap(),
            ))
        };
        assert!(!asked(&other, [&p, &c], band()), "another net");
        let off = plane(1e-15);
        assert!(!asked(&spline, [&off, &c], band()), "a surface's scalar");
        for twice in [&p, &c] {
            assert!(!asked(&spline, [twice, twice], band()), "one surface twice");
        }
        let wider = Band::new(1e-9, 2e-8).unwrap();
        assert!(!asked(&spline, [&p, &c], wider), "the band");
        let round = LocusCertificate::stand_in(circle(1.0), params, [&p, &c], band(), None);
        assert!(
            round.covers(&circle(1.0), params, [&p, &c], band()),
            "a closed form's own"
        );
        assert!(
            !round.covers(&circle(beside_one().1), params, [&p, &c], band()),
            "a closed form's radius"
        );
    }

    /// **A certificate's text does not say whether the pin has proved it
    /// again**: a reader compares a held one with one derived again by
    /// their text, and the mark is no part of what either certifies. Red
    /// where the mark's text is its cell's.
    #[test]
    fn a_certificates_text_does_not_hold_the_pins_mark() {
        let held = LocusCertificate::stand_in(
            net(),
            (0.0, 1.0),
            [&plane(0.0), &cylinder(1.0)],
            band(),
            None,
        );
        let before = format!("{held:?}");
        held.0.proved_again.0.set(()).unwrap();
        assert_eq!(format!("{held:?}"), before);
    }

    /// **A certificate covers any piece of the span it was proved over and
    /// nothing outside it**: a middle piece, a piece sharing an end and one
    /// an ulp inside read; an end an ulp outside, either way, and an end
    /// that is no number do not. Over a box the interval's outer ends
    /// decide: a piece whose end's box reaches past the span's own misses,
    /// though the box's middle is inside. Red under a containment read off
    /// either end alone, off a box's middle, or left out.
    #[test]
    fn a_certificate_covers_a_piece_of_its_span_and_nothing_past_it() {
        let (p, c, spline) = (plane(0.0), cylinder(1.0), net());
        let (below, above) = beside_one();
        let over = |span| LocusCertificate::stand_in(spline.clone(), span, [&p, &c], band(), None);
        let whole = over((0.0, 1.0));
        for piece in [(0.25, 0.75), (0.0, 0.5), (0.5, 1.0), (0.0, below)] {
            assert!(whole.covers_curve(&spline, piece), "{piece:?}");
        }
        let part = over((0.25, below));
        for outside in [
            (0.25, 1.0),
            (0.0, 0.5),
            (0.25_f64.next_down(), 0.5),
            (0.0, 1.0),
            (0.5, f64::NAN),
            (f64::NAN, 0.5),
        ] {
            assert!(!part.covers_curve(&spline, outside), "{outside:?}");
        }
        assert!(!whole.covers_curve(&spline, (0.5, above)), "an ulp past");

        let boxed = spline.fixture_at::<Interval>(geom_core::lift::Embed);
        let at = |s: &Surface<f64>| s.fixture_at::<Interval>(geom_core::lift::Embed);
        let point = Interval::from_f64;
        let held = LocusCertificate::stand_in(
            boxed.clone(),
            (point(0.0), Interval::from_bounds(0.75, 0.8)),
            [&at(&p), &at(&c)],
            band(),
            None,
        );
        let ends_at = |hi: Interval| held.covers_curve(&boxed, (point(0.5), hi));
        assert!(ends_at(Interval::from_bounds(0.7, 0.8)), "to its outer end");
        assert!(
            !ends_at(Interval::from_bounds(0.7, 0.8_f64.next_up())),
            "a box reaching an ulp past the proved span's"
        );
    }

    /// **A curve that only looks the same reads nothing**: the net cut to
    /// a piece, and a loop's base opening stored as a net, trace the same
    /// points over the same parameters and are other nets, so neither
    /// reads the whole's certificate, and the loop does not read its
    /// opening's. Red under a comparison by evaluation, or one that reads a
    /// loop as its clamped view.
    #[test]
    fn a_curve_that_only_traces_the_same_points_reads_nothing() {
        let (p, c, spline) = (plane(0.0), cylinder(1.0), net());
        let Curve3::Nurbs(n) = &spline else {
            unreachable!("a net")
        };
        let cut = Curve3::Nurbs(Arc::new(n.split_at(0.5).unwrap().0));
        assert!((cut.eval(0.25) - spline.eval(0.25)).norm() < 1e-15);
        let held = LocusCertificate::stand_in(spline, (0.0, 1.0), [&p, &c], band(), None);
        assert!(!held.covers_curve(&cut, (0.0, 0.5)), "the cut net");

        let ring = a_loop();
        let turn = ring.base_span();
        let opening = Curve3::Nurbs(Arc::new(ring.base_opening()));
        let ring = Curve3::Periodic(Arc::new(ring));
        let of = |curve: &Curve3<f64>| {
            LocusCertificate::stand_in(curve.clone(), turn, [&p, &c], band(), None)
        };
        assert!(!of(&ring).covers_curve(&opening, turn), "a loop's opening");
        assert!(!of(&opening).covers_curve(&ring, turn), "an opening's loop");
    }

    /// **A curve run back is the same curve**, of every kind: one run
    /// back reads over the negated interval, either one's certificate the
    /// other's, and over the interval un-negated it does not; a piece past
    /// the proved span misses run back as it does forward. Red under a
    /// reversal compared without the interval's, or an interval negated
    /// without its ends exchanged.
    #[test]
    fn a_curve_run_back_reads_over_the_negated_interval_alone() {
        let (p, c) = (plane(0.0), cylinder(1.0));
        let frame = || geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let size = geom_core::Size::fixture;
        let mut kinds = Vec::new();
        for curve in [
            net(),
            Curve3::Periodic(Arc::new(a_loop())),
            Curve3::line(
                Point3::new(0.0, 1.0, 0.5),
                geom::stated_direction(Vec3::unit_x()),
            ),
            circle(1.0),
            Curve3::Ellipse(geom::Ellipse::new(frame(), size(2.0), size(1.0))),
            Curve3::Spiric {
                frame: frame(),
                ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
                offset: 0.75,
            },
        ] {
            let kind = curve.kind();
            kinds.push(kind);
            let b0 = match &curve {
                Curve3::Periodic(turn) => turn.base_span().0,
                _ => 0.0,
            };
            let (span, piece) = ((b0, b0 + 0.75), (b0 + 0.25, b0 + 0.5));
            let back = curve.reversed();
            let neg = |(a, b): (f64, f64)| (-b, -a);
            let forth = LocusCertificate::stand_in(curve.clone(), span, [&p, &c], band(), None);
            let from_back =
                LocusCertificate::stand_in(back.clone(), neg(span), [&p, &c], band(), None);
            assert!(forth.covers_curve(&back, neg(piece)), "{kind:?}: run back");
            assert!(
                from_back.covers_curve(&curve, piece),
                "{kind:?}: run back twice"
            );
            assert!(
                !forth.covers_curve(&back, piece),
                "{kind:?}: the interval not negated"
            );
            let past = (piece.0, span.1.next_up());
            assert!(!forth.covers_curve(&curve, past), "{kind:?}: past the end");
            assert!(
                !forth.covers_curve(&back, neg(past)),
                "{kind:?}: past it, run back"
            );
        }
        kinds.dedup();
        assert_eq!(kinds.len(), 6, "one row a kind: {kinds:?}");
    }

    /// **A loop's certificate over its base turn covers a view past the
    /// turn at `f64` and not over a box**: at `f64` an interval that
    /// starts in the base turn and ends in the next reads, and one past
    /// the two turns a view is cut from does not; over a box the same
    /// interval misses, and one inside the turn reads. A certificate over
    /// part of the turn covers that part alone at either. Red under a
    /// whole-turn reading at an enclosure, whose view past the turn stands
    /// on other knots, and under one of a part of the turn.
    #[test]
    fn a_loops_certificate_covers_past_its_turn_at_f64_alone() {
        fn rows<T: geom_core::CertifiedBounds>(past_the_turn: bool) {
            let ring = Curve3::Periodic(Arc::new(a_loop())).fixture_at::<T>(geom_core::lift::Embed);
            let Curve3::Periodic(turn) = &ring else {
                unreachable!("a loop")
            };
            let at = |s: &Surface<f64>| s.fixture_at::<T>(geom_core::lift::Embed);
            let (p, c) = (at(&plane(0.0)), at(&cylinder(1.0)));
            let (b0, b1) = a_loop().base_span();
            let t = |share: f64| T::from_f64(b0 + share * (b1 - b0));
            let held =
                |span| LocusCertificate::stand_in(ring.clone(), span, [&p, &c], band(), None);
            let whole = held(turn.base_span_in());
            assert!(whole.covers_curve(&ring, (t(0.25), t(0.75))), "in the turn");
            assert_eq!(
                whole.covers_curve(&ring, (t(0.5), t(1.25))),
                past_the_turn,
                "past the turn"
            );
            assert!(
                !whole.covers_curve(&ring, (t(1.5), t(2.25))),
                "past the two turns a view is cut from"
            );
            let part = held((t(0.0), t(0.75)));
            assert!(part.covers_curve(&ring, (t(0.25), t(0.5))), "in the part");
            assert!(
                !part.covers_curve(&ring, (t(0.5), t(1.0))),
                "past the part, in the turn"
            );
            assert!(
                !held((t(0.5), t(1.25))).covers_curve(&ring, (t(0.5), t(1.5))),
                "past a part astride the turn"
            );
            assert_eq!(
                held((t(0.5), t(1.25))).covers_curve(&ring, (t(0.75), t(1.125))),
                past_the_turn,
                "a piece of a part astride the turn"
            );
        }
        rows::<f64>(true);
        rows::<Interval>(false);
    }

    /// **An edge between a cone and another surface does not read a
    /// search's certificate**, whose limb 2 reads the double cone, and
    /// reads one its own door proved on the nappe; the curve itself is
    /// covered by either. Red without the exception.
    #[test]
    fn a_searchs_certificate_against_a_cone_covers_no_edge() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        let (c, spline, span) = (cylinder(1.0), net(), (0.0, 1.0));
        let limbs = SsiCertificate {
            on_locus: None,
            hull_sup: 0.0,
            tube: SsiTube::Spatial {
                radius: 0.1,
                narrow: None,
                nodes: [None; 2],
            },
            tube_transversality: 1.0,
            tube_boxes: 1,
        };
        for (pair, by, edge) in [
            ([&cone, &c], Some(limbs), false),
            ([&c, &cone], Some(limbs), false),
            ([&cone, &c], None, true),
            ([&c, &plane(0.0)], Some(limbs), true),
        ] {
            let held = LocusCertificate::stand_in(spline.clone(), span, pair, band(), by);
            assert_eq!(held.covers(&spline, span, pair, band()), edge, "{pair:?}");
            assert!(held.covers_curve(&spline, span), "the curve");
        }
    }

    /// **A marched certificate holds the region its search used**: the
    /// box searched and the extent its constructor was handed, each apart from
    /// what the curve alone would give, kept through the narrow rung, and
    /// enough to run the proof again to the same numbers. The curve is a
    /// ruling, whose tube is a few boxes. Red under another extent stored
    /// or read, and under another box stored.
    #[test]
    fn a_marched_certificate_holds_its_searchs_box_and_extent() {
        let upright = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
        };
        let rod = cylinder(1.0);
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ends = [-0.25, 0.25].map(|z| Point3::new(1.0, 0.0, z));
        let ruling = NurbsCurve3::new(kv, ends.to_vec(), vec![1.0, 1.0]).unwrap();
        let (searched, extent) = (Box3::around(Point3::new(0.875, 0.0, 0.125), 0.5), 0.4);
        let lane = Lane::Spatial {
            pair: (&upright, &rod),
            searched,
        };
        let marched =
            LocusCertificate::searched(Curve3::Nurbs(Arc::new(ruling)), lane, extent, band())
                .map_err(|refused| refused.error)
                .unwrap();
        for held in [&marched, marched.narrowed().unwrap().locus()] {
            let Prover::March { region, .. } = held.0.by else {
                panic!("a march's");
            };
            assert_eq!(region.extent, extent);
            assert_eq!(format!("{:?}", region.searched), format!("{searched:?}"));
        }
        let Prover::March { limbs, region } = marched.0.by else {
            panic!("a march's");
        };
        let read = Curve3::Nurbs(marched.net());
        let again = marched.limbs_over(&region, &read);
        assert_eq!(
            format!("{:?}", again.unwrap()),
            format!("{limbs:?}"),
            "the proof run again over the held region"
        );
    }

    /// The bilinear sheet on `corners`, `u` first.
    fn sheet(corners: [Point3<f64>; 4]) -> Surface<f64> {
        let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let [a, b, c, d] = corners;
        let net = NurbsSurface::new(kv(), kv(), vec![a, b, c, d], vec![1.0; 4]).unwrap();
        Surface::Nurbs(Arc::new(net))
    }

    /// The saddle `(u, v, 2uv)` with its far corner lifted by `off`.
    fn saddle(off: f64) -> Surface<f64> {
        sheet([
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 2.0 + off),
        ])
    }

    /// The plane `y = 1/2`, which cuts [`saddle`]`(0)` in [`cut`].
    fn upright() -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.5, 0.0), Vec3::unit_y(), Vec3::unit_x()),
        }
    }

    fn segment(a: Point3<f64>, b: Point3<f64>) -> Curve3<f64> {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(kv, vec![a, b], vec![1.0, 1.0]).unwrap(),
        ))
    }

    /// The segment `(t, 1/2, t)`.
    fn cut() -> Curve3<f64> {
        segment(Point3::new(0.0, 0.5, 0.0), Point3::new(1.0, 0.5, 1.0))
    }

    /// An edge's certificate at the door, as `certify::run_checks` asks it.
    fn at_the_door(
        held: &[&LocusCertificate<f64>],
        carrier: &Curve3<f64>,
        params: (f64, f64),
        pair: [&Surface<f64>; 2],
        band: Band,
    ) -> Result<LocusCertificate<f64>, PlaneNurbsRefusal> {
        let extent = crate::edge_extent_inf(carrier, params.0, params.1);
        let lane = NurbsLane::certified();
        LocusCertificate::of_spline_edge(held, (carrier, carrier), params, pair, extent, band, lane)
    }

    /// `(reads, derivations)` of the locus certificates `ask` made.
    fn asked<R>(ask: impl FnOnce() -> R) -> (R, (u64, u64)) {
        let (r0, d0) = counts::of(Certified::Locus);
        let out = ask();
        let (r1, d1) = counts::of(Certified::Locus);
        (out, (r1 - r0, d1 - d0))
    }

    /// **One proof on a spline wall serves every piece of its net, and no
    /// changed input**: the door proves the whole net from a quarter of it,
    /// and an edge on another quarter, on the net run back, on twin
    /// allocations of the net and the wall and with its pair in the other
    /// order reads that proof; the wall's control, the partner, the net or
    /// the band changed derives its own. Red under a proof of the piece
    /// alone or levered by it, a comparison by address, and one that leaves
    /// out an input the limbs read.
    #[test]
    fn one_proof_on_a_spline_wall_serves_every_piece_of_its_net() {
        let (wall, plane) = (saddle(0.0), upright());
        let (first, count) =
            asked(|| at_the_door(&[], &cut(), (0.25, 0.5), [&plane, &wall], band()));
        let first = first.unwrap();
        assert_eq!((first.span(), count), ((0.0, 1.0), (0, 1)));
        let last = at_the_door(&[], &cut(), (0.9, 1.0), [&plane, &wall], band()).unwrap();
        assert_eq!(
            format!("{:?}", first.0.by),
            format!("{:?}", last.0.by),
            "a proof is of the net, whichever piece asks for it"
        );
        let read = |curve: &Curve3<f64>, params, pair, band| {
            let (got, count) = asked(|| at_the_door(&[&first], curve, params, pair, band));
            got.unwrap_or_else(|e| panic!("{params:?}: {e:?}"));
            count
        };
        let (fwd, back) = (cut(), cut().reversed());
        let (twin, bent) = (saddle(0.0), saddle(1e-12));
        for (curve, params, pair) in [
            (&fwd, (0.5, 0.75), [&plane, &wall]),
            (&back, (-0.9, -0.6), [&plane, &wall]),
            (&fwd, (0.0, 1.0), [&twin, &plane]),
        ] {
            assert_eq!(read(curve, params, pair, band()), (1, 0), "{params:?}");
        }
        // Each moved by less than the band, so the edge still certifies.
        let near = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.5 + 1e-12, 0.0),
                Vec3::unit_y(),
                Vec3::unit_x(),
            ),
        };
        let other = segment(Point3::new(0.0, 0.5, 1e-12), Point3::new(1.0, 0.5, 1.0));
        let wider = Band::new(1e-9, 2e-8).unwrap();
        for (what, curve, pair, band) in [
            ("the wall", &fwd, [&plane, &bent], band()),
            ("the partner", &fwd, [&near, &wall], band()),
            ("the net", &other, [&plane, &wall], band()),
            ("the band", &fwd, [&plane, &wall], wider),
        ] {
            assert_eq!(read(curve, (0.5, 0.75), pair, band), (0, 1), "{what}");
        }
    }

    /// **A held proof's images are its own pair's**: two charts, a wall
    /// `(u, v, 2uv + v)` and the flat sheet that cuts it along
    /// `(t, 1/2, t + 1/2)`, held in one order and asked in the other. The
    /// angle closes along the cut, so an edge at its far end, a little
    /// longer than the band's far end, crosses or does not by its sine there,
    /// which the wall's image read as the flat sheet's misplaces. Red where
    /// the images are paired in the asker's order.
    #[test]
    fn a_proof_held_in_the_other_order_is_read_through_its_own_images() {
        let at = Point3::new;
        let wall = sheet([
            at(0.0, 0.0, 0.0),
            at(0.0, 1.0, 1.0),
            at(1.0, 0.0, 0.0),
            at(1.0, 1.0, 3.0),
        ]);
        let flat = sheet([
            at(-1.0, 0.5, 0.0),
            at(-1.0, 0.5, 2.0),
            at(2.0, 0.5, 0.0),
            at(2.0, 0.5, 2.0),
        ]);
        let cut = segment(at(0.0, 0.5, 0.5), at(1.0, 0.5, 1.5));
        let whole = at_the_door(&[], &cut, (0.0, 1.0), [&flat, &wall], band()).unwrap();
        let read = |params, pair| {
            let (got, count) = asked(|| at_the_door(&[&whole], &cut, params, pair, band()));
            // A crossing refused is refused before the proof is read.
            assert_eq!(count, (u64::from(got.is_ok()), 0), "{params:?}: {got:?}");
            got.is_ok()
        };
        let mut crossed = Vec::new();
        for s in [1.05, 1.3, 1.6, 2.0, 3.0] {
            let params = (1.0 - s * band().escalate(), 1.0);
            let held = read(params, [&flat, &wall]);
            assert_eq!(read(params, [&wall, &flat]), held, "{s}");
            crossed.push(held);
        }
        assert!(
            crossed.contains(&true) && crossed.contains(&false),
            "{crossed:?}"
        );
        assert!(read((0.5, 1.0), [&wall, &flat]));
    }

    /// **A loop's proof made at the door is the loop's**: on the wall the
    /// loop sweeps along `z`, cut by the plane `z = 0`, the edge once round
    /// it proves its turn, and an edge across the turn, one on the loop run
    /// back and one on the loop's twin read that proof. The door reads a loop
    /// through a clamped view, and a proof that kept the view in place of
    /// the loop would cover none of these: red under one that does.
    #[test]
    fn a_loops_proof_made_at_the_door_serves_every_turn_of_it() {
        let points: Vec<_> = (0..8)
            .map(|i| {
                let a = f64::from(i) * core::f64::consts::FRAC_PI_4;
                Point3::new(a.cos(), a.sin(), 0.0)
            })
            .collect();
        let ring = || {
            let ring = PeriodicNurbs3::interpolate(&points).unwrap();
            Curve3::Periodic(Arc::new(ring))
        };
        let (ring, twin) = (ring(), ring());
        let Curve3::Periodic(turn) = &ring else {
            unreachable!("a loop");
        };
        let (b0, b1) = turn.base_span();
        let view = super::net_over(&ring, (b0, b1));
        let swept = view
            .control()
            .iter()
            .flat_map(|p| [-1.0, 1.0].map(|z| Point3::new(p.x, p.y, z)));
        let wall = Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                view.knot_values().clone(),
                KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                swept.collect(),
                vec![1.0; 2 * view.control().len()],
            )
            .unwrap(),
        ));
        let flat = plane(0.0);
        let ask = |held: &[&LocusCertificate<f64>], curve: &Curve3<f64>, params: (f64, f64)| {
            let read = super::reading_of(curve, params).unwrap();
            let read = read.as_ref().unwrap_or(curve);
            let extent = crate::edge_extent_inf(read, params.0, params.1);
            asked(|| {
                LocusCertificate::of_spline_edge(
                    held,
                    (curve, read),
                    params,
                    [&flat, &wall],
                    extent,
                    band(),
                    NurbsLane::certified(),
                )
                .unwrap_or_else(|e| panic!("{params:?}: {e:?}"))
            })
        };
        let t = |share: f64| b0 + share * (b1 - b0);
        let (made, count) = ask(&[], &ring, (b0, b1));
        assert_eq!((made.span(), count), ((b0, b1), (0, 1)));
        for (curve, params) in [
            (&ring, (t(0.9), t(1.15))),
            (&ring.reversed(), (-t(1.15), -t(0.9))),
            (&twin, (t(0.5), t(0.75))),
        ] {
            assert_eq!(ask(&[&made], curve, params).1, (1, 0), "{params:?}");
        }
    }

    /// **What is read for the piece does not answer for its own angle**:
    /// an edge a fraction of the band long, on a net whose whole proof
    /// covers it, is asked whether its surfaces cross at its own extent,
    /// where they do not, whether its proof is read or made. Red where a
    /// read answers the crossing, and where the crossing levers at the
    /// proof's extent.
    #[test]
    fn an_edge_too_short_to_cross_is_refused_beside_a_proof_that_covers_it() {
        let (wall, plane) = (saddle(0.0), upright());
        let whole = at_the_door(&[], &cut(), (0.0, 1.0), [&plane, &wall], band()).unwrap();
        let short = (0.5, 0.5 + 1e-10);
        assert!(whole.covers(&cut(), short, [&plane, &wall], band()));
        for held in [&[&whole][..], &[]] {
            let got = at_the_door(held, &cut(), short, [&plane, &wall], band());
            assert!(
                matches!(got, Err(PlaneNurbsRefusal::NotTransverse { .. })),
                "{} held: {got:?}",
                held.len()
            );
        }
    }

    /// **The crossing angle is the edge's own, read where the edge runs**:
    /// the sheet `(u, v, 2uv + v)` and the plane `y = 1/2`, given as a
    /// surface and as a chart of its own, cross at
    /// `sin θ = √(2/(2 + (2x + 1)²))` at the section's `(x, 1/2, x + 1/2)`,
    /// least at the edge's far end, so the least sine over an edge is the
    /// closed form at its last interior station. Over the net's first half,
    /// its last quarter, and that quarter run back. Red under a run back
    /// read as forward, and under an image read on the other's chart.
    #[test]
    fn the_crossing_angle_is_read_at_the_edges_own_feet() {
        let at = Point3::new;
        let wall = sheet([
            at(0.0, 0.0, 0.0),
            at(0.0, 1.0, 1.0),
            at(1.0, 0.0, 0.0),
            at(1.0, 1.0, 3.0),
        ]);
        let flat = sheet([
            at(-1.0, 0.5, 0.0),
            at(-1.0, 0.5, 2.0),
            at(2.0, 0.5, 0.0),
            at(2.0, 0.5, 2.0),
        ]);
        let cut = segment(at(0.0, 0.5, 0.5), at(1.0, 0.5, 1.5));
        let sine = |x: f64| (2.0 / (2.0 + (2.0 * x + 1.0).powi(2))).sqrt();
        let back = Run {
            back: true,
            turn: None,
        };
        for partner in [upright(), flat] {
            let whole = at_the_door(&[], &cut, (0.0, 1.0), [&partner, &wall], band()).unwrap();
            for (params, run, last) in [
                ((0.0, 0.5), Run::FORWARD, 0.5 * 31.0 / 32.0),
                ((0.75, 1.0), Run::FORWARD, 0.75 + 0.25 * 31.0 / 32.0),
                ((-1.0, -0.75), back, 0.75 + 0.25 * 31.0 / 32.0),
            ] {
                let extent = crate::edge_extent_inf(&cut, 0.0, 1.0);
                let images = whole.images().unwrap();
                let pair = sides(whole.0.pair.each_ref());
                let got = NurbsLane::certified()
                    .spline_crossing((params, run), pair, images, extent, band())
                    .unwrap();
                assert!((got - sine(last)).abs() < 1e-9, "{params:?} {run:?}: {got}");
            }
        }
    }

    /// **A read asks the crossing where the edge is**: on a net whose
    /// surfaces cross at a right angle at one end and at 35° at the other,
    /// an edge of one length crosses at the first and is refused at the
    /// second, one proof covering both. Red under a schedule over the
    /// proof's whole span.
    #[test]
    fn a_read_asks_the_crossing_where_the_edge_is() {
        let (wall, plane) = (saddle(0.0), upright());
        let whole = at_the_door(&[], &cut(), (0.0, 1.0), [&plane, &wall], band()).unwrap();
        let long = 0.95 * band().escalate();
        let ask = |params| at_the_door(&[&whole], &cut(), params, [&plane, &wall], band());
        ask((0.0, long)).unwrap_or_else(|e| panic!("the surfaces cross there: {e:?}"));
        let far = ask((1.0 - long, 1.0));
        assert!(
            matches!(far, Err(PlaneNurbsRefusal::TransversalityEscalated { .. })),
            "{far:?}"
        );
    }

    /// **A chart search's certificate is read by the edge it covers, a
    /// cone beside the wall included**, since both prove the double cone
    /// there: the ruling of a cone on a flat sheet through its axis,
    /// certified in the search's lane, read at the door with nothing
    /// proved but what the pin proves again. Red under a march's exception
    /// for a cone applied to a chart search, and where the certificate
    /// keeps other images than its limbs read.
    #[test]
    fn a_chart_searchs_certificate_beside_a_cone_is_read() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let at = |x: f64, z: f64| Point3::new(x, 0.0, z);
        let wall = sheet([at(0.0, 0.0), at(0.0, 1.0), at(1.0, 0.0), at(1.0, 1.0)]);
        let ruling = segment(at(0.25, 0.25), at(0.75, 0.75));
        let chart = wall.spline_chart().unwrap();
        let image = crate::carrier_image::alone::carrier_image(&ruling, (0.0, 1.0), chart, band());
        let image = image.map_err(|_| "no image").unwrap();
        let SsiOperand::Nurbs(charted) = SsiOperand::nurbs(chart).unwrap() else {
            panic!("a chart operand");
        };
        let lane = Lane::Chart {
            partner: &cone,
            wall: charted,
            pcurve: &image,
        };
        let searched = LocusCertificate::searched(ruling.clone(), lane, 0.5, band())
            .map_err(|refused| refused.error)
            .unwrap();
        let (got, count) =
            asked(|| at_the_door(&[&searched], &ruling, (0.25, 0.5), [&cone, &wall], band()));
        got.unwrap();
        assert_eq!(count, (1, 0));
    }

    /// The plane `y = c` stored from `origin`, and its cut of
    /// [`saddle`]`(0)`, with the certificate a search in the chart's lane
    /// makes of it.
    fn searched_cut(
        c: f64,
        origin: Point3<f64>,
    ) -> (Surface<f64>, Curve3<f64>, LocusCertificate<f64>) {
        let plane = Surface::Plane {
            frame: geom::Frame::new(origin, Vec3::unit_y(), Vec3::unit_x()),
        };
        let cut = segment(Point3::new(0.0, c, 0.0), Point3::new(1.0, c, 2.0 * c));
        let searched = searched_against(&plane, &cut);
        (plane, cut, searched)
    }

    /// The certificate of `cut` a search against `plane` on
    /// [`saddle`]`(0)` makes.
    fn searched_against(plane: &Surface<f64>, cut: &Curve3<f64>) -> LocusCertificate<f64> {
        let wall = saddle(0.0);
        let chart = wall.spline_chart().unwrap();
        let image = crate::carrier_image::alone::carrier_image(cut, (0.0, 1.0), chart, band());
        let image = image.map_err(|_| "no image").unwrap();
        let SsiOperand::Nurbs(charted) = SsiOperand::nurbs(chart).unwrap() else {
            panic!("a chart operand");
        };
        let lane = Lane::Chart {
            partner: plane,
            wall: charted,
            pcurve: &image,
        };
        LocusCertificate::searched(cut.clone(), lane, 0.5, band())
            .map_err(|refused| refused.error)
            .unwrap()
    }

    /// `plane` run back.
    fn run_back(plane: &Surface<f64>) -> Surface<f64> {
        let Surface::Plane { frame } = plane else {
            panic!("a plane");
        };
        Surface::Plane {
            frame: frame.reversed(),
        }
    }

    /// **A line's proof is made again on its plane stated otherwise**: about
    /// another origin, with other axes and its normal turned about. What the
    /// line stands off the plane that is asked is charged, and one it is not
    /// shown in is not its plane; nor is one through the line that the wall is
    /// not shown to cross. Red against the plane asked for by its own numbers,
    /// a height not charged, and the turn between the normals not taken off the
    /// sine.
    #[test]
    fn a_lines_proof_is_made_again_on_its_plane_stated_otherwise() {
        use crate::ssi::ChartAxis;
        use crate::ssi::known_line::KnownLine;
        let wall = saddle(0.0);
        let chart = wall.spline_chart().unwrap();
        // The saddle's line at `y = 0.5` climbs along `(1, 0, 1)`, and the wall
        // leaves it along `(0, 1, 2x)`.
        let line = KnownLine::of(chart, (ChartAxis::V, 0.5), None).unwrap();
        let at = |x: f64, y: f64, z: f64, n: Vec3<f64>, u: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(Point3::new(x, y, z), n, u),
        };
        let (ex, ey, ez) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let Surface::Plane { frame } = at(0.0, 0.5, 0.0, ey, ex) else {
            unreachable!()
        };
        let extent = geom_core::test_support::fixture_lever(Interval::from_bounds(1.0, 1.0));
        let across = 0.44;
        let (proof, _) =
            LocusCertificate::of_pole_line(line, (chart, (&frame, across)), extent, band())
                .unwrap();
        let carrier = proof.carrier().clone();
        let asked = |plane: &Surface<f64>| {
            let again = proof.restated((&carrier, (0.0, 1.0)), [plane, &wall], band())?;
            assert!(again.0.covers(&carrier, (0.0, 1.0), [&wall, plane], band()));
            Some(again.0.limbs().unwrap().hull_sup)
        };
        for plane in [
            at(3.0, 0.5, -2.0, ey, ex),
            at(0.0, 0.5, 0.0, -ey, ez),
            at(0.1, 0.5, 7.0, ey, ez),
        ] {
            let covered = proof.covers(&carrier, (0.0, 1.0), [&plane, &wall], band());
            assert!(!covered, "another statement of it: {plane:?}");
            assert!(asked(&plane).unwrap() < 1e-14, "{plane:?}");
        }
        let off = 0.5 * band().zero();
        let charged = asked(&at(0.0, 0.5 + off, 0.0, ey, ex)).unwrap();
        assert!(charged >= off && charged < 1.01 * off, "{charged:e}");
        assert!(asked(&at(0.0, 0.5 + 2.0 * band().escalate(), 0.0, ey, ex)).is_none());
        // Turned about the line: still through it, and past the sine at 0.5 rad.
        let up = Vec3::new(-1.0, 0.0, 1.0).normalize();
        let turned = |by: f64| at(0.0, 0.5, 0.0, ey * by.cos() + up * by.sin(), up);
        assert!(asked(&turned(0.1)).is_some());
        assert!(asked(&turned(0.5)).is_none());
    }

    /// **A plane and the plane run back are one support on a spline wall**:
    /// proved against either, a cut leaves the same numbers, the same tube
    /// and the same recorded decisions, and the proof against one is read by
    /// an edge that asks with the other, nothing proved again. A plane run
    /// back and moved off by an ulp, or its normal turned by one, is another
    /// plane; and between two analytic surfaces a certificate keeps to the
    /// plane it names. Red under a plane compared without its flip, and under
    /// a flip that forgets the origin or the axis.
    #[test]
    fn a_plane_run_back_is_one_support_on_a_spline_wall() {
        let wall = saddle(0.0);
        for c in [0.5, 0.3, 0.7] {
            let (plane, cut, forth) = searched_cut(c, Point3::new(0.1, c, -0.2));
            let flipped = run_back(&plane);
            let back = searched_against(&flipped, &cut);
            assert_eq!(
                format!("{:?}", forth.limbs()),
                format!("{:?}", back.limbs()),
                "the limbs' numbers"
            );
            assert!(
                forth.0.recorded == back.0.recorded,
                "the recorded decisions"
            );
            let (got, count) =
                asked(|| at_the_door(&[&forth], &cut, (0.25, 0.5), [&flipped, &wall], band()));
            got.unwrap();
            assert_eq!(count, (1, 0), "y = {c}");
            let Surface::Plane { frame } = &flipped else {
                panic!("a plane");
            };
            let off = Surface::Plane {
                frame: frame.with_origin(Point3::new(0.1, c.next_up(), -0.2)),
            };
            let turned = Surface::Plane {
                frame: geom::Frame::new(
                    frame.origin(),
                    Vec3::new(f64::EPSILON, -1.0, 0.0),
                    Vec3::unit_z(),
                ),
            };
            for other in [&off, &turned] {
                assert!(!forth.covers(&cut, (0.0, 1.0), [other, &wall], band()));
            }
        }
        let (p, c) = (plane(0.0), cylinder(1.0));
        let held = LocusCertificate::stand_in(net(), (0.0, 1.0), [&p, &c], band(), None);
        assert!(!held.covers(&net(), (0.0, 1.0), [&run_back(&p), &c], band()));
    }

    /// **A proof names the plane it was asked of where the plane was read
    /// from an origin on it**, and one a certified shift off it where the
    /// shift is charged: read at another origin of `y = 1/2`, a cut's proof
    /// is read by an edge that states the plane from far away, there, an ulp
    /// or a share of the band to either side, either way round, and the pin proves
    /// it again on the stated plane at the run's band. A plane two bands off,
    /// one whose normal or seam is turned by an ulp or more, and a surface
    /// that is no plane are refused. Red where the shift is not added to
    /// what the limbs read, where the height is not asked, and where the axes
    /// are not.
    #[test]
    fn a_proof_names_the_stated_plane_it_was_read_beside() {
        let wall = saddle(0.0);
        let (read, cut, searched) = searched_cut(0.5, Point3::new(0.4, 0.5, 0.7));
        let stated = |y: f64, normal: Vec3<f64>, seam: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(Point3::new(12.3, y, -4.1), normal, seam),
        };
        let level = |y: f64| stated(y, Vec3::unit_y(), Vec3::unit_x());
        let eps = band().zero();
        for y in [
            0.5,
            0.5f64.next_up(),
            0.5f64.next_down(),
            0.5 + eps / 32.0,
            0.5 - eps / 32.0,
        ] {
            let own = level(y);
            assert!(!searched.covers(&cut, (0.0, 1.0), [&own, &wall], band()));
            let named = searched
                .naming(&own, band())
                .unwrap_or_else(|| panic!("{y} is beside it"));
            for asks in [&own, &run_back(&own)] {
                let (got, count) =
                    asked(|| at_the_door(&[&named], &cut, (0.25, 0.5), [asks, &wall], band()));
                got.unwrap();
                assert_eq!(count, (1, 0), "{y}");
            }
            assert!(!named.covers(&cut, (0.0, 1.0), [&read, &wall], band()));
            let limbs = named.limbs().unwrap();
            let off = (y - 0.5).abs();
            assert!(
                limbs.hull_sup >= off && limbs.on_locus.unwrap().max >= off,
                "{limbs:?}"
            );
        }
        for (why, other) in [
            ("two bands above", level(0.5 + 2.0 * eps)),
            ("two bands below", level(0.5 - 2.0 * eps)),
            (
                "turned",
                stated(0.5, Vec3::new(f64::EPSILON, 1.0, 0.0), Vec3::unit_z()),
            ),
            ("another seam", stated(0.5, Vec3::unit_y(), Vec3::unit_z())),
            ("no plane", cylinder(1.0)),
        ] {
            assert!(searched.naming(&other, band()).is_none(), "{why}");
        }
        // A carrier 0.98 of the band's zero off the plane that was read, on
        // the wall: a plane a further share off it is past the band.
        let c = 0.5 + 0.98 * eps;
        let off = segment(Point3::new(0.0, c, 0.0), Point3::new(1.0, c, 2.0 * c));
        let held = searched_against(&read, &off);
        assert!(held.naming(&level(0.5), band()).is_some());
        assert!(held.naming(&level(0.5 - eps / 32.0), band()).is_none());
    }

    /// **A proof names a plane beside the one it read only where its tube
    /// holds that plane's section too, and its distances and the shift
    /// together are within the band**: a plane half a band off is named, and
    /// one a tenth off is refused with the tube's pads cut under the shift,
    /// and with a distance between the ends that leaves the shift no room. The
    /// plane that was read is named throughout, at the band that is asked and
    /// at no other; and none is at a band that escalates past the one it was
    /// proved at. Red where the tube is not read again, where it is read of
    /// the plane that was read, where the sum is not held to the band, where
    /// the name keeps the search's band, and where the escalations are not
    /// compared.
    #[test]
    fn a_proof_names_no_plane_whose_section_leaves_its_tube() {
        let (_, _, searched) = searched_cut(0.5, Point3::new(0.4, 0.5, 0.7));
        let eps = band().zero();
        // A band of its own, so that the plane read asks the tube as well.
        let own = Band::new(0.9 * eps, band().escalate()).unwrap();
        let names = |held: &LocusCertificate<f64>, y: f64| {
            let origin = Point3::new(12.3, y, -4.1);
            let frame = geom::Frame::new(origin, Vec3::unit_y(), Vec3::unit_x());
            held.naming(&Surface::Plane { frame }, own).is_some()
        };
        let asked = |held| [0.0, 0.1, -0.1, 0.5, -0.5].map(|k| names(held, 0.5 + k * eps));
        assert_eq!(asked(&searched), [true; 5]);
        let (plane, cut, _) = searched_cut(0.5, Point3::new(12.3, 0.5, -4.1));
        let (wall, named) = (saddle(0.0), searched.naming(&plane, own).unwrap());
        assert!(named.covers(&cut, (0.0, 1.0), [&plane, &wall], own));
        assert!(!named.covers(&cut, (0.0, 1.0), [&plane, &wall], band()));
        let wider = Band::new(eps, 2.0 * band().escalate()).unwrap();
        assert!(searched.naming(&plane, wider).is_none());
        let proof = &*searched.0;
        let with = |change: &dyn Fn(&mut SsiCertificate)| {
            let mut by = proof.by.clone();
            let Prover::Charts { limbs, .. } = &mut by else {
                panic!("a chart proof");
            };
            change(limbs);
            LocusCertificate::of(
                proof.carrier.clone(),
                proof.span,
                proof.pair.clone(),
                proof.band,
                by,
                proof.recorded.clone(),
            )
        };
        let thin = with(&|limbs| {
            let SsiTube::Chart { pad_u, pad_v, .. } = &mut limbs.tube else {
                panic!("a chart tube");
            };
            (*pad_u, *pad_v) = (1e-9 * *pad_u, 1e-9 * *pad_v);
        });
        let bowed = with(&|limbs| limbs.hull_sup = 0.85 * eps);
        let off_station = with(&|limbs| limbs.on_locus.as_mut().unwrap().max = 0.85 * eps);
        for held in [&thin, &bowed, &off_station] {
            assert_eq!(asked(held), [true, false, false, false, false]);
        }
    }

    /// **The tube holds of a plane only where its chain holds one arc of the
    /// section from end to end**: an image of three pieces, its middle one
    /// `h` off the section, whose first and last hold the section's ends. The
    /// section is a graph over every window. Padded by twice `h` the chain
    /// holds it whole; padded by half of `h` the section leaves the chain
    /// between the ends, and the tube does not hold. Red where a chain of
    /// graphs is taken for one arc.
    #[test]
    fn a_tube_the_section_leaves_between_its_ends_does_not_hold() {
        let wall = saddle(0.0);
        let (plane, _, searched) = searched_cut(0.5, Point3::new(0.4, 0.5, 0.7));
        let form = ImplicitForm::of(&plane).unwrap();
        let SsiTube::Chart { nodes, layout, .. } = searched.limbs().unwrap().tube else {
            panic!("a chart tube");
        };
        let h = 1e-3;
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.3, 0.7, 0.75, 1.0, 1.0], 1).unwrap();
        let net = [
            (0.0, 0.0),
            (0.25, 0.0),
            (0.3, h),
            (0.7, h),
            (0.75, 0.0),
            (1.0, 0.0),
        ]
        .map(|(u, off)| geom_core::Point2::new(u, 0.5 + off));
        let image = geom::NurbsCurve2::new(kv, net.to_vec(), vec![1.0; 6]).unwrap();
        let holds = |pad: f64| {
            let tube = SsiTube::Chart {
                rung: pad,
                pad_u: pad,
                pad_v: pad,
                nodes,
                layout,
            };
            let chart = (wall.spline_chart().unwrap(), &image);
            chart_tube_holds(&searched.net(), chart, &form, &tube, band())
        };
        assert_eq!([2.0 * h, 0.5 * h].map(holds), [true, false]);
    }

    /// **An edge past its loop's base turn reads a proof through images,
    /// each foot a turn back**: the image runs along the sheet
    /// `(u, v, 2uv + v)`, whose angle with `y = 1/2` closes along it, so
    /// the least sine is at the last station before the turn, and not at
    /// the image's end, where a parameter past it would clamp. The loop run
    /// back over the same points reads the same. Red under feet not
    /// brought back, and under a run that names no turn.
    #[test]
    fn a_loops_images_are_read_a_turn_back() {
        let at = Point3::new;
        let wall = sheet([
            at(0.0, 0.0, 0.0),
            at(0.0, 1.0, 1.0),
            at(1.0, 0.0, 0.0),
            at(1.0, 1.0, 3.0),
        ]);
        let ring = Curve3::Periodic(Arc::new(a_loop()));
        let (b0, b1) = a_loop().base_span();
        let kv = KnotVector::clamped(vec![b0, b0, b1, b1], 1).unwrap();
        let ends = [0.0, 1.0].map(|u| geom_core::Point2::new(u, 0.5)).to_vec();
        let image = geom::NurbsCurve2::new(kv, ends, vec![1.0; 2]).unwrap();
        let by = Prover::Charts {
            limbs: SsiCertificate {
                on_locus: None,
                hull_sup: 0.0,
                tube: SsiTube::Spatial {
                    radius: 0.1,
                    narrow: None,
                    nodes: [None; 2],
                },
                tube_transversality: 1.0,
                tube_boxes: 1,
            },
            images: vec![image],
            extent: 1.0,
        };
        let pair = [upright(), wall];
        let held =
            LocusCertificate::of(ring.clone(), (b0, b1), pair, band(), by, Default::default());
        let t = |share: f64| b0 + share * (b1 - b0);
        let sine = |x: f64| (2.0 / (2.0 + (2.0 * x + 1.0).powi(2))).sqrt();
        let past = (t(0.6), t(1.1));
        for (curve, params) in [(ring.clone(), past), (ring.reversed(), (-past.1, -past.0))] {
            let run = held.run_of(&curve, params).expect("a piece of the loop");
            let got = NurbsLane::certified()
                .spline_crossing(
                    (params, run),
                    sides(held.0.pair.each_ref()),
                    held.images().unwrap(),
                    crate::edge_extent_inf(&cut(), 0.0, 1.0),
                    band(),
                )
                .unwrap();
            assert!((got - sine(0.6 + 0.5 * 25.0 / 32.0)).abs() < 1e-9, "{got}");
        }
    }

    /// **Nothing is read at `Sym`**: the same support, the same `Arc`
    /// included, does not read there, while at `f64` it does; and at
    /// `f64` the bits decide, so `0.0` and `-0.0` differ. Red under a
    /// read at a scalar whose derivations mint fresh unknowns.
    #[test]
    fn nothing_is_read_at_the_symbolic_tier() {
        let lift = |c: &Curve3<f64>| c.fixture_at::<Sym<f64>>(geom_core::lift::Embed);
        let lift_s = |s: &Surface<f64>| s.fixture_at(geom_core::lift::Embed);
        let budget = geom_core::SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let (read, _) = geom_core::sym::with_session(budget, || {
            let (carrier, p, c) = (lift(&net()), lift_s(&plane(0.0)), lift_s(&cylinder(1.0)));
            let params = (Sym::from_f64(0.0), Sym::from_f64(1.0));
            let held = LocusCertificate::stand_in(carrier.clone(), params, [&p, &c], band(), None);
            held.covers(&carrier, params, [&p, &c], band())
        });
        assert!(!read, "Sym reads its own support");
        assert!(!0.0_f64.same_value(-0.0), "f64 compares bits");
    }
}
