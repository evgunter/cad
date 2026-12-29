//! The confirm lanes for records on **curved edges**: a `(vertex,
//! edge)` record whose edge is not a line, and an edge-edge record with
//! a curved side. The join writes both (`boolean::edge_join`): a
//! vertex a record named that the join took, or a conventional vertex,
//! reads as the joined edge's interior, whatever its carrier.
//!
//! One reading serves every carrier kind. A point is on a curved edge's
//! interior when [`geom_brep::curve_pair::Span::contact`], the one
//! point-on-span reading, places it `On` the edge's span at its foot
//! ([`geom::Curve3::foot`], the one foot reading): on the carrier and
//! clear of both ends, or anywhere on a closed edge whose vertex is
//! conventional, which reads as a span with no ends.
//!
//! Two edges' interiors meet when [`geom_brep::curve_pair::meet`], the
//! one reading of two carrier spans' meetings, places a meeting on both
//! interiors (C5, `crates/geom-brep/README.md`); the census reads it
//! through [`meet_unlogged`], its verdicts off the log and a refusal's
//! escalations on it (ledger row F54). A closed edge whose
//! vertex is conventional reads as a span with no ends. A meeting at an
//! end of either edge is not one, and a refusal past the band's own
//! escalation is pushed typed on both edges. Tier 3′'s pass 5′ sweeps
//! with the same reading ([`interiors_meeting`]), and pass 5 reads by it
//! the line pairs that [`super::lines_meeting`] gives it, each edge as the
//! segment between its vertices ([`segments_meeting`]). A meeting at an end
//! takes its whole stretch, so the in-band points about a vertex event
//! are no meeting of their own.

use crate::straight_edge::CarrierRead;
use geom::Curve3;
use geom_brep::curve_pair::{
    Hit, MeetFault, MeetKind, MeetRefusal, MeetUnread, Meeting, MeetingKind, Meetings, Span,
    SpanEnd,
};
use geom_core::k_stats::AttemptEnd;
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, Point3, Real, Sign};

use super::{CensusUnsupportedCause, PairFindings, TakesUndecided};
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, VertexKey};
use crate::geometry::PointKey;
use crate::validate::EdgeTangentUnread;

geom_core::decisions! {
    /// Whether a curved edge is long enough to be read along.
    pub enum CensusSpeedRead {
        /// The edge's greatest speed is positive.
        Highest,
        /// The edge's least speed is positive.
        Floor,
    }
}

/// An edge's certified curve as these lanes read it.
struct Read<T: Real> {
    edge: EdgeKey,
    curve: Curve3<T>,
    span: (T, T),
    /// Its two ends as the body stores them ([`stored_ends`]); `None`
    /// only for a span no body holds (`Read::unheld`, a test fixture).
    ends: Option<[StoredEnd<T>; 2]>,
}

impl<T: Real> Read<T> {
    /// **A fixture's span no body holds**: `curve` over `span`, with no
    /// stored ends, so it joins nothing ([`joined`]).
    #[cfg(test)]
    fn unheld(curve: Curve3<T>, span: (T, T)) -> Self {
        Self {
            edge: EdgeKey::default(),
            curve,
            span,
            ends: None,
        }
    }
}

/// **Why one edge was not read** ([`read`], and the readings of a point
/// against it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum EdgeUnread {
    /// A decision escalated.
    Undecided(Indeterminate),
    /// The reading refused this edge, for its typed reason.
    Refused(EdgeKey, EdgeTangentUnread),
}

impl EdgeUnread {
    /// Reports it as a finding of the pair of cells the edge was read for.
    pub(super) fn report(self, errors: &mut PairFindings) {
        match self {
            Self::Undecided(cause) => errors.undecided(cause),
            Self::Refused(edge, why) => errors.unread(
                EntityId::Edge(edge),
                CensusUnsupportedCause::CurvedEdge(why),
            ),
        }
    }

    /// It as a touch's refusal.
    pub(super) fn touch(self) -> crate::link::TouchUnread {
        use crate::link::TouchUnread;
        match self {
            Self::Undecided(_) => TouchUnread::InBand,
            Self::Refused(_, why) => TouchUnread::EdgeTangent(why),
        }
    }
}

/// Reports the meeting of two edges refused for `why` on `edge`, one of
/// them: its reading's typed reason, carried whole.
fn refuse_meeting(edge: EdgeKey, why: MeetUnread, errors: &mut PairFindings) {
    errors.unread(EntityId::Edge(edge), CensusUnsupportedCause::Meeting(why));
}

/// `margin`'s sign, or `None` with the escalation pushed.
pub(super) fn decided_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    margin: Margin<T>,
    band: Band,
    errors: &mut impl TakesUndecided,
) -> Option<Sign> {
    // reader_door: refusal — the escalation is pushed as the census's finding
    geom_core::k_stats::decide(name, margin, band)
        .map_err(|cause| errors.undecided(N::erase(cause)))
        .ok()
}

/// `e`'s certified curve and span, or the typed refusal of an edge with
/// none; whose speed bound meters no reach over its span (a span within
/// the band, or a bound that is poison — which certification refuses to
/// mint, so the refusal guards a door closed upstream today); or whose
/// least speed over its span meters no length there (a spline's
/// control-net floor can be zero: a single-span rational arc whose
/// derivative net turns past a right angle has none, so such an edge
/// refuses here whole).
fn read<T: Decide>(body: &Body<T>, edge: EdgeKey, band: Band) -> Result<Read<T>, EdgeUnread> {
    let Some(curve) = body
        .edges
        .get(edge)
        .and_then(|d| body.curves.get(d.curve))
        .and_then(crate::null::CurveGeom::certified)
    else {
        return Err(EdgeUnread::Refused(edge, EdgeTangentUnread::NoCurve));
    };
    let CarrierRead {
        curve: carrier,
        params: span,
    } = crate::straight_edge::carrier_read(body, edge, curve);
    let hi = geom::carrier_speed::speed_sup(&carrier);
    // The floor over the span itself: a conic's speed about the span,
    // never below its global floor, so a short arc on a steep ellipse's
    // flank meters at its own speed and not the minor semi-axis; a clamped
    // spline's over the knot spans it meets; every other kind's
    // whole-carrier floor, as `speed_range`'s.
    let lo = geom::carrier_speed::speed_inf_between(&carrier, span.0, span.1);
    let span_reach = Margin::metered_sup((span.1 - span.0).abs(), hi);
    let sign = |name: CensusSpeedRead, margin| {
        geom_core::k_stats::decide(name, margin, band)
            .map_err(|cause| EdgeUnread::Undecided(cause.erased()))
    };
    let refused = |why| Err(EdgeUnread::Refused(edge, why));
    if sign(CensusSpeedRead::Highest, span_reach)? != Sign::Positive {
        return refused(EdgeTangentUnread::NoReach);
    }
    let length = Margin::metered((span.1 - span.0).abs(), lo);
    if sign(CensusSpeedRead::Floor, length)? != Sign::Positive {
        return refused(EdgeTangentUnread::NoLength);
    }
    Ok(Read {
        edge,
        curve: carrier,
        span,
        ends: Some(stored_ends(body, edge)),
    })
}

/// **Whether `q` may rest on `e`'s span** — pass 2′'s skip, a consumer of
/// the point-on-span reading ([`Span::contact`] at `q`'s foot): `false`
/// only where it decides `q` off the span, so a vertex the sweep passes by
/// holds no touch the reading would have found; `true` where it places
/// `q` on the span or refuses, or for an edge with no certified curve,
/// leaving the question to the reading.
pub(super) fn may_rest_on<T: geom::StoresFoot>(
    body: &Body<T>,
    e: EdgeKey,
    q: Point3<T>,
    band: Band,
) -> bool {
    let Some(curve) = body.edge(e).and_then(crate::live::EdgeView::certified) else {
        return true;
    };
    let read = crate::straight_edge::carrier_read(body, e, curve);
    let (t0, t1) = read.params;
    !matches!(
        read.span().contact(q, geom::mid_param(t0, t1), band),
        Ok(None)
    )
}

/// Whether `q` lies on `e`'s interior (module docs).
///
/// # Errors
///
/// A decision that escalated, or an edge that is not read.
pub(super) fn on_curved_interior<T: geom::StoresFoot>(
    body: &Body<T>,
    e: EdgeKey,
    q: Point3<T>,
    band: Band,
) -> Result<bool, EdgeUnread> {
    on_curved_interior_reading(body, e, q, band).map(|on| on.is_some())
}

/// [`on_curved_interior`], keeping the reading: `Some(margin)` on the
/// interior, by the margin its gap decided Zero on; `None` not.
pub(super) fn on_curved_interior_reading<T: geom::StoresFoot>(
    body: &Body<T>,
    e: EdgeKey,
    q: Point3<T>,
    band: Band,
) -> Result<Option<MarginDiag>, EdgeUnread> {
    let r = read(body, e, band)?;
    on_interior_reading(body, &r, q, band)
}

/// [`on_curved_interior_reading`] on an edge already read: `q` read
/// against the edge's span ([`span`]) at its foot by
/// [`geom_brep::curve_pair::Span::contact`], the one point-on-span
/// reading. A refusal is typed: an escalation as itself, a spline's walk
/// past its budget or a spline with no speed bound as the edge's.
fn on_interior_reading<T: geom::StoresFoot>(
    body: &Body<T>,
    r: &Read<T>,
    q: Point3<T>,
    band: Band,
) -> Result<Option<MarginDiag>, EdgeUnread> {
    Ok(on_interior_at(body, r, q, band)?.map(|(_, margin)| margin))
}

/// **`e`'s tangent where `q` lies on its interior**, along its plus
/// half, with the edge's two halves from there ([`super::edge_halves`]):
/// each one's reach read from `q`'s foot on the edge, the point the
/// tangent leaves, and placed at `q` with the gap between the two carried
/// into every sign against it ([`geom_brep::EdgeReach::placed_at`]). The
/// corner they bound is read by the wedge, which acts on every sign, so
/// each half's lever is its own region's measure from where it is read,
/// and where that is known only from both sides (an ellipse, spiric or
/// spline edge, whose bound from above can pass it many times over) the
/// half carries both and the wedge acts only on a sign both read. The
/// direction is [`edge_tangent_at`]'s, and the foot's parameter comes first.
/// `None` where `q` is not on a curved edge's interior. Its caller reads a
/// straight edge's departure off the snapshot's direction first, so a straight
/// edge never reaches it.
///
/// # Errors
///
/// As [`edge_tangent_at`].
pub(super) fn tangent_on_interior<T: geom::StoresFoot>(
    body: &Body<T>,
    e: EdgeKey,
    q: Point3<T>,
    band: Band,
) -> Result<Option<(T, super::EdgeHalves<T>)>, EdgeUnread> {
    let Some(EdgeTangent::Curved { dir, t, .. }) = edge_tangent_at(body, e, q, band)? else {
        return Ok(None);
    };
    let halves = body
        .edge(e)
        .and_then(crate::live::EdgeView::certified)
        .and_then(|curve| {
            let CarrierRead {
                curve: carrier,
                params: span,
            } = crate::straight_edge::carrier_read(body, e, curve);
            super::edge_halves(body, e, (&carrier, span), t, q)
        });
    Ok(halves.map(|halves| (t, (geom_core::UnitVec3::squared(dir), halves))))
}

/// An edge's unit tangent at a point, along its plus half
/// ([`edge_tangent_at`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum EdgeTangent<T: Real> {
    /// A straight edge's direction: its course's
    /// ([`crate::straight_edge::course`]), the same at every point.
    Straight(geom_core::Vec3<T>),
    /// A curve's tangent and curvature vector at the parameter the edge's
    /// span certifies the point on ([`Hit::On`]).
    Curved {
        /// The unit tangent.
        dir: geom_core::Vec3<T>,
        /// The curvature vector ([`geom_brep::curvature_vector`]).
        bend: geom_core::Vec3<T>,
        /// That parameter: `q`'s foot on the edge, the point the tangent
        /// leaves.
        t: T,
    },
}

impl<T: Real> EdgeTangent<T> {
    /// The unit direction, either way.
    pub(super) fn dir(self) -> geom_core::Vec3<T> {
        match self {
            Self::Straight(dir) | Self::Curved { dir, .. } => dir,
        }
    }

    /// The curvature vector: zero on a straight edge.
    pub(super) fn bend(self) -> geom_core::Vec3<T> {
        match self {
            Self::Straight(_) => geom_core::Vec3::zero(),
            Self::Curved { bend, .. } => bend,
        }
    }
}

/// **`e`'s unit tangent at `q`, where `q` lies on its interior**, along
/// its plus half: the one reading of an edge's direction at a point.
/// A straight edge's is its course's direction
/// ([`crate::straight_edge::course`]), the same at every point, so it answers for any `q` and the caller
/// holds `q` on the edge. A curve's is its tangent, with its curvature
/// vector, at the parameter its span certifies `q` on ([`Hit::On`]).
/// That parameter is `q`'s own branch where the body's boundary is
/// embedded at the band, which the at-rest gate certifies
/// (`DESIGN.md` `[topology.tiers]`). `None` where `q` is not on a curve's
/// interior.
///
/// # Errors
///
/// A decision that escalated, or an edge that is not read.
pub(super) fn edge_tangent_at<T: geom::StoresFoot>(
    body: &Body<T>,
    e: EdgeKey,
    q: Point3<T>,
    band: Band,
) -> Result<Option<EdgeTangent<T>>, EdgeUnread> {
    if let Some(read) = crate::straight_edge::course(body, e) {
        return Ok(Some(EdgeTangent::Straight(read.line.dir.get().normalize())));
    }
    let r = read(body, e, band)?;
    Ok(on_interior_at(body, &r, q, band)?.map(|(t, _)| {
        let deriv = r.curve.deriv(t);
        EdgeTangent::Curved {
            dir: deriv.normalize(),
            bend: geom_brep::curvature_vector(deriv, r.curve.deriv2(t)),
            t,
        }
    }))
}

/// [`on_interior_reading`], keeping the parameter `q`'s foot is at.
fn on_interior_at<T: geom::StoresFoot>(
    body: &Body<T>,
    r: &Read<T>,
    q: Point3<T>,
    band: Band,
) -> Result<Option<(T, MarginDiag)>, EdgeUnread> {
    let span = span(body, r);
    match span.contact(q, geom::mid_param(r.span.0, r.span.1), band) {
        Ok(Some(Hit::On { t, margin })) => Ok(Some((t, margin))),
        Ok(Some(Hit::End(_)) | None) => Ok(None),
        Err(refusal) => Err(match refusal.escalation() {
            Ok(cause) => EdgeUnread::Undecided(cause),
            Err(why) => EdgeUnread::Refused(r.edge, EdgeTangentUnread::Unwalked(why)),
        }),
    }
}

/// **What a refused meeting of two edges says**: the reason of a
/// reading that did not run to an answer, or `Err` with the cause of one
/// in band. A kernel fault is the census's ([`super::meet_fault`],
/// reported `on` the pair).
pub(crate) fn meeting_unread(
    fault: MeetFault,
    on: core::fmt::Arguments<'_>,
) -> Result<MeetUnread, geom_core::Indeterminate> {
    match fault.kind() {
        MeetKind::Escalated(cause) | MeetKind::Touch(cause) => Err(cause),
        MeetKind::Unread(why) => Ok(why),
        MeetKind::Fault { .. } => super::meet_fault(on, fault),
    }
}

/// **An edge's span as these lanes read it**: its carrier over its span, as
/// [`crate::straight_edge::carrier_read`] hands the two, with no ends where
/// it is closed on a conventional vertex ([`span`]). A straight edge's
/// parameter runs from its first vertex, and is not one of its stored
/// curve's. The ray's edge read (`solid_contain`) reads a
/// point against an edge through it, so the census and the ray read one
/// span.
pub(crate) struct EdgeSpan<T: Real> {
    read: Read<T>,
    endless: bool,
}

impl<T: Decide> EdgeSpan<T> {
    /// The edge's carrier.
    pub(crate) fn carrier(&self) -> &Curve3<T> {
        &self.read.curve
    }

    /// Its span's middle parameter.
    pub(crate) fn middle(&self) -> T {
        geom::mid_param(self.read.span.0, self.read.span.1)
    }

    /// Its span, read as the census reads it.
    pub(crate) fn span(&self) -> Span<'_, T> {
        let span = Span::new(&self.read.curve, self.read.span);
        if self.endless { span.endless() } else { span }
    }

    /// Its span and `other`'s, joined where the two edges end on one
    /// stored point ([`joined`]): what a reading of the two spans'
    /// meetings takes.
    pub(crate) fn joined_with<'s>(
        &'s self,
        other: &'s Self,
        band: Band,
    ) -> (Span<'s, T>, Span<'s, T>) {
        joined(
            (self.span(), self.read.ends),
            (other.span(), other.read.ends),
            band,
        )
    }

    /// Its span, each end on the stored point `key` named that point
    /// ([`Span::joined`]): a stored vertex read against the edge reads
    /// as the edge's end where it is one, with no band between them.
    pub(crate) fn span_on(&self, key: Option<PointKey>, band: Band) -> Span<'_, T> {
        let mut span = self.span();
        for (which, (k, p)) in [SpanEnd::Start, SpanEnd::Stop]
            .into_iter()
            .zip(self.read.ends.into_iter().flatten())
        {
            if super::on_one_point_key(Some(k), key) {
                span = span.joined(which, p, band);
            }
        }
        span
    }

    /// [`Self::of`], closed on no vertex.
    #[cfg(test)]
    pub(crate) fn of_endless(curve: Curve3<T>, span: (T, T)) -> Self {
        Self {
            read: Read::unheld(curve, span),
            endless: true,
        }
    }

    /// A span of `curve` with its ends, owned by no edge
    /// ([`Read::unheld`]).
    #[cfg(test)]
    pub(crate) fn of(curve: Curve3<T>, span: (T, T)) -> Self {
        Self {
            read: Read::unheld(curve, span),
            endless: false,
        }
    }
}

/// `edge`'s [`EdgeSpan`], `None` where the census's read of it refuses
/// (no certified curve, or a speed bound that meters no length).
pub(crate) fn edge_span<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Option<EdgeSpan<T>> {
    span_of(body, edge, band).ok()
}

/// [`edge_span`], with why the census's read of it refuses.
pub(super) fn span_of<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Result<EdgeSpan<T>, EdgeUnread> {
    let read = read(body, edge, band)?;
    let endless = on_conventional_vertex(body, &read);
    Ok(EdgeSpan { read, endless })
}

/// `r`'s span, with no ends where its edge is closed on a conventional
/// vertex: that vertex has no identity of its own, so its point is the
/// edge's interior too.
fn span<'r, T: Decide>(body: &Body<T>, r: &'r Read<T>) -> Span<'r, T> {
    let span = Span::new(&r.curve, r.span);
    if on_conventional_vertex(body, r) {
        span.endless()
    } else {
        span
    }
}

/// One end of a span as the body stores it: the point key its vertex
/// sits on, and that point.
pub(super) type StoredEnd<T> = (PointKey, Point3<T>);

/// **`edge`'s two ends as the body stores them**, start then stop, in
/// `he_plus`-forward order: the order of its curve's parameters, which
/// tier 3's carrier re-certification holds each carrier to
/// (`validate.rs`, check 2, its `edge_endpoints`: the `he_plus` start
/// at the first parameter). `edge` is a live edge the census reached; a
/// miss is a kernel bug and panics ([`crate::query::edge_ends`]).
pub(super) fn stored_ends<T: Real>(body: &Body<T>, edge: EdgeKey) -> [StoredEnd<T>; 2] {
    let (start, stop) = crate::query::edge_ends(body, edge);
    [start, stop].map(|v| {
        let vertex = crate::live::proven(&body.vertices, v, EntityId::Vertex);
        (vertex.point, body.point_of(v, vertex))
    })
}

/// **Two spans joined where their edges are**: each end of `a` and each
/// of `b` on one stored point ([`super::on_one_point_key`]) is that
/// point on both spans ([`Span::joined`]). The two ends are one point by
/// topology (`[verdicts.closeness]`), so their meeting there is not read
/// again from the carriers' own ends: each edge certifies its vertex
/// within the band's zero of its carrier's end, so two carriers' ends at
/// one vertex can lie up to twice that apart, in the band of each other.
/// A span with no stored ends (`None`, a fixture's) joins nothing.
pub(super) fn joined<'s, T: Decide>(
    (mut a, a_ends): (Span<'s, T>, Option<[StoredEnd<T>; 2]>),
    (mut b, b_ends): (Span<'s, T>, Option<[StoredEnd<T>; 2]>),
    band: Band,
) -> (Span<'s, T>, Span<'s, T>) {
    const WHICH: [SpanEnd; 2] = [SpanEnd::Start, SpanEnd::Stop];
    let (Some(a_ends), Some(b_ends)) = (a_ends, b_ends) else {
        return (a, b);
    };
    for (wa, (ka, p)) in WHICH.into_iter().zip(a_ends) {
        for (wb, (kb, _)) in WHICH.into_iter().zip(b_ends) {
            if super::on_one_point_key(Some(ka), Some(kb)) {
                a = a.joined(wa, p, band);
                b = b.joined(wb, p, band);
            }
        }
    }
    (a, b)
}

/// Whether `r`'s edge starts at a conventional vertex: a closed edge's
/// vertex with no identity of its own, so its point is the edge's
/// interior too.
fn on_conventional_vertex<T: Decide>(body: &Body<T>, r: &Read<T>) -> bool {
    body.edges
        .get(r.edge)
        .and_then(|d| body.half_edges.get(d.he_plus))
        .is_some_and(|h| crate::boolean::is_conventional_vertex(body, h.start))
}

/// A meeting on two edges' interiors, as pass 5′ reports it.
pub(crate) struct Interior<T: Real> {
    /// The meeting's point.
    pub(crate) point: Point3<T>,
    /// The margin the first edge's reading put it on that edge by.
    pub(super) margin: MarginDiag,
    /// Its parameter on each edge's carrier, the first edge's first.
    pub(super) params: (T, T),
    /// Whether the carriers are one curve: the edges then overlap
    /// along a run of it, rather than crossing or touching at a point.
    pub(super) overlap: bool,
    /// Whether the two edges cross there or touch, as the meeting says.
    pub(super) kind: MeetingKind<T>,
}

/// **The ends of two edges' run along one curve**, each with its
/// parameter on both carriers: every end of either span, joined where
/// their edges are ([`joined`]), that the other span reads as on it
/// ([`Span::contact`]), its interior or its own end. An edge that does not
/// read, or a contact the band leaves undecided, is a side not read there
/// (`Err`), for the caller's ladder to rank.
pub(super) fn run_ends<T: geom::StoresFoot>(
    body: &Body<T>,
    a: EdgeKey,
    b: EdgeKey,
    band: Band,
) -> Vec<super::RunPoint<T>> {
    let unread = |e: EdgeKey| {
        super::WedgeRefusal::Unread(
            e,
            crate::link::TouchUnread::Curved(crate::CurvedUnread::Unreadable),
        )
    };
    let (ra, rb) = match (read(body, a, band), read(body, b, band)) {
        (Ok(ra), Ok(rb)) => (ra, rb),
        (Err(_), _) => return vec![Err(unread(a))],
        (_, Err(_)) => return vec![Err(unread(b))],
    };
    let (sa, sb) = joined((span(body, &ra), ra.ends), (span(body, &rb), rb.ends), band);
    let on = |span: &Span<'_, T>, r: &Read<T>, p: Point3<T>| match span.contact(
        p,
        geom::mid_param(r.span.0, r.span.1),
        band,
    ) {
        Ok(Some(Hit::On { t, .. })) => Some(Ok(t)),
        Ok(Some(Hit::End(SpanEnd::Start))) => Some(Ok(r.span.0)),
        Ok(Some(Hit::End(SpanEnd::Stop))) => Some(Ok(r.span.1)),
        Ok(None) => None,
        Err(refusal) => Some(Err(super::WedgeMargin::of_contact(&refusal)
            .map_or_else(|| unread(r.edge), super::WedgeRefusal::Undecided))),
    };
    let mut ends = Vec::new();
    for (ta, p) in sa.ends() {
        ends.extend(on(&sb, &rb, p).map(|tb| tb.map(|tb| (p, (ta, tb)))));
    }
    for (tb, p) in sb.ends() {
        ends.extend(on(&sa, &ra, p).map(|ta| ta.map(|ta| (p, (ta, tb)))));
    }
    ends
}

/// A span as a body holds it: its two ends as stored ([`joined`]).
type HeldSpan<'r, T> = (Span<'r, T>, Option<[StoredEnd<T>; 2]>);

/// **Whether the whole of `edge` runs along the edges `others`**
/// ([`runs_cover`]), each of which overlaps it. An edge that does not read
/// is covered by nothing, and covers nothing.
pub(crate) fn runs_along_whole<T: geom::StoresFoot>(
    body: &Body<T>,
    edge: EdgeKey,
    others: &[EdgeKey],
    band: Band,
) -> bool {
    let read = |e| read(body, e, band).ok();
    let runs: Option<Vec<Read<T>>> = others.iter().map(|&o| read(o)).collect();
    let (Some(own), Some(runs)) = (read(edge), runs) else {
        return false;
    };
    let runs: Vec<_> = runs.iter().map(|r| (span(body, r), r.ends)).collect();
    // One left undecided is not known to be covered.
    runs_cover((span(body, &own), own.ends), &runs, band).unwrap_or(false)
}

/// **Whether no stretch of `own` stands off all of `runs`**, each a span of
/// the one curve that `own` is on, within a movement.
///
/// A run covers a stretch of `own` from one place to another, each an end
/// of either that is read on the other, so what it covers ends where
/// something was read. One with a single such place meets `own` there and
/// leaves it sideways, however little: it covers nothing.
///
/// A place on `own` is *carried* where some run goes on from it, along
/// `own`: it lies inside that run, or at the end that the run leaves from.
/// `own` is covered where its start is carried, and every place inside it
/// where a run stops is carried by another run. For then the stretch that
/// is covered from the start ends nowhere short of `own`'s stop: it would
/// end where a run stops, and another goes on from there. Going on is past
/// the band, since a run that stops within the band of a place has its own
/// stop there: two runs that stop at one place do not carry each other. A
/// run no longer than the band would read its stop as the end it
/// leaves from, so it is left out: it covers nothing. Each going on is then
/// longer than the band's zero, and no two runs carry each other round one
/// place.
///
/// **No order is read.** Each run is asked against each other, so a box over
/// places that stand in one order at one member and in another at the next
/// says what holds at both.
///
/// Which run carries a place is one question of the reader door
/// ([`geom_core::k_stats::read_in_turn`]): one that leaves it undecided says
/// nothing where another carries it.
///
/// A whole turn that starts elsewhere than a whole-turn `own`, or runs the
/// other way, stops where it starts and does not carry itself: it is not
/// read as covering `own`, though it does.
///
/// # Errors
///
/// A run's length, an end of either on the other or the way a run goes, not
/// decided. It is on the record: a caller that is told "not covered"
/// refuses, and a split of the box may answer.
fn runs_cover<T: geom::StoresFoot>(
    own: HeldSpan<'_, T>,
    runs: &[HeldSpan<'_, T>],
    band: Band,
) -> Result<bool, AttemptEnd> {
    use crate::LoopTurnRead;
    use geom_core::k_stats::{Ended, decide, prove, read_in_turn};
    let contact = |s: &Span<'_, T>, p: Point3<T>| {
        let (t0, t1) = s.params();
        s.contact(p, geom::mid_param(t0, t1), band).map_err(|why| {
            why.escalation()
                .map_or(AttemptEnd::Unsettled, AttemptEnd::Undecided)
        })
    };
    // Whether `run` leaves its end `end` along `own`, whose parameter there
    // is `t`; else it stops there.
    let leaves = |run: &Span<'_, T>, end: SpanEnd, t: T| -> Result<bool, AttemptEnd> {
        let fitted = |s: &Span<'_, T>| {
            matches!(
                s.carrier().kind(),
                geom::CurveKind::Nurbs | geom::CurveKind::Periodic
            )
        };
        if !PROBE_BASE.load(core::sync::atomic::Ordering::Relaxed)
            && (fitted(&own.0) || fitted(run))
        {
            let has = |p| Ok(contact(&own.0, p)?.map(|hit| own.0.at(hit)));
            return runs_ahead((has, t), (run, end), band);
        }
        let at = run.at(Hit::End(end));
        let along = own.0.carrier().deriv(t).dot(run.carrier().deriv(at));
        let forward = match prove(LoopTurnRead::Along, Margin::sign_of(along))? {
            Sign::Positive => true,
            Sign::Negative => false,
            Sign::Zero => return Err(AttemptEnd::Unread),
        };
        Ok(forward == (end == SpanEnd::Start))
    };
    let carries = |run: &Span<'_, T>, hit: Hit<T>, t: T| match hit {
        Hit::On { .. } => Ok(true),
        Hit::End(end) => leaves(run, end, t),
    };
    let mut long: Vec<HeldSpan<'_, T>> = Vec::with_capacity(runs.len());
    for &(run, ends) in runs {
        let (t0, t1) = run.params();
        let slowest = geom::carrier_speed::speed_inf_between(run.carrier(), t0, t1);
        let length = Margin::metered(t1 - t0, slowest);
        // question-mark: not-a-search — every run is asked, and none answers for another: which
        // runs there are is owed before any carries a place.
        if decide(LoopTurnRead::RunLength, length, band)? == Sign::Positive {
            long.push((run, ends));
        }
    }
    // Where a run stops inside `own`: the run, the end it stops at, and
    // `own`'s parameter there.
    let mut stops: Vec<(usize, SpanEnd, T)> = Vec::new();
    let mut started = false;
    // The runs that cover a stretch of `own`.
    let mut along: Vec<usize> = Vec::new();
    for (k, &run) in long.iter().enumerate() {
        let (own, run) = joined(own, run, band);
        // Of a place that is an end of both, the run's end is counted.
        let mut places = 0;
        let mut start = None;
        let mut inside = Vec::new();
        // An endless span has no ends: any place on it is a start.
        let (t0, _) = own.params();
        let whole = (own.ends().next().is_none()).then(|| (t0, own.carrier().eval(t0)));
        for (nth, (t, p)) in own.ends().chain(whole).enumerate() {
            let hit = contact(&run, p)?;
            places += usize::from(matches!(hit, Some(Hit::On { .. })));
            if nth == 0 {
                start = hit.map(|hit| (hit, t));
            }
        }
        for (end, (_, p)) in [SpanEnd::Start, SpanEnd::Stop].into_iter().zip(run.ends()) {
            let hit = contact(&own, p)?;
            places += usize::from(hit.is_some());
            if let Some(Hit::On { t, .. }) = hit {
                inside.push((end, t));
            }
        }
        // Two spans with no ends are one whole curve.
        let endless = whole.is_some() && run.ends().next().is_none();
        if places >= 2 || endless {
            if let Some((hit, t)) = start {
                started |= carries(&run, hit, t)?;
            }
            for (end, t) in inside {
                if !leaves(&run, end, t)? {
                    stops.push((k, end, t));
                }
            }
            along.push(k);
        }
    }
    let carried = |&(k, end, t): &(usize, SpanEnd, T)| {
        let others = along.iter().copied().filter(|&o| o != k);
        let read = read_in_turn(LoopTurnRead::Carried, others, |o| {
            let (run, other) = joined(long[k], long[o], band);
            let stop = run.ends().nth(usize::from(end == SpanEnd::Stop));
            let on = stop.map_or(Ok(None), |(_, p)| contact(&other, p));
            let goes_on = on.and_then(|hit| hit.map_or(Ok(false), |hit| carries(&other, hit, t)));
            Ok::<_, core::convert::Infallible>(match goes_on {
                Ok(true) => Ok(Sign::Positive),
                Ok(false) => Err(Ended {
                    ending: AttemptEnd::Unread,
                    report: (),
                }),
                Err(ending) => Err(Ended { ending, report: () }),
            })
        });
        matches!(read, Ok(Ok(Sign::Positive)))
    };
    Ok(started && stops.iter().all(carried))
}

pub(crate) static PROBE_BASE: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);
pub(crate) static MUT: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);
fn mu(k: i32) -> bool {
    MUT.load(core::sync::atomic::Ordering::Relaxed) == k
}

/// How many stretches of a run [`runs_ahead`] tries, each three quarters of
/// the last.
// work-bound: cap — a run whose way no stretch of it tells is left undecided, and covers nothing
const STRETCHES: i32 = 128;

/// **Whether `run` goes on from its end `end` the way an edge runs from its
/// parameter `t`**, which is at that end, read off places and not off a slope:
/// a spline is certified to lie within the band's zero `z` of its curve, and
/// nothing is certified of its slope. `has` is the edge's parameter at a place,
/// where the edge has it.
///
/// The two are one curve, as [`runs_cover`]'s are, and one that nowhere comes
/// back beside itself. `q` is a stretch on from the end `p`, and `m` between
/// them on the run, each of the three more than `2z` from the others, so that
/// the edge has them in the order they stand in. With `m` inside, the edge's
/// part from `p` to `q` is the run's, and the way is the order in which it has
/// the two. On a closed curve it may be the other way round, and tells nothing.
///
/// # Errors
///
/// No stretch tells: the edge has no such `q`, or no such `m` inside.
fn runs_ahead<T: geom::StoresFoot>(
    (has, t): (impl Fn(Point3<T>) -> Result<Option<T>, AttemptEnd>, T),
    (run, end): (&Span<'_, T>, SpanEnd),
    band: Band,
) -> Result<bool, AttemptEnd> {
    use crate::LoopTurnRead;
    use geom_core::k_stats::{Ended, Unanswered, param_order, read_in_turn};
    let (from, far) = match (run.params(), end) {
        ((t0, t1), SpanEnd::Start) => (t0, t1),
        ((t0, t1), SpanEnd::Stop) => (t1, t0),
    };
    let apart = |a: Point3<T>, b: Point3<T>| {
        geom_core::structure_ascends(band.zero_width().at::<T>() * T::integer(2), (a - b).norm())
    };
    let order = |s, t| param_order(LoopTurnRead::Along, s, t);
    let tells = |k: i32| -> Result<Sign, AttemptEnd> {
        let to = from + (far - from) * T::lit(geom_core::lit!(0.75)).powi(k);
        let [p, m, q] = [from, geom::mid_param(from, to), to].map(|at| run.carrier().eval(at));
        if !((mu(1) || apart(p, m)) && (mu(2) || apart(m, q)) && (mu(3) || apart(p, q))) && !mu(4) {
            return Err(AttemptEnd::Unsettled);
        }
        let there = has(q)?.ok_or(AttemptEnd::Unread)?;
        let way = order(there, t)?;
        if mu(5) {
            return Ok(way);
        }
        let between = has(m)?.ok_or(AttemptEnd::Unread)?;
        let inside = order(between, t)? == way && order(there, between)? == way;
        inside.then_some(way).ok_or(AttemptEnd::Unread)
    };
    let Ok(read) = read_in_turn(
        LoopTurnRead::Along,
        0..if mu(7) { 1 } else { STRETCHES },
        |k| {
            let read = tells(k).map_err(|ending| Ended { ending, report: () });
            Ok::<_, core::convert::Infallible>(read)
        },
    );
    match read {
        Ok(way) => Ok(way == Sign::Positive),
        Err(Unanswered::Escalated { escalation, .. }) => Err(AttemptEnd::Undecided(escalation)),
        Err(Unanswered::Unrecorded { .. }) => Err(AttemptEnd::Unsettled),
    }
}

/// **Whether a meeting [`interiors_meeting`] read is an overlap along one
/// curve**: a meeting on both interiors of two spans read as one curve,
/// over both or over the run they share
/// ([`geom_brep::curve_pair::Meetings::shared`]). A meeting on both interiors of two curves that are not one is a
/// crossing or a touch, even where the two leave a vertex alike to second
/// order: an ellipse and its osculating circle at a point off the
/// ellipse's vertices meet there three times over and cross once more
/// (`an_ellipse_and_its_osculating_circle_cross_again_and_are_no_overlap`).
pub(super) fn one_curve_overlap<T: Real>(met: Option<&Option<Interior<T>>>) -> bool {
    matches!(met, Some(Some(Interior { overlap: true, .. })))
}

/// **Two spans' meetings as the census, check 9 and the offset door read
/// them**, topo's one
/// door to [`geom_brep::curve_pair::meet`]: its verdicts held off the
/// node's verdict log and its escalations forwarded to it (ledger row
/// F54 in `docs/predicate-dimension-audit.md`). The meeting's walk and
/// pose take another route at a scalar whose sums are enclosures than at
/// the `f64` witness, so its route's verdicts logged would part the two
/// lanes' vectors. Where the meeting refuses, its escalations are the
/// node's undecided reading, which the subdivision driver refines; where
/// it decides, they were superseded by its decision. A run beside an end
/// left undecided decides `asked`'s [`MeetingAsked::Whether`] and not its
/// [`MeetingAsked::Whole`].
pub(crate) fn meet_unlogged<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    asked: MeetingAsked,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    meet_unlogged_past(a, b, None, asked, band).0
}

/// The ends two spans in one plane share, each on the one and on the
/// other, and the plane's normal.
type SharedEnds<'a, T> = (&'a [(SpanEnd, SpanEnd)], geom_core::Vec3<T>);

/// [`meet_unlogged`], with the fault that leaves the question `asked` open,
/// where one does: the meeting refuses it, or leaves it open beside a run,
/// and the two spans, in the plane of the normal beside `ends`, are not
/// shown to stand apart past the ends `ends` they share, everywhere where
/// they share none ([`geom_brep::curve_pair::apart_past_ends`], not asked
/// where `ends` is `None`). Standing apart answers a question of the pose's:
/// a fault of the kernel's own ([`MeetKind::Fault`]) stands open whatever
/// the spans do.
///
/// A pair whose method is a walk is asked that first, and where it stands
/// apart has no meeting: the walk spends its budget on two edges close
/// beside each other, and names points beside a shared end that are the
/// corner's.
///
/// Two that share no end need lie in no one plane: the normal is then a
/// direction to measure across alone. The escalations are on the log only
/// where a fault stands open: a reader whose corner arm reads a shared end
/// (tier 3's loop arm, `crate::loop_crossing`) rests no answer on a refusal
/// about that end alone, so it is no cue to refine.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F54): the meeting's route parts the lanes' vectors, so its verdicts stay off; where it leaves the question asked open its escalations are the node's cue, where it decides they were superseded by the decision"
)]
pub(crate) fn meet_unlogged_past<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    ends: Option<SharedEnds<'_, T>>,
    asked: MeetingAsked,
    band: Band,
) -> (Result<Meetings<T>, MeetRefusal<T>>, Option<MeetFault>) {
    use geom_brep::curve_pair::{apart_past_ends, walked};
    geom_core::k_stats::unlogged_but_escalations(
        "F54",
        || {
            let apart =
                || ends.is_some_and(|(ends, normal)| apart_past_ends(a, b, ends, normal, band));
            let walked = walked(a, b);
            if walked && apart() {
                let none = Meetings {
                    shared: None,
                    points: Vec::new(),
                    beside: Box::default(),
                    undecided: None,
                };
                return (Ok(none), None);
            }
            let met = geom_brep::curve_pair::meet(a, b, band);
            let fault = match (&met, asked) {
                (Err(refusal), _) => Some(refusal.fault),
                (Ok(met), MeetingAsked::Whole) => met.undecided,
                (Ok(_), MeetingAsked::Whether) => None,
            };
            let open = fault.filter(|&fault| stands_open(fault, || !walked && apart()));
            (met, open)
        },
        |(_, open)| open.is_some(),
    )
}

/// How two edges stand to each other off the points they share
/// ([`meet_off_joints`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum OffJoints {
    /// They meet at no point but a stored one both end on.
    OnlyJoined,
    /// They meet at another point, or run together.
    Meet,
    /// A decision of the reading fell in the band.
    Undecided(geom_core::Indeterminate),
    /// The reading did not run to an answer.
    Unread(MeetUnread),
}

/// **Whether edges `a` and `b` meet anywhere but where they are joined**:
/// [`meet_unlogged`] of their two spans, each end on one stored point
/// joined ([`joined`]), any other meeting of either one's interior or end
/// with the other's a crossing, a touch or a shared run. A meeting placed
/// before a refusal stands. An edge with no certified curve or no length
/// has nothing to cross, and is the validator's to refuse.
pub(crate) fn meet_off_joints<T: geom::StoresFoot>(
    body: &Body<T>,
    a: EdgeKey,
    b: EdgeKey,
    band: Band,
) -> OffJoints {
    let [ra, rb] = [a, b].map(|e| read(body, e, band));
    let (ra, rb) = match (ra, rb) {
        (Ok(ra), Ok(rb)) => (ra, rb),
        (Err(EdgeUnread::Undecided(cause)), _) | (_, Err(EdgeUnread::Undecided(cause))) => {
            return OffJoints::Undecided(cause);
        }
        (Err(EdgeUnread::Refused(..)), _) | (_, Err(EdgeUnread::Refused(..))) => {
            return OffJoints::OnlyJoined;
        }
    };
    let end = |r: &Read<T>, which: SpanEnd| {
        r.ends.map(|[start, stop]| match which {
            SpanEnd::Start => start.0,
            SpanEnd::Stop => stop.0,
        })
    };
    let joint = |m: &Meeting<T>| match (m.on_a, m.on_b) {
        (Hit::End(x), Hit::End(y)) => super::on_one_point_key(end(&ra, x), end(&rb, y)),
        _ => false,
    };
    let (sa, sb) = joined((span(body, &ra), ra.ends), (span(body, &rb), rb.ends), band);
    let off = |points: &[Meeting<T>], beside: &[Meeting<T>]| {
        points.iter().chain(beside).any(|m| !joint(m))
    };
    match meet_unlogged(&sa, &sb, MeetingAsked::Whether, band) {
        Ok(met) if off(&met.points, &met.beside) => OffJoints::Meet,
        Ok(_) => OffJoints::OnlyJoined,
        Err(refusal) if off(&refusal.found, &refusal.beside) => OffJoints::Meet,
        Err(refusal) => {
            match meeting_unread(refusal.fault, format_args!("edges {a:?} and {b:?}")) {
                Ok(why) => OffJoints::Unread(why),
                Err(cause) => OffJoints::Undecided(cause),
            }
        }
    }
}

/// Whether a meeting's `fault` leaves the question open though its spans may
/// be shown `apart`, which is asked only where it can settle one.
fn stands_open(fault: MeetFault, apart: impl FnOnce() -> bool) -> bool {
    matches!(fault.kind(), MeetKind::Fault { .. }) || !apart()
}

/// What a reader of two spans' meeting asks of it ([`meet_unlogged`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MeetingAsked {
    /// Whether, and where, they meet: a shared run answers it, whatever is
    /// beside it.
    Whether,
    /// All of their meeting: a run does not answer it where an end beside
    /// it is left undecided
    /// ([`geom_brep::curve_pair::Meetings::undecided`]).
    Whole,
}

/// **The first meeting [`meet_unlogged`] places on both of `a`'s and
/// `b`'s interiors**: pass 5′'s reading (`census::sweep_curved_edge_edge`),
/// a curved edge–edge record's confirm, and [`super::curved_overlap`]. `Some(None)` where none is placed;
/// `None` where a decision escalated or an edge is not read (pushed).
pub(super) fn interiors_meeting<T: geom::StoresFoot>(
    body: &Body<T>,
    a: EdgeKey,
    b: EdgeKey,
    band: Band,
    errors: &mut PairFindings,
) -> Option<Option<Interior<T>>> {
    let mut read = |e| read(body, e, band).map_err(|why| why.report(errors)).ok();
    let (ra, rb) = (read(a)?, read(b)?);
    interior_meeting(body, &ra, &rb, band, errors)
}

/// **[`interiors_meeting`] of two line edges**, each read as the segment
/// between its vertices ([`super::EdgeGeo`]), as pass 5 reads a line edge
/// wherever it reads one, and never over its carrier's own parameters.
pub(super) fn segments_meeting<T: geom::StoresFoot>(
    body: &Body<T>,
    ea: &super::EdgeGeo<T>,
    eb: &super::EdgeGeo<T>,
    band: Band,
    errors: &mut PairFindings,
) -> Option<Option<Interior<T>>> {
    let [ra, rb] = [ea, eb].map(segment_read);
    interior_meeting(body, &ra, &rb, band, errors)
}

/// A line edge read as the segment between its vertices
/// ([`segments_meeting`]).
fn segment_read<T: Real>(e: &super::EdgeGeo<T>) -> Read<T> {
    Read {
        edge: e.key,
        curve: e.carrier(),
        span: (T::zero(), e.len),
        ends: e.stored_ends(),
    }
}

/// **The end of each of `a` and `b` that their one meeting is at**, `None`
/// for one that it is inside: the owner of their touch by C5's end rule.
/// `None` for the pair where they meet inside both, along a run, nowhere, or
/// more than once, and where the reading refuses. `lines` are the two as the
/// census reads line edges, where both are.
pub(super) fn meeting_at_an_end<T: geom::StoresFoot>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
    lines: Option<(&super::EdgeGeo<T>, &super::EdgeGeo<T>)>,
    band: Band,
) -> Option<[Option<VertexKey>; 2]> {
    let (ra, rb) = match lines {
        Some((ea, eb)) => (segment_read(ea), segment_read(eb)),
        None => (read(body, a, band).ok()?, read(body, b, band).ok()?),
    };
    let (sa, sb) = joined((span(body, &ra), ra.ends), (span(body, &rb), rb.ends), band);
    let met = meet_unlogged(&sa, &sb, MeetingAsked::Whether, band).ok()?;
    let ([one], None) = (met.points.as_slice(), met.shared) else {
        return None;
    };
    let end = |edge, hit| {
        let (start, stop) = crate::query::edge_ends(body, edge);
        match hit {
            Hit::On { .. } => None,
            Hit::End(SpanEnd::Start) => Some(start),
            Hit::End(SpanEnd::Stop) => Some(stop),
        }
    };
    let at = [end(a, one.on_a), end(b, one.on_b)];
    (at != [None, None]).then_some(at)
}

/// **Whether two line edges share a run of positive length**, by the reading
/// [`segments_meeting`] makes of the pair, with nothing asked about where
/// else they meet. The pose of the two lines answers
/// ([`geom_brep::curve_pair::pose()`]), and it reads no span's end against the
/// other edge, so an end in the band's gap refuses a meeting and nothing
/// here. Only of two edges on one line that overlap by no definite length do
/// the ends say whether there is a run, and there the whole meeting is read.
///
/// "No run" over a box is every member's
/// ([`geom_brep::curve_pair::pose::run_left_open`]): the pose alone can be a
/// crossing where a member of the box runs.
///
/// # Errors
///
/// Why the pose, or that meeting, is undecided, or what leaves a run open to
/// some member.
pub(super) fn segments_share_a_run<T: geom::StoresFoot>(
    ea: &super::EdgeGeo<T>,
    eb: &super::EdgeGeo<T>,
    band: Band,
) -> Result<bool, MeetFault> {
    use geom_brep::curve_pair::pose::{Pose, PoseRefusal, pose, run_left_open};
    let [ca, cb] = [ea, eb].map(super::EdgeGeo::carrier);
    let (a, b) = joined(
        (Span::new(&ca, (T::zero(), ea.len)), ea.stored_ends()),
        (Span::new(&cb, (T::zero(), eb.len)), eb.stored_ends()),
        band,
    );
    let run = match pose(&a, &b, band) {
        Ok(Pose::Run { .. }) => true,
        Ok(Pose::Coincident { .. }) => meet_unlogged(&a, &b, MeetingAsked::Whether, band)
            .map_err(|refusal| refusal.fault)?
            .shares_a_run(),
        Ok(Pose::Tangent(_) | Pose::Generic(_) | Pose::Apart) => false,
        Err(PoseRefusal::Closed(fault)) => return Err(fault),
        Err(PoseRefusal::Walked { .. }) => unreachable!("two lines have a closed-form pose"),
    };
    match run_left_open(&a, &b, band) {
        Some(open) if !run => Err(MeetFault::Escalated(open)),
        _ => Ok(run),
    }
}

/// The first meeting [`meet_unlogged`] places on both
/// interiors, a decided one standing whatever refusal followed it; a
/// refusal with none such pushed typed on both edges.
fn interior_meeting<T: geom::StoresFoot>(
    body: &Body<T>,
    ra: &Read<T>,
    rb: &Read<T>,
    band: Band,
    errors: &mut PairFindings,
) -> Option<Option<Interior<T>>> {
    meetings_of(body, ra, rb, MeetingAsked::Whether, band, errors)
        .map(|(all, _)| all.into_iter().next())
}

/// **Every meeting [`meet_unlogged`] places on both of `a`'s and `b`'s
/// interiors**, read as [`interiors_meeting`] reads the first, and
/// whether the reading settled ([`meetings_of`]). `None` where a
/// decision escalated or an edge is not read (pushed).
pub(super) fn interior_meetings<T: geom::StoresFoot>(
    body: &Body<T>,
    (a, b): (EdgeKey, EdgeKey),
    asked: MeetingAsked,
    band: Band,
    errors: &mut PairFindings,
) -> Option<(Vec<Interior<T>>, bool)> {
    let mut read = |e| read(body, e, band).map_err(|why| why.report(errors)).ok();
    let (ra, rb) = (read(a)?, read(b)?);
    meetings_of(body, &ra, &rb, asked, band, errors)
}

/// The meetings on two read edges' interiors, in the order the meeting
/// lists them, and whether it settled: `false` where it refused after
/// placing some, or left an end undecided beside a run, so the list need
/// not be all of them. A refusal that placed none is pushed, and reads
/// `None`, though it may know that the two meet ([`MeetRefusal::unplaced`]):
/// what reads a meeting here reads where it is.
fn meetings_of<T: geom::StoresFoot>(
    body: &Body<T>,
    ra: &Read<T>,
    rb: &Read<T>,
    asked: MeetingAsked,
    band: Band,
    errors: &mut PairFindings,
) -> Option<(Vec<Interior<T>>, bool)> {
    // A shared run's points first, then the meetings beside it, which
    // are points and no overlap.
    let all = |points: &[Meeting<T>], beside: &[Meeting<T>], shared: Option<_>| {
        let run = points.iter().map(|m| (m, shared.is_some()));
        run.chain(beside.iter().map(|m| (m, false)))
            .filter_map(|(m, overlap)| match (m.on_a, m.on_b) {
                (Hit::On { t: ta, margin }, Hit::On { t: tb, .. }) => Some(Interior {
                    point: m.point,
                    margin,
                    params: (ta, tb),
                    overlap,
                    kind: m.kind,
                }),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let (a, b) = joined((span(body, ra), ra.ends), (span(body, rb), rb.ends), band);
    let refusal = match meet_unlogged(&a, &b, asked, band) {
        Ok(met) => {
            let settled = met.undecided.is_none();
            return Some((all(&met.points, &met.beside, met.shared), settled));
        }
        Err(refusal) => {
            let found = all(&refusal.found, &refusal.beside, refusal.shared);
            if !found.is_empty() {
                return Some((found, false));
            }
            refusal
        }
    };
    let why = match meeting_unread(
        refusal.fault,
        format_args!("edges {:?} and {:?}", ra.edge, rb.edge),
    ) {
        Ok(why) => why,
        Err(cause) => {
            errors.undecided(cause);
            return None;
        }
    };
    refuse_meeting(ra.edge, why, errors);
    refuse_meeting(rb.edge, why, errors);
    None
}

/// **What runs cover, over a box and at its members** ([`runs_cover`]).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod cover_rows {
    use geom::{Circle, Curve3, Frame, Line};
    use geom_brep::curve_pair::Span;
    use geom_core::{
        Band, Interval, ParamSymbol, Point3, Size, Sym, SymBudget, Tol, UnitVec3, Vec3,
    };

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// Whether the runs over `runs` cover the one over `own`, all on
    /// `carrier`, a run given from its far end back running the other way.
    fn covers<T: geom::StoresFoot>(
        carrier: &Curve3<T>,
        own: (T, T),
        runs: &[((T, T), bool)],
    ) -> bool {
        let back = carrier.reversed();
        let spans: Vec<_> = (runs.iter())
            .map(|&((a, b), reversed)| {
                let zero = T::zero();
                let span = if reversed {
                    Span::new(&back, (zero - b, zero - a))
                } else {
                    Span::new(carrier, (a, b))
                };
                (span, None)
            })
            .collect();
        super::runs_cover((Span::new(carrier, own), None), &spans, band()) == Ok(true)
    }

    fn line<T: geom_core::Real>() -> Curve3<T> {
        Curve3::Line(Line {
            origin: Point3::origin(),
            dir: UnitVec3::exact_x(),
        })
    }

    /// Every order of three.
    const ORDERS: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];

    /// An edge ten long, a run over `[0, x]`, one over `[z, 10]` and one over
    /// `[4.4, 6.6]`, in every order and either way: a member covers it where
    /// the three join up. A box over members that do and members that leave
    /// a gap does not, though the middles of its stretches, a metre wide,
    /// all read on a run. Red where the stops are put in an order.
    #[test]
    fn a_box_over_a_member_with_a_gap_is_not_covered() {
        fn ask<T: geom::StoresFoot>(x: T, z: T) -> bool {
            let at = T::from_f64;
            let runs = [(at(0.0), x), (z, at(10.0)), (at(4.4), at(6.6))];
            let asked: Vec<bool> = (ORDERS.iter())
                .flat_map(|order| {
                    [false, true].map(|back| {
                        let runs = order.map(|k| (runs[k], back != (k == 1)));
                        covers(&line(), (at(0.0), at(10.0)), &runs)
                    })
                })
                .collect();
            assert!(asked.iter().all(|&a| a == asked[0]), "{asked:?}");
            asked[0]
        }
        for (x, z, want) in [
            (4.0, 5.2, false),
            (4.2, 5.0, false),
            (5.0, 5.25, true),
            (6.0, 5.5, true),
        ] {
            assert_eq!(ask(x, z), want, "the member {x}, {z}");
        }
        // At the driver's scalar: a bare enclosure does not tell that a wide
        // point of the line is on it.
        let boxed = |x: (f64, f64), z: (f64, f64)| {
            let budget = SymBudget {
                max_terms: 64,
                max_degree: 8,
            };
            let over = |name: &str, (lo, hi): (f64, f64)| {
                let symbol = ParamSymbol::new(test_utils::symbol_id(name));
                Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi)
            };
            geom_core::sym::with_session(budget, || ask(over("x", x), over("z", z))).0
        };
        assert!(!boxed((4.0, 6.0), (5.0, 5.5)), "the box of all four");
        assert!(boxed((4.9, 5.1), (5.2, 5.4)), "a box with no gap");
    }

    /// Two runs that touch at one place cover an edge past it; two that stop
    /// at one place, with nothing going on from it, do not. Red where a run
    /// that stops at a place is taken to go on from it.
    #[test]
    fn two_runs_that_stop_at_one_place_do_not_carry_each_other() {
        let own = (0.0, 10.0);
        for back in [false, true] {
            let run = |a: f64, b: f64| ((a, b), back);
            let on = |runs: &[((f64, f64), bool)]| covers(&line(), own, runs);
            assert!(on(&[run(0.0, 5.0), run(5.0, 10.0)]), "they touch");
            assert!(!on(&[run(0.0, 5.0), run(2.0, 5.0)]), "both stop");
            assert!(!on(&[run(0.0, 5.0), run(5.5, 10.0)]), "a gap");
            assert!(!on(&[run(3.0, 10.0)]), "no run at the start");
            assert!(on(&[run(-1.0, 11.0)]), "one past both ends");
        }
    }

    /// Runs shorter than the band at the place where another stops cover
    /// nothing past it, however many. Red where they are not left out: each
    /// reads the others' stops as the end that it leaves from.
    #[test]
    fn runs_shorter_than_the_band_carry_nothing() {
        let eps = Tol::witness().eps();
        let on = |runs: &[(f64, f64)]| {
            let runs: Vec<_> = runs.iter().map(|&run| (run, false)).collect();
            covers(&line(), (0.0, 10.0), &runs)
        };
        let (long, before, after) = ((0.0, 5.0), (5.0 - 0.4 * eps, 5.0), (5.0, 5.0 + 0.4 * eps));
        assert!(!on(&[long, after]));
        assert!(!on(&[long, before, after]));
        assert!(!on(&[before, after]));
        assert!(
            on(&[long, before, after, (5.0, 10.0)]),
            "beside one that goes on"
        );
    }

    /// A straight run that meets the edge at one place and leaves it sideways
    /// covers nothing, alone or between two that lie on it, however little it
    /// leans past the band. Red where a run is taken to go on along the edge
    /// from an end that is on it, wherever its other end is.
    #[test]
    fn a_run_that_leaves_the_edge_sideways_covers_nothing() {
        let to = |a: f64, b: f64, off: f64| {
            let (from, to) = (Point3::new(a, 0.0, 0.0), Point3::new(b, off, 0.0));
            let (line, length) = Line::chord(from, to);
            (Curve3::Line(line), length)
        };
        let on = |own: f64, runs: &[(f64, f64, f64)]| {
            let runs: Vec<_> = runs.iter().map(|&(a, b, off)| to(a, b, off)).collect();
            let spans: Vec<_> = (runs.iter())
                .map(|(carrier, length)| (Span::new(carrier, (0.0, *length)), None))
                .collect();
            super::runs_cover((Span::new(&line(), (0.0, own)), None), &spans, band()) == Ok(true)
        };
        let eps = Tol::witness().eps();
        for off in [20.0 * eps, 1e-3, 1.0] {
            for past in [2.0, 3.0] {
                assert!(!on(2.0, &[(0.0, past, off)]), "alone, {off} off");
                assert!(!on(2.0, &[(past, 0.0, off)]), "at the other end, {off} off");
            }
            let between = |off| [(0.0, 3.0, 0.0), (3.0, 7.0, off), (7.0, 10.0, 0.0)];
            assert!(!on(10.0, &between(off)), "between two, {off} off");
            assert!(on(10.0, &between(0.0)), "between two, on the edge");
        }
        assert!(on(2.0, &[(0.0, 2.0, 0.0)]), "on the edge");
        assert!(on(2.0, &[(-1.0, 3.0, 0.0)]), "past both its ends");
    }

    /// A spline over `0..1` from the origin a metre along `x`, or against
    /// it (`way`), half of ε off the axis at most. Where it is `hooked` it
    /// leaves the origin the other way, by a hook 0.8 ε long.
    fn bristle<T: geom::StoresFoot>(way: f64, hooked: bool) -> Curve3<T> {
        let eps = Tol::witness().eps();
        let (h, off) = (0.8 * eps, 0.5 * eps);
        let first = if hooked { -h } else { h };
        let points = [
            (0.0, 0.0),
            (first, 0.0),
            (first, off),
            (0.5, off),
            (1.0, 0.0),
        ];
        let knots = [0.0, 0.0, 0.0, 2.0 * h, 4.0 * h, 1.0, 1.0, 1.0];
        let points = points.map(|(x, y)| Point3::new(way * x, y, 0.0)).to_vec();
        let knots = geom_core::spline::KnotVector::clamped(knots.to_vec(), 2).unwrap();
        let curve = geom::NurbsCurve3::new(knots, points, vec![1.0; 5]).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(curve)).fixture_at(geom_core::lift::Embed)
    }

    /// **The way a run goes is where it goes, and not its slope at its end**,
    /// where a spline within ε of its line may leave backward. On the edge or
    /// on the run beside it, that neither uncovers an edge nor covers the
    /// stretch past a run that stops, and the hook alone tells no way. Red on
    /// the sign of the two slopes, and where places in the band tell the way.
    #[test]
    fn a_hooked_run_goes_the_way_its_places_do() {
        fn rows<T: geom::StoresFoot>() {
            type Run<'a, T> = (&'a Curve3<T>, (f64, f64));
            let f = T::from_f64;
            let on = |(own, over): Run<'_, T>, (run, along): Run<'_, T>| {
                let own = (Span::new(own, (f(over.0), f(over.1))), None);
                let run = (Span::new(run, (f(along.0), f(along.1))), None);
                super::runs_cover(own, &[run], band())
            };
            let axis = line();
            let mut wrong = Vec::new();
            for hooked in [false, true] {
                let (ahead, against) = (bristle(1.0, hooked), bristle(-1.0, hooked));
                let slope = ahead.deriv(f(0.0)).x;
                assert_eq!(slope.structure_positive(), !hooked);
                for (what, run) in [
                    ("as it is", (&against, (0.0, 1.0))),
                    ("run back", (&against.reversed(), (-1.0, 0.0))),
                ] {
                    for (own, want) in [((-1.0, 0.0), true), ((-1.0, 1.0), false)] {
                        let got = on((&axis, own), run);
                        if got != Ok(want) {
                            wrong.push(format!("{what}, hooked {hooked}, over {own:?}: {got:?}"));
                        }
                    }
                }
                for (what, own, run) in [
                    ("the run", (&axis, (0.0, 1.0)), (&ahead, (0.0, 1.0))),
                    ("the edge", (&ahead, (0.0, 1.0)), (&axis, (0.0, 1.0))),
                ] {
                    let got = on(own, run);
                    if got != Ok(true) {
                        wrong.push(format!("{what} hooked {hooked}: {got:?}"));
                    }
                }
            }
            assert!(wrong.is_empty(), "{wrong:#?}");
            let (run, on_axis) = (bristle(1.0, true), |p: Point3<T>| Ok(Some(p.x)));
            let hook = Span::new(&run, (f(0.0), f(1.6 * Tol::witness().eps())));
            let got = super::runs_ahead(
                (on_axis, f(0.0)),
                (&hook, geom_brep::curve_pair::SpanEnd::Start),
                band(),
            );
            assert!(got.is_err(), "the hook alone: {got:?}");
        }
        rows::<f64>();
        rows::<Interval>();
    }

    /// **On a closed curve that starts at a vertex, a run may leave the vertex
    /// backward**, along the far end, and does not cover the start. Both halves
    /// cover a flat ellipse, whichever way each is held; on a spline that is
    /// left undecided, and one whole turn along another is read. Red where the
    /// order of two places says the way round, and where the lengths of the two
    /// parts are asked whether they are one.
    #[test]
    fn a_run_that_leaves_a_closed_edges_vertex_backward_does_not_start_it() {
        use core::f64::consts::TAU;
        let (one, flat) = (Size::fixture(1.0), Size::fixture(0.05));
        let (up, x) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let ellipse = Curve3::ellipse(Point3::origin(), up, one, flat, x).unwrap();
        let points = [(0.0, 0.0), (2.4, -0.3), (2.4, 0.3), (0.0, 0.0)];
        let points = points.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
        let knots = [[0.0; 4], [1.0; 4]].concat();
        let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
        let drop = geom::NurbsCurve3::new(knots, points, vec![1.0; 4]).unwrap();
        let drop = Curve3::Nurbs(std::sync::Arc::new(drop));
        for (carrier, turn, exact) in [(ellipse, TAU, true), (drop, 1.0, false)] {
            let (half, whole) = (turn / 2.0, ((0.0, turn), false));
            assert!(covers(&carrier, whole.0, &[whole]), "a whole turn");
            for stop in [0.55 * turn, turn] {
                let on = |runs: &[((f64, f64), bool)]| covers(&carrier, (0.0, stop), runs);
                for back in [false, true] {
                    let (first, second) = (((0.0, half), back), ((half, turn), !back));
                    let across = ((0.3 * turn, 0.7 * turn), back);
                    assert!(!on(&[second]), "the second half alone, to {stop}");
                    assert!(!on(&[second, across]), "none at the start, to {stop}");
                    assert_eq!(on(&[first, second]), exact, "both, to {stop}");
                }
            }
        }
    }

    #[test]
    fn zz_mutants() {
        for m in 0..=8 {
            super::MUT.store(m, core::sync::atomic::Ordering::Relaxed);
            super::PROBE_BASE.store(m == 8, core::sync::atomic::Ordering::Relaxed);
            println!(
                "mutant {m} a_hooked_run_goes_the_way_its_places_do {}",
                if std::panic::catch_unwind(|| a_hooked_run_goes_the_way_its_places_do()).is_err() {
                    "RED"
                } else {
                    "ok"
                }
            );
            println!(
                "mutant {m} a_run_that_leaves_a_closed_edges_vertex_backward_does_not_start_it {}",
                if std::panic::catch_unwind(|| {
                    a_run_that_leaves_a_closed_edges_vertex_backward_does_not_start_it()
                })
                .is_err()
                {
                    "RED"
                } else {
                    "ok"
                }
            );
        }
        super::MUT.store(0, core::sync::atomic::Ordering::Relaxed);
        super::PROBE_BASE.store(false, core::sync::atomic::Ordering::Relaxed);
        panic!("above");
    }

    /// On a whole turn, a run across the place where the parameters start again goes on from a stop of a
    /// greater parameter. Red where "goes on past" compares the parameters.
    #[test]
    fn a_run_across_a_circles_seam_carries_one_that_stops_before_it() {
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let circle = Curve3::Circle(Circle::new(frame, Size::one()));
        let whole = (0.0, core::f64::consts::TAU);
        let on = |runs: &[((f64, f64), bool)]| covers(&circle, whole, runs);
        assert!(on(&[((1.0, 5.0), false), ((4.0, 8.0), false)]));
        assert!(!on(&[((1.0, 5.0), false), ((5.5, 8.0), false)]));
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use core::f64::consts::TAU;

    use geom::Curve3;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{EdgeUnread, EntityId, PairFindings, Read, interior_meeting, interiors_meeting};
    use crate::EdgeCurveSpec;
    use crate::ValidationError;

    /// **A touch read on a curved edge ends with its reason's recourse**:
    /// a walk past its budget offers the tolerance, a reason the kernel
    /// does not read yet says so, and two readings of the touch that
    /// disagree (an abort) say a kernel defect. Red where any of the three
    /// ends with another's.
    #[test]
    fn a_curved_edge_touch_ends_with_its_reasons_recourse() {
        use crate::link::TouchUnread;
        use crate::validate::EdgeTangentUnread;
        use geom::PieceWalkRefusal::{Exhausted, Unbounded};
        for (why, ending) in [
            (
                TouchUnread::EdgeTangent(EdgeTangentUnread::Unwalked(Exhausted)),
                geom_core::KERNEL_LIMIT_RECOURSE,
            ),
            (
                TouchUnread::EdgeTangent(EdgeTangentUnread::Unwalked(Unbounded)),
                concat!(geom_core::not_yet_ending!(), " for this shape"),
            ),
            (
                TouchUnread::EdgeTangent(EdgeTangentUnread::NoCurve),
                concat!(geom_core::not_yet_ending!(), " for this shape"),
            ),
            (
                TouchUnread::EdgeTangent(EdgeTangentUnread::NoReach),
                concat!(geom_core::not_yet_ending!(), " for this shape"),
            ),
            (
                TouchUnread::EdgeTangent(EdgeTangentUnread::NoLength),
                concat!(geom_core::not_yet_ending!(), " for this shape"),
            ),
            (TouchUnread::OffInterior, geom_core::kernel_defect_ending!()),
        ] {
            assert!(
                why.sentence(Some(geom_brep::recourse::Reading::AtRest.into()))
                    .ends_with(ending),
                "{why:?}: {}",
                why.sentence(Some(geom_brep::recourse::Reading::AtRest.into()))
            );
        }
    }

    /// **The cross-solid backstop carries a touch's reason whole**
    /// ([`crate::census::Undecided::Touch`]): an edge-tangent reason and
    /// two readings of the touch that disagree each wait as an undecided
    /// touch, and each renders by its own recourse: a walk past its
    /// budget offers the tolerance, a reason not built yet says so, and
    /// the disagreement says a kernel defect. A corrupt body is the
    /// backstop's own refusal and does not wait. Red where a reason is
    /// dropped on the way, or a sentence ends with another's.
    #[test]
    fn the_backstop_carries_a_touchs_reason_whole() {
        use crate::census::Undecided;
        use crate::link::TouchUnread;
        use crate::validate::EdgeTangentUnread;
        use geom::PieceWalkRefusal::Exhausted;
        for (why, ending) in [
            (
                TouchUnread::EdgeTangent(EdgeTangentUnread::Unwalked(Exhausted)),
                concat!(
                    "Recourse: loosen the tolerance, ",
                    geom_core::kernel_limit_last_resort!(),
                    "; otherwise move them until their bounding boxes no longer overlap"
                ),
            ),
            (
                TouchUnread::EdgeTangent(EdgeTangentUnread::NoReach),
                concat!(
                    geom_core::not_yet_ending!(),
                    " for this shape; otherwise move them until their bounding boxes no \
                     longer overlap"
                ),
            ),
            (TouchUnread::OffInterior, "disagree"),
        ] {
            let undecided = why.undecided();
            assert_eq!(undecided, Undecided::Touch(why), "{why:?}: carried whole");
            assert!(undecided.is_undecided_touch(), "{why:?}: waits as a touch");
            assert!(
                undecided.what().ends_with(ending),
                "{why:?}: {}",
                undecided.what()
            );
            // The disagreement alone is a defect, the kernel's.
            assert_eq!(
                undecided.fault(),
                (why == TouchUnread::OffInterior).then_some(geom_core::Culprit::Kernel),
                "{why:?}"
            );
        }
        let corrupt = TouchUnread::Corrupt.undecided();
        assert_eq!(corrupt, Undecided::CorruptInstance);
        assert!(
            !corrupt.is_undecided_touch(),
            "a corrupt body does not wait"
        );
    }

    /// **A refused meeting of two curved edges carries its reading's
    /// reason and reads as it**: the reason is the meeting's own fault
    /// ([`geom_brep::curve_pair::MeetUnread`]), the cause renders the
    /// reading and the reason's sentence (a pose its own phrase), and a
    /// person reads the recourse its standing gives
    /// ([`geom_core::ladder::Refusal::recourse`]): the kernel limit's
    /// lever for a reading a coarser band or a budget may settle, moving
    /// the geometry for one in band (a cone's apex), and no way through
    /// yet for one not built, or a crease's mixed payload not yet split. Red where a sentence or recourse is rewritten or swapped,
    /// or the cause renders through anything but its reason.
    #[test]
    fn a_refused_curved_meeting_reads_as_its_reason() {
        use geom::PieceWalkRefusal::{Exhausted, Unbounded};
        use geom_brep::curve_pair::{MeetFault, MeetUnread};
        use geom_brep::roots::Unsettled;
        use geom_core::{KERNEL_LIMIT_RECOURSE, NOT_YET_ENDING};
        let settle = "the meeting reading of two edges did not settle:";
        for (fault, reading, recourse) in [
            (
                MeetFault::Unwalked(Exhausted),
                format!("{settle} a spline's piece walk ran past its budget"),
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                MeetFault::Unwalked(Unbounded),
                format!("{settle} a spline's speed bound is zero or poison"),
                NOT_YET_ENDING,
            ),
            (
                MeetFault::Unsettled(Unsettled::Exhausted),
                format!("{settle} the walk ran past its piece budget"),
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                MeetFault::Unsettled(Unsettled::Tangency),
                format!("{settle} a double root"),
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                MeetFault::Unsettled(Unsettled::AtApex),
                format!("{settle} a root at a cone's apex"),
                geom_core::MOVE_RECOURSE,
            ),
            (
                MeetFault::Unsettled(Unsettled::Degenerate),
                format!("{settle} a residual whose leading term vanishes"),
                NOT_YET_ENDING,
            ),
            (
                MeetFault::Unsettled(Unsettled::Crease),
                format!("{settle} a meeting at a spline's crease"),
                NOT_YET_ENDING,
            ),
            (
                MeetFault::Unsupported { pose: "a pose" },
                "the meeting reading of two edges has no closed form for a pose".to_owned(),
                NOT_YET_ENDING,
            ),
        ] {
            let why = MeetUnread::of(fault).unwrap();
            assert_eq!(
                super::meeting_unread(fault, format_args!("a pair")),
                Ok(why),
                "{fault:?}: the reason is the meeting's"
            );
            assert_eq!(
                crate::CensusUnsupportedCause::Meeting(why).to_string(),
                reading,
                "{why:?}: the cause renders its reason's sentence"
            );
            let edge = EntityId::Edge(EdgeKey::default());
            let mut errors = PairFindings::of(edge, edge);
            super::refuse_meeting(EdgeKey::default(), why, &mut errors);
            assert_eq!(
                errors
                    .found()
                    .iter()
                    .map(|e| e.render(geom_brep::recourse::Reading::AtRest))
                    .collect::<Vec<_>>(),
                [format!(
                    "an edge could not be checked against an edge: {reading}. {recourse}"
                )],
                "{why:?}: a person reads the reason's sentence and recourse"
            );
        }
    }

    /// **Every reason the census refuses a curved edge for reads back as
    /// itself**: the refusal carries the reason whole
    /// ([`crate::CensusUnsupportedCause::CurvedEdge`]), the edge-tangent
    /// reading of it is that reason, and a person reads the reason's own
    /// sentence and recourse, on the cause (its `Display`) and on the
    /// refusal. Red where a sentence or a recourse is rewritten or
    /// swapped between reasons, or the cause renders through anything
    /// but its reason.
    #[test]
    fn a_curved_edge_refusal_reads_back_as_its_reason() {
        use crate::link::TouchUnread;
        use crate::validate::EdgeTangentUnread;
        use geom::PieceWalkRefusal::{Exhausted, Unbounded};
        use geom_core::{KERNEL_LIMIT_RECOURSE, NOT_YET_ENDING};
        for (why, sentence, recourse) in [
            (
                EdgeTangentUnread::NoCurve,
                "a curved edge with no certified curve",
                NOT_YET_ENDING,
            ),
            (
                EdgeTangentUnread::NoReach,
                "a curved edge whose speed bound meters no reach over its span",
                NOT_YET_ENDING,
            ),
            (
                EdgeTangentUnread::NoLength,
                "a curved edge whose least speed meters no length over its span",
                NOT_YET_ENDING,
            ),
            (
                EdgeTangentUnread::Unwalked(Exhausted),
                "a spline's piece walk ran past its budget",
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                EdgeTangentUnread::Unwalked(Unbounded),
                "a spline's speed bound is zero or poison",
                NOT_YET_ENDING,
            ),
        ] {
            let refused = EdgeUnread::Refused(EdgeKey::default(), why);
            assert_eq!(
                refused.touch(),
                TouchUnread::EdgeTangent(why),
                "{why:?}: the reason reads back as itself"
            );
            let edge = EntityId::Edge(EdgeKey::default());
            let mut errors = PairFindings::of(edge, edge);
            refused.report(&mut errors);
            assert_eq!(
                crate::CensusUnsupportedCause::CurvedEdge(why).to_string(),
                sentence,
                "{why:?}: the cause renders as its reason's sentence"
            );
            assert_eq!(
                errors
                    .found()
                    .iter()
                    .map(|e| e.render(geom_brep::recourse::Reading::AtRest))
                    .collect::<Vec<_>>(),
                [format!(
                    "an edge could not be checked against an edge: {sentence}. {recourse}"
                )],
                "{why:?}: a person reads the reason's sentence and recourse"
            );
        }
    }
    use crate::body::Body;
    use crate::construction::MevSite;
    use crate::entity::EdgeKey;

    /// Arcs of one unit circle, from `t0` to `t1` degrees, each its own
    /// solid in one arena.
    fn arcs(spans: [(f64, f64); 2]) -> (Body<f64>, [EdgeKey; 2]) {
        let tol = Tol::witness();
        let c = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let mut body = Body::<f64>::new();
        let edges = spans.map(|(t0, t1)| {
            let (t0, t1) = (t0.to_radians(), t1.to_radians());
            let born = body.mvfs(c.eval(t0), geom_brep::FaceSense::ALONG).unwrap();
            body.mev(
                MevSite::Lone {
                    r#loop: born.r#loop,
                },
                c.eval(t1),
                EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(c.clone()), t0, t1)
                    .unwrap(),
                tol,
            )
            .unwrap()
            .edge
        });
        (body, edges)
    }

    /// **Two arcs of one circle meet where they overlap**, though the
    /// overlap holds neither arc's midpoint; arcs a gap apart do not.
    #[test]
    fn overlapping_arcs_meet_off_both_midpoints() {
        let band = Band::linear(Tol::witness()).unwrap();
        for (spans, meet) in [
            ([(0.0, 100.0), (90.0, 190.0)], true),
            ([(90.0, 190.0), (0.0, 100.0)], true),
            ([(0.0, 80.0), (90.0, 190.0)], false),
        ] {
            let (body, [a, b]) = arcs(spans);
            let mut errors = PairFindings::stand_in();
            assert_eq!(
                interiors_meeting(&body, a, b, band, &mut errors).map(|m| m.is_some()),
                Some(meet),
                "{spans:?}: {errors:?}"
            );
        }
    }

    /// **Two edges joined at a vertex meet there, and nowhere near it**,
    /// whatever their carriers leave between their own ends: a quarter
    /// of the unit circle in `xy` and a quarter of the unit circle in
    /// `xz`, joined at `v = (1, 0.9ε, 0)`. Each carrier's end lies `0.9ε`
    /// from `v`, which the edge's endpoint certificate reads Zero, so they
    /// lie `1.8ε` apart, in the band of each other, and the
    /// carriers cross at the `xz` one's end. Red where the meeting at `v`
    /// is read again from the carriers' ends, which escalates
    /// `geom_brep::SpanRead::EndChord`.
    #[test]
    fn two_arcs_joined_at_a_vertex_meet_only_there() {
        let tol = Tol::witness();
        let flat = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let up = Curve3::circle(
            Point3::origin(),
            -Vec3::unit_y(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let (quarter, turn) = (core::f64::consts::FRAC_PI_2, 1.8 * tol.eps());
        let v = Point3::new(1.0, 0.9 * tol.eps(), 0.0);
        let mut body = Body::<f64>::new();
        let born = body.mvfs(v, geom_brep::FaceSense::ALONG).unwrap();
        let a = body
            .mev(
                MevSite::Lone {
                    r#loop: born.r#loop,
                },
                flat.eval(quarter),
                EdgeCurveSpec::arc_of_circle(
                    geom_brep::StatedCurve::new(flat.clone()),
                    turn,
                    quarter,
                )
                .unwrap(),
                tol,
            )
            .unwrap()
            .edge;
        let at_v = body.get_edge(a).unwrap().he_plus;
        let b = body
            .mev(
                MevSite::Fan {
                    he1: at_v,
                    he2: at_v,
                },
                up.eval(quarter),
                EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(up.clone()), 0.0, quarter)
                    .unwrap(),
                tol,
            )
            .unwrap()
            .edge;
        let apart = (up.eval(0.0) - flat.eval(turn)).norm();
        assert!(
            apart > 1.5 * tol.eps() && apart < 2.0 * tol.eps(),
            "the carriers' ends at v lie in the band of each other: {apart:e}"
        );
        let mut errors = PairFindings::stand_in();
        let met = super::interiors_meeting(&body, a, b, band(), &mut errors);
        assert!(errors.is_empty(), "no reading escalates: {errors:?}");
        assert!(
            matches!(met, Some(None)),
            "no meeting on both interiors: {:?}",
            met.map(|m| m.map(|m| m.point))
        );
    }

    /// **An end on another edge's interior, on its own point key, is no
    /// joint**: a quarter of the unit circle in `xy` from `(1, 0, 0)`, and
    /// an arc of the unit circle in `xz` from −45° to 45°, whose interior
    /// passes through `(1, 0, 0)`, each its own lamina with its own
    /// vertices. Nothing joins, and the meeting reads at the first arc's
    /// start and on the second's interior. Red where ends are joined on
    /// anything but one stored point.
    #[test]
    fn an_end_on_another_edges_interior_is_no_joint() {
        use geom_brep::curve_pair::{Hit, SpanEnd, meet};
        let tol = Tol::witness();
        let flat = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let up = Curve3::circle(
            Point3::origin(),
            -Vec3::unit_y(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let quarter = core::f64::consts::FRAC_PI_2;
        let mut body = Body::<f64>::new();
        let mut arc = |c: &Curve3<f64>, (t0, t1): (f64, f64)| {
            let born = body.mvfs(c.eval(t0), geom_brep::FaceSense::ALONG).unwrap();
            body.mev(
                MevSite::Lone {
                    r#loop: born.r#loop,
                },
                c.eval(t1),
                EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(c.clone()), t0, t1)
                    .unwrap(),
                tol,
            )
            .unwrap()
            .edge
        };
        let a = arc(&flat, (0.0, quarter));
        let b = arc(&up, (-0.5 * quarter, 0.5 * quarter));
        let ra = super::read(&body, a, band()).unwrap();
        let rb = super::read(&body, b, band()).unwrap();
        let (x, y) = super::joined(
            (super::span(&body, &ra), ra.ends),
            (super::span(&body, &rb), rb.ends),
            band(),
        );
        for (span, r) in [(&x, &ra), (&y, &rb)] {
            let carrier = [r.curve.eval(r.span.0), r.curve.eval(r.span.1)];
            assert!(
                span.ends().count() == 2
                    && span
                        .ends()
                        .zip(carrier)
                        .all(|((_, p), q)| p.equals_exactly(q)),
                "no end is joined: {:?}",
                span.ends().collect::<Vec<_>>()
            );
        }
        let mut errors = PairFindings::stand_in();
        let met = meet(&x, &y, band()).expect("the spans meet");
        assert!(
            met.points
                .iter()
                .any(|m| matches!((m.on_a, m.on_b), (Hit::End(SpanEnd::Start), Hit::On { .. }))),
            "the meeting at the first arc's start, on the second's interior: {:?}",
            met.points
        );
        assert!(
            matches!(
                super::interior_meeting(&body, &ra, &rb, band(), &mut errors),
                Some(None)
            ),
            "no meeting on both interiors"
        );
        assert!(errors.is_empty(), "nothing escalates: {errors:?}");
    }

    fn read(curve: Curve3<f64>, span: (f64, f64)) -> Read<f64> {
        Read::unheld(curve, span)
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn ellipse(major: f64, minor: f64, u_ref: Vec3<f64>) -> Curve3<f64> {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), u_ref),
            geom_core::Size::fixture(major),
            geom_core::Size::fixture(minor),
        ))
    }

    fn circle(center: Point3<f64>, radius: f64) -> Curve3<f64> {
        Curve3::circle(
            center,
            Vec3::unit_z(),
            geom_core::Size::fixture(radius),
            Vec3::unit_x(),
        )
    }

    fn line(origin: Point3<f64>, dir: geom_core::UnitVec3<f64>) -> Curve3<f64> {
        Curve3::Line(geom::Line { origin, dir })
    }

    /// The rational quadratic arc from `(0, 0)` to `(2, 0)` through
    /// `(1, 0.25)`-ish, in `z = 0`.
    fn spline() -> Curve3<f64> {
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                    .unwrap(),
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(1.0, 0.5, 0.0),
                    Point3::new(2.0, 0.0, 0.0),
                ],
                vec![1.0, 2.0, 1.0],
            )
            .unwrap(),
        ))
    }

    /// Whether the two carriers' spans meet, read without a body: no
    /// vertex of theirs is conventional.
    fn meet(a: &Read<f64>, b: &Read<f64>) -> (Option<bool>, Vec<crate::ValidationError>) {
        let mut errors = PairFindings::stand_in();
        let met = interior_meeting(&Body::new(), a, b, band(), &mut errors).map(|m| m.is_some());
        (met, errors.into_iter().collect())
    }

    /// **A touch of two splines across planes is undecided, and no point of
    /// it is read as where they meet.** `y = x²/2r` and `z = x²/2r` touch at
    /// the origin and lie within the band's zero of each other for some way
    /// either side, so the two orders read it at points up to `11ε` apart
    /// (`geom_brep::curve_pair::MeetRefusal::unplaced`). At 32 and `100ε`
    /// the spread refuses, which is pushed on both edges. At `320ε` how far
    /// the two run together escalates, which is pushed once.
    ///
    /// Red where the refusal lists the meeting among those found: each order
    /// reads its own point, with nothing pushed.
    #[test]
    fn a_spline_touch_across_planes_is_undecided_in_both_orders() {
        let bezier = |points: [Point3<f64>; 4]| {
            let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
            let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
            let net = geom::NurbsCurve3::new(knots, points.to_vec(), vec![1.0; 4]).unwrap();
            read(Curve3::Nurbs(std::sync::Arc::new(net)), (0.0, 1.0))
        };
        // The parabola `x²/2r` over `[from, to]`, by blossoming: its height
        // at each control point, set across `x` by `up`.
        let parabola = |r: f64, from: f64, to: f64, up: Vec3<f64>| {
            bezier(
                [
                    (from, from, from),
                    (from, from, to),
                    (from, to, to),
                    (to, to, to),
                ]
                .map(|(a, b, d)| {
                    let height = (a * b + b * d + a * d) / (6.0 * r);
                    Point3::new((a + b + d) / 3.0, 0.0, 0.0) + up * height
                }),
            )
        };
        for (radii, pushed) in [(32.0, 2), (100.0, 2), (320.0, 1)] {
            let r = radii * Tol::witness().eps();
            let x = parabola(r, -r, r, Vec3::unit_y());
            let y = parabola(r, -0.83 * r, 0.9 * r, Vec3::unit_z());
            for (a, b) in [(&x, &y), (&y, &x)] {
                let (met, errors) = meet(a, b);
                assert!(
                    met.is_none() && errors.len() == pushed,
                    "radius {radii}ε: {met:?}, {errors:?}"
                );
            }
        }
    }

    /// **The reading answers a meeting on every kind**, and clears
    /// carriers that keep apart: a line across a spiric's oval meets it;
    /// a line through a spline's point meets it there; an ellipse and a
    /// circle a metre above it nowhere; two coplanar ellipses at right
    /// angles meet near `(a, a)`, `a² = 4/5`. Every pair is decided, with
    /// nothing pushed.
    #[test]
    fn the_reading_answers_a_meeting_on_every_kind() {
        let a = 0.8_f64.sqrt();
        let theta = (a / 2.0).acos();
        let (r, d) = (0.5, 0.3);
        let on = spline().eval(0.5);
        let cases = [
            (
                "ellipse × ellipse",
                read(
                    ellipse(2.0, 1.0, Vec3::unit_x()),
                    (theta - 0.3, theta + 0.1),
                ),
                read(
                    ellipse(2.0, 1.0, Vec3::unit_y()),
                    (-theta - 0.2, -theta + 0.3),
                ),
                Some(true),
            ),
            (
                "spiric × line",
                read(
                    Curve3::Spiric {
                        frame: geom::Frame::new(
                            Point3::new(0.0, 0.0, 0.0),
                            Vec3::unit_z(),
                            Vec3::unit_x(),
                        ),
                        ring: geom::RingTorus::fixture(2.0, r, geom_core::Tol::witness()),
                        offset: d,
                    },
                    (-3.0, 0.3),
                ),
                read(
                    line(Point3::new(d, 2.0, -1.0), geom_core::UnitVec3::exact_z()),
                    (0.0, 2.0),
                ),
                Some(true),
            ),
            (
                "spline × line",
                read(spline(), (0.0, 1.0)),
                read(
                    line(on - Vec3::unit_z() * 0.3, geom_core::UnitVec3::exact_z()),
                    (0.0, 1.0),
                ),
                Some(true),
            ),
            (
                "ellipse × a circle above it",
                read(ellipse(2.0, 1.0, Vec3::unit_x()), (0.0, TAU)),
                read(circle(Point3::new(0.0, 0.0, 1.0), 1.5), (0.0, TAU)),
                Some(false),
            ),
        ];
        for (what, x, y, want) in cases {
            let (met, errors) = meet(&x, &y);
            assert_eq!(met, want, "{what}: {errors:?}");
            assert!(
                errors.is_empty(),
                "{what}: decided, nothing pushed: {errors:?}"
            );
        }
    }

    /// **A tangency and a shallow crossing are decided.** A line tangent
    /// to a circle, two coplanar circles touching from outside, and a
    /// line crossing a circle at 0.01 rad each meet; the line moved
    /// `1e-4` off the circle does not. An arc ending where a circle
    /// touches it from outside meets it at the arc's end alone: the arc
    /// stays within ε of the circle over its last few hundredths of a
    /// millimetre, but that stretch's one meeting is the touch at the end,
    /// and it takes the whole stretch. Red when a point of that stretch is
    /// read as an interior meeting of its own.
    #[test]
    fn a_tangency_and_a_shallow_crossing_are_decided() {
        let o = Point3::new(0.0, 0.0, 0.0);
        let unit = (0.3, 2.9);
        let to_top = (0.3, core::f64::consts::FRAC_PI_2);
        let shallow = Vec3::new(0.01_f64.cos(), 0.01_f64.sin(), 0.0);
        let cases = [
            (
                "a line tangent to a circle",
                unit,
                read(
                    line(Point3::new(-1.0, 1.0, 0.0), geom_core::UnitVec3::exact_x()),
                    (0.0, 2.3),
                ),
                Some(true),
            ),
            (
                "a circle touching it from outside",
                unit,
                read(circle(Point3::new(0.0, 2.0, 0.0), 1.0), (-2.9, -0.3)),
                Some(true),
            ),
            (
                "a line crossing it at 0.01 rad",
                unit,
                read(
                    line(
                        Point3::new(0.0, 1.0, 0.0) - shallow * 0.2,
                        geom::stated_direction(shallow),
                    ),
                    (0.0, 0.4),
                ),
                Some(true),
            ),
            (
                "a circle touching it from outside at the end of an arc of it",
                to_top,
                read(circle(Point3::new(0.0, 2.0, 0.0), 1.0), (-2.9, -0.3)),
                Some(false),
            ),
            (
                "a line 1e-4 off it",
                unit,
                read(
                    line(
                        Point3::new(-1.0, 1.0 + 1e-4, 0.0),
                        geom_core::UnitVec3::exact_x(),
                    ),
                    (0.0, 2.3),
                ),
                Some(false),
            ),
        ];
        for (what, arc, other, want) in cases {
            let arc = read(circle(o, 1.0), arc);
            assert_eq!(meet(&arc, &other), (want, vec![]), "{what}");
        }
    }

    /// **A point past the band from an ellipse arc's end is inside
    /// it**, though its parameter distance metered by the least speed
    /// reads zero. The ellipse `1 × 0.05` runs at speed 1 from `π/2`, so
    /// a point 15ε along it is 15ε from the end, past the band's
    /// escalation; its parameter gap times the minor semi-axis is
    /// 0.75ε. Red when that metered gap decides the end.
    #[test]
    fn a_point_past_the_band_from_an_ellipse_end_is_inside() {
        let eps = Tol::witness().eps();
        assert!(band().escalate() < 15.0 * eps, "the row needs K < 15");
        let t0 = core::f64::consts::FRAC_PI_2;
        let r = read(ellipse(1.0, 0.05, Vec3::unit_x()), (t0, t0 + 1.0));
        let t = t0 + 15.0 * eps;
        let q = r.curve.eval(t);
        let inside = super::span(&Body::new(), &r)
            .contact(q, t, band())
            .map(|c| matches!(c, Some(geom_brep::curve_pair::Hit::On { .. })));
        assert_eq!(inside.ok(), Some(true));
    }

    /// **A point past the band outside an ellipse arc's start is not on
    /// it, and nor is a line crossing there.** The mirror of
    /// [`a_point_past_the_band_from_an_ellipse_end_is_inside`]: the point
    /// 15ε before `π/2` on the `1 × 0.05` ellipse reads a parameter gap
    /// of 0.75ε at the minor semi-axis, zero, and its distance from the
    /// end's point is 15ε, past the band, but it lies outside the span.
    /// A line crossing the `1 × 0.02` ellipse 30ε before the start reads
    /// the same way (0.6ε metered, 30ε away), with the overlap
    /// candidates halfway to the start 15ε out, past the band too. Red
    /// when the distance from the end's point decides without the side.
    #[test]
    fn a_point_past_the_band_outside_an_ellipse_start_is_off_it() {
        let eps = Tol::witness().eps();
        let t0 = core::f64::consts::FRAC_PI_2;
        let r = read(ellipse(1.0, 0.05, Vec3::unit_x()), (t0, t0 + 1.0));
        let q = r.curve.eval(t0 - 15.0 * eps);
        let on = super::on_interior_reading(&Body::new(), &r, q, band()).map(|on| on.is_some());
        assert_eq!(on, Ok(false), "the vertex reading");
        let thin = read(ellipse(1.0, 0.02, Vec3::unit_x()), (t0, t0 + 1.0));
        let (q, d) = thin.curve.ders1(t0 - 30.0 * eps);
        let across = Vec3::unit_z().cross(d).normalize();
        let crossing = read(
            line(q - across * 0.1, geom::stated_direction(across)),
            (0.0, 0.2),
        );
        assert_eq!(
            meet(&thin, &crossing),
            (Some(false), vec![]),
            "the crossing reading"
        );
    }

    /// **Near a fast end, a point's side and distance decide where the
    /// metered span reads in its band.** On the `1 × 0.05` ellipse from
    /// `π/2`, a point `k·ε` along the curve from the end, `k` from 20 to
    /// 200, meters `0.05·k·ε` by the least speed: from ε to 10ε, the
    /// span decision's band. Its side (speed 1 there) and its distance
    /// from the end's point are `k·ε`, past the band: inside it is on
    /// the arc, outside it is not, and a line crossing the ellipse there
    /// meets the arc or does not alike. Outside, the crossing starts at
    /// 50ε: nearer, the candidate halfway to the end lies within the
    /// band of it and escalates. Red when the span decision's band
    /// escalates rather than falling through to the side.
    #[test]
    fn near_a_fast_end_the_side_decides_where_the_span_reads_in_band() {
        let eps = Tol::witness().eps();
        assert!(band().escalate() < 20.0 * eps, "the row needs K < 20");
        let t0 = core::f64::consts::FRAC_PI_2;
        let r = read(ellipse(1.0, 0.05, Vec3::unit_x()), (t0, t0 + 1.0));
        for k in [20.0, 50.0, 100.0, 200.0] {
            for (sign, inside) in [(1.0, true), (-1.0, false)] {
                let (q, d) = r.curve.ders1(t0 + sign * k * eps);
                let on =
                    super::on_interior_reading(&Body::new(), &r, q, band()).map(|on| on.is_some());
                assert_eq!(on, Ok(inside), "the vertex {sign}·{k}ε");
                if !inside && k < 50.0 {
                    continue;
                }
                let across = Vec3::unit_z().cross(d).normalize();
                let crossing = read(
                    line(q - across * 0.1, geom::stated_direction(across)),
                    (0.0, 0.2),
                );
                assert_eq!(
                    meet(&r, &crossing),
                    (Some(inside), vec![]),
                    "the crossing {sign}·{k}ε"
                );
            }
        }
    }

    /// **Near-concentric arcs are decided**: two coplanar concentric arcs
    /// `Δr` apart meet where `Δr` is half the band's coincidence threshold
    /// (one curve, whose overlap meets), and nowhere at thirty times the
    /// escalation band and at `1e-3` (two circles on one centre, their
    /// radii definitely apart): the circle pair's closed form, as
    /// `geom_brep::curve_pair`'s `near_concentric_arcs_are_decided` pins.
    #[test]
    fn near_concentric_arcs_are_decided() {
        let o = Point3::new(0.0, 0.0, 0.0);
        let pair = |dr: f64| {
            meet(
                &read(circle(o, 1.0), (0.3, 2.9)),
                &read(circle(o, 1.0 + dr), (0.5, 3.1)),
            )
        };
        assert_eq!(
            pair(band().zero() / 2.0),
            (Some(true), vec![]),
            "coincident"
        );
        for dr in [30.0 * band().escalate(), 1e-3] {
            assert_eq!(pair(dr), (Some(false), vec![]), "{dr:e} apart");
        }
    }

    /// **A point within the band of a long thin ellipse is on it.** The
    /// ellipse `1 × 0.02` and a point half an ε off it along its normal:
    /// `param_near`'s eccentric anomaly reads it about 25 times farther
    /// off, past the band, and its polished foot reads it on. Red when
    /// the foot is not polished.
    #[test]
    fn a_point_in_the_band_of_a_thin_ellipse_is_on_it() {
        let eps = Tol::witness().eps();
        let r = read(ellipse(1.0, 0.02, Vec3::unit_x()), (0.0, 1.0));
        let (p, d) = r.curve.ders1(0.3);
        let normal = Vec3::unit_z().cross(d).normalize();
        let q = p + normal * (0.5 * eps);
        let on = super::on_interior_reading(&Body::new(), &r, q, band()).map(|on| on.is_some());
        assert_eq!(on, Ok(true));
    }

    /// **Two circles kissing in their plane meet at the point**: the
    /// unit circle's arc over ±30° against an arc over 150..210° of a
    /// unit circle outside it or a half-unit one inside it, each touching
    /// it at (1, 0, 0) (the point touch C3 names for two edges).
    /// Pushed 0.1 m apart they do not meet; pushed 3ε, whether they
    /// meet is undecided and escalates. A circle inside it whose centre
    /// is `1000ε` off and whose radius is `1000ε + g` short touches it
    /// within the band at `g = ε/2` and is apart at `g = 30ε`: the gap is
    /// read in metres, not magnified by the centres' offset.
    #[test]
    fn kissing_circles_meet_at_their_touch_point() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let eps = tol.eps();
        for (what, (cx, r, t), meet) in [
            ("outside", (2.0, 1.0, 180.0), Some(true)),
            ("inside", (0.5, 0.5, 0.0), Some(true)),
            ("outside, 0.1 m apart", (2.1, 1.0, 180.0), Some(false)),
            ("inside, 0.1 m apart", (0.4, 0.5, 0.0), Some(false)),
            ("outside, 3ε apart", (2.0 + 3.0 * eps, 1.0, 180.0), None),
            (
                "inside, nearly equal radii, ε/2 apart",
                (1e3 * eps, 1.0 - 1e3 * eps - eps / 2.0, 0.0),
                Some(true),
            ),
            (
                "inside, nearly equal radii, 30ε apart",
                (1e3 * eps, 1.0 - 1e3 * eps - 30.0 * eps, 0.0),
                Some(false),
            ),
        ] {
            let mut body = Body::<f64>::new();
            let mut arc = |center: Point3<f64>, radius: f64, (t0, t1): (f64, f64)| {
                let c = geom::Curve3::circle(
                    center,
                    Vec3::unit_z(),
                    geom_core::Size::fixture(radius),
                    Vec3::unit_x(),
                );
                let (t0, t1) = (t0.to_radians(), t1.to_radians());
                let born = body.mvfs(c.eval(t0), geom_brep::FaceSense::ALONG).unwrap();
                body.mev(
                    MevSite::Lone {
                        r#loop: born.r#loop,
                    },
                    c.eval(t1),
                    EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(c.clone()), t0, t1)
                        .unwrap(),
                    tol,
                )
                .unwrap()
                .edge
            };
            let a = arc(Point3::new(0.0, 0.0, 0.0), 1.0, (-30.0, 30.0));
            let b = arc(Point3::new(cx, 0.0, 0.0), r, (t - 30.0, t + 30.0));
            let mut errors = PairFindings::stand_in();
            assert_eq!(
                interiors_meeting(&body, a, b, band, &mut errors).map(|m| m.is_some()),
                meet,
                "{what}: {errors:?}"
            );
            assert_eq!(
                meet.is_none(),
                !errors.is_empty(),
                "{what}: an escalation is pushed exactly where undecided: {errors:?}"
            );
        }
    }

    /// **A meeting on both interiors of two curves that are not one is no
    /// overlap.** Two unit circles about `(0, 0)` and `(1, 0)`, each
    /// spanned over most of its turn, cross on both interiors: the meeting
    /// is read and is no overlap along one curve. The ellipse `a = 2`,
    /// `b = 1` and its osculating circle at `θ = π/4`, off its vertices,
    /// both leaving that one stored point, tie there at higher order
    /// (`tied_vertex::rows::an_ellipse_and_its_osculating_circle_tie_at_higher_order`)
    /// and cross again at `5π/4`; the reading escalates in band
    /// (`geom_brep::EdgePairPose::CoplanarSubSide`) at the triple contact, so it reads
    /// no overlap either. Red if a meeting on both interiors is read as an
    /// overlap whatever the carriers.
    #[test]
    fn a_meeting_of_two_curves_that_are_not_one_is_no_overlap() {
        use core::f64::consts::{FRAC_PI_4, PI};
        let one =
            |met: &Option<Option<super::Interior<f64>>>| super::one_curve_overlap(met.as_ref());
        let a = read(
            circle(Point3::new(0.0, 0.0, 0.0), 1.0),
            (-0.5 * PI, 1.5 * PI - 0.1),
        );
        let b = read(
            circle(Point3::new(1.0, 0.0, 0.0), 1.0),
            (0.5 * PI, 2.5 * PI - 0.1),
        );
        let mut errors = PairFindings::stand_in();
        let met = interior_meeting(&Body::new(), &a, &b, band(), &mut errors);
        assert!(
            errors.is_empty() && matches!(&met, Some(Some(m)) if !m.overlap),
            "a crossing on both interiors: {errors:?}"
        );
        assert!(!one(&met), "two crossing circles are no overlap");
        let e = ellipse(2.0, 1.0, Vec3::unit_x());
        let theta = FRAC_PI_4;
        let p = e.eval(theta);
        let (d1, d2) = (e.deriv(theta), e.deriv2(theta));
        let speed = d1.norm();
        let unit = d1 / speed;
        // The curvature vector square to the tangent, toward the centre.
        let bend = (d2 - unit * d2.dot(unit)) / (speed * speed);
        let radius = 1.0 / bend.norm();
        let centre = p + bend * (radius * radius);
        let osculating = Curve3::circle(
            centre,
            Vec3::unit_z(),
            geom_core::Size::fixture(radius),
            (p - centre) / radius,
        );
        // Both start on one stored point, as two edges leaving a vertex do.
        let key = |k: u64| -> crate::geometry::PointKey {
            slotmap::KeyData::from_ffi(k | 1 << 32).into()
        };
        let held = |curve: Curve3<f64>, span: (f64, f64), end: u64| {
            let ends = Some([(key(1), p), (key(end), curve.eval(span.1))]);
            Read {
                ends,
                ..read(curve, span)
            }
        };
        let ellipse_arc = held(e, (theta, theta + 1.75 * PI), 2);
        let circle_arc = held(osculating, (0.0, 1.9 * PI), 3);
        let mut errors = PairFindings::stand_in();
        let met = interior_meeting(&Body::new(), &ellipse_arc, &circle_arc, band(), &mut errors);
        assert!(
            met.is_none()
                && matches!(
                    errors.found(),
                    [ValidationError::CensusEscalated { cause, .. }]
                        if cause.predicate == Some(geom_brep::EdgePairPose::CoplanarSubSide.erased())
                ),
            "the triple contact escalates: {errors:?}"
        );
        assert!(
            !one(&met),
            "an ellipse and its osculating circle are no overlap"
        );
    }

    /// **Two arcs of one circle that overlap past the escalation do not read
    /// clean**, however short the overlap: a meeting inside both, or a
    /// refusal. Red where the reading answers with the overlap's ends alone,
    /// which are no meeting of two interiors.
    #[test]
    fn two_arcs_overlapping_past_the_escalation_do_not_read_clean() {
        let c = circle(Point3::new(0.0, 0.0, 0.0), 1.0);
        let mut clean = Vec::new();
        for l in [11.0, 15.0, 19.0, 25.0] {
            for long in [1.0, 5.0] {
                let a = read(c.clone(), (0.0, long));
                let over = read(c.clone(), (long - l * band().zero(), long + 0.83));
                let inside = read(c.clone(), (0.4137, 0.4137 + l * band().zero()));
                for (what, b) in [("over the end", over), ("inside", inside)] {
                    let met = interior_meeting(
                        &Body::new(),
                        &a,
                        &b,
                        band(),
                        &mut PairFindings::stand_in(),
                    );
                    if matches!(met, Some(None)) {
                        clean.push(format!("{what} of {long}, {l}"));
                    }
                }
            }
        }
        assert!(clean.is_empty(), "read clean: {clean:?}");
    }

    /// **A crossing beside a shared run is a meeting and no overlap**: two
    /// edges along one self-crossing cubic share a run and cross where the
    /// cubic crosses itself. Pass 5′'s reading lists the run first, an
    /// overlap, then the crossing, a point. Red where the crossing is
    /// dropped, and where the run's overlap is claimed of it.
    #[test]
    fn a_crossing_beside_a_shared_run_is_a_meeting_and_no_overlap() {
        let cubic = || {
            let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
            let control = [[0.0, 0.0], [3.0, 2.0], [-2.0, 2.0], [1.0, 0.0]];
            Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(
                    geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
                    control.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec(),
                    vec![1.0; 4],
                )
                .unwrap(),
            ))
        };
        let (a, b) = (read(cubic(), (0.0, 0.6)), read(cubic(), (0.4, 1.0)));
        let mut errors = PairFindings::stand_in();
        let met = super::meetings_of(
            &Body::new(),
            &a,
            &b,
            super::MeetingAsked::Whole,
            band(),
            &mut errors,
        );
        let Some((all, true)) = met else {
            panic!("the pair settles: {errors:?}")
        };
        let [run, crossing] = all.as_slice() else {
            panic!("a run and a crossing: {}", all.len())
        };
        assert!(run.overlap, "the run first");
        assert!(!crossing.overlap, "the crossing is no overlap");
        let off = (crossing.point - Point3::new(0.5, 0.375, 0.0)).norm();
        assert!(off < 1e-8, "at the cubic's crossing: {:?}", crossing.point);
    }

    /// **An arc ending tangent on a line's interior meets it at no
    /// interior point**, nor does a line leaving the arc's end along its
    /// tangent (the slot's joint). Near the arc's end the two stay within
    /// the band of each other a short way, inside both; that stretch's one
    /// meeting is at the arc's end, a vertex on the line, which pass 2
    /// answers by its own record. A line crossing the arc nearby is a
    /// meeting all the same. Red when a point of that stretch is read as a
    /// meeting of its own, which would owe an edge-edge record beside the
    /// `(vertex, edge)` one.
    #[test]
    fn a_tangent_touch_at_an_arcs_end_holds_no_interior_meeting_for_pass_five_prime() {
        let half_pi = core::f64::consts::FRAC_PI_2;
        let arc = read(circle(Point3::new(0.0, 0.0, 0.0), 1.0), (0.0, half_pi));
        let pass = |other: &Read<f64>| {
            let mut errors = PairFindings::stand_in();
            let met = interior_meeting(&Body::new(), &arc, other, band(), &mut errors)
                .map(|m| m.map(|m| m.overlap));
            (met, errors.into_iter().collect::<Vec<_>>())
        };
        let joint = read(
            line(Point3::new(0.0, 1.0, 0.0), -geom_core::UnitVec3::exact_x()),
            (0.0, 1.0),
        );
        assert_eq!(pass(&joint), (Some(None), vec![]), "the joint");
        let through = read(
            line(Point3::new(1.0, 1.0, 0.0), -geom_core::UnitVec3::exact_x()),
            (0.0, 2.0),
        );
        assert_eq!(
            pass(&through),
            (Some(None), vec![]),
            "the arc's end on the line"
        );
        let radial = arc.curve.eval(0.5) - Point3::new(0.0, 0.0, 0.0);
        let across = read(
            line(
                Point3::new(0.0, 0.0, 0.0) + radial * 0.5,
                geom::stated_direction(radial),
            ),
            (0.0, 1.0),
        );
        assert_eq!(pass(&across), (Some(Some(false)), vec![]), "a crossing");
    }

    /// Two quarters of the unit circle in `xy` leaving `(1, 0, 0)` one
    /// each way, a lamina at `T`: one circle, one shared end.
    fn two_quarters<T: geom_core::Decide + crate::props::AtRestPolicy>(
        tol: Tol,
    ) -> (crate::body::Body<T>, EdgeKey, EdgeKey) {
        use crate::construction::MevSite;
        let circle = Curve3::<T>::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(T::one()),
            Vec3::unit_x(),
        );
        let back = Curve3::<T>::circle(
            Point3::origin(),
            -Vec3::unit_z(),
            geom_core::Size::fixture(T::one()),
            Vec3::unit_x(),
        );
        let quarter = T::from_f64(core::f64::consts::FRAC_PI_2);
        let mut body = crate::body::Body::<T>::new();
        let born = body
            .mvfs(circle.eval(T::zero()), geom_brep::FaceSense::ALONG)
            .unwrap();
        let a = body
            .mev(
                MevSite::Lone {
                    r#loop: born.r#loop,
                },
                circle.eval(quarter),
                EdgeCurveSpec::arc_of_circle(
                    geom_brep::StatedCurve::new(circle.clone()),
                    T::zero(),
                    quarter,
                )
                .unwrap(),
                tol,
            )
            .unwrap()
            .edge;
        let at_v = body.get_edge(a).unwrap().he_plus;
        let b = body
            .mev(
                MevSite::Fan {
                    he1: at_v,
                    he2: at_v,
                },
                back.eval(quarter),
                EdgeCurveSpec::arc_of_circle(
                    geom_brep::StatedCurve::new(back.clone()),
                    T::zero(),
                    quarter,
                )
                .unwrap(),
                tol,
            )
            .unwrap()
            .edge;
        (body, a, b)
    }

    /// **The census reads two curved edges' meeting off the log, alike
    /// at `f64` and at `Interval`** (ledger row F54): on two quarters of
    /// one circle sharing an end, each lane's reading records no
    /// `curve_pair` verdict, where `curve_pair::meet` on the same spans
    /// records some.
    ///
    /// Red where [`super::meet_unlogged`] logs the route's verdicts. The
    /// last assertion, that both lanes decide the pair alike, is the
    /// fixture's premise and not the parity: on this pair both lanes
    /// take one route, so a logged route would not part them here.
    #[test]
    fn the_census_reads_a_curved_meeting_off_the_log() {
        fn curve_pair(log: &geom_core::k_stats::Detached) -> Vec<geom_core::Predicate> {
            let verdicts = log.recorded().verdicts.iter().map(|v| v.predicate);
            verdicts
                .filter(|&p| geom_brep::curve_pair::decided_by_curve_pair(p))
                .collect()
        }
        fn read<T: geom_core::Decide + crate::props::AtRestPolicy>(tol: Tol) -> Option<bool> {
            let (body, a, b) = two_quarters::<T>(tol);
            let mut errors = PairFindings::stand_in();
            let (met, log) = geom_core::k_stats::detached(|| {
                super::interiors_meeting(&body, a, b, band(), &mut errors)
            });
            assert!(errors.is_empty(), "no reading escalates: {errors:?}");
            let logged = curve_pair(&log);
            assert!(logged.is_empty(), "the census's reading logged {logged:?}");
            let (ra, rb) = (
                super::read(&body, a, band()).unwrap(),
                super::read(&body, b, band()).unwrap(),
            );
            let (_, raw) = geom_core::k_stats::detached(|| {
                geom_brep::curve_pair::meet(
                    &super::span(&body, &ra),
                    &super::span(&body, &rb),
                    band(),
                )
            });
            assert!(!curve_pair(&raw).is_empty(), "the meeting decides nothing");
            met.map(|m| m.is_some())
        }
        let tol = Tol::witness();
        let met = read::<f64>(tol);
        assert_eq!(met, Some(false), "the quarters meet only at their end");
        assert_eq!(
            read::<geom_core::Interval>(tol),
            met,
            "the two lanes read the pair apart"
        );
    }

    /// **A fault of the kernel's own stands open though the spans are shown
    /// apart**, and a reading left undecided does not: standing apart
    /// answers where two curves are, and no contradiction in the reader.
    #[test]
    fn a_kernel_fault_stands_open_though_the_spans_are_apart() {
        use geom_brep::curve_pair::MeetFault;
        let contradiction = MeetFault::Contradiction {
            readings: "two readings of one pose",
        };
        for (fault, past_apart) in [
            (contradiction, true),
            (MeetFault::Desync, true),
            (MeetFault::Unsupported { pose: "a pose" }, false),
        ] {
            assert_eq!(super::stands_open(fault, || true), past_apart, "{fault:?}");
            assert!(super::stands_open(fault, || false), "{fault:?}");
        }
    }

    /// **An undecided meeting reaches the node's log as an escalation**
    /// (ledger row F54): the in-band triple contact of an ellipse and its
    /// osculating circle
    /// (`a_meeting_of_two_curves_that_are_not_one_is_no_overlap`), read
    /// as `census::curved_overlap` reads it for ∖'s unjoined coincidence,
    /// its errors thrown away. The meeting's escalation is the
    /// subdivision driver's cue (`drive::classify_replay`), so it must
    /// stand on the enclosing log though the route's verdicts do not.
    ///
    /// Red where [`super::meet_unlogged`] drops its escalations with its
    /// verdicts (`k_stats::unlogged`).
    #[test]
    fn an_undecided_meeting_reaches_the_log_as_an_escalation() {
        use core::f64::consts::{FRAC_PI_4, PI};
        let e = ellipse(2.0, 1.0, Vec3::unit_x());
        let theta = FRAC_PI_4;
        let p = e.eval(theta);
        let (d1, d2) = (e.deriv(theta), e.deriv2(theta));
        let speed = d1.norm();
        let unit = d1 / speed;
        let bend = (d2 - unit * d2.dot(unit)) / (speed * speed);
        let radius = 1.0 / bend.norm();
        let centre = p + bend * (radius * radius);
        let osculating = Curve3::circle(
            centre,
            Vec3::unit_z(),
            geom_core::Size::fixture(radius),
            (p - centre) / radius,
        );
        let key = |k: u64| -> crate::geometry::PointKey {
            slotmap::KeyData::from_ffi(k | 1 << 32).into()
        };
        let held = |curve: Curve3<f64>, span: (f64, f64), end: u64| {
            let ends = Some([(key(1), p), (key(end), curve.eval(span.1))]);
            Read {
                ends,
                ..read(curve, span)
            }
        };
        let ellipse_arc = held(e, (theta, theta + 1.75 * PI), 2);
        let circle_arc = held(osculating, (0.0, 1.9 * PI), 3);
        let (met, log) = geom_core::k_stats::detached(|| {
            interior_meeting(
                &Body::new(),
                &ellipse_arc,
                &circle_arc,
                band(),
                &mut PairFindings::stand_in(),
            )
        });
        assert!(met.is_none(), "the triple contact is read undecided");
        assert!(
            !log.recorded().escalations.is_empty(),
            "the undecided meeting left no escalation on the enclosing log"
        );
        let route = log
            .recorded()
            .verdicts
            .iter()
            .filter(|v| geom_brep::curve_pair::decided_by_curve_pair(v.predicate));
        assert_eq!(route.count(), 0, "the meeting's route reached the log");
    }

    /// **Over a box, a run beside an end left undecided cues the reader
    /// that asks for the whole**: a unit circle's arcs `(0, 4)` and `(3, t)`,
    /// `t` a thousand zeros each way of `2π`. Every member shares the run,
    /// and some touch again at the circle's start. The reading of the whole
    /// does not settle, and leaves the escalation the driver bisects on.
    /// Pass 5′'s leaves none. Red where the reading of the whole leaves
    /// none, which over a box reads as a fault, and where pass 5′'s does.
    #[test]
    fn a_box_over_a_run_beside_an_open_end_cues_the_reader_of_the_whole() {
        use geom_core::{Interval, Real};
        let k = Interval::from_f64;
        let circle = || {
            Curve3::<Interval>::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(Interval::one()),
                Vec3::unit_x(),
            )
        };
        let w = 1e3 * band().zero();
        let one = Read::unheld(circle(), (k(0.0), k(4.0)));
        let two = Read::unheld(circle(), (k(3.0), Interval::from_bounds(TAU - w, TAU + w)));
        for asked in [super::MeetingAsked::Whole, super::MeetingAsked::Whether] {
            let mut errors = PairFindings::stand_in();
            let (met, log) = geom_core::k_stats::detached(|| {
                super::meetings_of(&Body::new(), &one, &two, asked, band(), &mut errors)
            });
            let (all, settled) = met.expect("a run");
            assert!(all.first().is_some_and(|m| m.overlap), "the run first");
            assert!(!settled, "the far end is open: {asked:?}");
            assert_eq!(
                log.recorded().escalations.is_empty(),
                asked == super::MeetingAsked::Whether,
                "{asked:?}"
            );
        }
    }

    /// **The census reaches `curve_pair::meet` only through
    /// [`super::meet_unlogged`]** (ledger row F54): outside its test
    /// items, no census source spells `curve_pair::meet` but the
    /// wrapper's own body, imports `meet` or `*` from `curve_pair`, or
    /// renames `curve_pair` (`curve_pair as cp`, under which `cp::meet`
    /// would not read as the path). Red where any of the wrapper's
    /// callers (`interior_meeting`, `census::meetings`,
    /// `census::arc_interiors_meet`) reads `meet` bare.
    ///
    /// Blind to a path to `meet` that a module outside the census's
    /// files re-exports under another name: no census file spells it.
    #[test]
    fn the_census_reaches_meet_only_through_its_wrapper() {
        use test_utils::source::{code_only, repo_root, test_only_extents};
        let root = repo_root(env!("CARGO_MANIFEST_DIR"));
        let dir = root.join("crates/topo/src/census");
        let mut files = vec![root.join("crates/topo/src/census.rs")];
        files.extend(
            std::fs::read_dir(&dir)
                .expect("census/ is readable")
                .map(|e| e.expect("an entry").path())
                .filter(|p| p.extension().is_some_and(|x| x == "rs")),
        );
        let mut spelled = Vec::new();
        for path in &files {
            let text = std::fs::read_to_string(path).expect("a readable source");
            let mut code = code_only(&text);
            for extent in test_only_extents(&text) {
                code.replace_range(extent.clone(), &" ".repeat(extent.len()));
            }
            let name = path.strip_prefix(&root).unwrap().display().to_string();
            spelled.extend(code.matches("curve_pair::meet").map(|_| name.clone()));
            for (at, _) in code.match_indices("curve_pair::{") {
                let list = &code[at..at + code[at..].find('}').expect("a closed use list")];
                let imports = list.split(|c: char| !c.is_alphanumeric() && c != '_');
                assert!(
                    !imports.clone().any(|w| w == "meet") && !list.contains('*'),
                    "{name} imports meet from curve_pair: {list}"
                );
            }
            assert!(!code.contains("curve_pair::*"), "{name} globs curve_pair");
            assert!(!code.contains("curve_pair as"), "{name} renames curve_pair");
        }
        assert!(
            files.len() > 5,
            "the census's sources were not found: {files:?}"
        );
        assert_eq!(
            spelled,
            ["crates/topo/src/census/curved.rs"],
            "curve_pair::meet spelled"
        );
    }
}

/// Review probes.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod review_probe {
    use core::f64::consts::{PI, TAU};
    use geom::{Curve3, Frame};
    use geom_brep::curve_pair::Span;
    use geom_core::{Band, Point3, Size, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The curve's own arcs as params; bare measured by param on the ellipse.
    #[test]
    fn ellipse_far_side() {
        for (major, minor) in [
            (1.0, 1.0),
            (1.0, 0.95),
            (1.0, 0.9),
            (1.0, 0.8),
            (1.0, 0.5),
            (1.0, 0.2),
            (1.0, 0.05),
        ] {
            let e: Curve3<f64> = Curve3::ellipse(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Size::fixture(major),
                Size::fixture(minor),
                Vec3::new(1.0, 0.0, 0.0),
            )
            .unwrap();
            let back = e.reversed();
            for past in [0.05, 0.3, 0.6] {
                let own = Span::new(&e, (0.0, PI + past));
                for (name, run) in [
                    ("fwd", Span::new(&e, (PI, TAU))),
                    ("back", Span::new(&back, (-TAU, -PI))),
                ] {
                    let r = [true, false].map(|b| {
                        base(b);
                        super::runs_cover((own, None), &[(run, None)], band())
                    });
                    println!(
                        "minor {minor} past {past} {name}: [slopes, places] {r:?}  (truth false)"
                    );
                }
            }
            // closed own, half run
            let own = Span::new(&e, (0.0, TAU));
            let r = [true, false].map(|b| {
                base(b);
                super::runs_cover((own, None), &[(Span::new(&e, (PI, TAU)), None)], band())
            });
            println!("minor {minor} closed, second half alone {r:?} (truth false)");
        }
        let _ = Frame::new(Point3::<f64>::origin(), Vec3::unit_z(), Vec3::unit_x());
        panic!("above");
    }

    fn base(on: bool) {
        super::PROBE_BASE.store(on, core::sync::atomic::Ordering::Relaxed);
    }

    fn spline(points: &[(f64, f64)], knots: Vec<f64>, deg: usize) -> Curve3<f64> {
        let points: Vec<_> = points
            .iter()
            .map(|&(x, y)| Point3::new(x, y, 0.0))
            .collect();
        let n = points.len();
        let knots = geom_core::spline::KnotVector::clamped(knots, deg).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, points, vec![1.0; n]).unwrap(),
        ))
    }

    /// A closed spline whose first `m` of parameter stays within `near` of its
    /// vertex, then goes round a drop `size` long: flat (tall small) or round.
    #[test]
    fn slow_start_closed() {
        let eps = Tol::witness().eps();
        for (size, near) in [
            (1.0, 1.0),
            (1.0, 2.0),
            (1.0, 1e3),
            (1000.0 * eps, 1.0),
            (30.0 * eps, 1.0),
            (30.0 * eps, 2.5),
            (15.0 * eps, 1.0),
        ] {
            for tall in [0.3, 1.0, 3.0] {
                for m in [0.55, 0.8] {
                    let h = near * eps;
                    let dir = |k: f64| (k * h * 2.0, -k * h * tall);
                    let c = spline(
                        &[
                            (0.0, 0.0),
                            dir(1.0 / 3.0),
                            dir(2.0 / 3.0),
                            dir(1.0),
                            (2.4 * size, -tall * size),
                            (2.4 * size, tall * size),
                            (0.0, 0.0),
                        ],
                        vec![0.0, 0.0, 0.0, 0.0, m, m, m, 1.0, 1.0, 1.0, 1.0],
                        3,
                    );
                    let q = m + (1.0 - m) * 0.5;
                    let own = Span::new(&c, (0.0, 1.0));
                    let second = Span::new(&c, (q, 1.0));
                    let first = Span::new(&c, (0.0, q));
                    let mut out = String::new();
                    for b in [true, false] {
                        base(b);
                        let short = |r: Result<bool, _>| match r {
                            Ok(b) => b.to_string(),
                            Err::<bool, super::AttemptEnd>(_) => "undecided".into(),
                        };
                        out += &format!(
                            " {}: 2nd half alone {} (truth false), both {} (truth true);",
                            if b { "slopes" } else { "places" },
                            short(super::runs_cover((own, None), &[(second, None)], band())),
                            short(super::runs_cover(
                                (own, None),
                                &[(second, None), (first, None)],
                                band()
                            ))
                        );
                    }
                    println!("size {size:e} near {near} tall {tall} m {m}:{out}");
                }
            }
        }
        base(false);
        panic!("above");
    }

    struct Rng(u64);
    impl Rng {
        fn u(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
        }
        fn n(&mut self, k: usize) -> usize {
            (self.u() * k as f64) as usize
        }
    }

    /// Parameters are places: every span is on one curve (a spline run's
    /// points are shifted by less than half ε).
    #[test]
    fn random_cover() {
        let eps = Tol::witness().eps();
        let mut r = Rng(11375);
        for (what, kinds) in [
            ("ellipse", 0),
            ("circle", 3),
            ("spline, open", 1),
            ("spline, closed", 2),
        ] {
            for size in [
                1.0,
                1e3 * eps,
                300.0 * eps,
                100.0 * eps,
                60.0 * eps,
                30.0 * eps,
                12.0 * eps,
            ] {
                // [covered, bare] x [slopes, places] x [true, false, undecided]
                let mut tally = [[[0u32; 3]; 2]; 2];
                let mut lost = 0;
                let mut newly = (0u32, 0.0f64, 0.0f64);
                let mut gained = 0u32;
                let mut shown = 0;
                for _ in 0..2000 {
                    let ratio = if kinds == 3 { 1.0 } else { 0.05 + 0.95 * r.u() };
                    let conic = kinds == 0 || kinds == 3;
                    let span = if conic { TAU } else { 1.0 };
                    let mut pts: Vec<(f64, f64)> = Vec::new();
                    if !conic {
                        let n = 5;
                        for k in 0..n {
                            let a = k as f64 / (n - 1) as f64;
                            pts.push(if kinds == 1 {
                                (size * (a + 0.3 * (r.u() - 0.5)), size * (r.u() - 0.5))
                            } else {
                                let t = a * TAU;
                                (
                                    size * t.cos() * (0.8 + 0.4 * r.u()),
                                    size * ratio * t.sin() * (0.8 + 0.4 * r.u()),
                                )
                            });
                        }
                        if kinds == 2 {
                            pts[4] = pts[0];
                        }
                    }
                    let inner = 0.02 + 0.96 * r.u();
                    let curve = |r: &mut Rng, shift: f64| {
                        if conic {
                            Curve3::ellipse(
                                Point3::origin(),
                                Vec3::new(0.0, 0.0, 1.0),
                                Size::fixture(size),
                                Size::fixture(size * ratio),
                                Vec3::new(1.0, 0.0, 0.0),
                            )
                            .unwrap()
                        } else {
                            let (dx, dy) = (shift * (r.u() - 0.5), shift * (r.u() - 0.5));
                            let p: Vec<_> = pts.iter().map(|&(x, y)| (x + dx, y + dy)).collect();
                            spline(&p, vec![0.0, 0.0, 0.0, 0.0, inner, 1.0, 1.0, 1.0, 1.0], 3)
                        }
                    };
                    let closed = kinds != 1;
                    let whole = kinds == 2 || (closed && r.n(4) == 0);
                    let (o0, o1) = if whole {
                        (0.0, span)
                    } else {
                        let a = r.u() * 0.3;
                        (
                            a * span,
                            (a + 0.3 + (0.7 - a.min(0.7)) * r.u() * 0.9) * span,
                        )
                    };
                    let own = curve(&mut r, 0.0);
                    // ends: own's two or places anywhere
                    let k = 1 + r.n(3);
                    let mut runs = Vec::new();
                    let mut cuts: Vec<f64> = (0..k + 1).map(|_| r.u() * span).collect();
                    cuts.push(o0);
                    cuts.push(o1);
                    for _ in 0..k {
                        let (a, b) = (cuts[r.n(cuts.len())], cuts[r.n(cuts.len())]);
                        let (a, b) = if conic {
                            if a < b { (a, b) } else { (a, b + span) }
                        } else {
                            (a.min(b), a.max(b))
                        };
                        if b - a > 0.02 * span && b - a < 0.999 * span {
                            runs.push((a, b, curve(&mut r, 0.5 * eps), r.n(2) == 0));
                        }
                    }
                    if runs.is_empty() {
                        continue;
                    }
                    // Truth, over a fine set of places: farthest bare run of length.
                    let steps = 4000;
                    let mut bare = 0.0f64;
                    let mut now = 0.0f64;
                    let mut last = own.eval(o0);
                    let mut len = 0.0;
                    for i in 0..=steps {
                        let t = o0 + (o1 - o0) * i as f64 / steps as f64;
                        let p = own.eval(t);
                        len += (p - last).norm();
                        let on = runs.iter().any(|&(a, b, _, _)| {
                            [0.0, span, -span].iter().any(|s| {
                                let s = if conic { *s } else { 0.0 };
                                a - 1e-9 <= t + s && t + s <= b + 1e-9
                            })
                        });
                        now = if on { 0.0 } else { now + (p - last).norm() };
                        bare = bare.max(now);
                        last = p;
                    }
                    let truth = if bare == 0.0 {
                        0
                    } else if bare > 20.0 * eps || bare > 0.2 * len {
                        1
                    } else {
                        continue;
                    };
                    if truth == 1 && bare <= 4.0 * eps {
                        continue;
                    }
                    let backs: Vec<_> = runs.iter().map(|(_, _, c, _)| c.reversed()).collect();
                    let held: Vec<_> = runs
                        .iter()
                        .zip(&backs)
                        .map(|((a, b, c, back), rev)| {
                            (
                                if *back {
                                    Span::new(rev, (-*b, -*a))
                                } else {
                                    Span::new(c, (*a, *b))
                                },
                                None,
                            )
                        })
                        .collect();
                    let read = |b: bool| {
                        base(b);
                        match super::runs_cover((Span::new(&own, (o0, o1)), None), &held, band()) {
                            Ok(true) => 0,
                            Ok(false) => 1,
                            Err(_) => 2,
                        }
                    };
                    let (s, p) = (read(true), read(false));
                    tally[truth][0][s] += 1;
                    tally[truth][1][p] += 1;
                    if s == 2 && p != 2 {
                        gained += 1;
                    }
                    if s != 2 && p == 2 {
                        let least = runs
                            .iter()
                            .map(|(a, b, c, _)| {
                                let mut l = 0.0;
                                let mut q = c.eval(*a);
                                for i in 1..=400 {
                                    let n = c.eval(a + (b - a) * f64::from(i) / 400.0);
                                    l += (n - q).norm();
                                    q = n;
                                }
                                l
                            })
                            .fold(len, f64::min);
                        newly = (
                            newly.0 + 1,
                            newly.1.max(len / eps),
                            newly.2.max(least / eps),
                        );
                    }
                    if truth == 0 && s == 0 && p != 0 {
                        lost += 1;
                    }
                    if truth == 0 && s == 0 && p != 0 && shown < 6 && size > 50.0 * eps {
                        shown += 1;
                        println!(
                            "   LOST ({p}): ratio {ratio:.3} own ({o0:.3},{o1:.3}) runs {:?}",
                            runs.iter().map(|x| (x.0, x.1, x.3)).collect::<Vec<_>>()
                        );
                    }
                    if truth == 1 && p == 0 && shown < 3 {
                        shown += 1;
                        println!(
                            "   WRONG COVERED (slopes said {s}): ratio {ratio:.3} own ({o0:.3},{o1:.3}) runs {:?} bare {bare:.3e} of {len:.3e}",
                            runs.iter().map(|x| (x.0, x.1, x.3)).collect::<Vec<_>>()
                        );
                    }
                }
                println!(
                    "{what}, size {size:e}: truly covered [cov,not,und] slopes {:?} places {:?} (lost {lost}; newly undecided {}, edge at most {:.1} eps, shortest of edge and runs at most {:.1} eps; newly decided {gained}); bare: slopes {:?} places {:?}",
                    tally[0][0], tally[0][1], newly.0, newly.1, newly.2, tally[1][0], tally[1][1]
                );
            }
        }
        base(false);
        panic!("above");
    }
}
