//! **A contact certificate**: how two analytic surfaces meet along the
//! whole of an edge (C7, [`crate::contact`]), held with the support it was
//! read over.
//!
//! The reading asks only what [`ContactSupport`] states: the two surfaces
//! in the order asked, the carrier, its span, the band and the reach of the
//! faces. The body enters as the reach alone, which is two numbers, so an
//! edge whose two faces are cut elsewhere keeps its reading where the
//! numbers stay. The edge's own certificate holds it beside the locus
//! ([`crate::LocusCertificate`]), and every door that hands that certificate
//! on hands this too.
//!
//! **What it covers is decided here, never on a door's word**
//! ([`ContactCertificate::covers`]): every field of the support compared
//! with the asker's, each value by [`Real::same_value`]. An edge that was
//! moved, mirrored, scaled, split or put between other surfaces has another
//! support, and its contact is read again. A scalar whose values are never
//! the same (a dual, `Sym`, `Probe`) reads none.
//!
//! **Only a proof is held**: one crossing of one sign over the whole edge,
//! or a touch along all of it. A contact that turns, or that is left
//! undecided, is read at each ask. So is one whose reading asked a face's
//! cover ([`crate::CoverWatch`]): how far a cover reaches is no part of the
//! support.
//!
//! **A read leaves what the reading left**: its decisions are replayed in
//! the reading's place, and in every test build the asker's own support is
//! read again beside it and must give the same answer and the same
//! decisions ([`k_stats::replay_or_derive`]).

use std::sync::Arc;

use geom::{Curve3, Surface};
use geom_core::k_stats::{self, Got, Replayable};
use geom_core::{Band, Decide, Indeterminate, Real};

use crate::contact::{Contact, Crossed};
#[cfg(any(test, feature = "read-pins-testing"))]
use crate::locus_certificate::Certified;
use crate::reach::{CoverWatch, HeldReach, ReachBounds};

/// **All that the contact of two analytic surfaces along an edge is read
/// from.** The reader ([`crate::edge_wedge::analytic_contact`]) is handed
/// this and nothing else, so what it comes to read is a field here, and
/// [`ContactCertificate::covers`] does not compile until it compares it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ContactSupport<'a, 'r, T: Real> {
    /// The two surfaces in the order asked: a crossing's sign is read off
    /// their normals in that order.
    pub(crate) faces: [&'a Surface<T>; 2],
    pub(crate) carrier: &'a Curve3<T>,
    pub(crate) span: (T, T),
    pub(crate) reach: ReachBounds<'r, T>,
    pub(crate) band: Band,
}

/// What [`crate::contact`] reads of an edge: `None` where no identity means
/// reaches it.
pub(crate) type ContactRead<T> = Option<Result<Contact<T>, Indeterminate>>;

/// A contact proved along the whole edge: the two of [`Contact`]'s answers
/// that refuse no edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Met {
    Crossing(Crossed),
    Touching,
}

impl Met {
    /// What `read` proves, where it proves a class over the whole edge.
    fn of<T>(read: &ContactRead<T>) -> Option<Self> {
        match read {
            Some(Ok(Contact::Crossing(crossed))) => Some(Self::Crossing(*crossed)),
            Some(Ok(Contact::Touching)) => Some(Self::Touching),
            Some(Ok(Contact::Mixed { .. } | Contact::Crossings { .. }) | Err(_)) | None => None,
        }
    }

    fn contact<T>(self) -> Contact<T> {
        match self {
            Self::Crossing(crossed) => Contact::Crossing(crossed),
            Self::Touching => Contact::Touching,
        }
    }
}

/// **A contact read over one support** (module docs). Made only by reading
/// it ([`Self::read_or_derive`]). Cheap to clone: the reading is shared.
#[derive(Clone, Debug)]
pub(crate) struct ContactCertificate<T: Real>(Arc<Reading<T>>);

/// The support as it is held, what was read over it, and the decisions of
/// that reading, which a read replays.
#[derive(Debug)]
struct Reading<T: Real> {
    faces: [Surface<T>; 2],
    carrier: Curve3<T>,
    span: (T, T),
    reach: HeldReach<T>,
    band: Band,
    met: Met,
    recorded: Replayable,
}

#[cfg(any(test, feature = "test-support"))]
impl<T: Real> ContactCertificate<T> {
    /// Whether `other` holds the same reading, every field: the support by
    /// its stored numbers, the rest by equality.
    pub(crate) fn stored_numbers_equal<U: Real>(&self, other: &ContactCertificate<U>) -> bool {
        use geom_core::scalar_map::stored_numbers as n;
        let Reading {
            faces,
            carrier,
            span,
            reach,
            band,
            met,
            recorded,
        } = &*self.0;
        let theirs = &*other.0;
        n(faces) == n(&theirs.faces)
            && n(carrier) == n(&theirs.carrier)
            && n(span) == n(&theirs.span)
            && n(reach) == n(&theirs.reach)
            && *band == theirs.band
            && *met == theirs.met
            && *recorded == theirs.recorded
    }
}

/// Whether two surfaces state every number alike, a frame's second axis
/// too, which [`Surface::shares_content_by`] leaves to the other two.
fn same_surface<T: Real>(a: &Surface<T>, b: &Surface<T>) -> bool {
    a.shares_content_by(b, T::same_value) && same_second_axis(a.frame(), b.frame())
}

/// Whether two carriers state every number alike, as [`same_surface`].
fn same_carrier<T: Real>(a: &Curve3<T>, b: &Curve3<T>) -> bool {
    let frame = |c: &Curve3<T>| c.conic().map(|conic| conic.frame());
    a.same_content_by(b, T::same_value) && same_second_axis(frame(a), frame(b))
}

fn same_second_axis<T: Real>(a: Option<geom::Frame<T>>, b: Option<geom::Frame<T>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            let (v, w) = (a.v_ref(), b.v_ref());
            v.x.same_value(w.x) && v.y.same_value(w.y) && v.z.same_value(w.z)
        }
        _ => false,
    }
}

impl<T: Decide> ContactCertificate<T> {
    /// **Whether this reading is `asked`'s own**: every number of the two
    /// supports alike, the surfaces in one order, at one band. Each support
    /// is taken apart whole, so a field added to either is compared or does
    /// not compile.
    fn covers(&self, asked: &ContactSupport<'_, '_, T>) -> bool {
        let Reading {
            faces: [plus, minus],
            carrier,
            span: (t0, t1),
            reach,
            band,
            met: _,
            recorded: _,
        } = &*self.0;
        let ContactSupport {
            faces: [asked_plus, asked_minus],
            carrier: asked_carrier,
            span: (asked_t0, asked_t1),
            reach: asked_reach,
            band: asked_band,
        } = asked;
        band == asked_band
            && t0.same_value(*asked_t0)
            && t1.same_value(*asked_t1)
            && reach.is(asked_reach)
            && same_carrier(carrier, asked_carrier)
            && same_surface(plus, asked_plus)
            && same_surface(minus, asked_minus)
    }

    /// **The contact over `asked`**, off the first of `kept` that covers it,
    /// or read; and the certificate of it for the edge to hold, where the
    /// reading is one (module docs).
    pub(crate) fn read_or_derive(
        kept: &[&Self],
        asked: ContactSupport<'_, '_, T>,
    ) -> (ContactRead<T>, Option<Self>) {
        let held = kept
            .iter()
            .find(|held| held.covers(&asked) && held.0.recorded.here().is_some());
        #[cfg(any(test, feature = "read-pins-testing"))]
        crate::locus_certificate::counts::tally(Certified::Contact, held.is_some());
        let derive = || {
            let watch = CoverWatch::of(asked.reach);
            let read = crate::edge_wedge::analytic_contact(ContactSupport {
                reach: watch.bounds(),
                ..asked
            });
            (read, watch.read())
        };
        let agree = |(held, held_covers): &(ContactRead<T>, bool),
                     again: &(ContactRead<T>, bool)| {
            Met::of(held).is_some() && Met::of(held) == Met::of(&again.0) && *held_covers == again.1
        };
        let answer = held.map(|held| {
            let read = Some(Ok(held.0.met.contact()));
            ((read, false), &held.0.recorded)
        });
        match k_stats::replay_or_derive(answer, derive, agree) {
            Got::Held((read, _)) => (read, held.map(|&held| held.clone())),
            Got::Derived((read, cover_read), recorded) => {
                let proved = Met::of(&read).filter(|_| !cover_read);
                let certificate = proved.map(|met| {
                    let ContactSupport {
                        faces,
                        carrier,
                        span,
                        reach,
                        band,
                    } = asked;
                    Self(Arc::new(Reading {
                        faces: [faces[0].clone(), faces[1].clone()],
                        carrier: carrier.clone(),
                        span,
                        reach: HeldReach::of(reach),
                        band,
                        met,
                        recorded,
                    }))
                });
                (read, certificate)
            }
        }
    }
}
