//! **The ray's reading of an edge a curved face bounds, or of a planar
//! face's curved edge** (D10, Booleans): every edge [`super::edge_meets`]
//! does not decide (a line between two crossed planes) is decided here
//! once, for both faces it bounds, where each of them reads its own
//! carrier's crossings on this ray (a planar face whose plane it
//! crosses, a trimmed curved face's roots).
//!
//! - **Where the ray passes the edge.** Each carrier crossing of either
//!   face is read against the edge's carrier first, and one definitely
//!   off it is clear of the edge there. From one that is not, the search
//!   goes to where the ray passes nearest the edge ([`fn@approach`]), by the
//!   edge's tangent and the point's foot on the carrier
//!   ([`geom::Curve3::foot`], the one foot reading). Near the carrier the
//!   foot is well placed; far from it (a point on a circle's axis) it
//!   need not be, and a crossing that far off reads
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
use approach::{Approach, approach};
use geom_core::k_stats::{BandSide, Wanting, one_sided, read_behind, sealed};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Sign, SizedPass};

/// What the ray reads against an edge from one crossing's point.
enum Passes<T> {
    /// It passes the edge inside its span between these advances
    /// ([`Approach::advance`]), by the gap the door sorted
    /// ([`super::edge_gap`]): within the band, where it meets the edge, or
    /// unplaced (`Err`), which sets the ray aside.
    Inside((T, T), Result<Gap, Indeterminate>),
    /// It passes within the band of an end of the edge, no nearer the ray's
    /// start than this advance.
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

/// A passage inside the span: the advances between which every member passes
/// the edge, and its gap there, or why it has none.
type Passage<T> = ((T, T), Result<Gap, Indeterminate>);

/// **One edge's passages, folded** (module docs, "Whether it meets it"):
/// every passage inside the span, met or unplaced, takes part alike in
/// where the edge is passed, so an unplaced one is never read past.
/// In order: passages wholly behind the ray's start read nothing
/// ([`super::edge_gap::start`]); passages past the band of each other are
/// two places, a graze at each, and passages not read past or within it
/// set the ray aside, on an unplaced gap where one has it. How far apart two
/// lie is measured between their nearer ends, so what a search could not
/// place finer parts nothing. One place
/// straddling the start ends the ray; an unplaced gap sets it aside; and
/// the edge is met, by a zero gap where one is.
fn fold<N: geom_core::decision::Names, T: Decide>(
    found: &[Passage<T>],
    ray: &geom::Ray<T>,
    band: Band,
    rows: RayRows<N>,
) -> Folded<T> {
    let Some(&(first, _)) = found.first() else {
        return Folded::Nothing;
    };
    let (lo, hi) = (found.iter()).fold(first, |(lo, hi), &((a, b), _)| (lo.min(a), hi.max(b)));
    let start = super::edge_gap::start(ray, (lo, hi), rows, band);
    if matches!(start, Start::Behind) {
        return Folded::Nothing;
    }
    if found.len() > 1 {
        let inner = |(lo, hi): (T, T), &((a, b), _): &Passage<T>| (lo.max(a), hi.min(b));
        let (last, first) = found.iter().fold(first, inner);
        let spread = Margin::of((last - first).max(T::zero()));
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
            // of it, which leaves more than `ε` between them as `K > 2`. A
            // cone face missed by its ball is farther off than that: the ball
            // holds the face's edges.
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
                if !crate::cell::is_conventional_vertex(body, v) {
                    meets.vertex(body, v, faces, (ray, top), band, rows)?;
                }
            }
            let mut found: Vec<Passage<T>> = Vec::new();
            let (mut decided, mut clear) = (true, true);
            for &(_, t) in ca.iter().chain(&cb) {
                match passes(&span, ray, q + d.get() * t, band) {
                    Passes::Inside(s, gap) => found.push((s, gap)),
                    Passes::End(s) => {
                        // A face is counted by its turn about the ray only where
                        // every bound of it is clear, which this one is not.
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
                        Passes::Inside((s, _), gap) => {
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

/// **What `ray` reads against `span` from `seed`**, a point of it (module
/// docs): clear of the edge where the seed is past the band from the
/// carrier, and otherwise what the point-on-span reading
/// ([`geom_brep::curve_pair::Span::read`]) says where the ray comes nearest
/// the edge ([`fn@approach`]).
///
/// **What it leaves on the record.**
/// - **The seed's distance**, only where some members of a box are past the
///   band there and some are not, and ahead of the rest
///   ([`geom_core::k_stats::read_behind`]). Past, the seed is an answer of its
///   own. Nor is it left where the edge is a line that the ray is read clear
///   of: a line's foot holds every member's, so each is clear. On any other
///   edge the place is searched for, and of 1,400 boxes read clear beside this
///   reading alone, 9 held a member that was not.
/// - **Clear**: nothing. A reading left undecided beside it stays.
/// - **Met**: one verdict, the gap's at that place of the edge, whichever
///   reading showed it, since a box can be met on the gap where a member is on the
///   carrier. A box whose gap shows nothing and which is on the carrier by
///   a symbolic identity keeps the span's verdicts instead.
/// - **Anything else**: the span's record, whole. So an undecided reading
///   of the span's ends never goes with the carrier's:
///   [`geom_brep::curve_pair::SpanRefusal::Carrier`] is answered only where
///   both ends are decided.
/// - **No nearest place settled**: one escalation, and the ray is set aside.
fn passes<T: geom::StoresFoot>(
    span: &crate::census::EdgeSpan<T>,
    ray: &geom::Ray<T>,
    seed: Point3<T>,
    band: Band,
) -> Passes<T> {
    let (past, parted) = past_the_edge(span, seed, geom::CarrierRead::Clear, band);
    if past {
        return Passes::Clear;
    }
    let holds = span.carrier().foot_holds_its_members();
    let nearest = || passes_nearest(span, ray, seed, band);
    read_behind(parted, nearest, |passes, _| {
        !(holds && matches!(passes, Passes::Clear))
    })
}

/// **[`passes`] of a seed not shown past the edge**: read where the ray comes
/// nearest the edge ([`fn@approach`]).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: a reading the answer rests on none of goes, and is spliced whole otherwise"
)]
fn passes_nearest<T: geom::StoresFoot>(
    span: &crate::census::EdgeSpan<T>,
    ray: &geom::Ray<T>,
    seed: Point3<T>,
    band: Band,
) -> Passes<T> {
    use geom_brep::curve_pair::{Reading, SpanRefusal};
    let ray = ray.line();
    let Approach {
        measured: (near, on),
        members,
        advance,
    } = match approach(span, &ray, seed, band) {
        Ok(found) => found,
        Err(s) => return Passes::Inside((s, s), Err(unsettled(band))),
    };
    // The members pass the edge each at its own place, so the ends are asked
    // of all of them, and the distance at the one place.
    if let Some((near, on)) = members
        && near.point_value().is_none()
    {
        let ends = sealed(|| span.span().read(on, near, band));
        if at_an_end(ends.look()) {
            let _ = ends.splice();
            return Passes::End(advance.0);
        }
        let _ = ends.stepped("no member is in band of an end; the distance is read at one place");
    }
    let read = sealed(|| span.span().read(on, near, band));
    let settled = read.recorded().escalations.is_empty();
    // How far the ray stands from a point of the edge, an upper bound on its
    // distance from it: the place, or the end that the search went on past.
    let gap = || {
        let gap = (span.carrier().eval(on_the_edge(span, near)) - on).norm();
        sealed(|| Reach::under(geom::CarrierRead::Gap, gap, band))
    };
    let answer = match read.look() {
        Ok(Reading::On { .. }) => {
            let gap = gap();
            if settled && gap.look().within() {
                let _ = read.stepped("on the edge, which the distance at its place shows met");
                let _ = gap.splice();
            } else {
                let _ = gap.stepped("met by the span's own reading");
                let _ = read.splice();
            }
            return Passes::Inside(advance, Ok(Gap::ON_CARRIER));
        }
        Ok(Reading::Off) => {
            if settled {
                let _ =
                    read.stepped("off the span at every member, as the seed's distance shows it");
                return Passes::Clear;
            }
            Passes::Clear
        }
        // In band of an end, or undecided against one, whatever the
        // carrier read: the ray passes within reach of its vertex, a
        // graze, which refuses the ray rather than answering it.
        Ok(Reading::End(_)) | Err(SpanRefusal::Place(_) | SpanRefusal::Both(_)) => {
            Passes::End(advance.0)
        }
        // The refusal may be a lower bound's on the point's distance; the
        // gap is an upper one.
        Err(SpanRefusal::Carrier(refused)) => match refused.escalation() {
            Ok(refused) => {
                let gap = gap();
                if let Reach::Within(met) = gap.look() {
                    let met = met.clone();
                    let _ = read
                        .stepped("met on the distance at its place, whatever the carrier's sign");
                    let _ = gap.splice();
                    return Passes::Inside(advance, Ok(met));
                }
                // The carrier's refusal says why: it reads both bounds.
                let _ = read.splice();
                let _ = gap.splice();
                return Passes::Inside(advance, Err(refused));
            }
            Err(_) => Passes::Unwalked,
        },
    };
    let _ = read.splice();
    answer
}

/// **Whether a crossing is past the band from the edge's carrier**, an answer
/// of its own wherever it is asked, so a box with members on both sides leaves
/// the reading. For a met edge of the crossings it stands for
/// ([`super::near_edge`]), under its own name, `row`.
pub(super) fn is_past<N: geom_core::decision::Names, T: geom::StoresFoot>(
    span: &crate::census::EdgeSpan<T>,
    crossing: Point3<T>,
    row: N,
    band: Band,
) -> bool {
    let (past, parted) = past_the_edge(span, crossing, row, band);
    let _ = parted.rests();
    past
}

/// **[`is_past`], with the reading that parts a box's members held off the
/// record**, which the reader leaves where its answer rests on it: the search's
/// seed, which past is clear of the edge wherever the ray passes it.
///
/// Past is shown on a lower bound on the distance: the carrier's closed
/// form, or a spline's own walk. That no member is past is shown on the same
/// closed form, and for a spline on the gap at the foot, an upper bound.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: a spline's walk goes where it leaves nothing open; where it is off and leaves some, it is spliced whole; and where it is not off, the foot's gap is asked"
)]
fn past_the_edge<N: geom_core::decision::Names, T: geom::StoresFoot>(
    span: &crate::census::EdgeSpan<T>,
    crossing: Point3<T>,
    row: N,
    band: Band,
) -> (bool, Wanting) {
    let carrier = span.carrier();
    let why = "a crossing not shown past the edge is within the band of it, for a reader that asks";
    let mut parted = Wanting::default();
    let past = if let Some(lower) = carrier.clearance(crossing) {
        one_sided(row, Margin::of(lower), band, why)
    } else {
        let foot = carrier.foot(crossing, span.middle(), band);
        let walk = sealed(|| foot.on_carrier(band));
        let off = matches!(walk.look(), Ok(geom::OnCarrier::Off));
        if off && !walk.recorded().escalations.is_empty() {
            // Some members' walks stop where the box's goes on, and theirs
            // may not be off.
            let _ = walk.splice();
            return (true, parted);
        }
        let _ = walk.stepped(why);
        if off {
            return (true, parted);
        }
        one_sided(
            row,
            Margin::held(geom_core::Held::bound_read(foot.gap())).upper_bound(),
            band,
            why,
        )
    };
    let past = past
        .answers_among(SizedPass::Positive, &mut parted)
        .is_some();
    (past, parted)
}

/// The place `t` of `span`'s carrier, or the span's end that it lies past. On a
/// closed carrier `t` is renamed to the span's own turn first, without which it
/// lies past an end that it does not.
fn on_the_edge<T: geom::StoresFoot>(span: &crate::census::EdgeSpan<T>, t: T) -> T {
    if span.span().ended() {
        let (from, to) = span.span().params();
        let t = span.carrier().turn_near(t, span.middle());
        t.max(from).min(to)
    } else {
        t
    }
}

/// Whether `read` is in band of an end of the span, or undecided against one.
fn at_an_end<T: Decide>(
    read: &Result<geom_brep::curve_pair::Reading<T>, geom_brep::curve_pair::SpanRefusal>,
) -> bool {
    use geom_brep::curve_pair::{Reading, SpanRefusal};
    matches!(
        read,
        Ok(Reading::End(_)) | Err(SpanRefusal::Place(_) | SpanRefusal::Both(_))
    )
}

/// **A passage with no place settled** ([`fn@approach`]): its gap has no value,
/// so nothing says whether the ray meets the edge there, at any scalar.
fn unsettled(band: Band) -> Indeterminate {
    match Reach::under(geom::CarrierRead::Gap, f64::NAN, band) {
        Reach::Unplaced(refused) => refused,
        Reach::Past | Reach::Within(_) => unreachable!("a gap of no value is not placed"),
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
    use geom_core::test_support::members::{Draw, Tally, trial};
    use geom_core::{Band, Interval, Point3, Real, Vec3};

    const ZERO: f64 = 1e-9;

    /// What a ray along `+x` at height `z` and `y` aside reads of a bore's
    /// seam, the segment over `(0, 0.2)` of the line along `z` through `x`, from
    /// its crossing at `seed`, and what it leaves undecided: of each question
    /// whether it is the crossing's distance from the line. What it decides on
    /// the way is a step of its ray, which the walk leaves off the record
    /// ([`crate::ray_walk::walk`]).
    fn past_a_seam<T: geom::StoresFoot>(
        [z, x]: [T; 2],
        [seed, aside]: [T; 2],
    ) -> (Passes<T>, Vec<bool>) {
        let k = T::from_f64;
        let seam = geom::Curve3::Line(geom::Line {
            origin: Point3::new(x, k(0.0), k(0.0)),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let seam = EdgeSpan::of(seam, (k(0.0), k(0.2)));
        let at = |x: T| Point3::new(x, aside, z);
        let ray = geom::Ray::new(at(x), geom_core::UnitVec3::exact_x());
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let bracket = geom_core::k_stats::Bracket::open();
        let read = passes(&seam, &ray, at(seed), band);
        let distance = geom::CarrierRead::Clear.erased();
        let left = bracket.finish().escalations;
        let left = left.iter().map(|e| e.source.predicate == distance);
        (read, left.collect())
    }

    /// **A ray on a seam's own line past its end is clear of it, and says no
    /// more.** Over a box the crossing's distance from the line may be zero
    /// and may not, and the end is a tenth away. Every member reads clear, some
    /// by the distance and some by the end, and leaves nothing, so the box
    /// leaves nothing. Red where the distance is left whatever the longer
    /// reading says.
    #[test]
    fn a_ray_past_a_seams_end_leaves_no_distance_from_its_line() {
        let boxed = Interval::from_bounds(0.24975, 0.25025);
        let [past, on] = [-0.1, 0.0].map(Interval::from_f64);
        let (read, left) = past_a_seam([past, boxed], [boxed, on]);
        assert!(matches!(read, Passes::Clear), "over the box");
        assert_eq!(left, [], "over the box");
        for off in [0.0, 5e-10, 5e-9, 5e-4] {
            let (read, left) = past_a_seam([-0.1, 0.25], [0.25 + off, 0.0]);
            assert!(matches!(read, Passes::Clear), "{off:e} off");
            assert_eq!(left, [], "{off:e} off");
        }
    }

    /// **A box that reads anything but clear leaves the distance that parts its
    /// members, ahead of all else that it leaves.** The crossing stands on the
    /// seam's line at one end of the box, and half a millimetre off it at the
    /// other, where the edge is clear. A ray through the seam meets it, one at
    /// the seam's end grazes that end, and one that the box moves off the seam
    /// has a gap that nothing places. Red where the distance is dropped at any
    /// of the three. The fourth end, a carrier whose walk could not run, is a
    /// spline's alone, which has no such distance.
    #[test]
    fn a_ray_not_read_clear_of_a_seam_leaves_the_distance_that_parts_its_members() {
        type Case<T> = (&'static str, [T; 2], [T; 2]);
        fn cases<T: Real>(off: T) -> [Case<T>; 3] {
            let [zero, seam, through] = [0.0, 0.25, 0.1].map(T::from_f64);
            [
                ("met", [through, seam], [seam + off, zero]),
                ("at the end", [zero, seam], [seam + off, zero]),
                ("unplaced", [through, seam], [seam, off]),
            ]
        }
        let boxed = cases(Interval::from_bounds(0.0, 5e-4));
        let ends = [vec![true], vec![true], vec![true, false, false]];
        for ((what, at, seed), ends) in boxed.into_iter().zip(ends) {
            let (read, left) = past_a_seam(at, seed);
            let as_named = match read {
                Passes::Inside(_, Ok(_)) => what == "met",
                Passes::End(_) => what == "at the end",
                Passes::Inside(_, Err(_)) => what == "unplaced",
                Passes::Clear | Passes::Unwalked => false,
            };
            assert!(as_named, "{what}");
            assert_eq!(left, ends, "{what}");
        }
        for (off, clear) in [(0.0, false), (5e-4, true)] {
            for (what, at, seed) in cases(off) {
                let (read, left) = past_a_seam(at, seed);
                assert_eq!(matches!(read, Passes::Clear), clear, "{what}, {off:e} off");
                assert_eq!(left, [], "{what}, {off:e} off");
            }
        }
    }

    /// The four kinds with a lower bound on a point's distance in closed form.
    #[derive(Clone, Copy, Debug)]
    enum Kind {
        Line,
        Circle,
        Ellipse,
        Spiric,
    }

    fn curve<T: geom::StoresFoot>(kind: Kind) -> geom::Curve3<T> {
        let k = T::from_f64;
        let size = |x| geom_core::Size::fixture(k(x));
        let v = |[x, y, z]: [f64; 3]| Vec3::new(k(x), k(y), k(z));
        let o = Point3::new(k(0.0), k(0.0), k(0.0));
        let (x, z) = (v([1.0, 0.0, 0.0]), v([0.0, 0.0, 1.0]));
        let frame = geom::Frame::new(o, z, x);
        match kind {
            Kind::Line => geom::Curve3::Line(geom::Line {
                origin: o,
                dir: geom_core::UnitVec3::along(x),
            }),
            Kind::Circle => geom::Curve3::circle(o, z, size(0.25), x),
            Kind::Ellipse => {
                geom::Curve3::Ellipse(geom::Ellipse::new(frame, size(0.35), size(0.25)))
            }
            Kind::Spiric => geom::Curve3::Spiric {
                frame,
                ring: geom::RingTorus::fixture(k(2.0), k(0.5), geom_core::Tol::witness()),
                offset: k(0.5),
            },
        }
    }

    /// A ray towards an edge of `kind` over `span`, from `from` along `dir`. It
    /// is read from the point `1 + mid` along it, or by a box's parameter `p`
    /// more, and the ray moves with `p` by `moves`.
    #[derive(Clone, Copy, Debug)]
    struct Pose {
        kind: Kind,
        span: [f64; 2],
        from: Vec3<f64>,
        dir: Vec3<f64>,
        moves: Vec3<f64>,
        mid: f64,
    }

    /// Whether the pose at `p` reads clear of its edge.
    fn clear<T: geom::StoresFoot>(pose: &Pose, p: T) -> bool {
        let k = T::from_f64;
        let edge = EdgeSpan::of(curve::<T>(pose.kind), (k(pose.span[0]), k(pose.span[1])));
        let from = Point3::origin() + pose.from.map(k) + pose.moves.map(k) * p;
        let ray = geom::Ray::new(from, geom_core::UnitVec3::along(pose.dir.map(k)));
        let seed = from + ray.line().dir.get() * (k(1.0) + k(pose.mid) + p);
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        matches!(passes(&edge, &ray, seed, band), Passes::Clear)
    }

    /// **A box about two ε wide does not read clear of an ellipse's or a
    /// spiric's edge over a member that does not.** One ray, its seed carried
    /// across the band's edge. The ellipse's ray meets the edge, 83 ε back from
    /// the seed, and the spiric's passes it 10.23 ε off, which its lower bound
    /// does not place. The member at the far end is past the band at its seed and
    /// clear. The one at the near end is not, and reads the ray where it passes
    /// nearest. The box does too, and says ahead of all else that its members
    /// part. Red where the search is alternate feet, which stop short of that
    /// place: the box then read clear.
    #[test]
    fn a_box_about_a_searched_edge_reads_clear_over_no_member_that_does_not() {
        let still = Vec3::new(0.0, 0.0, 0.0);
        let ellipse = Pose {
            kind: Kind::Ellipse,
            span: [0.47214642966640985, 1.3660905651999582],
            from: Vec3::new(
                0.9838803014726314,
                -0.5170622168031973,
                -0.08134712290249894,
            ),
            dir: Vec3::new(-0.7242527030878186, 0.6847194079807245, 0.08134712290249894),
            moves: still,
            mid: 8.330810449141227e-8,
        };
        let spiric = Pose {
            kind: Kind::Spiric,
            span: [-0.22411982850439638, 1.566776124404352],
            from: Vec3::new(0.5216168149143385, 2.7116387616294704, -0.8209864637087757),
            dir: Vec3::new(
                -0.021616814716055543,
                -0.2820257933159855,
                0.9591632630715278,
            ),
            moves: still,
            mid: 9.842819593859789e-11,
        };
        for (pose, half) in [
            (ellipse, 1.165990532205575e-9),
            (spiric, 7.385821670122486e-10),
        ] {
            let what = pose.kind;
            assert!(
                !clear(&pose, -half) && clear(&pose, half),
                "{what:?}: members"
            );
            let bracket = geom_core::k_stats::Bracket::open();
            assert!(
                !clear(&pose, Interval::from_bounds(-half, half)),
                "{what:?}: the box"
            );
            let left = bracket.finish().escalations;
            assert_eq!(
                left.first().map(|e| e.source.predicate),
                Some(geom::CarrierRead::Clear.erased()),
                "{what:?}"
            );
        }
    }

    /// The next of `draw`, even over `(0, 1)`.
    #[expect(clippy::cast_precision_loss, reason = "53 bits of a word")]
    fn unit(draw: &mut Draw) -> f64 {
        (draw.word() >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// Ten to a power even over `(a, b)`.
    fn decade(draw: &mut Draw, a: f64, b: f64) -> f64 {
        10f64.powf(a + (b - a) * unit(draw))
    }

    /// A pose about `kind`'s edge and its box's half width. The ray passes a
    /// place of the edge, near an end one time in three, at up to a dozen ε, and
    /// at any angle to it, more often a small one. The point it is read from
    /// stands about where the ray's distance from the edge leaves the band, or
    /// anywhere in a wide box. The box is a few ε wide, or up to as wide as the
    /// curve. In half of them the ray moves too.
    fn drawn(kind: Kind, draw: &mut Draw) -> (Pose, f64) {
        let toss = |draw: &mut Draw, p: f64| unit(draw) < p;
        let any = |draw: &mut Draw| {
            let [x, y, z] = [(); 3].map(|()| 2.0 * unit(draw) - 1.0);
            Vec3::new(x, y, z)
        };
        let carrier = curve::<f64>(kind);
        let t0 = 3.0 * unit(draw) - 1.5;
        let t1 = t0 + 0.4 + 2.0 * unit(draw);
        let along = if toss(draw, 0.33) {
            decade(draw, -10.0, -1.0)
        } else {
            unit(draw)
        };
        let from_start = toss(draw, 0.5);
        let t = if from_start {
            t0 + along * (t1 - t0)
        } else {
            t1 - along * (t1 - t0)
        };
        let tangent = carrier.deriv(t).normalize();
        let across = tangent.cross(any(draw)).normalize();
        let angle = if toss(draw, 0.6) {
            decade(draw, -4.0, -0.5)
        } else {
            1.5 * unit(draw)
        };
        let dir = (tangent * angle.cos() + across * angle.sin()).normalize();
        let gap = if toss(draw, 0.5) {
            0.0
        } else {
            12.0 * ZERO * unit(draw)
        };
        let half = if toss(draw, 0.3) {
            decade(draw, -1.5, 0.3)
        } else if toss(draw, 0.6) {
            decade(draw, -10.0, -8.0)
        } else {
            decade(draw, -9.0, -2.0)
        };
        // A quarter of the box, so that the member that the ray meets the edge at
        // is one of those tried.
        let quarter = half * draw.pick(&[-1.0, -0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0]);
        let off = 2.0 * unit(draw) - 1.0;
        let mid = if half < 0.03 && toss(draw, 0.7) {
            10.0 * ZERO / angle.sin() * (1.0 + off * decade(draw, -5.0, 0.0))
        } else {
            quarter
        };
        let moves = if toss(draw, 0.5) {
            any(draw) * unit(draw)
        } else {
            any(draw) * 0.0
        };
        let from = carrier.eval(t) - Point3::origin() + tangent.cross(across) * gap - dir;
        let pose = Pose {
            kind,
            span: [t0, t1],
            from,
            dir,
            moves,
            mid,
        };
        (pose, half)
    }

    /// **A box that reads clear of an edge and leaves nothing holds no member
    /// that does not**, over the four kinds at both scalars that hold a box
    /// ([`drawn`]). Fewer boxes at `Sym` about the two kinds whose foot is
    /// searched, at a second each. Red where the distance is dropped on every
    /// kind.
    #[test]
    fn a_box_clear_of_an_edge_with_nothing_left_holds_only_clear_members() {
        use geom_core::sym::with_session;
        use geom_core::{ParamSymbol, Sym, SymBudget, Tol};
        let budget = SymBudget {
            max_terms: 512,
            max_degree: 32,
        };
        let of_p = ParamSymbol::new(7);
        for (kind, at_sym) in [
            (Kind::Line, 100),
            (Kind::Circle, 100),
            (Kind::Ellipse, 8),
            (Kind::Spiric, 8),
        ] {
            for (scalar, boxes) in [("Interval", 600), ("Sym", at_sym)] {
                let (mut draw, mut tally) = (Draw(0x5ea), Tally::default());
                for _ in 0..boxes {
                    let (pose, half) = drawn(kind, &mut draw);
                    let over = |p: Interval| {
                        let read = if scalar == "Sym" {
                            let p = || Sym::param_over(of_p, p, -half, half);
                            with_session(budget, || clear(&pose, p())).0
                        } else {
                            clear(&pose, p)
                        };
                        read.then_some(true)
                    };
                    let member = |p: f64| Some(clear(&pose, p));
                    let what = || format!("{pose:?}, {half:e} wide");
                    trial(&mut tally, (half, Tol::witness()), over, member, what);
                }
                tally.answers_alike(&format!("{kind:?} at {scalar}"), boxes / 15);
            }
        }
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

    /// **What each answer leaves on the record**: a passage met on the gap
    /// at the foot, the gap's verdict and no escalation; one clear at the
    /// closest approach and not at the seed, nothing, as one clear at the
    /// seed; one in the band of an end, the span's reading. At `f64`, a
    /// line's span, whose two bounds agree. Red where the carrier's
    /// escalation stays beside a met edge, where a clear one says which
    /// reading cleared it, and where an end's reading goes with either.
    #[test]
    fn a_met_edge_and_a_clear_one_leave_no_route() {
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let along = geom::Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: geom::stated_direction(Vec3::unit_x()),
        });
        let span = EdgeSpan::of(along, (-1.0, 1.0));
        // Across the span `off` above it and `x` along it, seeded `aside`
        // short of the closest approach.
        let read = |x: f64, off: f64, aside: f64| {
            let near = Point3::new(x, 0.0, off * ZERO);
            let ray = geom::Ray::new(
                near - Vec3::unit_y(),
                geom::stated_direction(Vec3::unit_y()),
            );
            let seed = near - Vec3::unit_y() * (aside * ZERO);
            let frame = geom_core::k_stats::Bracket::open();
            let passes = passes(&span, &ray, seed, band);
            let left = frame.finish();
            (passes, left.verdicts.len(), left.escalations.len())
        };
        assert!(matches!(
            read(0.0, 5.0, 0.0),
            (Passes::Inside(_, Ok(_)), 1, 0)
        ));
        assert!(matches!(
            read(0.0, 0.5, 0.0),
            (Passes::Inside(_, Ok(_)), 1, 0)
        ));
        assert!(matches!(read(0.0, 20.0, 0.0), (Passes::Clear, 0, 0)));
        assert!(matches!(
            read(1.0 + 20.0 * ZERO, 5.0, 0.0),
            (Passes::Clear, 0, 0)
        ));
        assert!(matches!(read(1.0, 0.5, 0.0), (Passes::End(_), 2, 0)));
        assert!(matches!(read(1.0, 5.0, 0.0), (Passes::End(_), 0, 1)));
    }

    /// What [`passes`] answers, and the whole of what it leaves.
    #[derive(Clone, Debug, PartialEq)]
    enum Said {
        Met,
        Unplaced,
        End,
        Unwalked,
        Clear,
    }

    /// The edge about `(1, 0, 0)` along `y`, a line or a unit circle's arc,
    /// and a ray along `z` past it at `off` outside it, `y` along it, read
    /// from `aside` short of the closest approach.
    fn beside<T: geom::StoresFoot>(
        round: bool,
        [off, y, aside]: [T; 3],
        band: Band,
    ) -> (Said, geom_core::k_stats::Recorded) {
        let one = T::from_f64(1.0);
        let carrier = if round {
            geom::Curve3::Circle(geom::Circle::new(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(one),
            ))
        } else {
            geom::Curve3::Line(geom::Line {
                origin: Point3::new(one, T::zero(), T::zero()),
                dir: geom_core::UnitVec3::exact_y(),
            })
        };
        let span = EdgeSpan::of(carrier, (-one, one));
        let at = one + off;
        let seed = if round {
            Point3::new(at * y.cos(), at * y.sin(), aside)
        } else {
            Point3::new(at, y, aside)
        };
        let ray = geom::Ray::new(seed - Vec3::unit_z(), geom_core::UnitVec3::exact_z());
        let frame = geom_core::k_stats::Bracket::open();
        let said = match passes(&span, &ray, seed, band) {
            Passes::Inside(_, Ok(_)) => Said::Met,
            Passes::Inside(_, Err(_)) => Said::Unplaced,
            Passes::End(_) => Said::End,
            Passes::Unwalked => Said::Unwalked,
            Passes::Clear => Said::Clear,
        };
        (said, frame.finish())
    }

    /// **A box reads what its members read, answer and record**, where it
    /// meets the edge or passes it clear and leaves nothing undecided. Each
    /// box ends at a distance where the `f64` answer or its record turns,
    /// found by bisecting, or at ε, where the distance's sign turns and
    /// neither does; or it holds one. It reaches 0.1 ε to 6 ε to either
    /// side, over the distance alone. Red where an edge met on the
    /// gap at the foot and one the ray is on record two things, and where a
    /// clear one says which reading cleared it.
    #[test]
    fn a_box_about_a_turn_holds_its_members_whole() {
        use geom_core::{Interval, Real};
        /// What a box ends short of a turn by, in ε: over its rounding.
        const INSET: f64 = 1e-4;
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        for round in [false, true] {
            let at = |k: f64| beside::<f64>(round, [k * ZERO, 0.3, 0.0], band);
            let mut turns = Vec::new();
            for i in 0..80 {
                let (mut lo, mut hi) = (f64::from(i) * 0.25, f64::from(i + 1) * 0.25);
                if at(lo) == at(hi) {
                    continue;
                }
                let first = at(lo);
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    if at(mid) == first { lo = mid } else { hi = mid }
                }
                turns.push((lo, hi));
            }
            assert_eq!(turns.len(), 1, "round {round}: one turn, at K·ε: {turns:?}");
            // The sign of the distance turns here, and no answer shows it.
            turns.push((1.0, 1.0));
            let (mut met, mut clear) = (0, 0);
            for (below, above) in turns {
                for w in [0.1, 0.7, 2.0, 6.0] {
                    for (lo, hi) in [
                        (below - w, below - INSET),
                        (above + INSET, above + w),
                        (below - w, above + w),
                    ] {
                        let (lo, hi) = (lo.max(0.0), hi);
                        let off = Interval::from_bounds(lo * ZERO, hi * ZERO);
                        let point = Interval::from_f64;
                        let (said, left) = beside(round, [off, point(0.3), point(0.0)], band);
                        if !left.escalations.is_empty() || !matches!(said, Said::Met | Said::Clear)
                        {
                            continue;
                        }
                        met += usize::from(said == Said::Met);
                        clear += usize::from(said == Said::Clear);
                        for g in [0.0, 1.0, 0.5, 0.07, 0.31, 0.77, 0.93] {
                            let k = lo + g * (hi - lo);
                            assert_eq!(
                                at(k),
                                (said.clone(), left.clone()),
                                "round {round}, {lo} ε to {hi} ε at {k} ε"
                            );
                        }
                    }
                }
            }
            assert!(
                met > 0 && clear > 0,
                "round {round}: {met} met, {clear} clear"
            );
        }
    }

    /// **An edge read as met is within the band of the ray wherever the
    /// search for the closest approach began**: seeds drawn along the ray to
    /// the band's width short of it, places drawn along the edge, past both
    /// its ends and about one, distances drawn about the band. The distance is
    /// the closed form's, to the edge and not to its carrier. Red where the
    /// gap is read at a foot past the edge's end.
    #[test]
    fn an_edge_met_from_a_drawn_seed_is_within_the_band() {
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let mut x = 0x9E37_79B9_7F4A_7C15_u64;
        let mut draw = |lo: f64, hi: f64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            lo + (hi - lo) * ((x >> 11) as f64 / (1_u64 << 53) as f64)
        };
        let mut met = 0;
        for i in 0..4000 {
            let round = i % 2 == 0;
            let k = draw(0.0, 20.0);
            // Along the edge, or about its end, some bands either side.
            let y = if i % 4 < 2 {
                draw(-1.2, 1.2)
            } else {
                1.0 + draw(-20.0, 20.0) * ZERO
            };
            let aside = draw(-10.0, 10.0) * ZERO;
            let (said, _) = beside(round, [k * ZERO, y, aside], band);
            let over = (y.abs() - 1.0).max(0.0);
            let distance = (k * ZERO).hypot(over);
            if said == Said::Met {
                met += 1;
                assert!(
                    distance <= band.escalate() * (1.0 + 1e-6),
                    "round {round}: {k} ε off, {y} along, {aside:e} short: {distance:e}"
                );
            }
        }
        assert!(met > 200, "{met} met");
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
        let folded_over = |found: &[((f64, f64), _)]| match fold(found, &ray, band, rows) {
            Folded::Nothing => "nothing",
            Folded::Grazes(_) => "grazes",
            Folded::AtStart => "at the start",
            Folded::SetAside(_) => "set aside",
            Folded::Meets { .. } => "meets",
        };
        let folded = |found: &[(f64, Result<super::Gap, _>)]| {
            let found = found.iter().map(|(s, gap)| ((*s, *s), gap.clone()));
            folded_over(&found.collect::<Vec<_>>())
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
        // Two places 1 apart, each open by more than half that, are not shown
        // two; open by less, they are.
        let two = |open: f64| [1.0, 2.0].map(|s| ((s - open, s + open), met()));
        assert_eq!(folded_over(&two(0.6)), "meets");
        assert_eq!(folded_over(&two(0.4)), "grazes");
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
                .map(|&s| ((s, s), Ok(super::Gap::ON_CARRIER)))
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

mod approach;
#[cfg(test)]
mod approach_rows;
#[cfg(test)]
mod review_rows;
#[cfg(test)]
mod review_rows_3;
