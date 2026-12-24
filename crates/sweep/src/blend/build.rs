//! **The assembly half of the edge-blend unit** — both verbs' front
//! doors, turning a [`BatteryVerdict`](super::BatteryVerdict) into a
//! blended solid.
//!
//! # The ordering contract, structurally
//!
//! [`fillet_edges`] runs [`run_battery`] before any construction and
//! propagates its refusal unchanged. What precedes it reads and builds
//! nothing of the request's geometry: the operand gate
//! ([`operand_gate`], below), which reads the body for its finish, and
//! the request preamble ([`request_size`],
//! [`repeated_meet_gate`]), which reads only the request.
//! Nothing here mints a surface,
//! a point, or a topology entity before a verdict exists, and the one
//! predicate arm that answers after the battery (predicate 2's reach,
//! which needs the plan's feet) answers in the surgery before any
//! mutation — so every C8 predicate answers before anything is built,
//! kept by construction order, not by hope.
//!
//! # The operand is at rest
//!
//! Both doors take the scalar's finished body
//! ([`topo::AtRestPolicy::Finished`]), the Boolean's, the split's and the
//! shell's operand type, and return one: the blended body is finished at
//! the door's end ([`topo::AtRestPolicy::finish`]), its refusal
//! [`BlendError::NotFinished`].
//!
//! # The assembly front door
//!
//! The kernel has no face-soup constructor: bodies come only from
//! Euler operators. Every admissible request routes to the in-place
//! edge-blend **composition surgery** ([`super::surgery`]): split the
//! supports along the stored trimlines, excise the strips, graft the
//! blends — which is what carries a face's RINGS through and what
//! replaces a pip rim with a torus band. That module's docs state the
//! door as a predicate per chain kind, and what falls outside it
//! refuses typed through the `Unsupported*` frontier vocabulary, naming
//! itself.
//!
//! What lives here besides the entry point is the part of the
//! derivation that is about a SOURCE body rather than about the
//! mutation: a face's boundary cycle, a vertex's face orbit, a
//! planar face's outward normal, and the per-corner chart derivation
//! ([`octant_chart`]) the planar open band's corner plan
//! (`open::planar::corner_plan`) reads at each trivalent corner.
//! The corner's ORIENTATION bit is not derived here at all: it is
//! whatever its admitted links carry, which the blank phase reads off
//! `Corner`'s own field.
//!
//! # Naming
//!
//! The surgery emits per-entity birth records
//! ([`super::naming::BlendNaming`]) as it mutates, from the plan that
//! decided each mint — never recovered afterwards by matching
//! geometry, which is what N4 forbids.
//!
//! # The result carries no verdict
//!
//! The result is a tier-1/2 valid closed shell for every input the
//! front door admits; the door neither runs tier 3 on it nor asserts
//! it, so a consumer that takes finished bodies pays the at-rest gate
//! on it. An oblique trihedron is no exception to finishing: no chart
//! [`octant_chart`] picks makes its sphere patch an iso-rectangle, and
//! check 7 meters that spherical triangle through the sphere flux arm
//! (`m5_pr12_fix_pass::f4_an_oblique_trihedron_builds_and_passes_tier_3`).

use geom::Surface;
use geom_brep::OutwardNormal;
use geom_core::interval::certified_lo;
use geom_core::{Band, Bounds, Decide, Margin, OrthonormalizeError, Point3, Sign, Size, Vec3};
use topo::{Body, EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopBoundary, ShellKey, VertexKey};

use super::admit::{CornerFaces, CornerLinks};
use super::arms::corner_chart;
use super::battery::{BlendRequest, ball_side, run_battery, sided};
use super::chain::{Link, Meet};
use super::surgery::{CORNER_SUPPORT_NOT_PLANAR, disagrees, unbuilt_geometry};
use super::{
    BlendDecision, BlendError, BlendKind, BlendRefusal, BlendSite, BlendSizeRefusal,
    ClassifiedMargin, classify_reported,
};
use geom_core::Tol;

/// A blended body — the one result type both verbs return: the
/// carved body plus the keys of the faces the blend introduced.
/// [`Filleted`] and [`Chamfered`] alias it for call-site readability.
#[derive(Clone, Debug)]
pub struct Blended<T: topo::AtRestPolicy> {
    /// The blended body, finished: every solid and shell of the source,
    /// with the requested chains carved into the shells they lie in.
    pub body: T::Finished,
    /// The shells the blend carved, ascending, each one a shell of the
    /// source under its own key. Every other shell is the source's,
    /// entity for entity.
    pub shells: Vec<ShellKey>,
    /// The blend faces — the fillet's quarter-cylinder patches or
    /// the chamfer's flat strips, one per original edge of an open
    /// chain, in lowest-original-edge order; then each line contact's
    /// bands, one per void crescent, in request order.
    pub blend_faces: Vec<FaceKey>,
    /// The corner faces — the fillet's sphere patches or the
    /// chamfer's planar patches, one per original vertex, in
    /// original-vertex order.
    pub corner_faces: Vec<FaceKey>,
    /// The closed-rim band faces — one per CLOSED chain (the fillet's
    /// torus, the chamfer's cone frustum), in first-link-edge order.
    /// Empty when no requested chain closes.
    pub band_faces: Vec<FaceKey>,
    /// **Per-entity birth records**: what the blend minted and which
    /// source entity each mint was made for. The surgery writes the rows
    /// as it mutates. A record that leaves the body uncovered is refused
    /// where it is read: the editor's blend naming (`name_blend`) checks
    /// coverage and answers `NamingError::Unnamed`.
    pub naming: super::naming::BlendNaming,
    /// The coincidences the battery decided from values, in its order
    /// ([`super::BatteryVerdict::coincidences`]) and the source body's
    /// keys ([`topo::coincidence`]).
    pub coincidences: Vec<topo::Coincidence>,
}

impl<T: topo::AtRestPolicy> Blended<T> {
    /// **What the blend made of each source cell** (D1):
    /// [`super::naming::BlendNaming::lineage`].
    #[must_use]
    pub fn lineage(&self) -> topo::Lineage {
        self.naming.lineage()
    }
}

/// **Fillet a set of a body's edges** at constant radius `radius`.
///
/// The battery runs before any construction (module docs), behind
/// only the operand gate and the request preamble: a refusal from
/// [`run_battery`] propagates unchanged, and no entity is minted
/// before its verdict. Only then is the verdict handed to the
/// assembly, and only then is anything built.
///
/// # Errors
///
/// A [`BlendRefusal`] carrying [`BlendKind::Fillet`] — the verb
/// crosses HERE, once, and the inner [`BlendError`] stays
/// verb-neutral — around: [`BlendError::Band`] when the committed
/// tolerance admits no ambiguity band;
/// [`BlendError::Size`] when `radius` is no size (zero, negative, NaN
/// or unbounded at every point) or a size the band decides zero, and
/// [`BlendError::Escalated`] when the band cannot sign it
/// ([`BlendDecision::Size`]); any refusal the battery produces;
/// [`BlendError::Repeated`] when the request names one edge
/// twice; [`BlendError::UnsupportedChain`], [`BlendError::UnbuiltEnd`],
/// [`BlendError::ObliqueMixedCorner`] or
/// [`BlendError::UnsupportedGeometry`] when the request is outside
/// the assembly's front door ([`super::surgery`] names each case);
/// [`BlendError::BodyNotIntact`] when the body does not hold together
/// where the plan reads it, among them a requested chain or corner
/// bounded by faces of two shells;
/// [`BlendError::RingClearance`] when a carried-through ring does not
/// clear a trimline, or a cap cycle does not clear the sliver a ruled
/// cut-off removes; [`BlendError::Op`], carrying the operator's own
/// typed refusal, when an Euler operator refuses.
pub fn fillet_edges<F: topo::FinishedBody, M: Into<Meet> + Copy>(
    body: &F,
    meets: &[M],
    radius: F::Scalar,
    tol: Tol,
) -> Result<Filleted<F::Scalar>, BlendRefusal>
where
    F::Scalar: Bounds,
{
    let __door = if geom_core::capscale::on() { geom_core::capscale::enter::<F::Scalar>("fillet", &(&**body,meets.iter().map(|&m|{let m:Meet=m.into();format!("{m:?}")}).collect::<Vec<_>>(),&radius,tol)) } else { None };
    #[allow(clippy::redundant_closure_call)]
    let __r: Result<Filleted<F::Scalar>, BlendRefusal> = (move || -> Result<Filleted<F::Scalar>, BlendRefusal> {
    let meets: Vec<Meet> = meets.iter().map(|&m| m.into()).collect();
    shown_at_the_door(BlendKind::Fillet, radius, |radius| {
        fillet_edges_inner(body, &meets, radius, tol)
    })
    })();
    if let Some(d) = __door { d.leave(__r.is_ok(), &__r); }
    __r
}

/// **A blend door's one run, and a size it builds where that is refused**:
/// `run` at the size asked, and where it is refused, the sizes
/// [`bound_that_holds`] tries. Each try runs as a trial
/// (`k_stats::trial`): its verdicts, escalations, marks and its whole
/// symbolic record are dropped, since the node's record is what its own
/// size took (NAMING-DESIGN N5), and a try decides a size nobody asked
/// for, which the refusal speaks for only through the number it states.
fn shown_at_the_door<T: geom_core::Real, R>(
    verb: BlendKind,
    size: T,
    run: impl Fn(T) -> Result<R, BlendError>,
) -> Result<R, BlendRefusal> {
    run(size)
        .map_err(|error| {
            bound_that_holds(error, |metres| {
                geom_core::k_stats::trial(&[TRIAL, metres.to_bits()], || {
                    // from_f64: owed(the-blend-doors-bound-retry-enters-its-size-at-f64) — the
                    // size tried is the f64 bound a refusal states, built back at T
                    run(T::from_f64(metres)).map(drop)
                })
            })
        })
        .map_err(|error| BlendRefusal { verb, error })
}

/// The word a try's mint scope is named by, beside the size it tries
/// ([`shown_at_the_door`]).
const TRIAL: u64 = 0x424c_454e_445f_5452;

/// The fractions of the screen's candidate tried in turn
/// ([`bound_that_holds`]): the candidate itself, which leaves the band's
/// escalation threshold of room already
/// (`battery::ClearanceClaim::bound`), then wider steps down to a
/// quarter of it; the halvings after the step that builds close what
/// the steps leave between. Past the last the refusal states no number.
///
/// Measured on the holed and plain plates (release, every edge at seven
/// sizes, fillet and chamfer: 164 refusals that built a size), the first
/// build landed on the candidate 88 times, at 0.85 14, at 0.7 12, at
/// 0.5 10 and at a quarter 40; steps at 0.999, 0.99 and 0.95 never
/// landed, and are not tried.
const STEPS_DOWN: [f64; 5] = [1.0, 0.85, 0.7, 0.5, 0.25];

/// How many halvings close the gap between the last size refused and
/// the first that built ([`bound_that_holds`]): the widest step, from a
/// half to a quarter, closes to a sixteenth of it, and the others finer.
static HALVINGS_CAP: geom_core::capscale::Cap = geom_core::capscale::Cap::new("sweep/blend/build::HALVINGS", (3) as u64);
#[allow(non_snake_case, clippy::cast_possible_truncation, missing_docs)]
fn HALVINGS() -> usize { HALVINGS_CAP.get() as usize }

/// **The most sizes the door builds for one refusal**: every step and
/// every halving.
pub const MOST_TRIES: usize = STEPS_DOWN.len() + 3;

/// **What the door built, and how it searched** ([`bound_that_holds`]),
/// on a clearance refusal ([`super::ClearanceFit`]). Its fields are this
/// module's: no other code makes one, so the size a refusal states is
/// one the door built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Search {
    built: Option<f64>,
    tries: usize,
    landed: Option<usize>,
}

impl Search {
    /// The size built, in metres, where one built.
    #[must_use]
    pub(crate) fn built(&self) -> Option<f64> {
        self.built
    }

    /// How many sizes were built, at most [`MOST_TRIES`].
    #[must_use]
    pub(crate) fn tries(&self) -> usize {
        self.tries
    }

    /// The step of [`STEPS_DOWN`] that first built.
    #[must_use]
    pub(crate) fn landed(&self) -> Option<usize> {
        self.landed
    }
}

/// **A size the door builds in a refused one's place, and only that**:
/// from the screen's candidate ([`super::ClearanceFit::candidate`]),
/// each fraction of it in turn ([`STEPS_DOWN`]), or a smaller candidate
/// a clearance refusal there names, rounded down to three figures of a
/// metre and tried at exactly that ([`three_figures_down`], `retry` at
/// a size in metres) until one builds; then between it and the last
/// size refused, halving ([`HALVINGS`]), the largest that builds kept.
/// The refusal states that size and nothing of the sizes under it: the
/// clearance decision does not fall as the size grows on every body (a
/// far feature met only at middling sizes, a ring a larger blend
/// swallows and a smaller one crosses), so a size under one that built
/// can be refused.
///
/// No search where the refusal can state no number: a cross-chain
/// refusal's lever is the split, and its size lever carries none
/// ([`BlendError::story`]). Where nothing tried builds, the refusal
/// states no number. The refusal returned is the one the request itself
/// met, with the search on its fit.
fn bound_that_holds(
    mut error: BlendError,
    retry: impl Fn(f64) -> Result<(), BlendError>,
) -> BlendError {
    let Some(first) = candidate(&error) else {
        return error;
    };
    let mut tries = 0;
    let mut attempt = |size: f64| {
        tries += 1;
        retry(size)
    };
    let mut at = first;
    let mut refused = None;
    let mut built = None;
    let mut landed = None;
    for (step, fraction) in STEPS_DOWN.into_iter().enumerate() {
        at = at.min(first * fraction);
        let size = three_figures_down(at);
        match attempt(size) {
            Ok(()) => {
                built = Some(size);
                landed = Some(step);
                break;
            }
            Err(again) => {
                refused = Some(size);
                if let Some(smaller) = candidate(&again).filter(|smaller| *smaller < at) {
                    at = smaller;
                }
            }
        }
    }
    if let (Some(mut lo), Some(mut hi)) = (built, refused) {
        for _ in HALVINGS_CAP.along(0..HALVINGS()) {
            let size = three_figures_down(geom_core::mid_param(lo, hi));
            if size <= lo {
                break;
            }
            if attempt(size).is_ok() {
                lo = size;
            } else {
                hi = size;
            }
        }
        built = Some(lo);
    }
    if let BlendError::FaceClearanceUncertified { fit: Some(fit), .. } = &mut error {
        fit.search = Some(Search {
            built,
            tries,
            landed,
        });
    }
    error
}

/// The candidate a clearance refusal's screen names, in metres, where
/// its refusal can state a size: none on a cross-chain refusal.
fn candidate(error: &BlendError) -> Option<f64> {
    match error {
        BlendError::FaceClearanceUncertified {
            fit: Some(fit),
            cross_chain: false,
            ..
        } => fit.candidate,
        _ => None,
    }
}

/// **`x` rounded down to three significant figures of a metre**, the
/// nearest double to that decimal: a number a person types back as it
/// is told. Positive `x` only; others are returned as they are.
fn three_figures_down(x: f64) -> f64 {
    if !(x.is_finite() && x > 0.0) {
        return x;
    }
    // The decade `e` with 100 <= x / 10^e < 1000, read by stepping.
    let (mut e, mut scaled) = (0_i32, x);
    while scaled >= 1000.0 {
        scaled /= 10.0;
        e += 1;
    }
    while scaled < 100.0 {
        scaled *= 10.0;
        e -= 1;
    }
    // The three digits, through the decimal parser rather than a
    // product, so the double is the decimal's own.
    let digits = scaled.floor();
    format!("{digits}e{e}").parse().unwrap_or(x)
}

/// [`fillet_edges`] behind the door: the whole request, refusing
/// through the shared verb-neutral vocabulary. The door above is the
/// one place the fillet's verb is attached.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery
fn fillet_edges_inner<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &T::Finished,
    meets: &[Meet],
    radius: T,
    tol: Tol,
) -> Result<Filleted<T>, BlendError> {
    let operand = body;
    let (body, band) = operand_gate::<T>(operand, tol)?;
    let size = request_size(radius, band)?;
    repeated_meet_gate(meets)?;

    // ---- The ordering contract: verdict first, unchanged. ----
    let request = BlendRequest {
        body,
        records: topo::FinishedBody::records(operand),
        meets: meets.to_vec(),
        size,
    };
    let verdict = run_battery(&request, band)?;

    // ---- Then the assembly, which is the composition surgery. ----
    super::surgery::blend_surgery(operand, &verdict, band, tol)
}

/// **Both doors' operand read** (module docs): the finished body as a
/// body, and the band the request is read at. One home, for the reason
/// the preamble below gives.
fn operand_gate<T: Decide + topo::AtRestPolicy>(
    body: &T::Finished,
    tol: Tol,
) -> Result<(&Body<T>, Band), BlendError> {
    Ok((body, Band::linear(tol)?))
}

/// **Both doors' shared request preamble**: a repeated edge is
/// malformed for the chain walk (it would double a link), so it
/// refuses before the battery samples anything. It and
/// [`request_size`] are the whole preamble, and each has one
/// home rather than a stanza per door: a per-door copy is what lets
/// the two doors' input validation diverge.
fn repeated_meet_gate(meets: &[Meet]) -> Result<(), BlendError> {
    let mut requested = meets.to_vec();
    requested.sort_unstable();
    match requested.windows(2).find(|w| w[0] == w[1]).map(|w| w[0]) {
        Some(meet) => Err(BlendError::Repeated { meet }),
        None => Ok(()),
    }
}

/// **Both doors' size**: the request's number minted once, through the
/// one mint as given ([`Size::given`]), then decided positive on the
/// band (`BlendDecision::Size`, [`BlendDecision::Size`]), before anything else
/// is metered. A number that is no size refuses
/// [`BlendError::Size`] with [`BlendSizeRefusal::Size`]; a size the band
/// decides zero refuses it with [`BlendSizeRefusal::Band`], carrying the
/// reading and the band it was judged by; a size the band cannot sign,
/// in band or (at an enclosure scalar) straddling zero, escalates
/// [`BlendError::Escalated`] over the chain. Every predicate after this
/// one reads a size the band certifies positive.
fn request_size<T: Decide>(size: T, band: Band) -> Result<Size<T>, BlendError> {
    let refused = |refusal| BlendError::Size { refusal };
    let size = Size::given(size).map_err(|r| refused(BlendSizeRefusal::Size(r)))?;
    let decision = BlendDecision::Size;
    let decided = classify_reported(BlendSite::Chain, decision, Margin::of(size.get()), band)?;
    match decided.sign {
        Sign::Positive => Ok(size),
        Sign::Zero => Err(refused(BlendSizeRefusal::Band(ClassifiedMargin::of(
            decision.predicate(),
            decided,
            band,
        )))),
        Sign::Negative => unreachable!(
            "the size gate decided a minted size negative: the mint admits only a size above \
             zero somewhere"
        ),
    }
}

/// A vertex door's answer ([`Body::edges_of_vertex`],
/// [`Body::faces_of_vertex`]) at a vertex this module reached as the
/// end of a link or a rim crossing — so edges DO meet it, and an empty
/// answer means it holds no emanating half-edge: a corrupt body, not a
/// valence. Folded into the door's own refusal (`None`) so every
/// caller refuses it as the walk that does not close, never as a
/// geometric configuration with a recourse attached.
pub(super) fn fan_at<K>(door: Option<Vec<K>>) -> Option<Vec<K>> {
    door.filter(|fan| !fan.is_empty())
}

/// A face's boundary cycle (outer loop, cycle order).
pub(super) fn face_cycle<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<Vec<HalfEdgeKey>> {
    let f = body.get_face(face)?;
    // loop-discard: unaudited — no arm that asks the same question of the same pair is named
    let LoopBoundary::Cycle { first } = body.get_loop(f.outer)?.boundary else {
        return None;
    };
    body.loop_cycle(first)
}

/// The edges of a face's boundary cycle, in cycle order; `None` where
/// [`face_cycle`] is, or where a member does not resolve, so a caller
/// refuses one unreadable boundary rather than reading what is left.
pub(super) fn face_cycle_edges<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<Vec<EdgeKey>> {
    face_cycle(body, face)?
        .into_iter()
        .map(|he| body.get_half_edge(he).map(|h| h.edge))
        .collect()
}

/// The octant's chart pick at one trivalent corner: the chart is
/// [`corner_chart`] over the corner's feet with the pole on the THIRD
/// support's foot (up to sign) of one incident link. Every link yields
/// a valid chart that way — neither pole inside the patch off a
/// vertex — so the pick only PREFERS one: the octant is an
/// iso-parameter rectangle exactly when that link's edge axis
/// `n_a × n_b` is parallel to the third support's normal `n_c`, so it
/// minimizes `|n_c × (n_a × n_b)|` over the incident requested links,
/// ORDER-FREE, and finds the admitting edge whenever one exists. On a
/// genuinely oblique trihedron no link admits, and the octant is a
/// spherical triangle with two meridian sides whichever link wins.
/// Returns the sphere's frame at `center`, each candidate minted
/// ([`corner_chart`]) before it is scored.
///
/// **The chart follows the corner's convexity**: a convex octant's
/// feet lie along `+n_i` from the centre, a concave one's along `−n_i`,
/// and the seam passes through the foot `n_a` (convex) or `−n_b`
/// (concave). The pole's sign falls out of the winding of the winning
/// link's stored face order, so it differs between corners of one body
/// (`review_blend4_r2_probes::r2_the_octant_chart_pole_is_the_third_foot_only_up_to_sign`).
///
/// **The pick always yields, over one corner.** [`CornerLinks`] carries
/// at least one link and [`CornerFaces::third`] is total over the
/// corner's own three faces, so there is no "no candidate" state left.
///
/// **That the two tokens are ONE corner's is checked, not assumed** —
/// no type says it, and [`CornerLinks`] proves only that a link
/// terminates at its vertex. Today's one call site pairs them by
/// construction ([`super::open::planar`]'s corner plan), so the check
/// cannot fire; it guards future mis-wiring, and this value is worth
/// guarding because it fails silently — a wrong `u_ref`/`axis` still
/// closes and still passes tiers 1 and 2.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when `faces` and `links` are not the
/// same corner's, or when a link's supports are not two of this
/// corner's three; [`BlendError::UnsupportedGeometry`] when a support
/// of this corner is not a plane; [`corner_frame_refused`]'s where a
/// candidate's frame does not mint.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the build's
// octant chart, at the battery's seam
pub(super) fn octant_chart<T: Decide + Bounds>(
    body: &Body<T>,
    faces: &CornerFaces,
    links: &CornerLinks<'_, T>,
    convexity: geom_brep::Convexity,
    (center, radius, band): (Point3<T>, T, Band),
) -> Result<geom::Frame<T>, BlendError> {
    // The two tokens describe ONE corner. This is the total check:
    // the ends of a single edge share both of its supports and differ
    // only in the third, so a face-membership test alone cannot tell
    // adjacent corners apart, and the third support is exactly what
    // the score below turns on.
    if faces.vertex() != links.vertex() {
        return Err(disagrees(
            EntityId::Vertex(links.vertex()),
            "a corner's chart was offered the face orbit of a different vertex",
        ));
    }
    let convex = matches!(convexity, geom_brep::Convexity::Convex);
    // `(score, u_ref, axis)` for one candidate edge: the chart aimed
    // along it, scored by how nearly the third support's normal is
    // parallel to its axis. The score is side-blind (`|n_c × axis|`
    // is even in `axis`), so the pick and the fold commute.
    let candidate = |l: &Link<T>| -> Result<(f64, geom::Frame<T>), BlendError> {
        // Before a normal is read: this link's two supports are two of
        // THIS corner's three. Necessary, not sufficient — the vertex
        // check above is what identifies the corner.
        let third = faces.third(l.face_a, l.face_b).ok_or_else(|| {
            disagrees(
                EntityId::Vertex(links.vertex()),
                "a corner's chart candidate carries supports that are not two of this \
                 corner's own three faces",
            )
        })?;
        let planar = |f: FaceKey| {
            outward_of(body, f)
                .map(OutwardNormal::vec)
                .ok_or_else(|| unbuilt_geometry(EntityId::Face(f), CORNER_SUPPORT_NOT_PLANAR))
        };
        let (n_a, n_b) = (planar(l.face_a)?, planar(l.face_b)?);
        // The third support of the corner — the one this edge does not
        // touch.
        let n_c = planar(third)?;
        let score = certified_lo(n_c.cross(n_a.cross(n_b).normalize()).norm()).abs();
        // The feet's directions, the one fold; a concave corner's chart
        // also swaps the first two to keep its handedness.
        let foot = |n: Vec3<T>| sided(ball_side(convexity, geom_brep::FaceSense::ALONG), n);
        let (first, second) = if convex { (n_a, n_b) } else { (n_b, n_a) };
        let frame = corner_chart(
            center,
            [foot(first), foot(second), foot(n_c)],
            super::battery::corner_arm(radius),
            band,
        )
        .map_err(corner_frame_refused(links.vertex()))?;
        Ok((score, frame))
    };
    let mut best = candidate(links.first().link())?;
    for l in links.rest() {
        let next = candidate(l.link())?;
        if next.0 < best.0 {
            best = next;
        }
    }
    Ok(best.1)
}

/// **A corner ball's miss at `vertex`**: its chart's frame
/// ([`corner_frame_refused`]).
pub(super) fn corner_missed(vertex: VertexKey) -> impl Fn(OrthonormalizeError) -> BlendError {
    corner_frame_refused(vertex)
}

/// **A corner chart's refusal at `vertex`**: its frame is minted over
/// the three feet, which are dependent exactly where the support
/// normals are, so it is [`super::BlendDecision::CornerIndependence`]'s
/// refusal — in band its escalation, definite the dependent-normals end.
pub(super) fn corner_frame_refused(
    vertex: VertexKey,
) -> impl Fn(geom_core::OrthonormalizeError) -> BlendError {
    move |e| match e.error {
        geom_core::UnitVec3Error::Escalated(source) => BlendError::Escalated {
            site: super::BlendSite::Joint { vertex },
            decision: super::BlendDecision::CornerIndependence,
            source,
        },
        geom_core::UnitVec3Error::Degenerate
        | geom_core::UnitVec3Error::NonFiniteLength
        | geom_core::UnitVec3Error::UnderflowedLength => {
            BlendError::UnbuiltEnd(super::UnbuiltEnd::DependentNormals {
                vertex,
                margin: None,
            })
        }
    }
}

/// A planar face's OUTWARD normal: the stored plane normal folded
/// through the stored sense bit (S10 category A — never sampled),
/// typed so the fold cannot be applied twice.
pub(super) fn outward_of<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<OutwardNormal<T>> {
    let f = body.get_face(face)?;
    match body.face_surface(face).ok()? {
        Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            Some(OutwardNormal::from_chart(normal, f.sense))
        }
        _ => None,
    }
}

// ------------------------------------------------------------------
// The chamfer's front door.
//
// It lives beside `fillet_edges` rather than in `crate::chamfer`
// because the two are one seam: the same battery, the same admission
// tokens, the same composition surgery, and the same certified metric
// payloads that the `Decide + Bounds` scope rule ratifies for exactly
// these three files (`geom-core/src/real.rs`). `crate::chamfer` is
// the verb's documented module and re-exports what is written here.
// ------------------------------------------------------------------

/// A filleted body: [`Blended`] under the fillet's own noun.
pub type Filleted<T> = Blended<T>;

/// A chamfered body. The same record the fillet's assembly returns —
/// `blend_faces` are the strips, `corner_faces` the flat patches, and
/// `band_faces` the cone frustums over closed plane–cylinder rims.
pub type Chamfered<T> = Blended<T>;

/// **Chamfer a set of a body's edges** at equal setback `distance`
/// along both supports.
///
/// The battery runs before any construction and its refusal propagates
/// unchanged — the same ordering contract [`fillet_edges`] keeps,
/// for the same reason: nothing is minted before a verdict exists.
///
/// # Errors
///
/// A [`BlendRefusal`] carrying [`BlendKind::Chamfer`] — the verb
/// crosses HERE, once, and the inner [`BlendError`] stays
/// verb-neutral — around: [`BlendError::Band`] when the committed
/// tolerance admits no ambiguity band;
/// [`BlendError::Size`] when `distance` is no size (zero, negative,
/// NaN or unbounded at every point) or a size the band decides zero,
/// and [`BlendError::Escalated`] when the band cannot sign it
/// ([`BlendDecision::Size`]); [`BlendError::Repeated`] when the request names one
/// edge twice; [`BlendError::ChamferArmUnsupported`] when a requested
/// edge's supports are neither both planes nor a cylinder meeting a
/// plane in a circle about its axis, or the latter's arc lies in a
/// chain with links over other supports; any predicate refusal the
/// battery raises, or [`BlendError::Escalated`] carrying the margin;
/// [`BlendError::UnsupportedChain`],
/// [`BlendError::UnbuiltEnd`],
/// [`BlendError::ObliqueMixedCorner`] or
/// [`BlendError::UnsupportedGeometry`] when the request is outside
/// the assembly's front door; [`BlendError::BodyNotIntact`] when the
/// body does not hold together where the plan reads it, among them a
/// requested chain or corner bounded by faces of two shells;
/// [`BlendError::RingClearance`] when a carried-through ring does not
/// clear a trimline; [`BlendError::Op`] carrying an operator's own
/// typed refusal.
pub fn chamfer_edges<F: topo::FinishedBody, M: Into<Meet> + Copy>(
    body: &F,
    meets: &[M],
    distance: F::Scalar,
    tol: Tol,
) -> Result<Chamfered<F::Scalar>, BlendRefusal>
where
    F::Scalar: Bounds,
{
    let __door = if geom_core::capscale::on() { geom_core::capscale::enter::<F::Scalar>("chamfer", &(&**body,meets.iter().map(|&m|{let m:Meet=m.into();format!("{m:?}")}).collect::<Vec<_>>(),&distance,tol)) } else { None };
    #[allow(clippy::redundant_closure_call)]
    let __r: Result<Chamfered<F::Scalar>, BlendRefusal> = (move || -> Result<Chamfered<F::Scalar>, BlendRefusal> {
    let meets: Vec<Meet> = meets.iter().map(|&m| m.into()).collect();
    shown_at_the_door(BlendKind::Chamfer, distance, |distance| {
        chamfer_edges_inner(body, &meets, distance, tol)
    })
    })();
    if let Some(d) = __door { d.leave(__r.is_ok(), &__r); }
    __r
}

/// [`chamfer_edges`] behind the door: the whole request, refusing
/// through the shared verb-neutral vocabulary. The door above is the
/// one place the chamfer's verb is attached.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery
fn chamfer_edges_inner<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &T::Finished,
    meets: &[Meet],
    distance: T,
    tol: Tol,
) -> Result<Chamfered<T>, BlendError> {
    let operand = body;
    let (body, band) = operand_gate::<T>(operand, tol)?;
    let size = request_size(distance, band)?;
    repeated_meet_gate(meets)?;

    let request = BlendRequest {
        body,
        records: topo::FinishedBody::records(operand),
        meets: meets.to_vec(),
        size,
    };
    let verdict = super::battery::run_battery_for(&request, band, BlendKind::Chamfer)?;
    super::surgery::blend_surgery(operand, &verdict, band, tol)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use geom_core::Tol;

    use super::super::BlendError;
    use super::super::admit::{AdmittedOpen, CornerFaces, CornerLinks, OpenBand};
    use super::super::chain::{Chain, ChainClosure, Link};
    use crate::test_support::{L, all_links, cube};
    use geom_brep::Convexity;

    /// An empty fan is the corruption refusal; a stale key's `None`
    /// stays one; a live fan passes through untouched.
    #[test]
    fn an_empty_fan_refuses_like_a_broken_orbit() {
        assert_eq!(super::fan_at::<u8>(Some(vec![])), None);
        assert_eq!(super::fan_at::<u8>(None), None);
        assert_eq!(super::fan_at(Some(vec![3u8, 1])), Some(vec![3, 1]));
    }

    /// One open chain per link, so the door has something to admit.
    fn open_chain(link: Link<f64>) -> Chain<f64> {
        let (head, tail) = (link.start(), link.end());
        Chain::new(
            link,
            Vec::new(),
            Vec::new(),
            ChainClosure::Open { head, tail },
        )
    }

    /// The cross-corner refusal drill, shared by the two convexity
    /// arms below: the corner's OWN faces chart, a far corner (no
    /// shared support) refuses, and the SAME EDGE's other end (both
    /// supports shared, a different third — the face the score reads)
    /// refuses too.
    fn cross_corner_drill(convexity: Convexity, chains: &[Chain<f64>], body: &topo::Body<f64>) {
        let admitted: Vec<AdmittedOpen<'_, f64>> = chains
            .iter()
            .map(|c| {
                OpenBand::admit(body, c)
                    .expect("a cube's links are plane–plane")
                    .first()
            })
            .collect();
        let here = *admitted.first().expect("a cube has requested links");
        let vertex = here.link().start();
        let corner = CornerLinks::seed(vertex, here).expect("the seed link terminates here");

        // The corner's OWN faces still chart, so the refusals below are
        // about the pairing and not about the corner.
        let mine = CornerFaces::admit(body, vertex).expect("a cube corner is trivalent");
        let at = (
            geom_core::Point3::origin(),
            0.1,
            geom_core::Band::linear(Tol::witness()).expect("the band"),
        );
        assert!(
            super::octant_chart(body, &mine, &corner, convexity, at).is_ok(),
            "a corner charted against its own three supports must still yield"
        );

        // (1) A corner sharing NEITHER support of this link — on a
        // cube, the diagonally opposite one. Face membership alone
        // catches this one.
        let elsewhere = body
            .vertices()
            .map(|(v, _)| v)
            .filter_map(|v| CornerFaces::admit(body, v).ok())
            .find(|f| !f.contains(here.link().face_a) && !f.contains(here.link().face_b))
            .expect("a cube has a corner sharing neither of a given edge's supports");
        assert!(
            matches!(
                super::octant_chart(body, &elsewhere, &corner, convexity, at),
                Err(BlendError::BodyNotIntact { .. })
            ),
            "a chart derived from a link whose supports are not the corner's own must \
             refuse, not score"
        );

        // (2) The OTHER END of this very edge: both supports shared, a
        // different third — the mismatch every face-membership test
        // admits, and the one that changes the score.
        let adjacent = CornerFaces::admit(body, here.link().end())
            .expect("the far end of a cube edge is a trivalent corner too");
        assert!(
            adjacent.contains(here.link().face_a) && adjacent.contains(here.link().face_b),
            "the adjacent corner must share BOTH supports, or it is case (1) again"
        );
        assert_ne!(
            adjacent
                .third(here.link().face_a, here.link().face_b)
                .expect("both supports are this corner's"),
            mine.third(here.link().face_a, here.link().face_b)
                .expect("and this corner's"),
            "the two ends must differ in the third support, or the case is vacuous"
        );
        assert!(
            matches!(
                super::octant_chart(body, &adjacent, &corner, convexity, at),
                Err(BlendError::BodyNotIntact { .. })
            ),
            "a chart offered the face orbit of the edge's OTHER end must refuse: both \
             supports match and the third — the one the score reads — does not"
        );
    }

    /// **A chart may not be scored off a corner the links do not
    /// belong to.**
    ///
    /// [`super::octant_chart`] takes two tokens that are derived
    /// independently — the corner's three faces off the source body's
    /// vertex orbit, the incident links off the battery's resolved
    /// arms — and neither type says they describe the same corner.
    /// Handed a mismatched pair it would score one anyway, because
    /// excluding two faces from three still names a face.
    ///
    /// **Today's one production call site pairs them by construction**
    /// (`open::planar`'s corner plan derives both from one vertex), so this
    /// is not a live defect being pinned — it is the check that keeps
    /// a future caller from assembling them further apart and getting
    /// no complaint. That direction matters here because the value is
    /// a sphere face's `u_ref`/`axis`: a wrong one closes the same
    /// shell, passes tiers 1 and 2 unchanged, and would surface at
    /// most as a tier-3 `NotIsoRectangle` at a corner whose geometry
    /// is right.
    ///
    /// **Two mismatches, and the second is why the check is on the
    /// VERTEX.** A far corner shares no support, so a face-membership
    /// test catches it; the OTHER END OF THE SAME EDGE shares both
    /// supports and differs only in the third — which is precisely the
    /// face the score reads — so membership alone answers it happily.
    /// The positive half is asserted in the same row so the refusal
    /// cannot pass by refusing everything.
    #[test]
    fn a_chart_scored_off_another_corner_s_faces_is_refused() {
        let body = cube(L, Tol::witness());
        let links = all_links(&body, Tol::witness());
        let chains: Vec<Chain<f64>> = links.iter().cloned().map(open_chain).collect();
        cross_corner_drill(Convexity::Convex, &chains, &body);
    }

    /// **The concave arm carries the cross-corner refusal too.** The
    /// guard above resolves and refuses BEFORE the convexity fold, so
    /// on paper the arm cannot matter — and that is exactly the kind
    /// of claim the fold's own review showed needs a row rather than
    /// an argument (half of the fold was once pinned by nothing). The
    /// verdicts are FALSIFIED to concave on a cube whose geometry is
    /// untouched, the established shape for exercising the concave arm
    /// of a plan-level derivation: what is pinned is the guard's
    /// behaviour as a function of the tokens and the arm, not the
    /// cube.
    #[test]
    fn a_chart_scored_off_another_corner_s_faces_is_refused_on_the_concave_arm_too() {
        let body = cube(L, Tol::witness());
        let links = all_links(&body, Tol::witness());
        let chains: Vec<Chain<f64>> = links
            .iter()
            .cloned()
            .map(|mut l| {
                l.convexity = Convexity::Concave;
                open_chain(l)
            })
            .collect();
        cross_corner_drill(Convexity::Concave, &chains, &body);
    }
}
