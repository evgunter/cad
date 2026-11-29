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
    Cross, EdgeMeets, FaceGeo, Mark, Met, PlaneCross, PointInSolidError, RayHit, RayRows, RootCross,
};
use crate::body::Body;
use crate::entity::FaceKey;
use crate::ray_walk::RayFault;
use crate::side_reader::MarkKind;
use crate::validate::decide;
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Sign};

/// The alternate feet that carry a crossing's point to the ray's closest
/// approach to an edge's carrier. Each foot is never farther than the one
/// before it, so the count is work, not soundness: a point short of the
/// closest approach reads an upper bound on the ray's distance.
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
    /// A passage whose gap nothing placed: the ray is set aside.
    SetAside(Indeterminate),
    /// The edge is met over `span`, at `at`, by `gap`.
    Meets { at: T, span: (T, T), gap: Gap },
}

/// **One edge's passages, folded** (module docs, "Whether it meets it"):
/// every passage inside the span, met or unplaced, takes part alike in
/// where the edge is passed, so an unplaced one is never read past.
/// Passages definitely apart are met at two places, a graze at each; a
/// span wholly behind the ray's start reads nothing, and one straddling
/// it is a graze ([`super::edge_gap::start`]); else an unplaced gap sets
/// the ray aside, and the edge is met by a gap decided Zero where one
/// is, or the first.
fn fold<T: Decide>(
    found: &[(T, Result<Gap, Indeterminate>)],
    ray: &geom::Ray<T>,
    band: Band,
    rows: RayRows,
) -> Folded<T> {
    let Some(&(first, _)) = found.first() else {
        return Folded::Nothing;
    };
    let (lo, hi) = found
        .iter()
        .fold((first, first), |(lo, hi), &(s, _)| (lo.min(s), hi.max(s)));
    if geom_core::k_stats::decide_magnitude(rows.order(), Margin::of(hi - lo), band)
        == Ok(geom_core::k_stats::Magnitude::Positive)
    {
        return Folded::Grazes(vec![lo, hi]);
    }
    let at = geom::mid_param(lo, hi);
    match super::edge_gap::start(ray, (lo, hi), rows, band) {
        Start::Behind => return Folded::Nothing,
        Start::Straddles => return Folded::Grazes(vec![at]),
        Start::Ahead => {}
    }
    let mut gaps = Vec::with_capacity(found.len());
    for &(_, gap) in found {
        match gap {
            Ok(gap) => gaps.push(gap),
            Err(diag) => return Folded::SetAside(diag),
        }
    }
    let gap = gaps
        .iter()
        .copied()
        .find(|g| g.is_zero())
        .unwrap_or(gaps[0]);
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
pub(super) fn read<T: Decide>(
    body: &Body<T>,
    geos: &[(FaceKey, FaceGeo<T>)],
    planes: &[PlaneCross<T>],
    roots: &[RootCross<T>],
    missed: &[FaceKey],
    (ray, reach): (&geom::Ray<T>, T),
    band: Band,
    rows: RayRows,
    meets: &mut EdgeMeets<T>,
) -> Result<(), RayFault<PointInSolidError>> {
    let geom::Line { origin: q, dir: d } = ray.line();
    let top = reach * T::from_f64(2.0);
    // A face's own carrier crossings on this ray, where it reads them:
    // `None` for a face read whole or not at all (a closed sphere or torus
    // group, an untrimmable face, a plane the ray runs beside).
    let crossings = |f: FaceKey| -> Option<Vec<(Cross, T)>> {
        if let Some(c) = planes.iter().find(|c| c.face == f) {
            return Some(vec![(Cross::Plane, c.t)]);
        }
        match geos.iter().find(|g| g.0 == f).map(|g| &g.1) {
            Some(
                FaceGeo::Cylinder { .. }
                | FaceGeo::Cone { .. }
                | FaceGeo::SpherePatch { .. }
                | FaceGeo::TorusPatch { .. },
            ) => Some(
                roots
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.face == f)
                    .map(|(k, r)| (Cross::Root(k), r.t))
                    .collect(),
            ),
            _ => None,
        }
    };
    let mut seen = std::collections::BTreeSet::new();
    for &(face, _) in geos {
        for fe in body.proven_face(face).edges() {
            let (e, other) = (fe.edge, fe.across);
            if meets.lines.contains(&e) || !seen.insert(e) {
                continue;
            }
            // A seam inside the face bounds nothing: no reading of it is
            // owed, and none is taken, so it is not one of `read`.
            if other == face {
                continue;
            }
            let (Some(ca), Some(cb)) = (crossings(face), crossings(other)) else {
                continue;
            };
            // A carrier the ray definitely misses holds no point of the
            // edge within the band of the ray.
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
            // PROBE (M12): a crossing parameter that is unbounded.
            if geom_core::k_stats::probe_tally::m11() {
                let w = |x: &dyn core::fmt::Debug| {
                    geom_core::k_stats::probe_tally::strip_nodes(&format!("{x:?}"))
                };
                for (which, list) in [(face, &ca), (other, &cb)] {
                    for &(_, t) in list.iter() {
                        let text = w(&t);
                        if text.contains("inf") {
                            eprintln!(
                                "[m12-t] edge {e:?} crossing of face {which:?} kind={} t={text} n_crossings={}",
                                body.face_surface(which).map_or("?".to_owned(), |s| format!(
                                    "{s:?}"
                                )
                                .chars()
                                .take(12)
                                .collect()),
                                list.len(),
                            );
                        }
                    }
                }
            }
            for &(_, t) in ca.iter().chain(&cb) {
                match passes(&span, ray, q + d.get() * t, band) {
                    Passes::Inside(s, gap) => found.push((s, gap)),
                    Passes::End(s) => {
                        clear = false;
                        meets.marks.push(RayHit::marked(faces, s, Mark::Graze));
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
                Folded::Grazes(at) => {
                    for s in at {
                        meets.marks.push(RayHit::marked(faces, s, Mark::Graze));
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
                    meets.marks.push(RayHit::marked(
                        faces,
                        at,
                        Mark::SetAside(MarkKind::Order, gap),
                    ));
                    continue;
                }
                (Nearest::Graze, _) | (_, Nearest::Graze) => {
                    meets.marks.push(RayHit::marked(faces, at, Mark::Graze));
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
fn narrow<T: Decide>(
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
                if fe.across == face || meets.lines.contains(&e) || met.iter().any(|w| w.edge == e)
                {
                    continue;
                }
                let Some(span) = crate::census::edge_span(body, e, band) else {
                    continue;
                };
                let faces = [face, fe.across];
                if geom_core::k_stats::probe_tally::m11() {
                    let w = |x: &dyn core::fmt::Debug| {
                        geom_core::k_stats::probe_tally::strip_nodes(&format!("{x:?}"))
                    };
                    let text = format!("{} {}", w(&m.span.0), w(&m.span.1));
                    if text.contains("inf") || text.contains("Trv") {
                        eprintln!(
                            "[m12-span] met edge {:?} span=({text}) at={}",
                            m.edge,
                            w(&m.at)
                        );
                    }
                }
                for seed in [m.span.0, m.span.1] {
                    match passes(&span, ray, q + d.get() * seed, band) {
                        Passes::Inside(s, gap) => {
                            // A second edge by a gap nothing placed is no
                            // wedge shown: both are marked where no
                            // reading places the crossing.
                            let mark = gap.map_or(Mark::Graze, |gap| gap.mark(m.gap));
                            meets.marks.push(RayHit::marked(faces, s, mark));
                            meets.marks.push(RayHit::marked(m.faces, m.at, mark));
                        }
                        Passes::End(s) => {
                            meets.marks.push(RayHit::marked(faces, s, Mark::Graze));
                        }
                        Passes::Unwalked => {
                            meets.marks.push(RayHit::marked(m.faces, m.at, Mark::Graze));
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
fn passes<T: Decide>(
    span: &crate::census::EdgeSpan<T>,
    ray: &geom::Ray<T>,
    seed: Point3<T>,
    band: Band,
) -> Passes<T> {
    let carrier = span.carrier();
    let mut near = span.middle();
    // The carrier's closed-form lower bound on the point's distance from
    // it, as its on-carrier reading decides off (a spline's is that
    // reading's own walk): a point far off the carrier asks no foot.
    // PROBE (M12): the clearance's operands where it reads unbounded.
    if geom_core::k_stats::probe_tally::m11() {
        if let Some(lower) = carrier.clearance(seed) {
            let w = |x: &dyn core::fmt::Debug| {
                geom_core::k_stats::probe_tally::strip_nodes(&format!("{x:?}"))
            };
            let text = w(&lower);
            if text.contains("inf") || text.contains("Trv") {
                let l = ray.line();
                eprintln!(
                    "[m12-clear] lower={} seed={} ray_origin={} ray_dir={} carrier={}",
                    text,
                    w(&seed),
                    w(&l.origin),
                    w(&l.dir),
                    w(&carrier).chars().take(700).collect::<String>(),
                );
            }
        }
    }
    let clear = match carrier.clearance(seed) {
        Some(lower) => decide("curve_carrier_clear", Margin::of(lower), band) == Ok(Sign::Positive),
        None => matches!(
            carrier.foot(seed, near).on_carrier(band),
            Ok(geom::OnCarrier::Off)
        ),
    };
    if clear {
        return Passes::Clear;
    }
    let ray = ray.line();
    let mut r = seed;
    for _ in 0..FEET {
        near = span.span().foot(r, near).seed();
        r = ray.foot(carrier.eval(near));
    }
    let s = ray.param(r);
    use geom_brep::curve_pair::{Reading, SpanRefusal};
    let inside =
        |read| Reach::on_carrier(read).map_or(Passes::Unwalked, |gap| Passes::Inside(s, gap));
    match span.span().read(r, near, band) {
        Ok(Reading::On { margin, .. }) => inside(Ok(margin)),
        // Off the carrier, or past the span clear of both ends, whatever
        // the carrier read there: no reading of the carrier puts the point
        // on the edge.
        Ok(Reading::Off(_)) => Passes::Clear,
        // In band of an end, or undecided against one, whatever the
        // carrier read: the ray passes within reach of its vertex, a
        // graze, which refuses the ray rather than answering it.
        Ok(Reading::End(_)) | Err(SpanRefusal::Place(_) | SpanRefusal::Both(_)) => Passes::End(s),
        Err(SpanRefusal::Carrier(refused)) => inside(Err(refused)),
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
fn nearest<T: Decide>(cs: &[(Cross, T)], (lo, hi): (T, T), band: Band, rows: RayRows) -> Nearest {
    use geom_core::ladder::{FreeOf, Uncarried, Undecided, argmin_decided};
    let cmp = |&(_, t): &(Cross, T), &(_, u): &(Cross, T)| {
        let mut signs = [Sign::Zero; 2];
        for (k, at) in [lo, hi].into_iter().enumerate() {
            signs[k] = decide(
                rows.order(),
                Margin::of((t - at).abs() - (u - at).abs()),
                band,
            )
            .map_err(Undecided::of)?;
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
    /// reads as the edge met (`edge_gap::Reach::escalated` sorting every
    /// escalation within the band, or `passes` handing the door a forged
    /// `Ok` for a carrier that refused), or its `Past` is read anything
    /// but clear.
    #[test]
    fn a_straddle_inside_the_span_is_unplaced_and_past_the_span_is_clear() {
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            1.0,
            (ZERO / 100.0).sqrt(),
        ));
        let at = Point3::new(1.0 + 20.0 * ZERO, 0.0, 0.0);
        let (q, d) = (at - Vec3::unit_y(), Vec3::unit_y());
        let through = EdgeSpan::of(ellipse.clone(), (-0.5, 0.5));
        assert!(
            matches!(
                passes(&through, &geom::Ray::new(q, geom::stated_direction(d)), at, band),
                Passes::Inside(_, Err(diag)) if diag.predicate == Some("curve_carrier_straddle")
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
        use geom_core::k_stats::Magnitude;
        let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
        let rows = crate::rows::AIMED_RAY;
        let ray = geom::Ray::new(Point3::origin(), geom_core::UnitVec3::exact_x());
        let met = super::Reach::of(Ok(Magnitude::Zero)).met().unwrap();
        let unplaced = Err(geom_core::Indeterminate {
            margin: geom_core::MarginDiag::enclosure(0.0, 0.4),
            band,
            predicate: None,
            terminal_sliver: false,
        });
        let folded = |found: &[(f64, _)]| match fold(found, &ray, band, rows) {
            Folded::Nothing => "nothing",
            Folded::Grazes(_) => "grazes",
            Folded::SetAside(_) => "set aside",
            Folded::Meets { .. } => "meets",
        };
        assert_eq!(folded(&[(-1.0, unplaced), (1.0, met)]), "grazes");
        assert_eq!(folded(&[(1.0, met), (-1.0, unplaced)]), "grazes");
        assert_eq!(folded(&[(1.0, unplaced)]), "set aside");
        assert_eq!(folded(&[(-1.0, unplaced)]), "nothing");
        assert_eq!(folded(&[(1.0, met), (1.0 + ZERO, unplaced)]), "set aside");
        assert_eq!(folded(&[(1.0, met)]), "meets");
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
        let circle = geom::Curve3::circle(centre, Vec3::unit_z(), 2.0, Vec3::unit_x());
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
            // UNDECIDED-NAME: a fixture's label; the row reads the mark's kind and margin, not the name
            predicate: Some("ray_order"),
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
