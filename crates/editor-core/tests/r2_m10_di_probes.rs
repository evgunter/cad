//! **R2's adversarial consumer probes for M10-DI** (the Dual contract
//! implementation, PR #1154, frozen head `2435345d`). Independent
//! derivations — nothing here re-reads the unit's own digest; the deep
//! digest below is a second, wider instrument derived from the `Body`
//! arenas directly.
//!
//! What this suite adds over `m10_di_dual_corpus.rs`:
//!
//! 1. **A deeper value-channel instrument.** The unit's digest reads
//!    arena COUNTS plus vertex POINTS; a `Body<T>` also stores
//!    `CurveGeom<T>` carriers (line/circle/ellipse/NURBS control
//!    points, certified params) and `Surface<T>` geometry (plane
//!    frames, quadric parameters, NURBS control nets) — all of it
//!    T-valued and none of it read by the unit's row. The deep digest
//!    here walks those arenas too, so a value-channel divergence
//!    confined to, say, a loft wall's control net goes red HERE even
//!    though the unit's row would stay green.
//! 2. **A no-contamination oracle for threaded priors.** The unit
//!    asserts reuse/recompute COUNTS after a parameter bump; equal
//!    counts cannot see a node that reused the WRONG entry. The row
//!    here asserts the whole after-eval is deep-digest-identical to a
//!    fresh evaluation of the bumped document.
//! 3. **The census door at `Dual64`.** The gather's census is the third
//!    DL3 gating site (`AtRestPolicy::census_at_rest`) and the
//!    unit's suites never drive it at a dual; the row here does, over
//!    every corpus document, its gathers compared with `f64`.
//! 4. **An own-authored consumer document** built through the public
//!    edit API (arc profile → extrude → tilted split → boolean-free
//!    product) and driven at `Dual64` as an API consumer would.
//!
//! Evidence-only rows are marked in their doc comments; they assert
//! current facts a reviewer needed visible, and may be retired with
//! the review per the standing reviewer-suite policy. No fuzzing: every
//! row is a static-fixture enumeration over the committed corpus
//! (implementer-discipline §8: a witness you can write down is not a search).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;
use crate::fixture;

use corpus::{documents, eval, failures};
use editor_core::eval::KeyHasher;
use editor_core::{
    AssertionVerdict, BooleanValue, CancelToken, Dimension, EvalOptions, Evaluation, LoopProgram,
    Node, NodeStanding, ProfileProgram, SplitSide, Stand, ValuePayload, eval::ContentKey,
    product_recorded,
};
use geom::{Curve3, Surface};
use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, Decide, Dual64, Tol};
use topo::{Body, CurveGeom};

/// FNV-1a 64 (independent constants derivation: offset basis
/// 14695981039346656037, prime 1099511628211).
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Self(14_695_981_039_346_656_037)
    }
    fn u64(&mut self, x: u64) {
        for b in x.to_le_bytes() {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(1_099_511_628_211);
        }
    }
    /// A scalar's value channel, as bits, read through the scalar's
    /// own bracket: at `f64` lo = hi = the value; at `Dual` the
    /// bracket is the value channel's by the `Bounds for Dual`
    /// delegation. Both ends fed, so an asymmetric bracket cannot
    /// hide either.
    fn s<T: Bounds>(&mut self, x: T) {
        self.u64(x.lo().to_bits());
        self.u64(x.hi().to_bits());
    }
    fn p3<T: Decide + Bounds>(&mut self, p: &geom_core::Point3<T>) {
        self.s(p.x);
        self.s(p.y);
        self.s(p.z);
    }
    fn v3<T: Decide + Bounds>(&mut self, v: &geom_core::Vec3<T>) {
        self.s(v.x);
        self.s(v.y);
        self.s(v.z);
    }

    fn curve3<T: Decide + Bounds>(&mut self, c: &Curve3<T>) {
        match c {
            Curve3::Line(geom::Line { origin, dir }) => {
                self.u64(40);
                self.p3(origin);
                self.v3(&dir.get());
            }
            Curve3::Circle(circle) => {
                let (center, axis, u_ref) = (
                    circle.frame().origin(),
                    circle.frame().axis(),
                    circle.frame().u_ref(),
                );
                let radius = circle.radius();
                self.u64(41);
                self.p3(&center);
                self.v3(&axis);
                self.s(radius);
                self.v3(&u_ref);
            }
            Curve3::Ellipse(ellipse) => {
                let (center, axis, u_ref) = (
                    ellipse.frame().origin(),
                    ellipse.frame().axis(),
                    ellipse.frame().u_ref(),
                );
                let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
                self.u64(42);
                self.p3(&center);
                self.v3(&axis);
                self.s(semi_u);
                self.s(semi_v);
                self.v3(&u_ref);
            }
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                self.u64(44);
                self.p3(&center);
                self.v3(&axis);
                self.v3(&u_ref);
                self.s(major_radius);
                self.s(minor_radius);
                self.s(*offset);
            }
            Curve3::Nurbs(n) => {
                self.u64(43);
                self.u64(n.control().len() as u64);
                for p in n.control() {
                    self.p3(p);
                }
                for w in n.point_weights().unwrap() {
                    self.u64(w.to_bits());
                }
                for k in n.knots_f64_interim().knots() {
                    self.u64(k.to_bits());
                }
            }
            // The whole loop's net and where its base turn starts.
            Curve3::Periodic(p) => {
                self.u64(45);
                for q in p.whole_loop().control() {
                    self.p3(q);
                }
                for k in p.turn_breaks() {
                    self.u64(k.to_bits());
                }
            }
        }
    }

    fn surface<T: Decide + Bounds>(&mut self, s: &Surface<T>) {
        match s {
            Surface::Plane { frame } => {
                let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                self.u64(60);
                self.p3(&origin);
                self.v3(&normal);
                self.v3(&u_ref);
            }
            Surface::Cylinder { frame, radius } => {
                let (origin, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                self.u64(61);
                self.p3(&origin);
                self.v3(&axis);
                self.s(radius.get());
                self.v3(&u_ref);
            }
            Surface::Cone(cone) => {
                let (apex, axis, u_ref) = (cone.apex(), cone.axis(), cone.u_ref());
                self.u64(62);
                self.p3(&apex);
                self.v3(&axis);
                self.s(cone.slope().get());
                self.v3(&u_ref);
            }
            Surface::Sphere { frame, radius } => {
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                self.u64(63);
                self.p3(&center);
                self.s(radius.get());
                self.v3(&axis);
                self.v3(&u_ref);
            }
            Surface::Torus { frame, ring } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                self.u64(64);
                self.p3(&center);
                self.v3(&axis);
                self.s(major_radius);
                self.s(minor_radius);
                self.v3(&u_ref);
            }
            Surface::EllipticCylinder { frame, section } => {
                let (origin, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                self.u64(69);
                self.p3(&origin);
                self.v3(&axis);
                self.s(section.semi_u());
                self.s(section.semi_v());
                self.v3(&u_ref);
            }
            Surface::Spheroid { frame, radii } => {
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                self.u64(68);
                self.p3(&center);
                self.v3(&axis);
                self.s(radii.equatorial_radius());
                self.s(radii.polar_radius());
                self.v3(&u_ref);
            }
            Surface::Spindle { frame, sheet, .. } => {
                let (major_radius, minor_radius) = sheet.radii();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                self.u64(67);
                self.p3(&center);
                self.v3(&axis);
                self.s(major_radius);
                self.s(minor_radius);
                self.v3(&u_ref);
            }
            Surface::Nurbs(n) => {
                self.u64(65);
                let (cu, cv) = n.control_counts();
                self.u64(cu as u64);
                self.u64(cv as u64);
                for p in n.control() {
                    self.p3(p);
                }
                for w in n.point_weights().unwrap() {
                    self.u64(w.to_bits());
                }
                for k in n.knots_u_f64_interim().knots() {
                    self.u64(k.to_bits());
                }
                for k in n.knots_v_f64_interim().knots() {
                    self.u64(k.to_bits());
                }
            }
            // Blind spot, disclosed: the approx payload's certificate
            // internals are not walked; the arm is pinned by tag.
            Surface::Approx(_) => self.u64(66),
        }
    }

    fn body<T: Decide + Bounds>(&mut self, body: &Body<T>) {
        self.u64(body.solids().count() as u64);
        self.u64(body.faces().count() as u64);
        self.u64(body.edges().count() as u64);
        self.u64(body.vertices().count() as u64);
        for (_k, p) in body.points() {
            self.p3(p);
        }
        for (_k, c) in body.curves() {
            match c {
                CurveGeom::Certified(ec) => {
                    self.u64(50);
                    self.curve3(ec.carrier());
                    let (t0, t1) = ec.params();
                    self.s(t0);
                    self.s(t1);
                }
                CurveGeom::NoCarrier(_) => self.u64(51),
            }
        }
        for (_k, s) in body.described_surfaces() {
            self.surface(s);
        }
    }
}

/// The deep per-node value-channel digest (module docs, instrument 1).
fn deep_digest<T: topo::AtRestPolicy + Decide + Bounds>(ev: &Evaluation<T>) -> u64 {
    let mut d = Fnv::new();
    for &id in &ev.order {
        d.u64(u64::from(id.0.ordinal()));
        d.u64(id.0.digest());
        match ev.stand(id) {
            Err(NodeStanding::NotInDocument { .. } | NodeStanding::NotAsked { .. }) => {
                d.u64(0);
            }
            Err(NodeStanding::Members { .. }) => unreachable!("`stand` answers a family as one"),
            Err(NodeStanding::Failed { .. }) => d.u64(1),
            Err(NodeStanding::Poisoned { .. }) => d.u64(2),
            // A family of bodies digests as its `Instances` value did:
            // the bodies its read gathers, each at its place.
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
            // A family of anything else digests as its `Family` value
            // did, its members its own nodes' values, digested where
            // each is read.
            Ok(Stand::Family(_)) => {
                d.u64(3);
                d.u64(19);
            }
            Ok(Stand::Value(v)) => {
                d.u64(3);
                match &v.payload {
                    ValuePayload::Profile(p) => {
                        d.u64(13);
                        for lp in p.validated.loops() {
                            d.u64(lp.vertices().len() as u64);
                            for (v, s) in lp.vertices().iter().zip(lp.segments()) {
                                d.s(v.x);
                                d.s(v.y);
                                if let profile::SegmentKind::Arc { arc, .. } = s.kind {
                                    d.s(arc.centre.x);
                                    d.s(arc.centre.y);
                                    d.s(arc.radius);
                                    d.s(arc.sweep);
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
                    ValuePayload::Datum(_) => d.u64(20),
                    ValuePayload::Path(path) => {
                        d.u64(23);
                        for leg in path.chain.legs() {
                            d.s(leg.from.x);
                            d.s(leg.from.y);
                            d.s(leg.to.x);
                            d.s(leg.to.y);
                            match leg.segment {
                                profile::ConstructedSegment::Line { stride } => {
                                    d.s(stride.length())
                                }
                                profile::ConstructedSegment::Arc { arc, .. } => {
                                    d.s(arc.radius * arc.sweep.abs())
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
                                        d.s(x);
                                    }
                                    let along = ellipse.principal.get();
                                    d.s(along.x);
                                    d.s(along.y);
                                }
                            }
                        }
                    }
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
                        d.s(*value);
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
                                d.s(*measured);
                                d.s(*bound);
                            }
                            AssertionVerdict::Unevaluated { .. } => {}
                            AssertionVerdict::Clearance(report) => {
                                for b in report.serialize().bytes() {
                                    d.u64(u64::from(b));
                                }
                            }
                            AssertionVerdict::Releases(_) | AssertionVerdict::LeastDraft(_) => {
                                for b in format!("{verdict:?}").bytes() {
                                    d.u64(u64::from(b));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    d.0
}

/// Instrument 1: the value channel is bit-identical to `f64` in the
/// CURVE and SURFACE arenas too — the T-valued geometry the unit's
/// digest does not read (NURBS control nets on `loft_prism` and
/// `die_composed`'s torus band included).
#[test]
fn deep_value_channel_identity_f64_vs_dual64_including_carrier_arenas() {
    for doc in documents() {
        let ev_f = eval::<f64>(&doc.doc);
        let ev_d = eval::<Dual64>(&doc.doc);
        assert!(
            failures(&ev_d).is_empty(),
            "{}: Dual64 evaluation not green",
            doc.name
        );
        assert_eq!(
            deep_digest(&ev_f),
            deep_digest(&ev_d),
            "{}: value channel diverged from f64 in the deep digest \
             (points, curve carriers, surface geometry)",
            doc.name
        );
    }
}

/// Instrument 1 at `Dual<Interval>`, one closed-form and one
/// NURBS-walled document (mirrors the unit's own draw).
#[test]
fn deep_value_channel_identity_interval_vs_dual_interval() {
    use geom_core::{DualInterval, Interval};
    // A LOUD row list (the unit suite's shape): a renamed document
    // fails the lookup rather than silently emptying the row.
    let docs = documents();
    for name in ["die", "loft_prism"] {
        let doc = docs
            .iter()
            .find(|d| d.name == name)
            .unwrap_or_else(|| panic!("row `{name}` is not in the corpus"));
        let ev_i = eval::<Interval>(&doc.doc);
        let ev_d = eval::<DualInterval>(&doc.doc);
        assert_eq!(
            deep_digest(&ev_i),
            deep_digest(&ev_d),
            "{}: Dual<Interval> value channel diverged in the deep digest",
            doc.name
        );
    }
}

/// Instrument 2: a threaded prior can never CONTAMINATE values — after
/// the corpus bump edit at `Dual64`, the incremental evaluation is
/// deep-digest-identical to a from-scratch evaluation of the bumped
/// document. (The unit's rows assert reuse/recompute counts, which a
/// wrong-entry reuse with the right count would satisfy.)
#[test]
fn threaded_prior_never_contaminates_values_at_dual64() {
    for doc in documents() {
        let prior = eval::<Dual64>(&doc.doc);
        let bumped = doc.bumped();
        let after = editor_core::test_support::evaluate_bound::<Dual64>(
            &bumped,
            Some(&prior),
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        let fresh = eval::<Dual64>(&bumped);
        assert_eq!(
            deep_digest(&after),
            deep_digest(&fresh),
            "{}: incremental result diverged from a fresh evaluation",
            doc.name
        );
    }
}

/// Instrument 3: the census door (DL3's third gating site,
/// `AtRestPolicy::census_at_rest`) at `Dual64`, over the whole
/// corpus — including the mate-carrying documents: a document gathers
/// at `Dual64` exactly where it gathers at `f64`, with a bit-identical
/// value channel. The corpus's `f64` census is empty, so a dual's census
/// (the base's, over the base body its finish copied out) is held where
/// it refuses: `topo`'s `props::at_rest_policy_tests::dual_finish_is_the_bases_over_its_copy`.
#[test]
fn the_gather_at_dual64_matches_f64() {
    let tol = Tol::witness();
    let mut gathered = 0usize;
    for doc in documents() {
        let ev_f = eval::<f64>(&doc.doc);
        let ev_d = eval::<Dual64>(&doc.doc);
        let f = editor_core::product_recorded(&doc.doc, &ev_f, tol);
        let d = editor_core::product_recorded(&doc.doc, &ev_d, tol);
        match (f, d) {
            (Ok(f), Ok(d)) => {
                let (mut a, mut b) = (Fnv::new(), Fnv::new());
                a.body(&f.body);
                b.body(&d.body);
                assert_eq!(a.0, b.0, "{}: the product's value channel", doc.name);
                gathered += 1;
            }
            (Err(_), Err(_)) => {}
            (f, d) => panic!(
                "{}: the gather disagreed across scalars: f64 {:?} vs Dual64 {:?}",
                doc.name,
                f.err(),
                d.err()
            ),
        }
    }
    assert!(gathered > 0, "the corpus gathered nothing at all");
}

/// Instrument 4: an own-authored consumer document through the public
/// edit API — an arc-walled disc extruded and split by a tilted plane
/// (curved section edges), driven at `Dual64` the way an API consumer
/// would, gathered through `product_recorded`, value channel checked
/// against `f64` with the deep digest.
#[test]
fn own_document_builds_at_dual64_with_f64_value_channel() {
    let mut r = fixture::Recorder::new();
    let disc = LoopProgram::circle(0.0, 0.0, 0.75).unwrap();
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![disc.into()],
        ids: Vec::new(),
        on: None,
    }));
    let puck = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: fixture::len(0.5),
        slide: editor_core::straight(),
    });
    let tool = fixture::plane_on_frame(
        &r.doc,
        puck,
        [0.1, 0.0, 0.25],
        [0.25f64.sin(), 0.0, 0.25f64.cos()],
    );
    let _split = r.insert(Node::Split {
        target: puck.into(),
        tool,
    });
    let doc = r.doc;

    let ev_f = eval::<f64>(&doc);
    let ev_d = eval::<Dual64>(&doc);
    assert!(
        failures(&ev_d).is_empty(),
        "own document not green at Dual64: {:?}",
        failures(&ev_d)
    );
    assert_eq!(deep_digest(&ev_f), deep_digest(&ev_d), "own doc channel");

    let tol = Tol::witness();
    let p_f = product_recorded(&doc, &ev_f, tol);
    let p_d = product_recorded(&doc, &ev_d, tol);
    // The two arms' products agree exactly, whatever each answers: a
    // dual's gate is its base's, run on the aggregate copied out
    // (DUAL-DESIGN DL3). At the rows' ε both gather, so this compares two
    // products and no gate refusal; a refusal at the gate is compared
    // node for node by `a_dual_builds_gate_refuses_where_its_record_does`.
    assert_eq!(
        format!("{:?}", p_f.as_ref().map(drop)),
        format!("{:?}", p_d.as_ref().map(drop)),
        "the two arms' products"
    );
}

/// EVIDENCE-ONLY (review record; retire freely): the DIRECT validation
/// door stays spellable at a dual — `AtRestPolicy` governs only the
/// evaluation service's gates. `topo::validate_geometric::<Dual64>`
/// still runs tier 1–3 with the quad lane's refusing dual arms: on a
/// NURBS-walled body it refuses typed (never silently), and on an
/// all-planar body it returns `Ok(())` — a tier-3 pass computed at a
/// dual, sound by value-channel delegation but indistinguishable at
/// the call site from a certified-scalar pass. Beside it,
/// `AtRestPolicy::finish::<Dual64>` returns the pair (`topo::OverBase`),
/// its verdict its base's — so the two adjacent doors' successes are
/// different TYPES, which is what this row puts on record.
#[test]
fn direct_validation_door_behavior_at_dual64() {
    let tol = Tol::witness();
    let docs = documents();
    let planar = docs.iter().find(|d| d.name == "die").unwrap();
    let ev = eval::<Dual64>(&planar.doc);
    let body = corpus::body_of(&ev, planar.result.unwrap());
    // `die` carries filleted (cylindrical/spherical) faces — curved but
    // closed-form; what matters here is that the door a dual CAN take
    // runs and answers. That door is the `_structural` twin: the composed
    // entry carries the +V invariant's certified bound and cannot be
    // called at a dual at all.
    let direct = topo::validate_geometric_structural(&body, tol);
    let policy = <Dual64 as topo::AtRestPolicy>::finish(topo::Built::of(body.clone()), tol);
    assert!(
        policy.is_ok(),
        "the policy arm finishes the copy at the base: {policy:?}"
    );
    if let Some(nurbs) = docs.iter().find(|d| d.name == "loft_prism")
        && let Some(result) = nurbs.result
    {
        let ev_n = eval::<Dual64>(&nurbs.doc);
        let body_n = corpus::body_of(&ev_n, result);
        // A NURBS-walled body is refused TYPED at the door a dual can
        // take, and by nothing else: the `_structural` door makes check 7
        // through the closed form, which has no flux for a described
        // NURBS wall and says so as `VolumeUncomputable` rather than
        // passing it unbounded. Nothing else the battery consults refuses
        // this body.
        let verdict = topo::validate_geometric_structural(&body_n, tol);
        assert!(
            matches!(&verdict, Err(errs) if !errs.is_empty() && errs.iter().all(|e| matches!(
                e,
                topo::ValidationError::VolumeUncomputable { .. }
            ))),
            "a NURBS-walled body is refused typed by the closed form's check 7, and \
             only there: {verdict:?}"
        );
    }
    // Record the die outcome either way — the row's value is the pair
    // of spellings being on the record, not a particular verdict.
    eprintln!("direct validate_geometric_structural::<Dual64>(die) = {direct:?}");
}

/// EVIDENCE-ONLY (review record; retire freely): `ContentBits::feed`
/// has no per-scalar domain separation — an `f64` pass feeding `a`
/// then `b` produces the SAME key bytes as one `Dual64` feeding
/// `Dual(a, b)`. That is a fact, not a defect: a memo lives inside one
/// monomorphic `Evaluation<T>` and a prior of a different `T` is
/// unrepresentable at the type level, so no lookup can cross the
/// aliased streams. This row makes the fact visible so the day keys
/// ever persist or cross scalars (the memo module's own "revisit
/// alongside PR 6 persistence" note) the collision is on record.
#[test]
fn cross_scalar_feed_streams_alias_and_the_type_system_is_the_guard() {
    use editor_core::ContentBits;
    let key_f64_pair = {
        let mut h = KeyHasher::new();
        2.0f64.feed(&mut h);
        5.0f64.feed(&mut h);
        h.finish()
    };
    let key_dual = {
        let mut h = KeyHasher::new();
        Dual64::new(2.0, 5.0).feed(&mut h);
        h.finish()
    };
    assert_eq!(
        key_f64_pair, key_dual,
        "the streams alias today; if this row ever goes red, the feed \
         gained framing and this record is stale"
    );
    // Within one scalar the fixed width IS the framing: no dual's
    // 16-byte feed can be a prefix or suffix confusion of another's.
    let a: ContentKey = {
        let mut h = KeyHasher::new();
        Dual64::new(2.0, 5.0).feed(&mut h);
        Dual64::new(7.0, 9.0).feed(&mut h);
        h.finish()
    };
    let b: ContentKey = {
        let mut h = KeyHasher::new();
        Dual64::new(2.0, 7.0).feed(&mut h);
        Dual64::new(5.0, 9.0).feed(&mut h);
        h.finish()
    };
    assert_ne!(a, b, "channel positions must not be re-groupable");
}
