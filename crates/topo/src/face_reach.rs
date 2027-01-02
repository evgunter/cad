//! **How far a face reaches from one of its vertices**: the lever arm a
//! reading over a face divides its angular residuals by ([`face_extent`]),
//! its cover's far distance ([`crate::cover::face_reach_from`]). The
//! reaches along an axis and against a cone's axis are the cover's too
//! ([`crate::cover::axial_range`], [`crate::cover::cone_region_reach`]).
//! A face as its region, with the points known on it, is
//! [`face_region`]; that region with the points of its carrier decided
//! to lie in the face known on it, read where a pair's boundaries leave
//! it in band, is [`face_region_inside`]. A point of a cone's face on a
//! ruling out of its apex, decided to lie in the face, is
//! [`inside_on_ruling`].

use std::sync::Arc;

use geom::Curve3;
use geom_brep::Reach;
use geom_core::{Band, Decide, Lever, Point3, UnitVec3, Vec3};

use crate::body::Body;
use crate::entity::{EntityId, FaceKey, VertexKey};
use crate::live::{BoundaryMember, Proven};

/// The face-extent lever arm for the coplanarity/sense predicates: the
/// farthest any point of the face stands from the base vertex, its
/// cover's far distance ([`crate::cover::face_reach_from`]), the largest
/// displacement a normal-angle error can induce across this face (D4
/// ¶1's "face extent" arm, computed, named).
///
/// The arm must be an OVER-estimate of that displacement: it divides
/// out of the caller's angular residuals ([`Margin::levered`]), so an
/// under-claimed arm shrinks the margin and makes a face that is not
/// parallel to the split plane likelier to decide `Zero`: a wrong
/// answer, not a loud one. A face with no cover has no arm, and is
/// refused ([`UncoveredFace`]): a ruled face whose outer loop is a lone
/// vertex, whose locus is unbounded, or one whose boundary holds an edge
/// with a curve and no cover. Null scaffolding on the boundary is no
/// bound and is passed over ([`crate::cover::face_reach_from`]).
///
/// [`Margin::levered`]: geom_core::Margin::levered
pub(crate) fn face_extent<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    vertex: VertexKey,
    face: FaceKey,
    band: Band,
) -> Result<Lever<T>, UncoveredFace> {
    // cover-reader: two-sided — a face's reach from a vertex levers the split's coplanarity and sense residuals: Zero grants parallel to the split plane and nonzero a side, so an under-claim decides Zero wrongly (the docs' named risk) and an over-claim decides a side for a face the true extent holds in band
    crate::cover::face_reach_from(body, face, body.resolve_vertex_point(vertex, Proven), band)
        .map_err(|why| UncoveredFace { face, why })
}

/// **`face`'s region with the points of its carrier decided to lie in
/// it known on it** ([`Reach::with_inside`]): `region`, the face's
/// region as [`face_region`] reads it, and each of the face's candidates
/// ([`inside_candidates`]) the placement door decides in the face
/// ([`crate::contain::face_placement_passed`] under
/// [`crate::CarrierPairRead::InsidePoint`]), with how it was
/// placed. Read only where a pair's boundary points leave the pair in
/// band. The token such a point is held as ([`geom_brep::InsidePoint`])
/// is minted here and read only here: it does not leave this function.
/// No candidate is decided in where the face is too thin or degenerate
/// for the placement door, or its carrier has no closed foot; the
/// region is then returned with none known ([`Inside::known`] false).
///
/// # Errors
///
/// [`geom_brep::InsideRefused`]: a point decided in the face that stands
/// past the band off its cover (two readings of one face that disagree),
/// or one that, or whose gap, is not a number. A gap the band does not
/// decide past it hulls the region with the point.
///
/// # Panics
///
/// Where `face` or a link of its boundary does not resolve: the face's
/// region read them first ([`face_region`]).
pub(crate) fn face_region_inside<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    region: &Arc<Reach<T>>,
    band: Band,
) -> Result<Inside<T>, geom_brep::InsideRefused<T>> {
    let points = inside_points(body, face, band);
    if points.is_empty() {
        return Ok(Inside {
            region: Arc::clone(region),
            known: false,
        });
    }
    let region = region.with_inside(&points, band)?;
    Ok(Inside {
        region: Arc::new(region),
        known: true,
    })
}

/// A face's region with its inside points known on it
/// ([`face_region_inside`]).
#[derive(Clone, Debug)]
pub(crate) struct Inside<T: geom_core::Real> {
    /// The region, with every point decided inside the face known on it.
    pub(crate) region: Arc<Reach<T>>,
    /// Whether any point inside the face is known.
    pub(crate) known: bool,
}

/// The points of `face`'s carrier decided to lie in the face, among its
/// candidates ([`inside_candidates`]), each minted with how it was placed
/// ([`face_region_inside`]).
fn inside_points<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Vec<geom_brep::InsidePoint<T>> {
    let Ok(surface) = body.proven_face(face).surface() else {
        return Vec::new();
    };
    inside_candidates(body, face, surface, band)
        .into_iter()
        .filter_map(|q| inside_point(body, face, q, band))
        .collect()
}

/// **`q`, minted as a point inside `face`**, where the placement door
/// decides it in the face ([`crate::contain::face_placement_passed`],
/// under [`crate::CarrierPairRead::InsidePoint`]): a plane's point
/// with the margin that decided it on the plane, a curved face's with
/// none. `None` for every other placement and for a refusal: nothing is
/// known there. The boundary pass answers only a point on the boundary,
/// so an `In` from it is not a placement this reads.
fn inside_point<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
) -> Option<geom_brep::InsidePoint<T>> {
    use crate::contain::{CurvedPlacement, FaceContainment, PlacementPass};
    let read = crate::contain::face_placement_passed(
        body,
        face,
        q,
        band,
        crate::CarrierPairRead::InsidePoint,
    )
    .ok()?;
    let (placed, margin) = match (read.at, read.pass) {
        (CurvedPlacement::Trim(Some(FaceContainment::In)), PlacementPass::Plane(margin)) => {
            (geom_brep::Placed::PlaneTrim, Some(margin))
        }
        (CurvedPlacement::Trim(Some(FaceContainment::In)), PlacementPass::CurvedInterior) => {
            (geom_brep::Placed::CurvedInterior, None)
        }
        _ => return None,
    };
    #[expect(
        clippy::disallowed_methods,
        reason = "known-point: the placement door decided `q` in the face (`Trim(Some(In))`), on its plane first where it is a plane: what places it shows it lies there"
    )]
    let point = geom_brep::InsidePoint::placed(q, placed, margin);
    Some(point)
}

/// **The stretch of a ruling out of `vertex` that lies in `face`**, a
/// cylinder's or a cone's, by a point on it decided to lie in the face by
/// the placement door ([`inside_point`]): `ruling` is the unit direction
/// of it out of the vertex, which may be the cone's apex, and `normal` the
/// face's along it.
///
/// **The candidate is read, not guessed.** The ruling leaves the face
/// where the face's boundary meets it, so half of the way to the nearest
/// such place is on the ruling inside the face, whatever the shape of the
/// rim and whatever holes the ruling crosses. That distance is read from
/// below over the boundary's pieces: a piece counts unless it stands clear
/// of the ruling by more than the band, to one side of it, off the wall's
/// tangent plane there, or behind the vertex, so one more only brings the
/// candidate nearer the vertex.
///
/// An edge out of the vertex itself is passed over where it meets the
/// ruling there alone or runs along it: a straight one, which is another
/// ruling or this one, and a circle or an ellipse, the wall's section by a
/// plane, which meets a ruling it does not hold once. A hyperbola or a
/// parabola out of the vertex is not passed over: it leaves the length
/// unknown (`None`), and a cut that needs it refuses.
///
/// No boundary meets the ruling before that place, so where the candidate
/// is in the face, all of the ruling up to there is.
///
/// `None` where the boundary meets the plane nowhere, or where the door
/// does not decide the candidate in the face.
pub(crate) fn inside_on_ruling<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    vertex: VertexKey,
    (ruling, normal): (UnitVec3<T>, Vec3<T>),
    band: Band,
) -> Option<OnRuling<T>> {
    let dir = ruling;
    let ruling = dir.get();
    let across = ruling.cross(normal);
    let at = body.resolve_vertex_point(vertex, Proven);
    // The nearest place found so far.
    let mut nearest: Option<T> = None;
    for member in body.proven_face(face).boundary() {
        // loop-discard: audited — a lone vertex bounds no stretch of the ruling, since the face
        // goes on past it; a candidate on it is on the boundary, and the placement door below,
        // whose boundary pass reads the lone vertices too, does not decide it in
        let BoundaryMember::Edge { he, half, edge } = member else {
            continue;
        };
        let Some(curve) = edge.certified() else {
            continue;
        };
        let ends = [half.start, body.proven_half_edge_end(he)];
        let meets_once = !curve.carrier().is_curved()
            || matches!(curve.carrier(), Curve3::Circle(_) | Curve3::Ellipse(_));
        if ends.contains(&vertex) && meets_once {
            continue;
        }
        let (_, pieces) = geom_brep::span_pieced(curve.carrier(), curve.params());
        let near = pieces.nearest_from(&geom::cover::Site::Point(at));
        let ranges = pieces
            .range_along(at, across)
            .into_iter()
            .zip(pieces.range_along(at, normal))
            .zip(pieces.range_along(at, ruling));
        for (near, ranges) in near.into_iter().zip(ranges) {
            let meets = match (near, ranges) {
                (Some(near), ((Some(across), Some(off)), Some((_, ahead)))) => {
                    let clear = |(lo, hi): (T, T)| lo.max(-hi);
                    let gap = clear(across).max(clear(off)).max(-ahead);
                    if (gap - band.escalate_width().at::<T>()).structure_positive() {
                        continue;
                    }
                    near
                }
                // A piece nothing covers may be anywhere.
                _ => T::zero(),
            };
            nearest = Some(nearest.map_or(meets, |n| n.min(meets)));
        }
    }
    let nearest = nearest?;
    if !nearest.structure_positive() {
        return None;
    }
    let candidate = at + ruling * (nearest * T::from_f64(0.5));
    inside_point(body, face, candidate, band).map(|p| OnRuling {
        point: p.point(),
        run: geom_brep::edge_extent_inf(
            &Curve3::Line(geom::Line { origin: at, dir }),
            T::zero(),
            nearest,
        ),
    })
}

/// **A stretch of a ruling out of a vertex, known to lie in its face.**
#[derive(Clone, Copy, Debug)]
pub(crate) struct OnRuling<T: geom_core::Real> {
    /// A point of the face on it.
    pub point: Point3<T>,
    /// How far it runs from the vertex, read off its carrier: the straight
    /// edge along it, or the ruling's own line.
    pub run: Lever<T>,
}

impl<T: geom_core::Real> OnRuling<T> {
    /// The stretch along a straight edge of the face out of the vertex,
    /// whose far end is `end`.
    pub(crate) fn of_edge(end: Point3<T>, carrier: &Curve3<T>, (t0, t1): (T, T)) -> Self
    where
        T: geom_brep::ScalarLanes,
    {
        Self {
            point: end,
            run: geom_brep::edge_extent_inf(carrier, t0, t1),
        }
    }
}

/// **The points decided inside `face`, as points** ([`face_region_inside`]'s
/// candidates decided in): for rows that check them by a reader of their
/// own, the token staying here.
#[cfg(test)]
pub(crate) fn inside_points_of<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Vec<(Point3<T>, geom_brep::Placed)> {
    inside_points(body, face, band)
        .iter()
        .map(|p| (p.point(), p.how()))
        .collect()
}

/// **Whether `q` is minted as a point inside `face`**
/// ([`inside_point`]), and how it was placed, for rows.
#[cfg(test)]
pub(crate) fn mints_inside<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
) -> Option<geom_brep::Placed> {
    inside_point(body, face, q, band).map(|p| p.how())
}

/// The face's boundary vertex positions (outer loop then rings; an
/// empty loop contributes its lone vertex): points known to lie on the
/// face. `None` where `face`, the caller's key, does not resolve.
///
/// Every hop past the face is a link (its loops, their walks, each
/// member's edge, start vertex and its point, a lone vertex's point; a null strut's half-edges walk
/// like any other), and a miss panics (on an at-rest body by tier 1,
/// mid-operation by [`crate::live::OPERATORS_KEEP_LINKS`]).
pub(crate) fn face_witnesses<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<Vec<Point3<T>>> {
    let f = body.face(face)?;
    Some(
        f.boundary()
            .map(|member| match member {
                BoundaryMember::Isolated { point, .. } => point,
                BoundaryMember::Edge { he, half, .. } => {
                    body.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start")
                }
            })
            .collect(),
    )
}

/// **Where a point inside `face` is looked for**: the middle of its
/// chart window, then a step across each boundary edge's middle into
/// either side of it, each put on the carrier. The step is a quarter of
/// the edge's chord, or of the chord to its middle where that is longer
/// (an edge that closes). A plane's chart window is its boundary's
/// window in the plane's frame; a curved face's is its bounded chart
/// window ([`crate::cover::bounded_chart_window`]), none where that has
/// none. A carrier with no closed foot ([`geom::Surface::foot`]) has no
/// step either. Candidates only: the placement door decides each.
fn inside_candidates<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    band: Band,
) -> Vec<Point3<T>> {
    let f = body.proven_face(face);
    let edges: Vec<_> = f
        .boundary()
        .filter_map(|member| match member {
            BoundaryMember::Edge { edge, .. } => {
                edge.certified().map(|c| (c.carrier().clone(), c.params()))
            }
            BoundaryMember::Isolated { .. } => None,
        })
        .collect();
    let mut out = Vec::new();
    // The boundary's chart window: each channel the face's chart window
    // reads (which holds a periodic channel's turn), else the box of its
    // boundary points' chart coordinates (the plane's own frame on a
    // plane).
    let half = T::from_f64(0.5);
    let mut uv: Option<(T, T, T, T)> = None;
    let vertices = face_witnesses(body, face).unwrap_or_default();
    let boundary =
        vertices
            .into_iter()
            .chain(edges.iter().flat_map(|(c, (t0, t1))| {
                [*t0, geom_core::mid_param(*t0, *t1), *t1].map(|t| c.eval(t))
            }));
    for p in boundary {
        let at = match *surface {
            geom::Surface::Plane { frame } => {
                let d = p - frame.origin();
                Some((d.dot(frame.u_ref()), d.dot(frame.v_ref())))
            }
            _ => surface
                .chart_point(p, band)
                .ok()
                .map(|at| (at.uv.x, at.uv.y)),
        };
        let Some((a, b)) = at else { continue };
        uv = Some(uv.map_or((a, a, b, b), |(a0, a1, b0, b1)| {
            (a0.min(a), a1.max(a), b0.min(b), b1.max(b))
        }));
    }
    let window = match surface {
        geom::Surface::Plane { .. } => None,
        // cover-reader: examines — a curved face's chart window, whose middle is only a candidate for a point inside the face: the placement door decides each candidate, so a looser window moves the candidate and at worst leaves it outside the face, where no point is minted
        _ => crate::cover::bounded_chart_window(
            body,
            face,
            crate::cover::RowAllowance::decided_within(band.zero_width()),
        ),
    };
    let middle = uv.map(|(a0, a1, b0, b1)| {
        let mid = |w: Option<geom::cover::ParamWindow<T>>, lo: T, hi: T| {
            w.map_or((lo + hi) * half, |w| (w.lo + w.hi) * half)
        };
        let u = mid(
            window.as_ref().and_then(|w| w.u.map(|u| u.turn.window())),
            a0,
            a1,
        );
        let v = mid(
            window
                .as_ref()
                .and_then(|w| w.v.map(crate::cover::TurnWindow::window)),
            b0,
            b1,
        );
        surface.eval(u, v)
    });
    out.extend(middle);
    for (c, (t0, t1)) in &edges {
        let tm = geom_core::mid_param(*t0, *t1);
        let m = c.eval(tm);
        let normal = match *surface {
            geom::Surface::Plane { frame } => Some(frame.axis()),
            _ => surface
                .chart_point(m, band)
                .ok()
                .map(|at| surface.normal(at.uv.x, at.uv.y)),
        };
        let Some(normal) = normal else { continue };
        let Ok((across, _)) = normal.cross(c.deriv(tm)).checked_direction() else {
            continue;
        };
        let chord = (c.eval(*t1) - c.eval(*t0)).norm();
        let to_middle = (m - c.eval(*t0)).norm();
        let step = chord.max(to_middle) * T::from_f64(0.25);
        for side in [step, -step] {
            out.extend(surface.foot(m + across * side));
        }
    }
    out
}

/// [`face_extent`]'s refusal: `face` has no cover, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UncoveredFace {
    pub(crate) face: FaceKey,
    pub(crate) why: crate::cover::FaceUncovered,
}

/// **A face as its region** ([`geom_brep::Reach::of_face_region`]): its
/// cover ([`crate::cover::face_cover`]) with the points known on it,
/// each vertex of its boundary and each boundary edge's carrier at its
/// span's ends and middle. Null scaffolding holds no carrier and places
/// no edge point; its vertices are points of the face.
///
/// # Errors
///
/// [`FaceRegionUnread::Uncovered`] as [`face_extent`];
/// [`FaceRegionUnread::NotAPoint`] where a point it would place is not
/// a finite number.
pub(crate) fn face_region<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Arc<Reach<T>>, FaceRegionUnread> {
    // cover-reader: refuses — the cover bounds the All door's range of
    // the stand-off over the face: a looser cover widens the range, which
    // can only turn an every-point claim into an in-band refusal; the
    // Some door reads the points known on the face, not the cover
    region_of_cover(body, face, crate::cover::face_cover(body, face, band))
}

/// [`face_region`] with `cover`, what [`crate::cover::face_cover`] reads of
/// `face`.
///
/// # Errors
///
/// As [`face_region`].
pub(crate) fn region_of_cover<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    cover: Result<geom::cover::Cover<T>, crate::cover::FaceUncovered>,
) -> Result<Arc<Reach<T>>, FaceRegionUnread> {
    let cover = cover.map_err(|why| FaceRegionUnread::Uncovered(UncoveredFace { face, why }))?;
    let view = body.proven_face(face);
    let mut vertices = Vec::new();
    let mut edges = Vec::new();
    for member in view.boundary() {
        vertices.push(body.resolve_vertex_point(member.vertex(), Proven));
        if let BoundaryMember::Edge { edge, .. } = member
            && let Some(curve) = edge.certified()
        {
            edges.push((curve.carrier(), curve.params()));
        }
    }
    #[expect(
        clippy::disallowed_methods,
        reason = "known-point: the face's own boundary vertices and its edges' certified carriers over their own spans"
    )]
    let region = Reach::of_face_region(cover, &vertices, &edges);
    region
        .map(Arc::new)
        .map_err(|_| FaceRegionUnread::NotAPoint { face })
}

/// [`face_region`]'s refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FaceRegionUnread {
    /// The face has no cover.
    Uncovered(UncoveredFace),
    /// A point of the face's boundary is not a finite number.
    NotAPoint {
        /// The face.
        face: FaceKey,
    },
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Point3, Tol};

    fn wband() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **The face extent panics on a ring link that does not resolve**,
    /// where it stepped over it.
    #[test]
    fn the_face_extent_panics_on_a_torn_ring_link() {
        use crate::live::OPERATORS_KEEP_LINKS;
        use crate::review_d18::{ROW_FOUR, assert_torn_op_panics, tear_ring};
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let face = body.faces().next().map(|(k, _)| k).unwrap();
        let vertex = body.vertices().next().map(|(k, _)| k).unwrap();
        assert!(
            face_extent(&body, vertex, face, wband()).is_ok(),
            "a bounded face"
        );
        let named = tear_ring(&mut body, face);
        assert_torn_op_panics(
            "face_extent",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| face_extent(b, vertex, face, wband()),
        );
    }

    /// **A face's axial range reaches its rim's bulge past every vertex,
    /// and not round the wall.** The wall about `z` trimmed at `φ`, its
    /// rim one closed ellipse on the seam vertex (`oblique_rim_wall`), the
    /// rim's highest point at `φ > 0` and its lowest at `φ < 0`: from that
    /// vertex the rim reaches `2·tan |φ|` down the axis (its low crest) or
    /// up it (its high one) and nothing the other way, which the vertex
    /// alone (zero) misses, and [`face_extent`]'s distance round the rim,
    /// `2/cos φ`, over-states.
    #[test]
    fn a_faces_axial_extent_reaches_its_rims_bulge() {
        for phi in [0.2, core::f64::consts::FRAC_PI_4, 1.2, -0.2, -1.2] {
            let (body, face, vertex) = crate::test_support_fixtures::oblique_rim_wall(phi);
            let at = body.resolve_vertex_point(vertex, Proven);
            let cover = crate::cover::face_cover(&body, face, wband()).unwrap();
            let (below, above) = crate::cover::axial_range(&cover, at, geom_core::Vec3::unit_z());
            let euclid = face_extent(&body, vertex, face, wband()).unwrap().length();
            let bulge = 2.0 * phi.tan().abs();
            let (far, near) = if phi > 0.0 {
                (below, above)
            } else {
                (above, below)
            };
            assert!(
                (far - bulge).abs() <= 1e-12 * bulge && near.abs() <= 1e-12,
                "φ = {phi}: the rim reaches {below} below and {above} above, not the bulge {bulge}"
            );
            assert!(
                (euclid - 2.0 / phi.cos()).abs() <= 1e-12 * euclid,
                "φ = {phi}: the face extent {euclid} is the distance round the rim"
            );
        }
    }

    /// **A face's reach reads an arc over its span only where the
    /// boundary bounds the face.** One face whose boundary is the arc of
    /// the unit circle about `z` from `(1, 0, 0)` a hundredth of a turn
    /// round, read from its start. On a cylinder about `z` (a rim arc)
    /// the face reaches the arc's far end, its chord. On the unit sphere
    /// (an equator arc) a face can stand farthest inside its boundary,
    /// out to the far side 2 away, so the arc is levered round its whole
    /// turn.
    #[test]
    fn a_faces_reach_reads_an_arc_over_its_span_only_on_a_ruled_face() {
        use geom_core::Vec3;
        let carrier = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let t1 = 0.01 * core::f64::consts::TAU;
        let chord = (carrier.eval(t1) - carrier.eval(0.0)).norm();
        for (surface, want) in [
            (
                geom::Surface::Cylinder {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                },
                chord,
            ),
            (
                geom::Surface::Sphere {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                },
                2.0,
            ),
        ] {
            let mut body = Body::<f64>::new();
            let seed = body
                .mvfs(carrier.eval(0.0), geom_brep::FaceSense::ALONG)
                .unwrap();
            body.set_face_surface(
                seed.face,
                crate::construction::FaceSurface::New {
                    surface: surface.clone(),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
            let wall = body.get_face(seed.face).unwrap().surface;
            let rim_plane = body.add_surface(geom::Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            });
            body.mev(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                carrier.eval(t1),
                geom_brep::EdgeCurveSpec {
                    description: geom_brep::EdgeDescriptionSpec::Intersection {
                        pair: geom_brep::SurfacePair::new(wall, rim_plane),
                        selector: geom_brep::CurveSelector::Witness(carrier.mid_point(0.0, t1)),
                    },
                    carrier: geom_brep::StatedCurve::new(carrier.clone()),
                    param_start: 0.0,
                    param_end: t1,
                },
                Tol::witness(),
            )
            .unwrap();
            let got = face_extent(&body, seed.vertex, seed.face, wband())
                .unwrap()
                .length();
            let slack = (1.0 - (t1 / 8.0).cos()) + 1e-15;
            assert!(
                got >= want - 1e-15 && got <= want + slack,
                "{surface:?}: the face reaches {got} from the arc's start, not {want}"
            );
        }
    }

    /// **An unbounded face has no lever arm.** `mvfs` seeds a face
    /// whose OUTER loop is a lone vertex, so the face's locus is the
    /// whole carrier: no finite distance over-estimates the
    /// displacement an angular error induces across it. `face_extent`
    /// used to walk past that loop and answer `0`, which is the
    /// under-claiming direction — a zero arm makes every angular
    /// residual decide `Zero`, i.e. coplanar.
    ///
    /// The zero answer was loud at ONE caller by accident (`apply_rule_a`
    /// gates on `SplitRuleRead::Extent` being definitely positive) and
    /// silent at the other two, in `chord_join`, which pass the extent
    /// straight into `section_case`. The refusal is at the source.
    #[test]
    fn an_unbounded_face_has_no_lever_arm() {
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )
            .unwrap();
        assert!(matches!(
            body.get_loop(seed.r#loop).unwrap().boundary,
            crate::entity::LoopBoundary::Empty { .. }
        ));
        assert!(
            matches!(
                face_extent(&body, seed.vertex, seed.face, wband()),
                Err(UncoveredFace { face, .. }) if face == seed.face
            ),
            "an empty OUTER loop refuses at its own lone vertex; it must not answer zero"
        );
    }

    /// **An isolated RING vertex is boundary, so it contributes.** The
    /// same `continue` also walked past a lone-vertex ring, whose
    /// vertex is a real point of the face's boundary and can be the
    /// farthest one. Planted on the cube's seed face, at the corner
    /// diagonally opposite the base vertex, it is strictly farther
    /// than every vertex of that face's own cycle — so the row is not
    /// vacuous, and it asserts that gap rather than just the maximum.
    #[test]
    fn an_isolated_ring_vertex_contributes_its_distance() {
        let mut cube = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness());
        // The BOTTOM face, whose own cycle stops at the far bottom
        // corner; the seed (top) face already reaches the body's
        // farthest vertex, which would make the row vacuous.
        let face = cube.mefs[0].face;
        let base = cube.seed.vertex;
        let before = face_extent(&cube.body, base, face, wband())
            .unwrap()
            .length();
        // The farthest vertex in the whole body from `base`.
        let p_base = *cube
            .body
            .get_point(cube.body.get_vertex(base).unwrap().point)
            .unwrap();
        let (far, far_d) = cube
            .body
            .vertex_points()
            .map(|(k, p)| (k, (p - p_base).norm()))
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .unwrap();
        assert!(
            far_d > before,
            "the fixture's precondition: the planted vertex must be farther \
             than the face's own cycle ({far_d} vs {before})"
        );
        let ring = cube.body.add_loop(
            crate::entity::Loop {
                boundary: crate::entity::LoopBoundary::Empty { vertex: far },
                face,
            },
            crate::provenance::Provenance::Primordial { op: "h14-row" },
        );
        cube.body.get_face_mut(face).unwrap().rings.push(ring);
        let after = face_extent(&cube.body, base, face, wband())
            .unwrap()
            .length();
        assert!(
            (after - far_d).abs() < 1e-12,
            "the ring's lone vertex sets the arm: {after} vs {far_d}"
        );
    }
}
