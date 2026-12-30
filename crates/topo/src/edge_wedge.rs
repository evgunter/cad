//! **An edge's wedge, read whole**: the one door from an edge to its
//! wedge's faces and walk ([`edge_wedge_walk`]), and the one composition
//! of its verdict ([`edge_wedge`]): the seam read by identity where the
//! two sides are one analytic surface record ([`one_surface_seam`]), else the
//! whole-edge fold over the walk levered at its faces' extent. What the
//! verdict demands the edge store is read off the same walk
//! ([`edge_wedge_description`]). Tier 3's check 4 reads its edges
//! through this composition, so what a constructor stores and what tier
//! 3 accepts are read from one verdict.

use geom_core::{Band, Decide};

use crate::wedge_reach::FacePoints;
use crate::{Body, EdgeKey};

/// **An edge's wedge walk** ([`geom_brep::WedgeWalk::along_edge`]): the
/// face of its `he_plus` as the plus face and of its `he_minus` as the
/// minus face, each with its `Face::sense` bit, and the interior stations
/// of its certified curve, whose increasing parameter is the way
/// `he_plus` walks it (`crate::entity`'s orientation section), with each
/// spline face's stored image of that curve on its chart
/// ([`geom_brep::WedgeWalk::on_charts`], [`Body::pcurve`]), where its
/// jet is read, and how far its chart's normal turns bounded over each
/// span through the scalar's lane ([`geom_brep::WedgeWalk::bounded_by`]). The one door from an edge to its wedge's faces
/// and walk, so no reader pairs a face order with a direction by hand
/// (`geom_brep::Convexity`'s convention). `None` where a record on the
/// way does not resolve, which tier 1 rules out. A spline face that
/// stores no row of the edge is walked on the pcurve derived for it at
/// rest ([`crate::pcurve_of`] at `band`), as every door from an edge to
/// its wedge walks it; one that derives none is walked with no image, and
/// the fold escalates at the image (`geom_brep::WedgeRung::Image`).
pub fn edge_wedge_walk<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Option<geom_brep::WedgeWalk<'_, T>> {
    walk_of(body, edge, band, is_arc_rim).map(|read| read.walk)
}

/// **[`edge_wedge_walk`] of an edge of a body under construction**, whose
/// rows its finish has yet to store: a spline face's derived image is
/// certified here, as that finish will certify it, so the contact reader
/// follows the edge along it. One that no certificate holds is walked as
/// [`edge_wedge_walk`] walks it.
pub(crate) fn edge_wedge_walk_certified<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Option<geom_brep::WedgeWalk<'_, T>> {
    walk_of(body, edge, band, |_| true).map(|read| read.walk)
}

/// The class of an edge of a body under construction, read off
/// [`edge_wedge_walk_certified`]'s walk at its faces' extent.
pub(crate) fn edge_wedge_certified<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Option<geom_brep::WedgeVerdict> {
    let read = walk_of(body, edge, band, |_| true)?;
    let points = FacePoints::of(body);
    let reach = points.edge(edge, band)?;
    let side = geom_core::k_stats::Role::Check;
    Some(fold_of(&read, reach.bounds(), band, side))
}

/// **A spline face's image of its half-edge's curve**, the one every
/// reader of a wedge beside a spline face reads it on (check 4, the wedge
/// doors here, the shared rim's `rim_image`): the stored pcurve row, else
/// the one derived for the half-edge at rest ([`crate::pcurve_of`]), so
/// two readers of one edge read one image. `None` where neither exists.
pub(crate) fn spline_image<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    half_edge: crate::HalfEdgeKey,
    band: Band,
) -> Option<geom_brep::Pcurve<T>> {
    held_image(body, half_edge, band).map(geom_brep::ChartImage::into_pcurve)
}

/// [`spline_image`] with its certificate, where the stored row or the
/// derivation has one.
fn held_image<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    half_edge: crate::HalfEdgeKey,
    band: Band,
) -> Option<geom_brep::ChartImage<T>> {
    body.pcurve(half_edge)
        .map(|row| geom_brep::ChartImage::Certified(row.clone()))
        .or_else(|| crate::pcurves::derived_pcurve_of(body, half_edge, band).ok())
}

/// Whether a body at rest certifies an image that no row of it holds: an
/// arc rim's ([`walk_of`]).
const fn is_arc_rim<T: geom_core::Real>(image: &geom_brep::Pcurve<T>) -> bool {
    matches!(image, geom_brep::Pcurve::IsoArc { .. })
}

/// An edge's walk with the sides it was built from.
struct EdgeRead<'a, T: Decide> {
    walk: geom_brep::WedgeWalk<'a, T>,
    sides: crate::readback::EdgeSides,
}

/// [`edge_wedge_walk`], keeping the sides. A spline face's image is the
/// edge's stored pcurve row on it, else the one derived for the half-edge
/// at rest ([`spline_image`]), certified here where `certifies` says.
fn walk_of<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
    certifies: impl Fn(&geom_brep::Pcurve<T>) -> bool,
) -> Option<EdgeRead<'_, T>> {
    let curve = body.edge(edge)?.certified()?;
    let sides = crate::readback::edge_sides(body, edge).ok()?;
    let side = |side: crate::readback::EdgeSide| {
        Some(geom_brep::SideFace {
            surface: body.get_surface(side.surface).ok()?,
            sense: body.get_face(side.face)?.sense,
        })
    };
    let (plus, minus) = (side(sides.plus)?, side(sides.minus)?);
    let (t0, t1) = curve.params();
    let image = |face: geom_brep::SideFace<'_, T>, side: crate::readback::EdgeSide| {
        face.surface.spline_chart()?;
        // The contact reader reads a row along an image a certificate
        // holds. An arc rim's is derived with its certificate, or stated by
        // the edge's description and certified here, so a rim with no
        // stored row is read whole as one with it is; so is every edge of a
        // body under construction. Without a certificate
        // the class is read at the stations and carried by the chart's turn
        // bound alone.
        let image = held_image(body, side.half_edge, band)?;
        let held = match &image {
            geom_brep::ChartImage::Certified(held) => Some(held.clone()),
            stated if certifies(stated.pcurve()) => geom_brep::PcurveCache::certify(
                stated.pcurve().clone(),
                t0,
                t1,
                curve.carrier(),
                face.surface,
                band,
            )
            .ok(),
            _ => None,
        };
        Some(held.map_or_else(
            || geom_brep::SideImage::derived(image.into_pcurve()),
            geom_brep::SideImage::of_edge,
        ))
    };
    let images = (image(plus, sides.plus), image(minus, sides.minus));
    let described = contact_described(
        curve,
        [
            (sides.plus.surface, plus.surface),
            (sides.minus.surface, minus.surface),
        ],
    );
    Some(EdgeRead {
        walk: geom_brep::WedgeWalk::along_edge(plus, minus, curve.carrier(), t0, t1)
            .on_charts(images.0, images.1)
            .bounded_by(T::nurbs_lane())
            .described_by(described),
        sides,
    })
}

/// **What a blend's band says of `curve`'s contact between `faces`**, its
/// two faces' surfaces, plus's first ([`geom_brep::DescribedContact`]):
/// `None` where the curve is no band's row, and where the face across no
/// longer lies on the support the band's description names.
fn contact_described<T: geom_core::Real>(
    curve: &geom_brep::EdgeCurve<T>,
    faces: [(crate::SurfaceKey, &geom::Surface<T>); 2],
) -> Option<geom_brep::DescribedContact<T>> {
    geom_brep::DescribedContact::read(curve.description().band_row()?, faces)
}

/// [`contact_described`] of `edge`, its curve and faces read off the body;
/// `None` too where they do not resolve.
pub(crate) fn contact_of<T: geom_core::Real>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Option<geom_brep::DescribedContact<T>> {
    let curve = body.edge(edge)?.certified()?;
    let (plus, minus) = crate::readback::edge_sides(body, edge).ok()?.surfaces();
    contact_described(
        curve,
        [
            (plus, body.get_surface(plus).ok()?),
            (minus, body.get_surface(minus).ok()?),
        ],
    )
}

/// **A seam read by identity**: an edge whose two sides lie on ONE
/// surface record with one sense is interior to that surface, which is
/// smooth and shares its own curvature there, so its wedge is the seam
/// with an under-determined bend — what the whole-edge fold reads at
/// `f64`, where the sagitta of a surface against itself is an exact zero
/// — and no margin is read for it. Keyed on the record, not on a value,
/// so it answers alike at every scalar: over a box the two evaluations
/// of one surface do not cancel, and the fold would read the zero as an
/// enclosure `[0, w]` in band (ONEHOME fork 259: a cylinder leaf taken
/// alone at `Sym`). `None` where the sides are two records or two
/// senses: the fold reads them. `None` too where the record is a spline
/// chart: a spline surface is smooth across its own domain only where its
/// chart closes G1 there, which neither tier 3 nor a wrap edge's
/// definition requires, so the fold reads that edge's two sides on the
/// chart ([`geom_brep::WedgeWalk::on_charts`]) like any other spline
/// edge, and a crease they agree on is a class only where the chart's
/// normal bound carries it across the spans
/// ([`geom_brep::WedgeWalk::bounded_by`]).
fn one_surface_seam<T: geom_core::Real>(
    body: &Body<T>,
    sides: crate::readback::EdgeSides,
) -> Option<geom_brep::WedgeVerdict> {
    let sense = |face| body.get_face(face).map(|f| f.sense);
    let surface = body.get_surface(sides.plus.surface).ok()?;
    (surface.spline_chart().is_none()
        && sides.plus.surface == sides.minus.surface
        && sense(sides.plus.face)? == sense(sides.minus.face)?)
    .then_some(geom_brep::WedgeVerdict::Seam {
        bend: geom_brep::Bend::UnderDetermined,
        margin: None,
    })
}

/// [`one_surface_seam`] of `edge`, its sides read off the body; `None`
/// too where they do not resolve.
pub(crate) fn one_surface_seam_of<T: geom_core::Real>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Option<geom_brep::WedgeVerdict> {
    one_surface_seam(body, crate::readback::edge_sides(body, edge).ok()?)
}

/// The one composition of an edge's verdict over its walk, levered at
/// `reach`.
fn verdict_of<T: Decide>(
    body: &Body<T>,
    read: &EdgeRead<'_, T>,
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
    side: geom_core::k_stats::Role,
) -> geom_brep::WedgeVerdict {
    one_surface_seam(body, read.sides).unwrap_or_else(|| fold_of(read, reach, band, side))
}

/// The whole-edge fold of an edge's walk, levered at `reach`: the arm
/// of [`verdict_of`] after the seam by identity.
fn fold_of<T: Decide>(
    read: &EdgeRead<'_, T>,
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
    side: geom_core::k_stats::Role,
) -> geom_brep::WedgeVerdict {
    geom_brep::edge_wedge_over_as(&read.walk, reach, band, side)
}

/// An edge's walk and what `compose` reads over it, levered at its
/// faces' extent ([`crate::edge_wedge_reach`]). `None` as
/// [`edge_wedge`].
fn levered<'a, T: crate::props::AtRestPolicy, V>(
    points: &FacePoints<'a, T>,
    edge: EdgeKey,
    band: Band,
    compose: impl FnOnce(&EdgeRead<'a, T>, geom_brep::ReachBounds<'_, T>) -> V,
) -> Option<(EdgeRead<'a, T>, V)> {
    let body = points.body();
    let read = walk_of(body, edge, band, is_arc_rim)?;
    let reach_read = points.edge(edge, band)?;
    let read_over = compose(&read, reach_read.bounds());
    Some((read, read_over))
}

/// **An edge's wedge** (module docs), levered at its faces' extent
/// ([`crate::edge_wedge_reach`]), read by a reader that reads its side
/// (its sign and end recorded as choices). `None` where the edge carries no
/// certified curve, a record on the way does not resolve, or a face of
/// the edge has no surface yet.
#[must_use]
pub fn edge_wedge<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Option<geom_brep::WedgeVerdict> {
    levered(&FacePoints::of(body), edge, band, |read, reach| {
        verdict_of(body, read, reach, band, geom_core::k_stats::Role::Choice)
    })
    .map(|(_, verdict)| verdict)
}

/// **What tier 3 asks of an edge's wedge** ([`edge_at_rest`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum EdgeAtRest {
    /// The wedge, as [`edge_wedge`] reads it.
    Read(geom_brep::WedgeVerdict),
    /// The faces part along the whole edge
    /// ([`geom_brep::WedgeWalk::parts`]), and whether they meet at a
    /// crease or a tangency is undecided.
    Open(geom_brep::Parts),
}

/// **An edge at rest**, levered at a `reach` the caller has read for the
/// edge already (check 4 reads every edge's once): its [`edge_wedge`],
/// or, where the class is undecided
/// ([`geom_brep::WedgeVerdict::is_undecided`]) and the faces part along
/// the whole edge, [`EdgeAtRest::Open`]. Of two analytic faces that is asked
/// too where the stations read the class and the whole edge does not; an edge
/// that is not read to part there stays unread, as beside a spline face
/// ([`geom_brep::WedgeRung::Span`]). A cusp or a slit is
/// asked besides whether what is between its faces is thick
/// ([`geom_brep::WedgeWalk::end_is_thick`]): that they are tangent says nothing
/// of it. A class or sign that changes along the edge is decided on both sides
/// of the change, and refuses, whether the stations read past the change or one
/// lands on it ([`geom_brep::WedgeWalk::stations_differ`]).
///
/// Where the edge is open nothing rests on the class, so what the fold
/// escalated is superseded.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: an open edge's undecided class decides nothing of the body"
)]
pub(crate) fn edge_at_rest<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
) -> Option<EdgeAtRest> {
    use geom_core::k_stats::{Role, sealed};
    let read = walk_of(body, edge, band, is_arc_rim)?;
    // Between two analytic faces, a class that the stations read and the whole
    // edge does not.
    let analytic = [read.sides.plus, read.sides.minus].iter().all(|side| {
        body.get_surface(side.surface)
            .is_ok_and(|surface| surface.spline_chart().is_none())
    });
    let between_stations = |verdict: &geom_brep::WedgeVerdict| {
        analytic
            && matches!(verdict, geom_brep::WedgeVerdict::InBand(stop)
                if stop.rung() == geom_brep::WedgeRung::Span)
    };
    let verdict = sealed(|| verdict_of(body, &read, reach, band, Role::Choice));
    let open = if verdict.look().is_undecided() || between_stations(verdict.look()) {
        sealed(|| {
            read.walk
                .parts(reach, band)
                .filter(|_| !read.walk.stations_differ(reach, band))
        })
        .superseded()
    } else {
        None
    };
    let verdict = verdict.splice_where(|_| open.is_none());
    Some(match (open, verdict) {
        (Some(parts), _) => EdgeAtRest::Open(parts),
        (None, geom_brep::WedgeVerdict::End { end, .. }) => {
            EdgeAtRest::Read(match read.walk.end_is_thick(end, reach, band) {
                Ok(()) => verdict,
                Err(thin) => geom_brep::WedgeVerdict::InBand(thin),
            })
        }
        (None, verdict) => EdgeAtRest::Read(verdict),
    })
}

/// **Whether an edge's two faces run on to opposite sides of it**, along
/// all of it ([`geom_brep::WedgeWalk::runs_on`]), levered at their extent.
/// `false` where they do not, are not read to, or the edge has no wedge. It
/// is asked to choose a description, so what it reads is superseded.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: faces not read to run on are asked their wedge"
)]
pub fn edge_faces_run_on<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> bool {
    geom_core::k_stats::sealed(|| {
        levered(&FacePoints::of(body), edge, band, |read, reach| {
            read.walk.runs_on(reach, band)
        })
    })
    .superseded()
    .is_some_and(|(_, runs_on)| runs_on)
}

/// **Whether an edge's two faces part along all of it**
/// ([`geom_brep::WedgeWalk::parts`]), whether or not they are read to meet at
/// a crease or a tangency: tier 3 then asks nothing more of the edge.
/// `false` where they do not, are not read to, or the edge has no wedge. It
/// is asked to choose a description, so what it reads is superseded.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: faces not read to part are asked their wedge"
)]
pub fn edge_faces_part<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> bool {
    geom_core::k_stats::sealed(|| {
        levered(&FacePoints::of(body), edge, band, |read, reach| {
            read.walk.parts(reach, band).is_some()
        })
    })
    .superseded()
    .is_some_and(|(_, part)| part)
}

/// **Whether an edge's two surfaces touch along it**: it states a tangency
/// (`TangentIntersection`), or a shared row, which states nothing of how its
/// walls meet, and its whole wedge reads smooth. `false` for a row whose
/// class is undecided: a reader that takes the edge for tangent has a
/// tangency of its own to certify.
pub(crate) fn states_or_reads_tangent<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> bool {
    use geom_brep::{EdgeDescription, WedgeClass};
    let Some(curve) = body.edge(edge).and_then(crate::live::EdgeView::certified) else {
        return false;
    };
    let stated = matches!(
        curve.description(),
        EdgeDescription::TangentIntersection { .. }
    );
    stated
        || curve.description().shared_row().is_some()
            && matches!(
                edge_wedge_fold_class(body, edge, band),
                Some(WedgeClass::Seam { .. } | WedgeClass::End { .. })
            )
}

/// **Whether `edge`'s two faces touch along all of it**
/// ([`geom_brep::touches_throughout`]), levered at their extent; `false`
/// where [`edge_wedge`] is `None`.
///
/// # Errors
///
/// The wedge's margin in the band, where nothing settles it.
pub(crate) fn touches_throughout<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Result<bool, geom_core::Indeterminate> {
    levered(&FacePoints::of(body), edge, band, |read, reach| {
        geom_brep::touches_throughout(&read.walk, reach, band)
    })
    .map_or(Ok(false), |(_, touches)| touches.map_err(|e| e.diag()))
}

/// Which way the corner of `edge` turns beside its `end`
/// ([`geom_brep::WedgeWalk::turn_beside`]), as [`edge_end_stands`] reads.
pub(crate) fn edge_turn_beside<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (edge, end): (EdgeKey, geom_brep::EdgeEnd),
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
) -> Option<geom_brep::Convexity> {
    walk_of(body, edge, band, is_arc_rim)?
        .walk
        .turn_beside(end, reach, band)
}

/// How the faces of `edge` stand at the first place inside it where its
/// corner is decided to turn with them not flat, whatever another turn
/// leaves undecided; `None` where there is none
/// ([`geom_brep::WedgeWalk::each_change`]).
pub(crate) fn edge_folds<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
) -> Option<geom_brep::ChangeKind> {
    let changes = walk_of(body, edge, band, is_arc_rim)?
        .walk
        .each_change(reach, band)?
        .ok()?;
    let mut kinds = changes.into_iter().flatten().map(|change| change.kind);
    kinds.find(|&kind| kind != geom_brep::ChangeKind::Flat)
}

/// How the faces of `edge` stand at its `end`
/// ([`geom_brep::WedgeWalk::stands_at`]), read over the walk check 4
/// reads and at the `reach` it read; `None` where no reader forms both
/// normals there, or a record on the way does not resolve.
pub(crate) fn edge_end_stands<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (edge, end): (EdgeKey, geom_brep::EdgeEnd),
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
) -> Option<Result<geom_brep::ChangeKind, geom_brep::WedgeEscalation>> {
    walk_of(body, edge, band, is_arc_rim)?
        .walk
        .stands_at(end, reach, band)
}

/// The fold of [`edge_wedge`]'s composition alone, its class
/// ([`geom_brep::WedgeClass`]) read with its sign and end recorded as
/// checks: for a reader that has taken the seam by identity
/// ([`one_surface_seam_of`]) and read what the edge stores before it
/// falls back to the fold (a loop's joint, [`crate::face_loop_joints`]).
pub(crate) fn edge_wedge_fold_class<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Option<geom_brep::WedgeClass> {
    levered(&FacePoints::of(body), edge, band, |read, reach| {
        geom_brep::WedgeClass::from(fold_of(read, reach, band, geom_core::k_stats::Role::Check))
    })
    .map(|(_, class)| class)
}

/// **What an edge's wedge demands it store**
/// ([`geom_brep::WedgeWalk::description`]): its [`edge_wedge`] over its
/// two faces' surface records, read off the walk the verdict was read
/// over. A constructor that wrote the edge restates it with this. `None`
/// as [`edge_wedge`].
///
/// An intersection states that its two surfaces determine the curve they cross
/// in, and not that they make a crease. So where the faces part and their
/// class is undecided it is asked that alone, at the reach
/// ([`geom_brep::ReachBounds::alone`]), as its certificate asks it.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: a class left undecided is read again without the run"
)]
pub fn edge_wedge_description<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Option<Result<geom_brep::MustCarryDescription<T>, geom_brep::WedgeRefusal>> {
    use geom_core::k_stats::{Role, sealed};
    let points = FacePoints::of(body);
    let demanded = sealed(|| edge_wedge_read(&points, edge, band));
    let undecided = matches!(
        demanded.look(),
        Some((_, Err(geom_brep::WedgeRefusal::InBand(_))))
    );
    let determined = (undecided && edge_faces_part(body, edge, band))
        .then(|| {
            let crosses = |read: &Option<(EdgeRead<'_, T>, geom_brep::WedgeVerdict)>| {
                matches!(read, Some((_, geom_brep::WedgeVerdict::Crease { .. })))
            };
            let read = sealed(|| {
                levered(&points, edge, band, |read, reach| {
                    verdict_of(body, read, reach.alone(), band, Role::Check)
                })
            })
            .splice_where(crosses);
            crosses(&read).then_some(read).flatten()
        })
        .flatten();
    let demanded = demanded.splice_where(|_| determined.is_none());
    let Some((read, verdict)) = determined else {
        return demanded.map(|(_, description)| description);
    };
    let pair = geom_brep::SurfacePair::new(read.sides.plus.surface, read.sides.minus.surface);
    Some(
        read.walk
            .description(geom_brep::WedgeClass::from(verdict), pair),
    )
}

/// [`edge_wedge`] with what it demands the edge store
/// ([`edge_wedge_description`]), both off one walk. What an edge stores
/// is its class's, the same for a crease of either turn and an end of
/// either side, so this reader records its sign and end as checks and
/// hands back the class alone ([`geom_brep::WedgeClass`]). The faces'
/// extent is read through `points`, which a pass over several edges
/// shares.
pub(crate) fn edge_wedge_read<T: crate::props::AtRestPolicy>(
    points: &FacePoints<'_, T>,
    edge: EdgeKey,
    band: Band,
) -> Option<(
    geom_brep::WedgeClass,
    Result<geom_brep::MustCarryDescription<T>, geom_brep::WedgeRefusal>,
)> {
    let body = points.body();
    let (read, verdict) = levered(points, edge, band, |read, reach| {
        verdict_of(body, read, reach, band, geom_core::k_stats::Role::Check)
    })?;
    let pair = geom_brep::SurfacePair::new(read.sides.plus.surface, read.sides.minus.surface);
    let class = geom_brep::WedgeClass::from(verdict);
    Some((class, read.walk.description(class, pair)))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol};

    use crate::Body;
    use crate::euler::{FaceSurface, MevSite};

    /// **An edge whose crease changes sign inside the band is not open**: a
    /// tube lying askew under a plane leans one way before the middle of
    /// the edge and the other way after it, and the middle station reads in
    /// the band. The faces run on all along, and what is decided on both
    /// sides of the change still refuses.
    #[test]
    fn a_change_of_sign_in_the_band_is_read_and_not_open() {
        use geom_core::Vec3;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let start = 6.0 * band.zero() - 0.5;
        let corners = [
            (start, 0.0),
            (start + 1.0, 0.0),
            (start + 1.0, 1.0),
            (start, 1.0),
        ];
        let prism = crate::test_support_fixtures::prism::<f64>(&corners, 1.0, tol);
        let mut body = prism.body;
        let walls = [prism.bottom_face, prism.side_faces[0]];
        let edge = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                walls
                    .iter()
                    .all(|f| crate::edge_faces(&body, e).contains(f))
            })
            .unwrap();
        let floor = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let askew = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, -1.0),
                Vec3::new(1.0, 1.0, 0.0).normalize(),
                Vec3::unit_z(),
            ),
            radius: geom::Radius::fixture(1.0, tol),
        };
        for (face, surface) in walls.into_iter().zip([floor, askew]) {
            assert_eq!(
                body.face(face).unwrap().sense(),
                geom_brep::FaceSense::ALONG
            );
            let key = body.get_face(face).unwrap().surface;
            assert!(body.describe_slot_for_tests(key, surface));
        }
        assert!(super::edge_faces_part(&body, edge, band));
        let points = super::FacePoints::of(&body);
        let reach = points.edge(edge, band).unwrap();
        let read = super::edge_at_rest(&body, edge, reach.bounds(), band).unwrap();
        assert!(
            matches!(read, super::EdgeAtRest::Read(v) if v.is_undecided()),
            "{read:?}"
        );
    }

    /// **A spline face's wrap edge is read by the fold, not by
    /// identity.** A closed spline tube whose chart closes at a corner
    /// (its `u` control polygon turns at `P0 = P3`) carries a wrap edge
    /// up its closing column, both halves on the one face: one surface
    /// record, one sense. The identity seam would read it a smooth
    /// `Seam`; the fold reads its two sides on the chart, where they meet
    /// at the corner the chart closes at. The wall's one loop runs out along
    /// the edge and back, so no run is read for the corner to part over, and
    /// the fold stops there.
    #[test]
    fn a_spline_wrap_edge_reaches_the_fold() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = Body::<f64>::new();
        let (p0, p1) = (Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0));
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ring = [(1.0, 0.0), (0.0, 1.5), (-1.5, 0.0), (1.0, 0.0)];
        let control: Vec<_> = ring
            .iter()
            .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
            .collect();
        let weights = vec![1.0; control.len()];
        let tube = geom::NurbsSurface::new(ku, kv, control, weights).unwrap();
        let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).unwrap();
        let wall = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: geom::Surface::Nurbs(std::sync::Arc::new(tube)),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        let edge = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p1,
                geom_brep::EdgeCurveSpec {
                    // The closing column `u = 0`, stated: a wrap edge's
                    // image is derived on analytic charts alone.
                    description: geom_brep::EdgeDescriptionSpec::Chart {
                        surface: wall,
                        image: Some(Box::new(geom_brep::Pcurve::IsoLine {
                            line: geom_brep::ChartLine::column(0.0),
                            at0: 0.0,
                            rate: 1.0,
                        })),
                        wrap: true,
                        declared: None,
                    },
                    carrier: geom_brep::StatedCurve::new(geom::Curve3::line(
                        p0,
                        geom_core::UnitVec3::exact_z(),
                    )),
                    param_start: 0.0,
                    param_end: 1.0,
                },
                tol,
            )
            .unwrap()
            .edge;
        let sides = crate::readback::edge_sides(&body, edge).unwrap();
        assert_eq!(
            sides.plus.face, sides.minus.face,
            "both halves bound the wall"
        );
        assert_eq!(
            super::one_surface_seam(&body, sides),
            None,
            "no seam by identity"
        );
        let verdict = super::edge_wedge(&body, edge, band).expect("the edge is read");
        assert!(
            matches!(
                verdict,
                geom_brep::WedgeVerdict::InBand(stop)
                    if stop.wants() == Some(geom_brep::WedgeWant::Run)
            ),
            "the fold reads the wrap edge's corner: {verdict:?}"
        );
    }
}
