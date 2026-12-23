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
//! description) reads the topology around the edge. A door that restates,
//! copies, rebases, grafts, splits or cuts an edge changes the second and
//! keeps the first, so the locus part is held apart, as a fact about its
//! support (`[topology.tiers]`), and read by whatever it covers.
//!
//! **It holds for any piece of the span it was proved over** (O5): limb 2
//! at every point of it, and limb 3 because the boxes that cover the piece
//! hold a piece of the one arc proved for the whole. So a chord of a
//! carried section component reads the component's, and a split child its
//! parent's. What is about the piece's own ends or size is asked of the
//! piece, by the edge door's other checks.
//!
//! **What it covers is decided here, never on a door's word**
//! ([`LocusCertificate::covers`]): the carrier and each surface by content
//! ([`Curve3::same_content_by`], [`Surface::shares_content_by`]), each
//! value through [`Real::same_value`], the interval by containment of its
//! outer ends, and the band exactly. `same_value` is the knob: a scalar
//! whose values are never the same (a dual, `Sym`, `Probe`) reads no
//! certificate and derives each where it is asked. A spline run back is
//! the same curve, since its reversal is exact; a clamped piece of it, or
//! a loop's opening, is another one, and reads nothing.
//!
//! **Only a proof makes one.** Its fields are private, and each
//! constructor runs the limbs on the curve it then holds: the edge door's
//! ([`LocusCertificate::of_edge`]) and a search's
//! ([`LocusCertificate::searched`]).
//!
//! **The agreement pin.** In every test build — this crate's, and every
//! dependent's, whose dev-dependencies turn on this crate's
//! `read-pins-testing` feature — a certificate that is read is derived
//! again and the two must agree. A locus certificate is proved again on
//! its own span and not on the reader's, since a proof of the piece alone
//! may stop at a limit the whole's did not, by the routine that first
//! proved it, once however often it is read. A release build (the
//! viewer's, debug assertions and all) carries no pin, so a read costs
//! the comparison and the replay of its record there. The pin's derivation runs detached from
//! the decision record (`k_stats::detached`, `sym::aside`), so a run
//! with it and one without record the same decisions.
//!
//! **A read records what the proof it rests on recorded.** A certificate
//! keeps those decisions and a read replays them ([`k_stats::relog`]), so
//! every lane's verdict and escalation logs are the same whether a door
//! read or derived on one support, and the same at a value scalar as over
//! a box for one piece: the subdivision driver certifies a leaf on that
//! equality.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::k_stats::{self, Replayable};
use geom_core::predicate::Band;
use geom_core::spline::SpanLocate;
use geom_core::{Bounds, CertifiedBounds, Certifies, Real, Witness};

use crate::certify::NurbsLane;
use crate::edge_nurbs::AnalyticRung3Refusal;
use crate::ssi::certify::{
    Lane, Limbs, Located, SsiCertificate, SsiTube, certify_located, narrow_rung,
};
use crate::ssi::{SsiOperand, enclose::Box3};

/// **C2's limbs over one support** (module docs): a curve, the span of it
/// they were proved over, the surface pair and the band. Its fields are
/// private and every constructor runs the limbs itself, on the curve it
/// then holds, so a certificate beside a curve it does not certify is
/// unrepresentable: what a reader may take from one is what
/// [`Self::covers`] answers of the reader's own curve. Cheap to clone: the
/// proof is shared.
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
    by: ProvedBy<T>,
    /// The decisions the limbs recorded, which a read replays.
    recorded: Replayable,
    /// Whether the pin has proved this certificate again.
    #[cfg(any(test, feature = "read-pins-testing"))]
    proved_again: std::sync::OnceLock<()>,
}

/// Which routine ran the limbs.
#[derive(Clone, Debug)]
enum ProvedBy<T: Real> {
    /// The edge door's ([`NurbsLane::analytic_limbs`]).
    Door(core::marker::PhantomData<T>),
    /// A search's, with what its limbs left.
    Search {
        limbs: SsiCertificate,
        region: SearchRegion<T>,
    },
}

/// The region a search's limb 3 was cut to.
#[derive(Clone, Debug)]
enum SearchRegion<T: Real> {
    /// An ℝ³ march's box, and the extent its tube was levered by.
    Slab {
        slab: Box3,
        extent: f64,
        /// The proof run again as the march ran it, for the pin.
        #[cfg(any(test, feature = "read-pins-testing"))]
        again: fn(&LocusCertificate<T>) -> Result<(), String>,
        /// The scalar, where no pin names it.
        scalar: core::marker::PhantomData<T>,
    },
    /// A chart search's knot rectangle, which the pair states.
    Chart,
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
            && format!("{:?}", self.limbs()) == format!("{:?}", other.limbs())
            && ours.recorded == theirs.recorded
    }
}

/// `curve` run back, where a spline states it exactly: the carrier whose
/// point at `t` is this one's at `−t`, a net by its knots negated
/// ([`crate::reversed_column`]) and a loop by its sense
/// ([`geom::PeriodicNurbs3::reversed`]). `None` for a closed form, whose
/// certificate is read in its own sense alone.
fn spline_run_back<T: SpanLocate>(curve: &Curve3<T>) -> Option<Curve3<T>> {
    match curve {
        Curve3::Nurbs(net) => Some(Curve3::Nurbs(Arc::new(crate::reversed_column(net)))),
        Curve3::Periodic(_) => curve.reversed(),
        Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => None,
    }
}

impl<T: Real> LocusCertificate<T> {
    fn of(
        carrier: Curve3<T>,
        span: (T, T),
        pair: [Surface<T>; 2],
        band: Band,
        by: ProvedBy<T>,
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
            proved_again: std::sync::OnceLock::new(),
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

    /// What a search's limbs left; `None` where the edge door proved it,
    /// whose limbs return no number.
    #[must_use]
    pub fn limbs(&self) -> Option<&SsiCertificate> {
        match &self.0.by {
            ProvedBy::Door(_) => None,
            ProvedBy::Search { limbs, .. } => Some(limbs),
        }
    }

    /// **The zero limb 2 decided the carrier within, against each surface
    /// of the support**: limb 2 passed each operand only where its reading
    /// over the whole span was decided coincident with zero at the
    /// band it was derived at, so it is that band's zero. On a sphere, a
    /// cylinder or a torus that reading can be of the surface's residual,
    /// which understates the distance on the inner side: a reader that
    /// needs metres takes [`crate::distance_within`] of it. A fact about
    /// this support: the carrier over its span, and these two
    /// surfaces, by their values; a reader applies it only where
    /// [`Self::covers`] answers for its own. At `f64` the reading it was decided
    /// on is the computation's rounded value, as every `f64` decision is.
    #[must_use]
    pub fn decided_miss(&self) -> f64 {
        self.0.band.zero()
    }

    /// The two surfaces of its support, in its order.
    #[must_use]
    pub fn pair(&self) -> &[Surface<T>; 2] {
        &self.0.pair
    }

    /// Whether a search proved it against a whole double cone, which is
    /// more than the nappe a face's cone is: an edge owes the nearer
    /// claim, so it reads no such certificate.
    fn reads_both_nappes(&self) -> bool {
        matches!(self.0.by, ProvedBy::Search { .. })
            && self
                .0
                .pair
                .iter()
                .any(|s| matches!(s, Surface::Cone { .. }))
    }
}

// bounds: payload — a certificate's containment reads the outer ends its limbs were proved over
impl<T: SpanLocate + Bounds> LocusCertificate<T> {
    /// **Whether this certificate proves an edge's locus**: `carrier` over
    /// `params` between `pair` at `band`. Its curve is `carrier` bit for
    /// bit, or `carrier` run back; `params` lies within the span proved
    /// ([`Self::covers_curve`]); the two surfaces are its pair, in either
    /// order, since what it proves of them names no first; and the band is
    /// its own exactly.
    ///
    /// A search's certificate against a cone answers no: its limb 2 reads
    /// the double cone, and an edge's the one nappe its face lies on.
    #[must_use]
    pub fn covers(
        &self,
        carrier: &Curve3<T>,
        params: (T, T),
        [s1, s2]: [&Surface<T>; 2],
        band: Band,
    ) -> bool {
        let [h1, h2] = &self.0.pair;
        let same = |a: &Surface<T>, b: &Surface<T>| a.shares_content_by(b, T::same_value);
        self.0.band == band
            && (same(h1, s1) && same(h2, s2) || same(h1, s2) && same(h2, s1))
            && !self.reads_both_nappes()
            && self.covers_curve(carrier, params)
    }

    /// **Whether `params` of `carrier` is a piece of what was proved**:
    /// the curve held, or that curve run back over the negated interval,
    /// with the interval's outer ends (`carrier_net::outer_ends`, which
    /// the limbs read) within the span proved.
    ///
    /// A loop's certificate over its whole base turn proves every point of
    /// the loop, so it covers any interval a clamped view is cut over. A
    /// view past the base turn stands on knots rounded apart from the
    /// base opening's, so that is a reading at a scalar whose own numbers
    /// round ([`Witness::Inexact`]) and not at an enclosure, where an
    /// interval past the turn is no piece of what was proved.
    #[must_use]
    pub fn covers_curve(&self, carrier: &Curve3<T>, params: (T, T)) -> bool {
        if [params.0, params.1]
            .iter()
            .any(|t| t.lo().is_nan() || t.hi().is_nan())
        {
            return false;
        }
        let (lo, hi) = crate::carrier_net::outer_ends(params);
        let held = &self.0.carrier;
        if held.same_content_by(carrier, T::same_value) {
            return self.proved_over((lo, hi));
        }
        spline_run_back(held).is_some_and(|back| back.same_content_by(carrier, T::same_value))
            && self.proved_over((-hi, -lo))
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
                let whole = p0 <= b0.lo() && b1.hi() <= p1;
                inside || whole && w0 <= lo && hi <= w1
            }
            Witness::Exact => {
                let (s0, s1) = self.0.span;
                let on_the_base_turn =
                    s0.same_value(b0) && s1.same_value(b1) || b0.hi() <= p0 && p1 <= b1.lo();
                inside && on_the_base_turn
            }
        }
    }
}

// bounds: limbs — C2, a certificate's constructors run the limbs on the curve they hold
impl<T: Certifies + CertifiedBounds> LocusCertificate<T> {
    /// **The edge door's certificate of `carrier` over `params`**: its
    /// limbs run on the reading of the carrier over that interval (a
    /// periodic loop's clamped view, any other as it is stored).
    ///
    /// # Errors
    ///
    /// The limbs' refusal.
    fn at_the_door(
        carrier: &Curve3<T>,
        params: (T, T),
        pair: [&Surface<T>; 2],
        band: Band,
        lane: NurbsLane<T>,
    ) -> Result<Self, AnalyticRung3Refusal> {
        let (proved, recorded) =
            k_stats::run_replayable(|| door_limbs(carrier, params, pair, band, lane));
        proved.map(|()| {
            Self::of(
                carrier.clone(),
                params,
                pair.map(Surface::clone),
                band,
                ProvedBy::Door(core::marker::PhantomData),
                recorded,
            )
        })
    }

    /// The proof run again on its own span, as it was first run.
    #[cfg(any(test, feature = "read-pins-testing"))]
    fn prove_again(&self, lane: NurbsLane<T>) -> Result<(), String> {
        let Proof {
            carrier,
            span,
            pair: [a, b],
            band,
            by,
            ..
        } = &*self.0;
        match by {
            ProvedBy::Door(_) => {
                door_limbs(carrier, *span, [a, b], *band, lane).map_err(|e| format!("{e:?}"))
            }
            ProvedBy::Search {
                region: SearchRegion::Slab { again, .. },
                ..
            } => again(self),
            ProvedBy::Search {
                region: SearchRegion::Chart,
                ..
            } => Err("a chart search's certificate read by an analytic pair's edge".to_owned()),
        }
    }

    /// **An edge's locus certificate**: the first of `held` that covers
    /// the edge, its record replayed, or one its door's limbs prove.
    ///
    /// In a test build a certificate is proved again the first time it is
    /// read, on its own span and by the routine that first proved it, and
    /// must hold with the same decisions (module docs).
    ///
    /// # Errors
    ///
    /// The limbs' refusal, where nothing held covers the edge.
    pub(crate) fn of_edge(
        held: &[&Self],
        carrier: &Curve3<T>,
        params: (T, T),
        pair: [&Surface<T>; 2],
        band: Band,
        lane: NurbsLane<T>,
    ) -> Result<Self, AnalyticRung3Refusal> {
        let read = held
            .iter()
            .filter(|c| c.covers(carrier, params, pair, band))
            .find_map(|c| c.0.recorded.here().map(|here| (*c, here)));
        #[cfg(any(test, feature = "read-pins-testing"))]
        counts::tally(Certified::Locus, read.is_some());
        let Some((held, here)) = read else {
            return Self::at_the_door(carrier, params, pair, band, lane);
        };
        #[cfg(any(test, feature = "read-pins-testing"))]
        held.0.proved_again.get_or_init(|| {
            assert_proved_again(&here, || held.prove_again(lane), |r| r.clone().err());
        });
        k_stats::relog(&here);
        Ok(held.clone())
    }
}

/// The edge door's limbs on `carrier`'s reading over `params`.
// bounds: limbs — C2, the door's limbs as a certificate's constructor and its pin run them
fn door_limbs<T: Certifies + CertifiedBounds>(
    carrier: &Curve3<T>,
    params: (T, T),
    [a, b]: [&Surface<T>; 2],
    band: Band,
    lane: NurbsLane<T>,
) -> Result<(), AnalyticRung3Refusal> {
    let view = match carrier {
        Curve3::Periodic(_) => match carrier.clamped_net(params) {
            Some(Ok(view)) => Some(Curve3::Nurbs(view)),
            _ => {
                return Err(AnalyticRung3Refusal::Unsupported {
                    what: "a periodic loop with no clamped view over the edge's interval",
                });
            }
        },
        _ => None,
    };
    lane.analytic_limbs(view.as_ref().unwrap_or(carrier), params, a, b, band)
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
            |s: super::ssi::ChartedNurbs<'_, f64>| Surface::Nurbs(Arc::new(s.surface().clone()));
        let operand = |s: &SsiOperand<'_, f64>| match s {
            SsiOperand::Analytic(s) => (*s).clone(),
            SsiOperand::Nurbs(s) => nurbs(s.clone()),
        };
        let (pair, region) = match &lane {
            Lane::Spatial { pair: (a, b), slab } => (
                [(*a).clone(), (*b).clone()],
                SearchRegion::Slab {
                    slab: *slab,
                    extent,
                    #[cfg(any(test, feature = "read-pins-testing"))]
                    again: march_again,
                    scalar: core::marker::PhantomData,
                },
            ),
            Lane::Chart { partner, wall, .. } => (
                [(*partner).clone(), nurbs(wall.clone())],
                SearchRegion::Chart,
            ),
            Lane::Pair { a, b, .. } => ([nurbs(a.clone()), nurbs(b.clone())], SearchRegion::Chart),
            Lane::AtRest { a, b, .. } => ([operand(a), operand(b)], SearchRegion::Chart),
        };
        let (proved, recorded) =
            k_stats::run_replayable(|| certify_located(&net, lane, extent, band, Limbs::All));
        let limbs = proved?;
        Ok(Self::of(
            carrier,
            span,
            pair,
            band,
            ProvedBy::Search { limbs, region },
            recorded,
        ))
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
    pub(crate) fn narrowed(&self) -> Option<Self> {
        let Proof {
            carrier,
            span,
            pair: [a, b],
            band,
            by,
            recorded,
            ..
        } = &*self.0;
        let ProvedBy::Search {
            limbs,
            region: region @ SearchRegion::Slab { slab, extent, .. },
        } = by
        else {
            return None;
        };
        let SsiTube::Spatial { radius, nodes, .. } = limbs.tube else {
            return None;
        };
        let narrow = narrow_rung(
            &self.net(),
            (a, b),
            (*slab, *extent, *band),
            (radius, limbs.tube_boxes),
            nodes,
        );
        let limbs = SsiCertificate {
            tube: SsiTube::Spatial {
                radius,
                narrow: Some(narrow),
                nodes,
            },
            ..*limbs
        };
        Some(Self::of(
            carrier.clone(),
            *span,
            [a.clone(), b.clone()],
            *band,
            ProvedBy::Search {
                limbs,
                region: region.clone(),
            },
            recorded.clone(),
        ))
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

/// `carrier` as a clamped net over `span`.
pub(crate) fn net_over(carrier: &Curve3<f64>, span: (f64, f64)) -> Arc<NurbsCurve3<f64>> {
    match carrier.clamped_net(span) {
        Some(Ok(net)) => net,
        Some(Err(e)) => unreachable!("a search's carrier over its own span: {e}"),
        None => unreachable!("a search's carrier is a fitted spline (C1 rung 3)"),
    }
}

/// An ℝ³ march's proof run again: its limbs on the certificate's own net,
/// cut to its box and levered by its extent.
#[cfg(any(test, feature = "read-pins-testing"))]
fn march_again(held: &LocusCertificate<f64>) -> Result<(), String> {
    let ProvedBy::Search {
        region: SearchRegion::Slab { slab, extent, .. },
        ..
    } = &held.0.by
    else {
        return Err("no march proved it".to_owned());
    };
    let [a, b] = &held.0.pair;
    let lane = Lane::Spatial {
        pair: (a, b),
        slab: *slab,
    };
    certify_located(&held.net(), lane, *extent, held.0.band, Limbs::All)
        .map(|_| ())
        .map_err(|e| format!("{:?}", e.error))
}

#[cfg(test)]
impl<T: Real> LocusCertificate<T> {
    /// **A row's stand-in**: a certificate of `carrier` over `span`
    /// between `pair` at `band` that no limbs ran for, for a row on what a
    /// certificate covers. The door's where `limbs` is `None`, a search's
    /// that left them otherwise.
    pub(crate) fn stand_in(
        carrier: Curve3<T>,
        span: (T, T),
        pair: [&Surface<T>; 2],
        band: Band,
        limbs: Option<SsiCertificate>,
    ) -> Self {
        let by = match limbs {
            None => ProvedBy::Door(core::marker::PhantomData),
            Some(limbs) => ProvedBy::Search {
                limbs,
                region: SearchRegion::Chart,
            },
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
}

/// **How often each certificate was read and derived on this thread**,
/// at [`read_or_derive`], in a test build: the witness a row reads to
/// tell that the doors read what they keep (`(reads, derivations)` per
/// [`Certified`]).
#[cfg(any(test, feature = "read-pins-testing"))]
pub mod counts {
    use super::Certified;
    use core::cell::Cell;

    std::thread_local! {
        static COUNTS: Cell<[(u64, u64); 2]> = const { Cell::new([(0, 0); 2]) };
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

/// **The pin of a read**: the proof the read rests on, run `again`
/// detached from the decision record, records what is `stated` and
/// nothing is `amiss` with what it gives.
#[cfg(any(test, feature = "read-pins-testing"))]
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a re-derivation checked against the stored certificate; its decisions are discarded with its Sym logs"
)]
fn assert_proved_again<R>(
    stated: &k_stats::Recorded,
    again: impl FnOnce() -> R,
    amiss: impl FnOnce(&R) -> Option<String>,
) {
    let ((again, recording), decisions) = geom_core::sym::aside(|| k_stats::detached(again));
    decisions.discard();
    let again_record = recording.recorded();
    assert!(
        *again_record == *stated,
        "a certificate read by its support records other decisions than one derived again: \
         {} verdicts and {} escalations held, {} and {} derived; first verdicts apart: {:?}",
        stated.verdicts.len(),
        stated.escalations.len(),
        again_record.verdicts.len(),
        again_record.escalations.len(),
        stated
            .verdicts
            .iter()
            .zip(&again_record.verdicts)
            .find(|(a, b)| a != b)
    );
    let amiss = amiss(&again);
    assert!(
        amiss.is_none(),
        "a certificate read by its support differs from the one derived again: {amiss:?}"
    );
}

/// **A certificate read by its support, or derived** (module docs).
///
/// Where nothing is `held`, `derive` runs, and records its decisions where
/// the caller's go. Where a reader's
/// comparison found one, the held certificate is returned and its
/// derivation's record replayed in the derivation's place
/// ([`k_stats::relog`]) as this scope would record it
/// ([`Replayable::here`]), so the frame holds exactly what the proof it
/// rests on left.
///
/// In a test build a held certificate is derived again, detached from
/// the decision record, and must `agree` with it and record the same
/// decisions.
///
/// # Errors
///
/// `derive`'s, where nothing is held.
///
/// # Panics
///
/// In a test build, where the certificate derived again refuses, does
/// not agree with the held one, or records other decisions: a door read
/// a certificate its support does not give.
#[cfg_attr(
    not(any(test, feature = "read-pins-testing")),
    allow(unused_variables, clippy::needless_pass_by_value)
)]
pub(crate) fn read_or_derive<R, E>(
    kind: Certified,
    held: Option<(R, &Replayable)>,
    derive: impl FnOnce() -> Result<R, E>,
    agree: impl FnOnce(&R, &R) -> bool,
) -> Result<R, E> {
    // A record that does not state here what its derivation would (one
    // taken in a check scope, read in a choice scope) is no read.
    let held = held.and_then(|(held, record)| record.here().map(|here| (held, here)));
    #[cfg(any(test, feature = "read-pins-testing"))]
    counts::tally(kind, held.is_some());
    let Some((held, recorded)) = held else {
        return derive();
    };
    #[cfg(any(test, feature = "read-pins-testing"))]
    assert_proved_again(&recorded, derive, |again| match again {
        Ok(again) if agree(&held, again) => None,
        Ok(_) => Some("another certificate".to_owned()),
        Err(_) => Some("a refusal".to_owned()),
    });
    k_stats::relog(&recorded);
    Ok(held)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::sync::Arc;

    use geom::{Curve3, NurbsCurve3, PeriodicNurbs3, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Interval, Point3, Real, Sym, Vec3};

    use super::LocusCertificate;
    use crate::ssi::{SsiCertificate, SsiTube};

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

    /// **A spline run back is the same curve**: a net and a loop run back
    /// read over the negated interval, either one's certificate the
    /// other's, and over the interval un-negated they do not; a piece past
    /// the proved span misses run back as it does forward. A closed form
    /// run back reads nothing. Red under a reversal compared without the
    /// interval's, or an interval negated without its ends exchanged.
    #[test]
    fn a_spline_run_back_reads_over_the_negated_interval_alone() {
        let (p, c, spline) = (plane(0.0), cylinder(1.0), net());
        let ring = Curve3::Periodic(Arc::new(a_loop()));
        let Curve3::Periodic(turn) = &ring else {
            unreachable!("a loop")
        };
        let (b0, b1) = turn.base_span();
        let third = (b0 + (b1 - b0) / 8.0, b0 + (b1 - b0) / 3.0);
        for (curve, span, piece) in [
            (&spline, (0.0, 0.75), (0.25, 0.5)),
            (&ring, (b0, b0 + 0.5 * (b1 - b0)), third),
        ] {
            let back = super::spline_run_back(curve).expect("a spline runs back");
            let neg = |(a, b): (f64, f64)| (-b, -a);
            let forth = LocusCertificate::stand_in(curve.clone(), span, [&p, &c], band(), None);
            let from_back =
                LocusCertificate::stand_in(back.clone(), neg(span), [&p, &c], band(), None);
            assert!(forth.covers_curve(&back, neg(piece)), "run back");
            assert!(from_back.covers_curve(curve, piece), "run back twice");
            assert!(
                !forth.covers_curve(&back, piece),
                "the interval not negated"
            );
            let past = (piece.0, span.1.next_up());
            assert!(!forth.covers_curve(curve, past), "past the end");
            assert!(!forth.covers_curve(&back, neg(past)), "past it, run back");
        }
        let round = LocusCertificate::stand_in(circle(1.0), (-1.0, 1.0), [&p, &c], band(), None);
        let back = circle(1.0).reversed().expect("a circle runs back");
        assert!(!round.covers_curve(&back, (-1.0, 1.0)), "a closed form");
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
        fn rows<T: geom_core::Decide + geom_core::CertifiedBounds>(past_the_turn: bool) {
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
        let cone = Surface::Cone {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(0.5),
        };
        let (c, spline, span) = (cylinder(1.0), net(), (0.0, 1.0));
        let limbs = SsiCertificate {
            samples: 0,
            on_locus_max: 0.0,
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
