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
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Band, Bounds, Decide, Margin, OrthonormalizeError, Point3, Sign, Size, Vec3};
use topo::{Body, EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopBoundary, ShellKey, VertexKey};

use super::admit::{CornerFaces, CornerLinks};
use super::arms::corner_chart;
use super::battery::{BlendRequest, ball_side, run_battery, sided};
use super::chain::{Link, Meet};
use super::reach::Ask;
use super::surgery::{CORNER_SUPPORT_NOT_PLANAR, disagrees, unbuilt_geometry};
use super::{
    BlendDecision, BlendError, BlendKind, BlendRefusal, BlendSite, BlendSizeRefusal,
    ClassifiedMargin, UnbuiltEnd, classify_reported,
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
    let meets: Vec<Meet> = meets.iter().map(|&m| m.into()).collect();
    fillet_edges_inner(body, &meets, radius, Ask::Refusal, tol).map_err(|error| BlendRefusal {
        verb: BlendKind::Fillet,
        error,
    })
}

/// **What builds in a refused blend's place**: `refused`, the refusal a
/// blend door ([`fillet_edges`], [`chamfer_edges`]) gave the request
/// `meets` at `size` on `body`, returned with what [`answered`] finds
/// written on it. The doors do not ask this themselves: it builds blends,
/// up to [`MOST_EDGES`] edges' worth, and only a caller whose refusal a
/// person reads has a use for the answer.
///
/// A size stated is three figures of `unit`, the unit the caller says it
/// will be told in, and is the size that was built: rounding is part of
/// choosing what to try, and costs no build.
///
/// `stop` is read before every build: once it says so no other is
/// started, and the refusal comes back with what was found by then, which
/// says less than the whole search would. A caller that keeps answers
/// keeps none of a search it stopped.
///
/// Each build is a trial (`k_stats::trial`): its verdicts, escalations,
/// marks and its whole symbolic record are dropped, since the node's
/// record is what its own request took (NAMING-DESIGN N5), and a try
/// decides a request nobody made, which the refusal speaks for only
/// through what it states.
pub fn what_builds<F: topo::FinishedBody, M: Into<Meet> + Copy>(
    body: &F,
    meets: &[M],
    (size, unit): (F::Scalar, SizeUnit),
    refused: BlendRefusal,
    tol: Tol,
    stop: impl Fn() -> bool,
) -> BlendRefusal
where
    F::Scalar: Bounds,
{
    let meets: Vec<Meet> = meets.iter().map(|&m| m.into()).collect();
    let across = geom_core::k_stats::trial(&[TRIAL_ACROSS], || {
        super::battery::least_support_across(body, &meets).map(certified_hi)
    });
    let BlendRefusal { verb, error } = refused;
    let (request, sizes) = ((body, &meets[..], size), (certified_lo(size), across, unit));
    let error = match verb {
        BlendKind::Fillet => answered(error, request, sizes, stop, |body, meets, radius| {
            fillet_edges_inner(body, meets, radius, Ask::Whether, tol)
        }),
        BlendKind::Chamfer => answered(error, request, sizes, stop, |body, meets, distance| {
            chamfer_edges_inner(body, meets, distance, Ask::Whether, tol)
        }),
    };
    BlendRefusal { verb, error }
}

/// The word the read of a request's faces names its mint scope by
/// ([`what_builds`]).
const TRIAL_ACROSS: u64 = 0x424c_454e_445f_4143;

/// The word a size's try names its mint scope by, beside the size it
/// tries ([`answered`]).
const TRIAL: u64 = 0x424c_454e_445f_5452;

/// The word a split's try names its mint scope by, beside its order
/// ([`answered`]).
const TRIAL_APART: u64 = 0x424c_454e_445f_4150;

/// Which way round a request's parts are blended
/// ([`one_after_another`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Order {
    /// As the request first names each.
    Asked,
    /// The other way.
    Reversed,
}

/// **The most parts a request is split into for a try**
/// ([`one_after_another`]): each is a run of the whole door over the
/// body, and a request of many is not built that way to answer a refusal.
const MOST_PARTS: usize = 4;

/// **Whether the request builds as blends made one after another**: its
/// edges grouped by the vertices they share ([`parts`]), and each part
/// run on the body the part before left, its edges followed there
/// through the lineage. `false` where there is one part, or too many
/// ([`MOST_PARTS`]), where an edge a later part asks for is gone, or
/// where a part is refused or `run` does not run it.
fn one_after_another<T: Decide + topo::AtRestPolicy>(
    body: &T::Finished,
    meets: &[Meet],
    order: Order,
    run: impl Fn(&T::Finished, &[Meet]) -> Option<Blended<T>>,
) -> bool {
    let Some(mut parts) = parts(body, meets).filter(|p| (2..=MOST_PARTS).contains(&p.len())) else {
        return false;
    };
    if order == Order::Reversed {
        parts.reverse();
    }
    let mut left: Option<T::Finished> = None;
    while !parts.is_empty() {
        let part: Vec<Meet> = parts.remove(0).into_iter().map(Meet::Edge).collect();
        let Some(out) = run(left.as_ref().unwrap_or(body), &part) else {
            return false;
        };
        let lineage = out.lineage();
        for edges in &mut parts {
            *edges = edges
                .iter()
                .flat_map(|&e| lineage.images(topo::Cell::Edge(e)))
                .filter_map(|cell| match cell {
                    topo::Cell::Edge(e) => Some(e),
                    topo::Cell::Vertex(_) | topo::Cell::Face(_) => None,
                })
                .collect();
            if edges.is_empty() {
                return false;
            }
        }
        left = Some(out.body);
    }
    true
}

/// **A request's edges, grouped so that no two groups share a vertex**,
/// in the order the request first names each group. Blending the groups
/// one after another asks for the same bands and corners as the request
/// does, which cutting it at a shared corner would not. `None` where the
/// request names a line contact, whose key the carve before it need not
/// keep, or an edge that does not resolve.
fn parts<T: Decide>(body: &Body<T>, meets: &[Meet]) -> Option<Vec<Vec<EdgeKey>>> {
    let mut groups: Vec<(Vec<EdgeKey>, Vec<VertexKey>)> = Vec::new();
    for meet in meets {
        let Meet::Edge(edge) = *meet else {
            return None;
        };
        let (start, end) = body.edge_vertices(edge)?;
        let (joined, rest): (Vec<_>, Vec<_>) = groups
            .into_iter()
            .partition(|(_, held)| held.contains(&start) || held.contains(&end));
        groups = rest;
        let (mut edges, mut held) = (Vec::new(), Vec::new());
        for (e, v) in joined {
            edges.extend(e);
            held.extend(v);
        }
        edges.push(edge);
        held.extend([start, end]);
        groups.push((edges, held));
    }
    let first = |edges: &[EdgeKey]| {
        meets
            .iter()
            .position(|m| edges.iter().any(|&e| *m == Meet::Edge(e)))
    };
    groups.sort_by_key(|(edges, _)| first(edges));
    Some(groups.into_iter().map(|(edges, _)| edges).collect())
}

/// The fractions of the screen's candidate tried in turn
/// ([`answered`]): the candidate itself, which leaves the band's
/// escalation threshold of room already
/// (`battery::ClearanceClaim::share`), then wider steps down to a tenth
/// of it; the halvings after the step that builds close what the steps
/// leave between. Past the last the refusal states no number, and says
/// how far down it looked.
///
/// The last is for a feature near the blended edge under a screen that
/// names the far wall: a hole 5 mm from the edge of a face 50 mm across
/// builds at a tenth of the candidate and at no wider step.
const STEPS_DOWN: [f64; 6] = [1.0, 0.85, 0.7, 0.5, 0.25, 0.1];

/// How many halvings close the gap between the last size refused and
/// the first that built ([`answered`]): the widest step, from a
/// half to a quarter, closes to a sixteenth of it, and the others finer.
const HALVINGS: usize = 3;

/// **The work one answer may take, in edges blended**: every build the
/// search makes, of a size or of a split's part, is counted at the edges
/// it blends, and none is started that would pass this many. A blend
/// costs about its number of edges (a few milliseconds each at `f64`), so
/// a request of many is tried at fewer sizes, and one of more edges than
/// this at none: its refusal states no size, since finding one would take
/// longer than a person waits for a refusal. A count and no clock, so the
/// answer is the same on every machine.
///
/// A try stops at the first reading that is not clear
/// ([`super::reach::Ask::Whether`]), and not after every pair of bands: without
/// that, one hopeless try of a 24-gon's cap costs ten seconds and no
/// count of edges bounds an answer.
pub const MOST_EDGES: usize = 24;

/// **What was built in a refused request's place, and how it
/// searched** ([`answered`]), on a clearance refusal
/// ([`super::ClearanceFit`]). Its fields are this module's: no other
/// code makes one, so what a refusal states was built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Search {
    apart: bool,
    built: Option<f64>,
    /// The least size tried and refused.
    refused: Option<f64>,
    /// The band end that refused it, where one did.
    end: Option<UnbuiltEnd>,
    tries: usize,
    edges: usize,
    /// Whether every step was tried or passed over, none building.
    through: bool,
    landed: Option<usize>,
}

impl Search {
    /// Whether the request built as blends made one after another, in
    /// either order.
    #[must_use]
    pub(crate) fn apart(&self) -> bool {
        self.apart
    }

    /// The size built, in metres, where one built.
    #[must_use]
    pub(crate) fn built(&self) -> Option<f64> {
        self.built
    }

    /// The least size tried, in metres, where none built.
    #[must_use]
    pub(crate) fn none_down_to(&self) -> Option<f64> {
        self.refused.filter(|_| self.built.is_none())
    }

    /// The band end that refused the least size tried, where none built.
    #[must_use]
    pub(crate) fn end(&self) -> Option<UnbuiltEnd> {
        self.end.filter(|_| self.built.is_none())
    }

    /// How many sizes were built.
    #[must_use]
    pub(crate) fn tries(&self) -> usize {
        self.tries
    }

    /// How many edges were blended over every build ([`MOST_EDGES`]).
    #[must_use]
    pub(crate) fn edges(&self) -> usize {
        self.edges
    }

    /// Whether the search came to its last step and no size built, as
    /// against stopping at its bound with steps left.
    #[must_use]
    pub(crate) fn through(&self) -> bool {
        self.through && self.built.is_none() && self.refused.is_some()
    }

    /// The step of [`STEPS_DOWN`] that first built.
    #[must_use]
    pub(crate) fn landed(&self) -> Option<usize> {
        self.landed
    }

    /// A search written down, for a rendering that no request is run for.
    #[cfg(test)]
    pub(crate) fn stated(apart: bool, none_down_to: Option<(f64, Option<UnbuiltEnd>)>) -> Self {
        Self {
            apart,
            built: None,
            refused: none_down_to.map(|(size, _)| size),
            end: none_down_to.and_then(|(_, end)| end),
            tries: 0,
            edges: 0,
            through: true,
            landed: None,
        }
    }
}

/// **What builds in a refused request's place, and only that**, written
/// on a clearance refusal ([`super::ClearanceFit`]); any other refusal is
/// returned as it came.
///
/// - **A size**: from a place to start, each fraction of it in turn
///   ([`STEPS_DOWN`]), or a smaller candidate a clearance refusal there
///   names, rounded down to three figures of `unit` and tried at exactly
///   that ([`ThreeFigures`]) until one builds; then between it and the
///   last size refused, halving ([`HALVINGS`]), the largest that builds
///   kept. The place to start is read off the body and not off the number
///   asked, so a request ten times too large is answered as one twice too
///   large is: the screen's candidate, its share of the size asked
///   ([`super::ClearanceFit::share`]), which is the room the face has;
///   and where the screen measured none, `across`, the least face the
///   blend sits on, where that is under the size asked.
/// - **The split**, where the refusal's two setbacks are two chains': the
///   request at the size `asked`, its parts made one after another
///   ([`one_after_another`]), held to build both ways round, since the
///   refusal does not say which to make first.
///
/// All of it within [`MOST_EDGES`], and `stop` read before every build.
/// The split is tried once a size is found or none is left, and the
/// halvings last, so that what a tight budget drops is the fineness of
/// the size.
///
/// The refusal states that size and nothing of the sizes under it: the
/// clearance decision does not fall as the size grows on every body (a
/// far feature met only at middling sizes, a ring a larger blend
/// swallows and a smaller one crosses), so a size under one that built
/// can be refused. Where nothing tried builds, it states the least size
/// tried and the band end that refused it, where one did. The refusal
/// returned is the one the request itself met, with the search on its
/// fit.
fn answered<T: Decide + topo::AtRestPolicy>(
    mut error: BlendError,
    (body, meets, size): (&T::Finished, &[Meet], T),
    (asked, across, unit): (f64, Option<f64>, SizeUnit),
    stop: impl Fn() -> bool,
    run: impl Fn(&T::Finished, &[Meet], T) -> Result<Blended<T>, BlendError>,
) -> BlendError {
    let BlendError::FaceClearanceUncertified {
        fit, cross_chain, ..
    } = &mut error
    else {
        return error;
    };
    let spent = core::cell::Cell::new(0_usize);
    let may_build = |edges: usize| spent.get() + edges <= MOST_EDGES && !stop();
    let counted = |body: &T::Finished, meets: &[Meet], size: T| {
        spent.set(spent.get() + meets.len());
        run(body, meets, size)
    };
    let retry = |tried: ThreeFigures| {
        geom_core::k_stats::trial(&[TRIAL, tried.metres().to_bits()], || {
            counted(body, meets, tried.at()).map(drop)
        })
    };
    let share = fit.as_ref().and_then(|fit| fit.share);
    let mut search = Search {
        apart: false,
        built: None,
        refused: None,
        end: None,
        tries: 0,
        edges: 0,
        through: true,
        landed: None,
    };
    let first = match (share, across) {
        (Some(share), _) => asked * share,
        (None, Some(across)) => asked.min(across),
        (None, None) => asked,
    };
    let mut at = first;
    // The least size known refused, which the halvings close from.
    let mut over = ThreeFigures::down(asked, unit).filter(|_| share.is_none());
    let mut under = None;
    for (step, fraction) in STEPS_DOWN.into_iter().enumerate() {
        at = at.min(first * fraction);
        let Some(size) = ThreeFigures::down(at, unit).filter(|size| size.metres() < asked) else {
            continue;
        };
        if !may_build(meets.len()) {
            search.through = false;
            break;
        }
        search.tries += 1;
        match retry(size) {
            Ok(()) => {
                under = Some(size);
                search.landed = Some(step);
                break;
            }
            Err(again) => {
                over = Some(size);
                search.refused = Some(size.metres());
                search.end = match again {
                    BlendError::UnbuiltEnd(end) => Some(end),
                    _ => None,
                };
                if let Some(smaller) = candidate(&again, size.metres()).filter(|s| *s < at) {
                    at = smaller;
                }
            }
        }
    }
    search.apart = *cross_chain
        && may_build(2 * meets.len())
        && [Order::Asked, Order::Reversed].into_iter().all(|order| {
            let words = [TRIAL_APART, u64::from(order == Order::Asked)];
            geom_core::k_stats::trial(&words, || {
                one_after_another(body, meets, order, |body, meets| {
                    may_build(meets.len()).then(|| counted(body, meets, size).ok())?
                })
            })
        });
    if let (Some(lo), Some(mut hi)) = (under.as_mut(), over) {
        for _ in 0..HALVINGS {
            let middle = geom_core::mid_param(lo.metres(), hi.metres());
            let Some(size) = ThreeFigures::down(middle, unit).filter(|s| s.metres() > lo.metres())
            else {
                break;
            };
            if !may_build(meets.len()) {
                break;
            }
            search.tries += 1;
            if retry(size).is_ok() {
                *lo = size;
            } else {
                hi = size;
            }
        }
    }
    search.built = under.map(ThreeFigures::metres);
    search.edges = spent.get();
    fit.get_or_insert_default().search = Some(search);
    error
}

/// The candidate a clearance refusal of `size` names, in metres: its
/// screen's share of it.
fn candidate(error: &BlendError, size: f64) -> Option<f64> {
    match error {
        BlendError::FaceClearanceUncertified { fit: Some(fit), .. } => {
            fit.share.map(|share| size * share)
        }
        _ => None,
    }
}

/// **The unit a stated size is a short number in** ([`what_builds`]):
/// `num / den` of a metre, exactly, as two integers. The caller knows
/// which unit the size is written in; the kernel knows only how to round
/// in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeUnit {
    num: u32,
    den: u32,
}

impl SizeUnit {
    /// The metre, and with it every unit that is a power of ten of it:
    /// three figures of one are three figures of the others.
    pub const METRE: Self = Self { num: 1, den: 1 };

    /// The unit that is `num / den` of a metre. `None` where either is
    /// zero.
    #[must_use]
    pub const fn of_a_metre(num: u32, den: u32) -> Option<Self> {
        if num == 0 || den == 0 {
            return None;
        }
        Some(Self { num, den })
    }
}

/// **A length of three significant figures of a unit**, `digits ·
/// 10^power` of it: a number a person types back as it is told. Held as
/// its integers, so the size tried is formed at the door's scalar from
/// them ([`Self::at`]) and no reading re-enters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ThreeFigures {
    /// From 100 to 999.
    digits: u32,
    power: i32,
    unit: SizeUnit,
}

impl ThreeFigures {
    /// `x` metres rounded down to one of `unit`. `None` where `x` is no
    /// positive length, or one so far from the unit that its number is
    /// no quotient of integers an `f64` holds ([`Self::terms`]).
    fn down(x: f64, unit: SizeUnit) -> Option<Self> {
        if !(x.is_finite() && x > 0.0) {
            return None;
        }
        // The shortest decimal that is `x` in the unit, cut after its
        // third figure. The conversion rounds, so the cut can land one
        // step off the number wanted, either way; the lengths say.
        let written = format!("{:e}", x * f64::from(unit.den) / f64::from(unit.num));
        let (mantissa, exponent) = written.split_once('e')?;
        let figures = mantissa.chars().filter(char::is_ascii_digit);
        let digits: String = figures.chain("00".chars()).take(3).collect();
        let cut = Self {
            digits: digits.parse().ok()?,
            power: exponent.parse::<i32>().ok()? - 2,
            unit,
        };
        [cut.above(), cut, cut.below()]
            .into_iter()
            .filter(|size| size.terms().is_some())
            .find(|size| size.metres() <= x)
    }

    /// The next one up.
    fn above(self) -> Self {
        let (digits, power) = match self.digits {
            999 => (100, self.power + 1),
            digits => (digits + 1, self.power),
        };
        Self {
            digits,
            power,
            ..self
        }
    }

    /// The next one down.
    fn below(self) -> Self {
        let (digits, power) = match self.digits {
            100 => (999, self.power - 1),
            digits => (digits - 1, self.power),
        };
        Self {
            digits,
            power,
            ..self
        }
    }

    /// The length in metres as a quotient of two integers, each one an
    /// `f64` holds exactly: so the quotient of the two is the double
    /// nearest the length, which is what the number typed in its unit
    /// reads as.
    fn terms(self) -> Option<(u64, u64)> {
        const HELD: u64 = 1 << 53;
        let scale = 10_u64.checked_pow(self.power.unsigned_abs())?;
        let (num, den) = (
            u64::from(self.digits) * u64::from(self.unit.num),
            u64::from(self.unit.den),
        );
        let (num, den) = if self.power < 0 {
            (num, den.checked_mul(scale)?)
        } else {
            (num.checked_mul(scale)?, den)
        };
        (num <= HELD && den <= HELD).then_some((num, den))
    }

    /// The length at `T`: its nearest double at `f64`, its enclosure at
    /// an enclosure scalar.
    fn at<T: geom_core::Real>(self) -> T {
        let Some((num, den)) = self.terms() else {
            unreachable!("a size is minted only where its terms are held ([`Self::down`])")
        };
        T::integer(num) / T::integer(den)
    }

    /// The length in metres.
    fn metres(self) -> f64 {
        self.at::<f64>()
    }
}

/// [`fillet_edges`] behind the door: the whole request, refusing
/// through the shared verb-neutral vocabulary. The door above is the
/// one place the fillet's verb is attached.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery
fn fillet_edges_inner<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &T::Finished,
    meets: &[Meet],
    radius: T,
    ask: Ask,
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
    super::surgery::blend_surgery(operand, &verdict, ask, band, tol)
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
    let meets: Vec<Meet> = meets.iter().map(|&m| m.into()).collect();
    chamfer_edges_inner(body, &meets, distance, Ask::Refusal, tol).map_err(|error| BlendRefusal {
        verb: BlendKind::Chamfer,
        error,
    })
}

/// [`chamfer_edges`] behind the door: the whole request, refusing
/// through the shared verb-neutral vocabulary. The door above is the
/// one place the chamfer's verb is attached.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery
fn chamfer_edges_inner<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &T::Finished,
    meets: &[Meet],
    distance: T,
    ask: Ask,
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
    super::surgery::blend_surgery(operand, &verdict, ask, band, tol)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use geom_core::Tol;

    use super::super::BlendError;
    use super::super::admit::{AdmittedOpen, CornerFaces, CornerLinks, OpenBand};
    use super::super::chain::{Chain, ChainClosure, Link, Meet};
    use super::{SizeUnit, ThreeFigures, parts};
    use crate::test_support::{L, all_links, cube};
    use geom_brep::Convexity;
    use topo::EdgeKey;

    /// **Asked only whether it builds, a request answers as the door
    /// does**: every edge alone, every cap and every edge at once of a
    /// twelve-sided prism, whose caps' bands the reach refuses in many
    /// pairs, at sizes that build and sizes that do not.
    #[test]
    fn a_try_builds_exactly_where_the_door_does() {
        use super::super::reach::Ask;
        let tol = Tol::witness();
        let corners = (0..12)
            .map(|i| {
                let turn = std::f64::consts::TAU * f64::from(i) / 12.0;
                (geom_core::Point2::new(turn.cos(), turn.sin()), 0.0)
            })
            .collect();
        let body = crate::test_support::prism_at(corners, 0.0, 0.7, tol);
        let edges: Vec<Meet> = body.edges().map(|(k, _)| Meet::Edge(k)).collect();
        let body = crate::test_support::at_rest(&body, tol);
        let mut requests: Vec<&[Meet]> = edges.chunks(1).step_by(5).collect();
        requests.extend([&edges[..2], &edges[..12], &edges[12..24], &edges[..]]);
        let (mut built, mut refused) = (0, 0);
        for meets in requests {
            for size in [0.01, 0.04, 0.1, 0.3] {
                let whole = super::fillet_edges_inner(&body, meets, size, Ask::Refusal, tol);
                let tried = super::fillet_edges_inner(&body, meets, size, Ask::Whether, tol);
                assert_eq!(
                    whole.is_ok(),
                    tried.is_ok(),
                    "{} edges at {size}: {:?} against {:?}",
                    meets.len(),
                    whole.err(),
                    tried.err()
                );
                *(if tried.is_ok() {
                    &mut built
                } else {
                    &mut refused
                }) += 1;
            }
        }
        assert!(built > 0 && refused > 0, "{built} built, {refused} refused");
    }

    /// An empty fan is the corruption refusal; a stale key's `None`
    /// stays one; a live fan passes through untouched.
    #[test]
    fn an_empty_fan_refuses_like_a_broken_orbit() {
        assert_eq!(super::fan_at::<u8>(Some(vec![])), None);
        assert_eq!(super::fan_at::<u8>(None), None);
        assert_eq!(super::fan_at(Some(vec![3u8, 1])), Some(vec![3, 1]));
    }

    /// **A size tried is the number it is told as**: over the decades a
    /// blend is made in, three figures rounded down, at `f64` the double
    /// the decimal reads as, and inside the enclosure tried at
    /// `Interval`.
    #[test]
    fn a_size_tried_is_the_double_its_decimal_reads_as() {
        for (x, decimal) in [
            (0.024_999_99, "0.0249"),
            (0.0215, "0.0215"),
            (0.005_999_99, "0.00599"),
            (0.06, "0.06"),
            (0.7, "0.7"),
            (1.0, "1"),
            (0.999_9, "0.999"),
            (1.536_9e-7, "1.53e-7"),
            (123_456.0, "123000"),
            (0.1 + 0.2, "0.3"),
        ] {
            let size = ThreeFigures::down(x, SizeUnit::METRE).expect("a length");
            let read: f64 = decimal.parse().expect("a decimal");
            assert_eq!(size.metres().to_bits(), read.to_bits(), "{x} as {decimal}");
            let ends = geom_core::Bounds::ends(size.at::<geom_core::Interval>())
                .expect("the enclosure certifies");
            assert!(ends.lo() <= read && read <= ends.hi(), "{x}: {ends:?}");
        }
        for none in [0.0, -1.0, f64::NAN, f64::INFINITY, 1e-300, 1e300] {
            assert_eq!(ThreeFigures::down(none, SizeUnit::METRE), None, "{none}");
        }
    }

    /// Review of PR 10547. In every length unit of the table, over
    /// twenty decades: the size tried is the double its telling, typed
    /// back, reads as, the telling has three figures at most, and the
    /// size is the one `quantity`'s own directed rounding picks.
    #[test]
    fn review_a_size_tried_in_every_unit_reads_back_and_is_quantitys_own_rounding() {
        use geom_core::quantity::{Rounding, UnitQuantity};
        let mut seen = 0;
        for unit in UnitQuantity::Length.units() {
            let (num, den) = unit.ratio().expect("a length unit has no pi");
            let size_unit = SizeUnit::of_a_metre(num.into(), den.into()).expect("a unit");
            let mut x = 1.234_567e-8;
            while x < 1e10 {
                for x in [x, unit.canonical_of_float(x), x.next_up(), x.next_down()] {
                    let size = ThreeFigures::down(x, size_unit).expect("a length").metres();
                    let told = unit.shortest(size);
                    assert!(told.figures() <= 3, "{x} in {}: {told:?}", unit.symbol());
                    assert_eq!(unit.canonical(&told).to_bits(), size.to_bits());
                    let [near, down] = [Rounding::Nearest, Rounding::Down]
                        .map(|r| unit.canonical(&unit.decimal(x, 3, r)));
                    let own = if near <= x { near } else { down };
                    assert_eq!(own.to_bits(), size.to_bits(), "{x} in {}", unit.symbol());
                    seen += 1;
                }
                x *= 1.003_7;
            }
        }
        assert!(seen > 10_000, "{seen}");
    }

    /// **A size tried in a unit is the greatest three-figure number of it
    /// not above the length**, and the double that number, typed in the
    /// unit, reads as: in millimetres, inches, feet and miles, over
    /// lengths that are such numbers exactly, a double either side of
    /// one, and between two. In a unit that is a power of ten of the
    /// metre it is the size tried in metres.
    #[test]
    fn a_size_tried_in_a_unit_is_the_greatest_number_of_it_that_fits() {
        let unit = |num, den| SizeUnit::of_a_metre(num, den).expect("a unit");
        assert_eq!(SizeUnit::of_a_metre(0, 1), None);
        assert_eq!(SizeUnit::of_a_metre(1, 0), None);
        for unit in [
            unit(1, 1000),
            unit(254, 10_000),
            unit(3048, 10_000),
            unit(1_609_344, 1000),
        ] {
            for digits in [100_u32, 101, 114, 249, 333, 500, 787, 998, 999] {
                for power in -6..=1 {
                    let number = ThreeFigures {
                        digits,
                        power,
                        unit,
                    };
                    let x = number.metres();
                    let next = number.above().metres();
                    for inside in [x, x.next_up(), (x + next) / 2.0, next.next_down()] {
                        assert_eq!(
                            ThreeFigures::down(inside, unit),
                            Some(number),
                            "{inside} m, {number:?}"
                        );
                    }
                    assert_eq!(
                        ThreeFigures::down(x.next_down(), unit),
                        Some(number.below()),
                        "under {number:?}"
                    );
                    if unit.num == 1 {
                        let metres = ThreeFigures::down(x, SizeUnit::METRE).expect("a length");
                        assert_eq!(metres.metres().to_bits(), x.to_bits(), "{number:?}");
                    }
                    let ends = geom_core::Bounds::ends(number.at::<geom_core::Interval>())
                        .expect("the enclosure certifies");
                    assert!(ends.lo() <= x && x <= ends.hi(), "{number:?}: {ends:?}");
                }
            }
        }
    }

    /// **A request parts where its edges share no vertex, and nowhere
    /// else**: a cube's twelve edges are one part, two that a third joins
    /// are one however they are listed, and two opposite are two, in the
    /// order asked.
    #[test]
    fn a_request_parts_only_where_no_vertex_is_shared() {
        let body = cube::<f64>(L, Tol::witness());
        let all: Vec<EdgeKey> = body.edges().map(|(e, _)| e).collect();
        let meets = |edges: &[EdgeKey]| Meet::edges(edges.iter().copied());
        assert_eq!(parts(&body, &meets(&all)).expect("parts").len(), 1);
        let ends = |e| body.edge_vertices(e).expect("an edge's ends");
        let shares = |a, b| {
            let ((a0, a1), (b0, b1)) = (ends(a), ends(b));
            a0 == b0 || a0 == b1 || a1 == b0 || a1 == b1
        };
        let a = all[0];
        let far = *all
            .iter()
            .find(|&&e| {
                e != a && !shares(a, e) && all.iter().any(|&j| shares(j, a) && shares(j, e))
            })
            .expect("an edge one away");
        let joining = *all
            .iter()
            .find(|&&j| j != a && j != far && shares(j, a) && shares(j, far))
            .expect("the edge between");
        assert_eq!(
            parts(&body, &meets(&[far, a])),
            Some(vec![vec![far], vec![a]])
        );
        assert_eq!(
            parts(&body, &meets(&[far, a, joining])).map(|p| p.len()),
            Some(1)
        );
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
