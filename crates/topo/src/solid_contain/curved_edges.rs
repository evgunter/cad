//! **The ray's reading of an edge a curved face bounds, or of a planar
//! face's curved edge** (D10, Booleans): every edge [`super::edge_meets`]
//! does not decide (a line between two crossed planes) is decided here
//! once, for both faces it bounds, where each of them reads its own
//! carrier's crossings on this ray (a planar face whose plane it
//! crosses, a trimmed curved face's roots).
//!
//! - **Where the ray passes the edge.** Each carrier crossing of either
//!   face is read against the edge's carrier first, and one definitely
//!   off it is clear of the edge there. From one that is not, the ray's
//!   point is carried to its closest approach to the carrier by alternate
//!   feet: the point's foot on the carrier ([`geom::Curve3::foot`], the
//!   one foot reading), then that foot's projection back onto the ray.
//!   Near the carrier the foot is well placed; far from it (a point on a
//!   circle's axis) it need not be, and a crossing that far off reads
//!   nothing about the edge. Two faces on one carrier (a seam split)
//!   cross it at one root, so their one point is read against the seam
//!   once.
//! - **Whether it meets it.** That ray point is read against the edge's
//!   span as the census reads it ([`crate::census::edge_span`]), by the
//!   point-on-span reading ([`geom_brep::curve_pair::Span::read`]): on the
//!   carrier (zero in the band, off only past it on a lower bound), and
//!   where its foot sits against the span's ends. On the carrier, or in
//!   the band's gap, inside the span, the ray meets the edge. Inside the
//!   span where the carrier's reading escalates past the band's edge (a
//!   box's enclosure, a straddle), the gap is unplaced: nothing says
//!   whether the ray meets the edge, and it is set aside
//!   ([`super::edge_gap`]). In band of
//!   an end, or where the place refuses, it is marked a graze; past the
//!   span its nearest point is that end, read as a vertex. Off the carrier from every crossing,
//!   it passes clear, and each face reads its own crossing.
//! - **Which crossing it stands for.** A met edge is half a crossing for
//!   each face, at that face's carrier crossing nearest where the ray
//!   passes the edge, decided nearest from both ends of the passage's
//!   span; a nearest in band of another reads nothing. Whether that
//!   crossing is one the edge represents is [`super::ray_crossings`]'
//!   question.
//!
//! An edge both of whose sides are one face (a seam inside a face) is no
//! boundary of it, and is decided as one. One met at two places along
//! the ray, or whose face offers no crossing to stand for it, reads
//! nothing there.
//!
//! **Clear is read at the crossings.** An edge every crossing of whose
//! faces reads clear of it is decided clear, and each face reads its own
//! crossing there. A ray can pass within the band of such an edge: from
//! a face met at another edge it is read again ([`narrow`]), and a met
//! edge stands only for a crossing near where the ray passes it, or one
//! its face holds that the ray reaches from there in band of the face's
//! carrier.

use super::edge_gap::{Gap, Reach, Start};
use super::{
    Cross, EdgeMeets, FaceGeo, Mark, Met, PlaneCross, PointInSolidError, RayFaces, RayRows,
    RootCross,
};
use crate::body::Body;
use crate::entity::FaceKey;
use crate::ray_walk::RayFault;
use crate::side_reader::MarkKind;
use crate::validate::decide;
use geom_core::k_stats::{BandSide, one_sided, step};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Sign, SizedPass};

/// The alternate feet that carry a crossing's point to the ray's closest
/// approach to an edge's carrier. Each foot is never farther than the one
/// before it, so the count is work, not soundness: a point short of the
/// closest approach reads an upper bound on the ray's distance.
// work-bound: unspendable — every foot is taken, and how near the closest approach the point comes turns on how many
const FEET: usize = 8;

/// What the ray reads against an edge from one crossing's point.
enum Passes<T> {
    /// It passes the edge inside its span at advance `s`, by the gap the
    /// door sorted ([`super::edge_gap`]): within the band, where it
    /// meets the edge, or unplaced (`Err`), which sets the ray aside.
    Inside(T, Result<Gap, Indeterminate>),
    /// It passes within the band of an end of the edge at advance `s`.
    End(T),
    /// It passes clear of the edge there.
    Clear,
    /// The carrier's walk could not run (a spline's): the edge is left
    /// unread, and each of its faces reads its own crossing.
    Unwalked,
}

/// What an edge's passages along the ray come to ([`fold`]).
enum Folded<T> {
    /// Nothing to read: no passage, or every one behind the ray's start.
    Nothing,
    /// Read nowhere: a graze marked at each of these advances.
    Grazes(Vec<T>),
    /// Passed perhaps at the ray's start, which settles nothing
    /// ([`Start::Straddles`]).
    AtStart,
    /// A passage whose gap nothing placed, or passages that nothing says
    /// are one place or two: the ray is set aside.
    SetAside(Indeterminate),
    /// The edge is met over `span`, at `at`, by `gap`.
    Meets { at: T, span: (T, T), gap: Gap },
}

/// **One edge's passages, folded** (module docs, "Whether it meets it"):
/// every passage inside the span, met or unplaced, takes part alike in
/// where the edge is passed, so an unplaced one is never read past.
/// In order: passages wholly behind the ray's start read nothing
/// ([`super::edge_gap::start`]); passages past the band of each other are
/// two places, a graze at each, and passages not read past or within it
/// set the ray aside, on an unplaced gap where one has it; one place
/// straddling the start ends the ray; an unplaced gap sets it aside; and
/// the edge is met, by a zero gap where one is.
fn fold<N: geom_core::decision::Names, T: Decide>(
    found: &[(T, Result<Gap, Indeterminate>)],
    ray: &geom::Ray<T>,
    band: Band,
    rows: RayRows<N>,
) -> Folded<T> {
    let Some(&(first, _)) = found.first() else {
        return Folded::Nothing;
    };
    let (lo, hi) = found
        .iter()
        .fold((first, first), |(lo, hi), &(s, _)| (lo.min(s), hi.max(s)));
    let start = super::edge_gap::start(ray, (lo, hi), rows, band);
    if matches!(start, Start::Behind) {
        return Folded::Nothing;
    }
    if found.len() > 1 {
        let spread = Margin::of(hi - lo);
        match geom_core::k_stats::decide_past(rows.order(), spread, band) {
            Ok(BandSide::Past) => return Folded::Grazes(vec![lo, hi]),
            Ok(BandSide::Within(_)) => {}
            Err(spread) => {
                let gap = found.iter().find_map(|(_, gap)| gap.as_ref().err());
                return Folded::SetAside(gap.copied().unwrap_or_else(|| N::erase(spread)));
            }
        }
    }
    let at = geom::mid_param(lo, hi);
    if matches!(start, Start::Straddles) {
        return Folded::AtStart;
    }
    let mut met: Option<Gap> = None;
    for (_, gap) in found {
        match gap {
            Ok(gap) if met.is_none() || gap.is_zero() => met = Some(gap.clone()),
            Ok(_) => {}
            Err(diag) => return Folded::SetAside(*diag),
        }
    }
    let Some(gap) = met else {
        unreachable!("a passage is met or sets the ray aside")
    };
    Folded::Meets {
        at,
        span: (lo, hi),
        gap,
    }
}

/// **Decides every edge between two faces that read their own crossings
/// on this ray** and that `meets` has not decided (module docs), into
/// `meets`: its met edges, its marks, its vertices, and its decided
/// edges.
///
/// # Errors
///
/// A broken face, or a vertex that does not resolve.
#[allow(clippy::too_many_arguments)] // the selection, its crossings, the ray and the rows
pub(super) fn read<N: geom_core::decision::Names, T: geom::StoresFoot>(
    body: &Body<T>,
    faces: &RayFaces<'_, T>,
    planes: &[PlaneCross<T>],
    roots: &[RootCross<T>],
    missed: &[FaceKey],
    (ray, reach): (&geom::Ray<T>, T),
    band: Band,
    rows: RayRows<N>,
    meets: &mut EdgeMeets<T>,
) -> Result<(), RayFault<PointInSolidError>> {
    let geom::Line { origin: q, dir: d } = ray.line();
    let top = reach * T::from_f64(2.0);
    // A face's own carrier crossings on this ray, where it reads them:
    // `None` for a face read whole or not at all (a closed sphere or torus
    // group, an untrimmable face, a plane the ray runs beside).
    // An analytic carrier's root is solved ([`RootCross::solved`]):
    // `cross`'s table places it in closed form. One that is not is a
    // kernel fault, not damage to the face; it fails loud through the
    // walk's one fatal answer, `CorruptFace`, which names the face read.
    let crossings = |f: FaceKey| -> Result<Option<Vec<(Cross, T)>>, RayFault<PointInSolidError>> {
        if let Some(c) = planes.iter().find(|c| c.face == f) {
            return Ok(Some(vec![(Cross::Plane, c.t)]));
        }
        match faces.geo_of(f) {
            Some(
                FaceGeo::Cylinder { .. }
                | FaceGeo::Cone { .. }
                | FaceGeo::SpherePatch { .. }
                | FaceGeo::TorusPatch { .. },
            ) => roots
                .iter()
                .enumerate()
                .filter(|(_, r)| r.face == f)
                .map(|(k, r)| {
                    r.solved
                        .map(|(t, _)| (Cross::Root(k), t))
                        .ok_or(RayFault::Fatal(PointInSolidError::CorruptFace { face: f }))
                })
                .collect::<Result<_, _>>()
                .map(Some),
            _ => Ok(None),
        }
    };
    let mut seen = std::collections::BTreeSet::new();
    for (face, _) in faces.iter() {
        for fe in body.proven_face(face).edges() {
            let (e, other) = (fe.edge, fe.across);
            if meets.whole.contains(&e) || !seen.insert(e) {
                continue;
            }
            // A seam inside the face bounds nothing: no reading of it is
            // owed, and none is taken, so it is not one of `read`.
            if other == face {
                continue;
            }
            let (Some(ca), Some(cb)) = (crossings(face)?, crossings(other)?) else {
                continue;
            };
            // A carrier the ray definitely misses holds no point of the
            // edge within the band of the ray: the ray is read more than `Kε`
            // off the carrier (`WallRoots::Miss`), and the edge is within `ε`
            // of it, which leaves more than `ε` between them as `K > 2`.
            if missed.contains(&face) || missed.contains(&other) {
                meets.read.insert(e);
                meets.clear.insert(e);
                continue;
            }
            if ca.is_empty() || cb.is_empty() {
                continue;
            }
            let Some(span) = crate::census::edge_span(body, e, band) else {
                continue;
            };
            let faces = [face, other];
            for v in fe.ends {
                if !crate::boolean::is_conventional_vertex(body, v) {
                    meets.vertex(body, v, faces, (ray, top), band, rows)?;
                }
            }
            let mut found: Vec<(T, Result<Gap, Indeterminate>)> = Vec::new();
            let (mut decided, mut clear) = (true, true);
            for &(_, t) in ca.iter().chain(&cb) {
                match passes(&span, ray, q + d.get() * t, band) {
                    Passes::Inside(s, gap) => found.push((s, gap)),
                    Passes::End(s) => {
                        clear = false;
                        meets.mark(faces, s, Mark::Graze);
                    }
                    Passes::Clear => {}
                    Passes::Unwalked => decided = false,
                }
            }
            if decided {
                meets.read.insert(e);
                if clear && found.is_empty() {
                    meets.clear.insert(e);
                }
            }
            let (at, (lo, hi), gap) = match fold(&found, ray, band, rows) {
                Folded::Nothing => continue,
                Folded::AtStart => return Err(RayFault::Unsettled),
                Folded::Grazes(at) => {
                    for s in at {
                        meets.mark(faces, s, Mark::Graze);
                    }
                    continue;
                }
                Folded::SetAside(diag) => return Err(super::edge_gap::set_aside(face, diag)),
                Folded::Meets { at, span, gap } => (at, span, gap),
            };
            let (xa, xb) = match (
                nearest(&ca, (lo, hi), band, rows),
                nearest(&cb, (lo, hi), band, rows),
            ) {
                (Nearest::Cross(xa), Nearest::Cross(xb)) => (xa, xb),
                (Nearest::Unplaced(diag), _) | (_, Nearest::Unplaced(diag)) => {
                    return Err(super::edge_gap::set_aside(face, diag));
                }
                (Nearest::Order(gap), _) | (_, Nearest::Order(gap)) => {
                    meets.mark(faces, at, Mark::SetAside(MarkKind::Order, gap));
                    continue;
                }
                (Nearest::Graze, _) | (_, Nearest::Graze) => {
                    meets.mark(faces, at, Mark::Graze);
                    continue;
                }
            };
            meets.meet(Met {
                edge: e,
                faces,
                at,
                span: (lo, hi),
                cross: [xa, xb],
                gap,
            });
        }
    }
    narrow(body, ray, band, meets)
}

/// **A face met at one edge, read again at its other edges from where
/// the ray passes that edge** (both ends of the passage's span): an edge
/// the line pass did not read of either face, which the ray passes within
/// the band of from there, is a second edge the face is met at, a wedge,
/// and both are marked (as [`EdgeMeets::meet`] marks one). The edges' own
/// reading starts at their faces' crossings, which a ray shallow to a
/// face can leave definitely off an edge it passes within the band of;
/// from a point where the ray passes within the band of the face, an
/// edge of a face narrower than the band there is near.
fn narrow<T: geom::StoresFoot>(
    body: &Body<T>,
    ray: &geom::Ray<T>,
    band: Band,
    meets: &mut EdgeMeets<T>,
) -> Result<(), RayFault<PointInSolidError>> {
    let geom::Line { origin: q, dir: d } = ray.line();
    let met = meets.met.clone();
    for m in &met {
        for &face in &m.faces {
            for fe in body.proven_face(face).edges() {
                let e = fe.edge;
                // A line edge between two crossed planes is read exactly
                // ([`super::edge_meets`]), and one met is marked where it
                // was met.
                if fe.across == face || meets.whole.contains(&e) || met.iter().any(|w| w.edge == e)
                {
                    continue;
                }
                let Some(span) = crate::census::edge_span(body, e, band) else {
                    continue;
                };
                let faces = [face, fe.across];
                for seed in [m.span.0, m.span.1] {
                    match passes(&span, ray, q + d.get() * seed, band) {
                        Passes::Inside(s, gap) => {
                            // A second edge by a gap nothing placed is no
                            // wedge shown: both are marked where no
                            // reading places the crossing.
                            let mark = gap.map_or(Mark::Graze, |gap| gap.mark(&m.gap));
                            meets.mark(faces, s, mark.clone());
                            meets.mark(m.faces, m.at, mark);
                        }
                        Passes::End(s) => {
                            meets.mark(faces, s, Mark::Graze);
                        }
                        Passes::Unwalked => {
                            meets.mark(m.faces, m.at, Mark::Graze);
                        }
                        Passes::Clear => {}
                    }
                }
            }
        }
    }
    Ok(())
}

/// **What `ray` reads against `span` from `seed`**, a point
/// of it (module docs). A point definitely off the edge's carrier (on the
/// carrier's lower bound, where it has a closed form) is clear of it
/// there. One that is not lies near the carrier, where its foot is well
/// placed, and is carried to the ray's closest approach by alternate
/// feet, over the edge's span ([`geom_brep::curve_pair::Span::foot`]) and
/// on the ray, which the point-on-span reading reads ([`geom_brep::curve_pair::Span::read`]).
fn passes<T: geom::StoresFoot>(
    span: &crate::census::EdgeSpan<T>,
    ray: &geom::Ray<T>,
    seed: Point3<T>,
    band: Band,
) -> Passes<T> {
    let carrier = span.carrier();
    let near = span.middle();
    // The carrier's closed-form lower bound on the point's distance from
    // it, as its on-carrier reading decides off (a spline's is that
    // reading's own walk): a point far off the carrier asks no foot.
    // One not shown clear is carried on. Where that reads clear as well, the
    // members shown clear here and those that are not end alike, and this
    // reading leaves nothing. Where the edge may be met they do not, and a
    // reading that parts them stays.
    let why = "a point not shown clear is read where the ray passes nearest; a reading that parts \
               a box's members stays, but where that reads clear as well";
    let off = carrier
        .clearance(seed)
        .map(|lower| one_sided(geom::CarrierRead::Clear, Margin::of(lower), band, why));
    let clear = match &off {
        Some(off) => off.prunes(SizedPass::Positive).is_some(),
        // *Not yet*: what the walk leaves open where some members are not clear
        // goes with the step, so a box answers clear over a member that marks
        // the edge
        // (`work/attempts/a-rays-walk-past-a-spline-edge-forgets-the-reach-that-parts-its-members.md`).
        None => step(
            "a point not shown clear is read where the ray passes nearest",
            || {
                let read = carrier.foot(seed, near, band).on_carrier(band);
                matches!(read, Ok(geom::OnCarrier::Off))
            },
            |_| true,
        ),
    };
    if clear {
        return Passes::Clear;
    }
    let passes = passes_nearest(span, ray, (seed, near), band);
    if let Some(off) = off
        && !matches!(passes, Passes::Clear)
    {
        let _ = off.answers(SizedPass::Positive);
    }
    passes
}

/// **[`passes`] of a point not shown clear**: `seed` carried to the ray's
/// closest approach to the edge by alternate feet from the parameter
/// `near`, and read there.
fn passes_nearest<T: geom::StoresFoot>(
    span: &crate::census::EdgeSpan<T>,
    ray: &geom::Ray<T>,
    (seed, mut near): (Point3<T>, T),
    band: Band,
) -> Passes<T> {
    let carrier = span.carrier();
    let ray = ray.line();
    let mut r = seed;
    for _ in 0..FEET {
        #[expect(
            clippy::disallowed_methods,
            reason = "a foot's seed: the walk carries its point to the closest approach, which `Span::read` reads"
        )]
        let place = span.span().foot(r, near, band).seed();
        near = place;
        r = ray.foot(carrier.eval(near));
    }
    let s = ray.param(r);
    use geom_brep::curve_pair::{Reading, SpanRefusal};
    match span.span().read(r, near, band) {
        Ok(Reading::On { .. }) => Passes::Inside(s, Ok(Gap::ON_CARRIER)),
        // Off the carrier, or past the span clear of both ends, whatever
        // the carrier read there: no reading of the carrier puts the point
        // on the edge.
        Ok(Reading::Off) => Passes::Clear,
        // In band of an end, or undecided against one, whatever the
        // carrier read: the ray passes within reach of its vertex, a
        // graze, which refuses the ray rather than answering it.
        Ok(Reading::End(_)) | Err(SpanRefusal::Place(_) | SpanRefusal::Both(_)) => Passes::End(s),
        // The refusal may be a lower bound's on the point's distance; the
        // gap at the foot is an upper one.
        Err(SpanRefusal::Carrier(refused)) => match refused.escalation() {
            Ok(refused) => {
                let gap = span.span().foot(r, near, band).gap();
                match Reach::under(geom::CarrierRead::Gap, gap, band) {
                    Reach::Within(gap) => Passes::Inside(s, Ok(gap)),
                    // The carrier's refusal says why: it reads both bounds.
                    Reach::Unplaced(_) => Passes::Inside(s, Err(refused)),
                    Reach::Past => unreachable!("an upper bound shows nothing passed"),
                }
            }
            Err(_) => Passes::Unwalked,
        },
    }
}

/// What [`nearest`] reads of a passage's crossings.
enum Nearest {
    /// The one nearest.
    Cross(Cross),
    /// No one is decided nearer than every other, on decided readings (a
    /// tie, or two crossings the span's ends order apart): the ray grazes.
    Graze,
    /// An in-band reading is left in contention: the ray grazes, keeping
    /// the margin ([`MarkKind::Order`]).
    Order(geom_core::Indeterminate),
    /// A reading aborted (a poison, an enclosure straddling the band's
    /// edge): no reading places the crossings, so the ray is set aside
    /// in band through the module's one door for an unplaced distance
    /// ([`super::edge_gap::set_aside`]), and another ray may answer.
    Unplaced(geom_core::Indeterminate),
}

/// The crossing of `cs` nearest the passage spanning `(lo, hi)` along
/// the ray, through the decided argmin free of nothing
/// ([`geom_core::ladder::argmin_decided`]): the only one, or the one
/// decided nearer than every other (`order`, a magnitude) from both ends
/// of the span. Two crossings the two ends order apart are no nearer
/// either way, a tie.
fn nearest<N: geom_core::decision::Names, T: Decide>(
    cs: &[(Cross, T)],
    (lo, hi): (T, T),
    band: Band,
    rows: RayRows<N>,
) -> Nearest {
    use geom_core::ladder::{FreeOf, Uncarried, Undecided, argmin_decided};
    let cmp = |&(_, t): &(Cross, T), &(_, u): &(Cross, T)| {
        let mut signs = [Sign::Zero; 2];
        for (k, at) in [lo, hi].into_iter().enumerate() {
            signs[k] = decide(
                rows.order(),
                Margin::of((t - at).abs() - (u - at).abs()),
                band,
            )
            .map_err(|e| Undecided::of(N::erase(e)))?;
        }
        Ok(if signs[0] == signs[1] {
            signs[0]
        } else {
            Sign::Zero
        })
    };
    match argmin_decided(cs.iter().copied(), cmp, FreeOf::Nothing) {
        Ok(Some((c, _))) => Nearest::Cross(c),
        Ok(None) => Nearest::Graze,
        Err(geom_core::ladder::Unpicked::Aborted(diag)) => Nearest::Unplaced(diag),
        Err(unpicked) => match unpicked.carried() {
            Ok(gap) => Nearest::Order(gap),
            Err(Uncarried::Tied(_)) => Nearest::Graze,
            // Nearer from both ends is the meet of two orders by distance,
            // which ranks in no cycle.
            Err(Uncarried::Cyclic) => unreachable!("an order from two ends ranks in no cycle"),
        },
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod straddle_rows {
    use super::{Passes, passes};
    use crate::census::EdgeSpan;
    use geom_core::{Band, Point3, Vec3};

    const ZERO: f64 = 1e-9;

    /// What a ray along `+x` at height `z` reads of a bore's seam, the
    /// segment over `(0, 0.2)` of the line along `z` through `x`, from its
    /// crossing at `seed`, and how many questions it leaves undecided. What it
    /// decides on the way is a step of its ray, which the walk leaves off the
    /// record ([`crate::ray_walk::walk`]).
    fn past_a_seam<T: geom::StoresFoot>(z: f64, x: T, seed: T) -> (Passes<T>, usize) {
        let k = T::from_f64;
        let seam = geom::Curve3::Line(geom::Line {
            origin: Point3::new(x, k(0.0), k(0.0)),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let seam = EdgeSpan::of(seam, (k(0.0), k(0.2)));
        let at = |x: T| Point3::new(x, k(0.0), k(z));
        let ray = geom::Ray::new(at(x), geom_core::UnitVec3::exact_x());
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let bracket = geom_core::k_stats::Bracket::open();
        let read = passes(&seam, &ray, at(seed), band);
        (read, bracket.finish().escalations.len())
    }

    /// **A ray on a seam's own line past its end is clear of it, and says no
    /// more.** Over a box the crossing's distance from the line may be zero
    /// and may not, and the end is a tenth away. Every member reads clear, some
    /// by the distance and some by the end, and leaves nothing, so the box
    /// leaves nothing. A ray that passes through the seam at every member is met
    /// where its crossing stands on the line, and read clear where the
    /// crossing stands off it: there the box leaves the distance, and that alone. The first
    /// is red where the distance is left whatever the longer reading says, and
    /// the second where it never is.
    #[test]
    fn a_ray_past_a_seams_end_leaves_no_distance_from_its_line() {
        use geom_core::Interval;
        let boxed = Interval::from_bounds(0.24975, 0.25025);
        let (read, left) = past_a_seam(-0.1, boxed, boxed);
        assert!(matches!(read, Passes::Clear), "past the end, over the box");
        assert_eq!(left, 0, "past the end, over the box");
        for off in [0.0, 5e-10, 5e-9, 5e-4] {
            let (read, left) = past_a_seam(-0.1, 0.25, 0.25 + off);
            assert!(matches!(read, Passes::Clear), "past the end, {off:e} off");
            assert_eq!(left, 0, "past the end, {off:e} off");
        }
        let (seam, crossing) = (0.25, Interval::from_bounds(0.25, 0.2505));
        let (read, left) = past_a_seam(0.1, Interval::from_bounds(seam, seam), crossing);
        assert!(!matches!(read, Passes::Clear), "through the seam");
        assert_eq!(left, 1, "through the seam, a member reads clear");
        for (off, clear) in [(0.0, false), (5e-4, true)] {
            let (read, left) = past_a_seam(0.1, seam, seam + off);
            let read = matches!(read, Passes::Clear);
            assert_eq!((read, left), (clear, 0), "through the seam, {off:e} off");
        }
    }

    /// Review probe of claim 1, RED at b8d0befb5e4 and green where the
    /// distance is always left: a box about two ε wide of a ray's crossing with
    /// a curved carrier's face reads clear and leaves nothing, though the
    /// members at its near end read the edge met, or unplaced. The nearest foot
    /// on an ellipse or a spiric is one number, searched from the box's middle,
    /// so what it reads past the band is not read at every member.
    #[test]
    fn a_box_read_clear_of_a_curved_edge_says_where_a_member_is_not() {
        use geom_core::{Interval, Size, UnitVec3};
        fn curve<T: geom::StoresFoot>(spiric: bool) -> geom::Curve3<T> {
            let k = T::from_f64;
            let (x, z) = (
                Vec3::new(k(1.0), k(0.0), k(0.0)),
                Vec3::new(k(0.0), k(0.0), k(1.0)),
            );
            let frame = geom::Frame::new(Point3::new(k(0.0), k(0.0), k(0.0)), z, x);
            if spiric {
                geom::Curve3::Spiric {
                    frame,
                    ring: geom::RingTorus::fixture(k(2.0), k(0.5), geom_core::Tol::witness()),
                    offset: k(0.5),
                }
            } else {
                let (a, b) = (Size::fixture(k(0.35)), Size::fixture(k(0.25)));
                geom::Curve3::Ellipse(geom::Ellipse::new(frame, a, b))
            }
        }
        fn read<T: geom::StoresFoot>(
            (spiric, s, q, d): (bool, [f64; 2], [f64; 3], [f64; 3]),
            at: T,
        ) -> (bool, usize) {
            let k = T::from_f64;
            let edge = EdgeSpan::of(curve::<T>(spiric), (k(s[0]), k(s[1])));
            let q = Point3::new(k(q[0]), k(q[1]), k(q[2]));
            let ray = geom::Ray::new(q, UnitVec3::along(Vec3::new(k(d[0]), k(d[1]), k(d[2]))));
            let seed = ray.line().origin + ray.line().dir.get() * at;
            let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
            let bracket = geom_core::k_stats::Bracket::open();
            let clear = matches!(passes(&edge, &ray, seed, band), Passes::Clear);
            (clear, bracket.finish().escalations.len())
        }
        let mut silent = Vec::new();
        for (what, case, mid, half) in [
            (
                "ellipse",
                (
                    false,
                    [0.47214642966640985, 1.3660905651999582],
                    [
                        0.9838803014726314,
                        -0.5170622168031973,
                        -0.08134712290249894,
                    ],
                    [-0.7242527030878186, 0.6847194079807245, 0.08134712290249894],
                ),
                8.330810449141227e-8,
                1.165990532205575e-9,
            ),
            (
                "spiric",
                (
                    true,
                    [-0.22411982850439638, 1.566776124404352],
                    [0.5216168149143385, 2.7116387616294704, -0.8209864637087757],
                    [
                        -0.021616814716055543,
                        -0.2820257933159855,
                        0.9591632630715278,
                    ],
                ),
                9.842819593859789e-11,
                7.385821670122486e-10,
            ),
        ] {
            let mid = 1.0 + mid;
            let over = read(case, Interval::from_bounds(mid - half, mid + half));
            let near = read(case, mid - half);
            let far = read(case, mid + half);
            assert!(
                !near.0 && far == (true, 0),
                "{what}: members {near:?} {far:?}"
            );
            if over == (true, 0) {
                silent.push(what);
            }
        }
        assert!(
            silent.is_empty(),
            "clear with nothing left over a member not clear: {silent:?}"
        );
    }

    /// **A straddle inside the span is unplaced, and past the span it is
    /// clear.** An ellipse bending tighter than the band (`b²/a = ε/100`)
    /// and a ray across its major axis `20ε` beyond the vertex, where
    /// the gap is past the band and the lower bound inside it (`geom`'s
    /// `a_gap_past_the_band_with_the_bound_inside_it_straddles`). The
    /// two bounds bracket the ray's distance from the carrier across the
    /// band's edge, so on an arc through the vertex no reading says the
    /// ray meets the edge, and none that it passes clear: the gap is
    /// unplaced, which sets the ray aside ([`super::super::edge_gap`]).
    /// An arc whose span lies past the closest approach is clear of it, a
    /// placement decided on the span's own ends. Red where a straddle
    /// reads as the edge met (`edge_gap::Reach::under` reading a gap past
    /// the band as within it, or `passes` handing it a forged `Ok`), or
    /// its `Past` is read anything but clear.
    #[test]
    fn a_straddle_inside_the_span_is_unplaced_and_past_the_span_is_clear() {
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture((ZERO / 100.0).sqrt()),
        ));
        let at = Point3::new(1.0 + 20.0 * ZERO, 0.0, 0.0);
        let (q, d) = (at - Vec3::unit_y(), Vec3::unit_y());
        let through = EdgeSpan::of(ellipse.clone(), (-0.5, 0.5));
        assert!(
            matches!(
                passes(&through, &geom::Ray::new(q, geom::stated_direction(d)), at, band),
                Passes::Inside(_, Err(diag)) if diag.predicate == geom::CarrierRead::Straddle.erased()
            ),
            "an arc through the vertex"
        );
        // An arc from just past the vertex: its middle's foot of the
        // closest approach is the vertex, read a straddle, so the span's
        // `Past` is what clears it.
        let (t0, t1) = (0.01, 0.5);
        assert!(
            matches!(
                ellipse.on_carrier(at, geom::mid_param(t0, t1), band),
                Err(geom::CarrierRefusal::Escalated(
                    geom::CarrierEscalation::Straddle(_)
                ))
            ),
            "the closest approach straddles from the arc's middle"
        );
        let past = EdgeSpan::of(ellipse, (t0, t1));
        assert!(
            matches!(
                passes(
                    &past,
                    &geom::Ray::new(q, geom::stated_direction(d)),
                    at,
                    band
                ),
                Passes::Clear
            ),
            "an arc past the closest approach"
        );
    }

    /// **An edge is met only where the point's distance from it is within
    /// the band, whatever kind its carrier is.** Rays beside each kind's
    /// edge at three places, at sixteen turns about it, at distances in
    /// the band and past it, on a span with ends and on a closed one: past
    /// the band none meets the edge, and in it every ray does (all but two
    /// beside the thin ellipse, whose feet do not settle in the count).
    /// Where the kind's lower bound on the distance is loose, it lies in
    /// the band under a gap at the foot past it: a spiric's is the greater
    /// of its distances from the plane and the torus, a spline's gives up
    /// a piece's reach, and an ellipse's falls short past the radius it
    /// bends by, `b²/a`. Red where a carrier's refusal in the band is an
    /// edge met, whichever bound refused: the thin ellipse at each distance
    /// past the band, the spirics to 15 ε, the spline at 10.5 ε.
    #[test]
    fn an_edge_past_the_band_is_met_on_no_kind_of_carrier() {
        use core::f64::consts::TAU;
        use geom::{Curve3, Frame, NurbsCurve3};
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let frame = || Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let ellipse = |a: f64, b: f64| {
            let size = geom_core::Size::fixture;
            Curve3::Ellipse(geom::Ellipse::new(frame(), size(a), size(b)))
        };
        let spiric = |offset: f64| Curve3::Spiric {
            frame: frame(),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            offset,
        };
        let spline = {
            let ends = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
            let knots = geom_core::spline::KnotVector::clamped(ends, 3).unwrap();
            let net = [(0.0, 0.0), (0.4, 1.0), (0.9, -0.3), (1.0, 0.8)]
                .map(|(x, y)| Point3::new(x, y, 0.0));
            let curve = NurbsCurve3::new(knots, net.to_vec(), vec![1.0; 4]).unwrap();
            Curve3::Nurbs(std::sync::Arc::new(curve))
        };
        let kinds = [
            ("a 2:1 ellipse", ellipse(1.0, 0.5), (-0.5, 0.5), 0),
            ("a 10:1 ellipse", ellipse(1.0, 0.1), (-0.5, 0.5), 0),
            ("a thin ellipse", ellipse(1.0, 3.2e-6), (-0.5, 0.5), 2),
            ("a spiric", spiric(0.5), (0.3, 1.3), 0),
            ("a shallow spiric", spiric(1.499), (0.3, 1.3), 0),
            ("a spline", spline, (0.0, 1.0), 0),
        ];
        for (name, curve, (t0, t1), unsettled) in kinds {
            let mut edges = vec![("with ends", EdgeSpan::of(curve.clone(), (t0, t1)))];
            if name != "a spline" {
                let turn = (t0, t0 + TAU);
                edges.push(("closed", EdgeSpan::of_endless(curve.clone(), turn)));
            }
            for (ends, edge) in &edges {
                let mut missed = 0;
                for k in [5.0, 9.0, 10.5, 12.0, 15.0, 100.0] {
                    for (f, turn) in [0.21, 0.5, 0.77]
                        .iter()
                        .flat_map(|&f| (0..16).map(move |i| (f, f64::from(i) * TAU / 16.0)))
                    {
                        let t = t0 + f * (t1 - t0);
                        let along = curve.deriv(t).normalize();
                        let u = along.cross(Vec3::new(0.3, -0.5, 0.8)).normalize();
                        let off = u * turn.cos() + along.cross(u) * turn.sin();
                        let at = curve.eval(t) + off * (k * ZERO);
                        let distance = curve.foot(at, t, band).gap();
                        let d = along.cross(off);
                        let ray = geom::Ray::new(at - d, geom::stated_direction(d));
                        let met = matches!(passes(edge, &ray, at, band), Passes::Inside(_, Ok(_)));
                        let past = distance > band.escalate() * (1.0 + 1e-6);
                        assert!(!(met && past), "{name} {ends}, {k} ε off at {f}, {turn}");
                        missed += usize::from(k < 10.0 && !met);
                    }
                }
                assert!(
                    missed <= unsettled,
                    "{name} {ends}: {missed} unmet in the band"
                );
            }
        }
    }

    /// **An unplaced passage takes part in the fold as a met one does.**
    /// Two seeds of one edge, stated: a passage a metre behind the ray's
    /// start whose gap nothing placed, and one a metre ahead met on a
    /// gap decided Zero. They are two places definitely apart, a graze at
    /// each, never the edge met at the one ahead; no fixture drives two
    /// such seeds through a body, so the fold is read directly. Alone,
    /// the unplaced passage sets the ray aside ahead of the start and
    /// reads nothing behind it; beside a met passage in band of it,
    /// ahead, it sets the ray aside. Red where `fold` passes over an
    /// unplaced passage behind the start before folding (the first two
    /// read `Meets`).
    #[test]
    fn an_unplaced_passage_is_folded_as_a_met_one_is() {
        use super::{Folded, fold};
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let rows = crate::rows::AIMED_RAY;
        let ray = geom::Ray::new(Point3::origin(), geom_core::UnitVec3::exact_x());
        let open = Err(geom_core::Indeterminate {
            margin: geom_core::MarginDiag::enclosure(0.0, 0.4),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        });
        let (met, unplaced) = (|| Ok(super::Gap::ON_CARRIER), || open.clone());
        let folded = |found: &[(f64, _)]| match fold(found, &ray, band, rows) {
            Folded::Nothing => "nothing",
            Folded::Grazes(_) => "grazes",
            Folded::AtStart => "at the start",
            Folded::SetAside(_) => "set aside",
            Folded::Meets { .. } => "meets",
        };
        assert_eq!(folded(&[(-1.0, unplaced()), (1.0, met())]), "grazes");
        assert_eq!(folded(&[(1.0, met()), (-1.0, unplaced())]), "grazes");
        assert_eq!(folded(&[(1.0, unplaced())]), "set aside");
        assert_eq!(folded(&[(-1.0, unplaced())]), "nothing");
        assert_eq!(
            folded(&[(1.0, met()), (1.0 + ZERO, unplaced())]),
            "set aside"
        );
        assert_eq!(folded(&[(1.0, met())]), "meets");
    }

    /// **Two passages of one edge are one meeting only where every member
    /// reads them as one.** Two passages of a rim ahead of the ray, both
    /// on it, their spread 5 ε at one end of a box and 15 ε at the other:
    /// the member at 5 ε meets the edge, the member at 15 ε is met at two
    /// places, a graze at each, so the box is neither and sets the ray
    /// aside. A box within the band meets the edge, wherever in the band
    /// it lies, and leaves no escalation; and one passage has no spread,
    /// however wide the box makes it. A ray both passages lie behind reads
    /// nothing of them, whatever their spread. The fold is read directly:
    /// no body here gives two such passages. Red where a spread not shown
    /// past the band is one meeting (the first box meets the edge).
    #[test]
    fn two_passages_across_the_bands_edge_are_no_one_meeting() {
        use super::{Folded, fold};
        use geom_core::k_stats::Bracket;
        use geom_core::{Decide, Interval};
        fn folded<T: Decide>(at: &[T]) -> (&'static str, usize) {
            let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
            let rows = crate::rows::AIMED_RAY;
            let ray = geom::Ray::new(Point3::origin(), geom_core::UnitVec3::exact_x());
            let found: Vec<_> = at
                .iter()
                .map(|&s| (s, Ok(super::Gap::ON_CARRIER)))
                .collect();
            let frame = Bracket::open();
            let says = match fold(&found, &ray, band, rows) {
                Folded::Nothing => "nothing",
                Folded::Grazes(_) => "grazes",
                Folded::AtStart => "at the start",
                Folded::SetAside(_) => "set aside",
                Folded::Meets { .. } => "meets",
            };
            (says, frame.finish().escalations.len())
        }
        let member = |by: f64| folded(&[1.0, 1.0 + by * ZERO]);
        let boxed = |start: f64, lo: f64, hi: f64| {
            let far = Interval::from_bounds(start + lo * ZERO, start + hi * ZERO);
            folded(&[Interval::from_bounds(start, start), far])
        };
        assert_eq!(member(5.0), ("meets", 0));
        assert_eq!(member(15.0), ("grazes", 0));
        assert_eq!(boxed(1.0, 5.0, 15.0), ("set aside", 1));
        assert_eq!(boxed(1.0, 0.5, 8.0), ("meets", 0));
        assert_eq!(boxed(1.0, 12.0, 15.0), ("grazes", 0));
        assert_eq!(boxed(-1.0, 5.0, 15.0), ("nothing", 0));
        assert_eq!(folded(&[Interval::from_bounds(1.0, 2.0)]), ("meets", 0));
    }

    /// **A place refusal at the door is a graze at the edge's end**: a
    /// ray along the radius of a circle through its point half the band
    /// past an arc's start, its chord to the start in band, so the span's
    /// place refuses (`span_rows`' `a_refusal_names_the_reading_it_rests_on`).
    /// The door reads it as the ray passing the end, which refuses the
    /// ray, never as meeting the edge in band. Red where a place refusal
    /// is read as a wedge.
    #[test]
    fn a_place_refusal_at_the_door_is_a_graze_at_the_end() {
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let half = 0.5 * (band.zero() + band.escalate());
        let centre = Point3::new(0.0, 0.0, 1.0);
        let circle = geom::Curve3::circle(
            centre,
            Vec3::unit_z(),
            geom_core::Size::fixture(2.0),
            Vec3::unit_x(),
        );
        let arc = EdgeSpan::of(circle.clone(), (0.5, 2.5));
        let at = circle.eval(0.5 - half / 2.0);
        assert!(
            matches!(
                arc.span().read(at, 0.5, band),
                Err(geom_brep::curve_pair::SpanRefusal::Place(_))
            ),
            "the span's place refuses the point"
        );
        let radial = (at - centre).normalize();
        assert!(
            matches!(
                passes(
                    &arc,
                    &geom::Ray::new(at - radial, geom::stated_direction(radial)),
                    at,
                    band
                ),
                Passes::End(_)
            ),
            "the ray grazes the arc's start"
        );
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod nearest_rows {
    use super::{Cross, Nearest, nearest};
    use crate::entity::FaceKey;
    use crate::ray_walk::RayFault;
    use crate::side_reader::MarkKind;
    use crate::solid_contain::{Mark, RayHit};
    use geom_core::Band;

    const ZERO: f64 = 1e-9;

    fn read(ts: &[f64], span: (f64, f64)) -> Nearest {
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap_or_else(|_| unreachable!("a valid band"));
        let cs: Vec<(Cross, f64)> = ts
            .iter()
            .enumerate()
            .map(|(k, &t)| (Cross::Root(k), t))
            .collect();
        nearest(&cs, span, band, crate::rows::SCHEDULE_RAY)
    }

    /// **A passage's nearest crossing is the one decided nearer from both
    /// ends of its span**, and anything short of that sets the ray aside:
    /// a decided tie grazes; a reading in band keeps its margin as
    /// [`MarkKind::Order`]; and one that aborts (a poisoned advance) is
    /// unplaced, which sets the ray aside in band through
    /// `edge_gap::set_aside`, never refusing the query. Red if an
    /// aborted reading reads as a mark, or an in-band one as a plain
    /// graze.
    #[test]
    fn a_passages_nearest_crossing_is_decided_from_both_ends() {
        let span = (1.0, 1.0);
        assert!(matches!(
            read(&[1.0, 3.0], span),
            Nearest::Cross(Cross::Root(0))
        ));
        assert!(matches!(
            read(&[3.0, 1.0], span),
            Nearest::Cross(Cross::Root(1))
        ));
        assert!(
            matches!(read(&[0.0, 2.0], span), Nearest::Graze),
            "a decided tie"
        );
        assert!(
            matches!(
                read(
                    &[1.0, 1.0 + 5.0 * ZERO],
                    (1.0 - 2.0 * ZERO, 1.0 - 2.0 * ZERO)
                ),
                Nearest::Order(_)
            ),
            "a reading in band keeps its margin"
        );
        assert!(
            matches!(read(&[1.0, f64::NAN], span), Nearest::Unplaced(_)),
            "a poisoned reading is unplaced: the ray, not the query"
        );
    }

    /// **A ray set aside at an unordered crossing reads in band, by its
    /// kind**: [`RayHit::unread`] hands the count's reader the mark's kind,
    /// its faces and its margin. Red if an unordered crossing reads as a
    /// graze, or as another kind.
    #[test]
    fn an_unordered_crossing_reads_in_band_by_its_kind() {
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap_or_else(|_| unreachable!("a valid band"));
        let gap = geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(5.0 * ZERO),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let faces = [FaceKey::default(); 2];
        let hit = RayHit::marked(faces, 1.0_f64, Mark::SetAside(MarkKind::Order, gap));
        match RayHit::unread(&[&hit], |kind, _, g| (kind, g)) {
            RayFault::InBand((MarkKind::Order, g)) => assert_eq!(g, gap),
            _ => panic!("an unordered crossing reads in band as one"),
        }
    }
}
