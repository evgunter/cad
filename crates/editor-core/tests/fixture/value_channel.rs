//! **The value-channel digest** — the ONE feed a cross-scalar
//! differential reads, so that "bit-identical to the `f64` run" means
//! the same thing in every suite that claims it.
//!
//! # What a value channel is
//!
//! A scalar the kernel evaluates at either IS an `f64` with
//! decoration (`Dual64`'s tangent, `Probe`'s recording) or CARRIES an
//! `f64` interval. [`ValueChannelBits`] is that scalar's own value
//! channel as EXACT BITS, and a differential quantifies over it: at
//! the interval pair the bits are `repr_bits`, decoration included, so
//! a decoration drift cannot hide behind equal endpoints.
//!
//! **Bits, never `==`.** `NaN != NaN` and `-0.0 == 0.0` both lie about
//! a wrapper: a channel that could not tell `-0.0` from `0.0` is not
//! checking one. Every scalar enters through `to_bits`/`repr_bits`
//! and every comparison is over the resulting words.
//!
//! # What it reads, and what it does not
//!
//! For every node in evaluation order: the result's arm
//! (`Ok`/`Failed`/`Poisoned`), the payload's arm, and the payload's
//! stored geometry read through the scalar's own value channel — every
//! body point, every profile loop's vertices and
//! arc carriers, plus arena counts.
//!
//! It does NOT read curve carriers, surface geometry, or pcurves, and
//! it reads a `Failed` node's error by its class alone
//! (`NodeErrorKind::class`, no payload) and a `Poisoned` node's
//! ancestor not at all past the arm tag. A consumer that needs those asserts them
//! beside this digest rather than inside it (`m4_pr8_k_probe`'s
//! differential does), and the adopted review digests sample the
//! carriers (`r1_dual_probes`, `r2_m10_di_probes`).
//!
//! # Four entry points over one feed
//!
//! [`value_digest`] folds the whole evaluation into one word — what a
//! row comparing two runs wholesale wants. [`value_digest_nodes`]
//! gives one word PER NODE over the same feed, so a differential that
//! diverges can name the first node it diverged at instead of
//! reporting that two numbers differ. Both call one `feed_node`, so
//! the two shapes cannot drift apart. [`body_digest`] reads ONE body,
//! for a row comparing product bodies with no evaluation to walk, and
//! [`props_digest`] reads one mass-properties certificate.
//! [`tangent_digest_nodes`] is [`value_digest_nodes`]' feed with one
//! tangent slot of a dual fed beside each value, for a differential
//! between two dual runs' derivatives.
//! [`fold_words`] folds words a caller collected into one, so a row
//! printing a single number for its run does not hand-roll a hash.
//!
//! **Everything but [`Digest::u64`] is private**, and that is the
//! module's whole defence. The primitives assemble a feed; a caller
//! holding them writes a fifth shape one file over, which is what this
//! module was extracted to stop. `u64` stays public only because a
//! [`ValueChannelBits`] impl for a scalar declared elsewhere — `Probe`,
//! which exists only under the `probe` feature — has to be written
//! where that scalar is visible.
//!
//! # What it does NOT read, per entry point
//!
//! [`props_digest`] reads every field of the certificate. The
//! evaluation walks read the payload's STORED geometry only: no curve
//! carriers, no surface geometry, no pcurves, and nothing outside the
//! payload — a `NodeValue`'s name table, verdict and escalation logs,
//! keys, contacts, carried declarations and frame placement are
//! scalar-free or `f64`-only channels a caller compares directly.

use editor_core::{
    AssertionVerdict, BooleanValue, Dimension, Evaluation, NodeStanding, RecipeNodeId, SplitSide,
    Stand, ValuePayload,
};
use geom_core::Decide;
use topo::{Body, MassProperties};

/// A scalar's VALUE CHANNEL as exact bits — what "bit-identical to the
/// base scalar's run" quantifies over. At the interval pair this is
/// `repr_bits`, decoration included, so a decoration drift cannot hide
/// behind equal endpoints.
pub trait ValueChannelBits: Copy {
    /// Feed this scalar's value channel, exactly.
    fn feed(self, d: &mut Digest);
}

impl ValueChannelBits for f64 {
    fn feed(self, d: &mut Digest) {
        d.u64(self.to_bits());
    }
}

/// A dual's value channel, and beside it the tangent slot the digest
/// reads ([`tangent_digest_nodes`]), when it reads one.
impl<D: geom_core::Tangent<f64>> ValueChannelBits for geom_core::Dual<f64, D> {
    fn feed(self, d: &mut Digest) {
        d.u64(self.value.to_bits());
        if let Some(slot) = d.slot {
            d.u64(self.slot(slot).map_or(u64::MAX, f64::to_bits));
        }
    }
}

impl ValueChannelBits for geom_core::Interval {
    fn feed(self, d: &mut Digest) {
        let (lo, hi, dec) = self.repr_bits();
        d.u64(lo);
        d.u64(hi);
        d.u64(u64::from(dec));
    }
}

/// As the `f64` dual's: the value channel, and beside it the tangent
/// slot the digest reads, when it reads one.
impl<D: geom_core::Tangent<geom_core::Interval>> ValueChannelBits
    for geom_core::Dual<geom_core::Interval, D>
{
    fn feed(self, d: &mut Digest) {
        self.value.feed(d);
        if let Some(slot) = d.slot {
            match self.slot(slot) {
                Some(t) => t.feed(d),
                None => d.u64(u64::MAX),
            }
        }
    }
}

/// FNV-1a 64 over the evaluation's value-channel bits (module docs),
/// with the count of words actually fed beside it.
///
/// **The count is not bookkeeping.** A differential whose two arms
/// both digest an empty feed agrees, and agreeing over nothing is the
/// failure mode a new instrument is most likely to ship with. A caller
/// asserts [`Digest::fed`] is positive and the vacuous pass is gone.
pub struct Digest {
    hash: u64,
    fed: usize,
    /// The tangent slot a dual feeds beside its value, or none.
    slot: Option<geom_core::TangentSlot>,
}

impl Digest {
    /// A fresh digest at the FNV-1a offset basis, having fed nothing.
    fn new() -> Self {
        Self {
            hash: 0xcbf2_9ce4_8422_2325,
            fed: 0,
            slot: None,
        }
    }

    /// The hash of everything fed so far.
    fn hash(&self) -> u64 {
        self.hash
    }

    /// How many words have been fed.
    fn fed(&self) -> usize {
        self.fed
    }

    /// Feed one exact word. The ONE primitive outside this module: a
    /// `ValueChannelBits` impl for a scalar the kernel gains later is
    /// written wherever that scalar is visible, and needs this. Nothing
    /// else is exported, because a caller holding the geometry
    /// primitives can assemble a FOURTH shape of the feed, which is the
    /// drift this module exists to remove.
    pub fn u64(&mut self, x: u64) {
        self.fed += 1;
        for b in x.to_le_bytes() {
            self.hash ^= u64::from(b);
            self.hash = self.hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    /// Feed one scalar through its own value channel.
    fn scalar<T: ValueChannelBits>(&mut self, x: T) {
        x.feed(self);
    }

    /// Feed a point's three coordinates.
    fn point3<T: Decide + ValueChannelBits>(&mut self, p: geom_core::Point3<T>) {
        self.scalar(p.x);
        self.scalar(p.y);
        self.scalar(p.z);
    }

    /// Feed a vector's three components.
    fn vec3<T: Decide + ValueChannelBits>(&mut self, v: geom_core::Vec3<T>) {
        self.scalar(v.x);
        self.scalar(v.y);
        self.scalar(v.z);
    }

    /// Feed a body's arena counts and every stored point.
    fn body<T: Decide + ValueChannelBits>(&mut self, body: &Body<T>) {
        self.u64(body.solids().count() as u64);
        self.u64(body.faces().count() as u64);
        self.u64(body.edges().count() as u64);
        self.u64(body.vertices().count() as u64);
        for (_k, p) in body.points() {
            self.point3(*p);
        }
    }
}

/// One node's record: its id, its result arm, and its payload read
/// through the scalar's value channel. The single feed both entry
/// points below share.
fn feed_node<T: topo::AtRestPolicy + Decide + ValueChannelBits>(
    d: &mut Digest,
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) {
    d.u64(u64::from(id.0.ordinal()));
    d.u64(id.0.digest());
    match ev.stand(id) {
        Err(NodeStanding::NotInDocument { .. } | NodeStanding::NotAsked { .. }) => d.u64(0),
        Err(NodeStanding::Members { .. }) => unreachable!("`stand` answers a family as one"),
        // A refusal by its class: which arm refused, without the
        // payload (whose numbers are a lane's), so a differential sees a
        // refusal change kind.
        Err(NodeStanding::Failed { .. }) => {
            let e = crate::fixture::own_failure(ev, id).expect("a failed node's own error");
            d.u64(1);
            for b in format!("{:?}", e.kind.class()).bytes() {
                d.u64(u64::from(b));
            }
        }
        Err(NodeStanding::Poisoned { .. }) => d.u64(2),
        // A family of bodies: the bodies its read gathers at port 0
        // (`FamilyResult::bodies`), each place in member order, a word
        // of its own at an empty member — as its `Instances` value was.
        Ok(Stand::Family(family)) if family.of_bodies() => {
            d.u64(3);
            d.u64(18);
            let bodies = family
                .bodies_of_family()
                .expect("a family of bodies gathers");
            d.u64(bodies.places.len() as u64);
            for place in &bodies.places {
                match &place.body {
                    None => d.u64(0),
                    Some(b) => {
                        d.u64(1);
                        d.body(b.body());
                    }
                }
            }
        }
        // A family of anything else, as its `Family` value was digested:
        // its members are its own nodes' values, digested where each is
        // read.
        Ok(Stand::Family(_)) => {
            d.u64(3);
            d.u64(25);
        }
        Ok(Stand::Value(v)) => {
            d.u64(3);
            match &v.payload {
                ValuePayload::Profile(p) => {
                    d.u64(13);
                    for lp in p.validated.loops() {
                        d.u64(lp.vertices().len() as u64);
                        for (v, s) in lp.vertices().iter().zip(lp.segments()) {
                            d.scalar(v.x);
                            d.scalar(v.y);
                            match s.kind {
                                profile::SegmentKind::Line { .. } => d.u64(0),
                                profile::SegmentKind::Arc { arc, turn, .. } => {
                                    d.u64(match turn {
                                        geom_core::ArcSweep::Cw => 2,
                                        geom_core::ArcSweep::Ccw => 1,
                                    });
                                    d.scalar(arc.centre.x);
                                    d.scalar(arc.centre.y);
                                    d.scalar(arc.radius);
                                    d.scalar(arc.sweep);
                                }
                                profile::SegmentKind::Ellipse { ellipse, turn, .. } => {
                                    d.u64(match turn {
                                        geom_core::ArcSweep::Cw => 4,
                                        geom_core::ArcSweep::Ccw => 3,
                                    });
                                    d.scalar(ellipse.centre.x);
                                    d.scalar(ellipse.centre.y);
                                    d.scalar(ellipse.principal.get().x);
                                    d.scalar(ellipse.principal.get().y);
                                    d.scalar(ellipse.semi_u);
                                    d.scalar(ellipse.semi_v);
                                    d.scalar(ellipse.sweep);
                                }
                            }
                        }
                    }
                }
                ValuePayload::Body(b) => {
                    d.u64(14);
                    d.body(b.body());
                }
                ValuePayload::Boolean(BooleanValue::Empty) => d.u64(15),
                ValuePayload::Boolean(BooleanValue::Body { body, .. }) => {
                    d.u64(16);
                    d.body(body.body());
                }
                ValuePayload::Split { above, below } => {
                    d.u64(17);
                    for side in [above, below] {
                        match side {
                            SplitSide::Empty => d.u64(0),
                            SplitSide::Body(b) => {
                                d.u64(1);
                                d.body(b.body());
                            }
                        }
                    }
                }
                // 20 and 25 were a mate's and a gauge's, and 28 a
                // placement's keyed copies, retired.
                // The measured quantity IS a lane value, so it is
                // digested through the same value-channel bracket
                // every coordinate takes.
                ValuePayload::Measure { value, dim, .. } => {
                    d.u64(21);
                    d.u64(match dim {
                        Dimension::Length => 1,
                        Dimension::Angle => 2,
                        Dimension::Count => 3,
                        Dimension::Scalar => 4,
                    });
                    d.scalar(*value);
                }
                ValuePayload::Assertion(verdict) => {
                    d.u64(22);
                    d.u64(match verdict.holds() {
                        Some(true) => 1,
                        Some(false) => 2,
                        None => 3,
                    });
                    match verdict {
                        AssertionVerdict::Holds { measured, bound }
                        | AssertionVerdict::Violated { measured, bound } => {
                            d.scalar(*measured);
                            d.scalar(*bound);
                        }
                        AssertionVerdict::Unevaluated { .. } => {}
                        AssertionVerdict::Clearance(report) => {
                            for b in report.serialize().bytes() {
                                d.u64(u64::from(b));
                            }
                        }
                        // Its numbers are plain f64 at every lane, so they are
                        // words and no lane's value.
                        AssertionVerdict::Releases(verdict) => {
                            use editor_core::mould::ReleaseVerdict;
                            if let ReleaseVerdict::Undercut(line) = &**verdict {
                                let numbers = line.from.iter().chain(&line.to);
                                for x in numbers.chain([&line.gap, &line.reach]) {
                                    d.u64(x.to_bits());
                                }
                            }
                        }
                        AssertionVerdict::LeastDraft(verdict) => {
                            use editor_core::mould::DraftVerdict;
                            if let DraftVerdict::Short(short) = &**verdict {
                                let ends = [&short.behind, &short.tall];
                                let ends = ends.into_iter().flat_map(|b| [&b.below, &b.above]);
                                for x in short.at.iter().chain([&short.lean]).chain(ends) {
                                    d.u64(x.to_bits());
                                }
                            }
                        }
                    }
                }
                ValuePayload::Datum(_) => d.u64(26),
                ValuePayload::Path(path) => {
                    d.u64(27);
                    for leg in path.chain.legs() {
                        d.scalar(leg.from.x);
                        d.scalar(leg.from.y);
                        d.scalar(leg.to.x);
                        d.scalar(leg.to.y);
                        match leg.segment {
                            profile::ConstructedSegment::Line { stride } => {
                                d.scalar(stride.length())
                            }
                            profile::ConstructedSegment::Arc { arc, .. } => {
                                d.scalar(arc.radius * arc.sweep.abs())
                            }
                            // Its length is no closed form of what it stores, so what it stores is read.
                            profile::ConstructedSegment::Ellipse { ellipse } => {
                                for x in [
                                    ellipse.centre.x,
                                    ellipse.centre.y,
                                    ellipse.semi_u,
                                    ellipse.semi_v,
                                    ellipse.sweep,
                                ] {
                                    d.scalar(x);
                                }
                                let along = ellipse.principal.get();
                                d.scalar(along.x);
                                d.scalar(along.y);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One body's arena counts and stored points, as a word and the count
/// of words fed. The shape a row comparing two runs' PRODUCT bodies
/// wants, where there is no evaluation to walk.
pub fn body_digest<T: Decide + ValueChannelBits>(body: &Body<T>) -> (u64, usize) {
    let mut d = Digest::new();
    d.body(body);
    (d.hash(), d.fed())
}

/// One mass-properties certificate, as a word and the count of words
/// fed: the closed-form faces' two sums through the lane's own value
/// channel, the quadrature's two enclosures by their ends, and the two
/// reported numbers and their pads as the raw `f64` words they are at
/// every scalar.
///
/// It lives here and not in its caller because "compare a
/// `MassProperties` by bits" is written in about thirty places in this
/// tree, each with its own answer to whether the PADS are part of the
/// comparison — and a spelling that omits them compares less than it
/// says it does.
pub fn props_digest<T: Decide + ValueChannelBits>(m: &MassProperties<T>) -> (u64, usize) {
    let mut d = Digest::new();
    d.scalar(m.closed.volume);
    d.scalar(m.closed.surface_area);
    for enclosure in m.quadrature.iter().flat_map(|q| [q.volume, q.surface_area]) {
        d.scalar(enclosure);
    }
    d.u64(m.volume.to_bits());
    d.u64(m.surface_area.to_bits());
    d.u64(m.volume_pad.to_bits());
    d.u64(m.area_pad.to_bits());
    (d.hash(), d.fed())
}

/// Fold a sequence of digest words into one — for a row that collected
/// per-node or per-certificate words and wants a single number to print
/// beside its census.
pub fn fold_words(words: impl IntoIterator<Item = u64>) -> u64 {
    let mut d = Digest::new();
    for w in words {
        d.u64(w);
    }
    d.hash()
}

/// The whole evaluation's value channel as one word — what a row
/// comparing two runs wholesale reads.
pub fn value_digest<T: topo::AtRestPolicy + Decide + ValueChannelBits>(ev: &Evaluation<T>) -> u64 {
    let mut d = Digest::new();
    for &id in &ev.order {
        feed_node(&mut d, ev, id);
    }
    d.hash()
}

/// The same feed, one word PER NODE, in evaluation order, with the
/// words fed for that node beside it.
///
/// A differential over this can name the FIRST node two arms disagreed
/// at; one over [`value_digest`] can only report that two numbers
/// differ, which for a corpus of thirty documents is a starting point
/// and not a finding.
pub fn value_digest_nodes<T: topo::AtRestPolicy + Decide + ValueChannelBits>(
    ev: &Evaluation<T>,
) -> Vec<(RecipeNodeId, u64, usize)> {
    ev.order
        .iter()
        .map(|&id| {
            let mut d = Digest::new();
            feed_node(&mut d, ev, id);
            (id, d.hash(), d.fed())
        })
        .collect()
}

/// [`value_digest_nodes`]' feed with one TANGENT slot of a dual fed
/// beside each value: what a differential between two dual runs'
/// derivatives quantifies over (a slot past the tangent's count feeds a
/// word of its own), at a dual over `f64` and over `Interval` alike. At
/// a scalar with no tangent it is the value feed.
pub fn tangent_digest_nodes<T: topo::AtRestPolicy + Decide + ValueChannelBits>(
    ev: &Evaluation<T>,
    slot: geom_core::TangentSlot,
) -> Vec<(RecipeNodeId, u64, usize)> {
    ev.order
        .iter()
        .map(|&id| {
            let mut d = Digest::new();
            d.slot = Some(slot);
            feed_node(&mut d, ev, id);
            (id, d.hash(), d.fed())
        })
        .collect()
}

/// **A body node's word, its body where it stands**: what
/// [`value_digest_nodes`] feeds for a `Body` payload, without the node's
/// id and with the body composed into its space
/// ([`crate::fixture::in_space`]) first, and the words fed; a family's word is each member's body, in member
/// order. `None` for a node whose value is neither.
///
/// A placement's copy is its source's body under its frame (D10
/// `[placement.frame]`), so the plain word digests the source's
/// coordinates; this one digests where the copy stands.
pub fn placed_body_digest(ev: &Evaluation<f64>, id: RecipeNodeId) -> Option<(u64, usize)> {
    let mut d = Digest::new();
    let v = match ev.stand(id) {
        Ok(Stand::Value(v)) => v,
        // A family of bodies: each member's body, in member order, and a
        // word of its own at an empty member.
        Ok(Stand::Family(family)) if family.of_bodies() => {
            let bodies = family.bodies_of_family().ok()?;
            d.u64(15);
            d.u64(bodies.places.len() as u64);
            for place in &bodies.places {
                match &place.body {
                    None => d.u64(0),
                    Some(b) => d.body(&crate::fixture::in_space(b)),
                }
            }
            return Some((d.hash(), d.fed()));
        }
        _ => return None,
    };
    match &v.payload {
        ValuePayload::Body(b) => {
            d.u64(14);
            d.body(&crate::fixture::in_space(b));
        }
        _ => return None,
    }
    Some((d.hash(), d.fed()))
}
