//! **How far a face reaches from one of its vertices**: the lever arm a
//! reading over a face divides its angular residuals by ([`face_extent`]),
//! its cover's far distance ([`crate::cover::face_reach_from`]). The
//! reaches along an axis and against a cone's axis are the cover's too
//! ([`crate::cover::face_axial_range`], [`crate::cover::cone_face_reach`]).
//! A face as the region a claim over it is read on is [`face_region`].

use std::sync::Arc;

use geom_brep::Reach;
use geom_core::{Band, Lever};

use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::live::Proven;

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

/// **A face as its region** ([`Reach::Region`]): its cover
/// ([`crate::cover::face_cover`]) with every point its boundary places
/// on it, each boundary vertex and each boundary edge's carrier at its
/// span's ends and middle, in its body's frame. The region the claims
/// over the face read ([`geom_brep::claim`]).
///
/// # Errors
///
/// [`UncoveredFace`] where the face has no cover; `None` inside it where
/// a point the boundary places is not a finite number, so no point of it
/// is known.
///
/// # Panics
///
/// Where `face` or a link of its boundary does not resolve: the face's
/// cover reads them first ([`crate::cover::face_cover`]).
pub(crate) fn face_region<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Option<Arc<Reach<T>>>, UncoveredFace> {
    face_region_as(body, face, band, false)
}

/// PROBE: [`face_region`] with the points inside the face that
/// `face_placement` decides in, among [`interior_candidates`], added to
/// its known points. Asked only where the claims leave a pair in band.
pub(crate) fn face_region_inside<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Option<Arc<Reach<T>>>, UncoveredFace> {
    face_region_as(body, face, band, true)
}

/// PROBE: the predicate a candidate's on-plane reading is decided under.
pub(crate) const CARRIER_PAIR_INSIDE_POINT: &str = "carrier_pair_inside_point";

fn face_region_as<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
    inside: bool,
) -> Result<Option<Arc<Reach<T>>>, UncoveredFace> {
    use crate::live::BoundaryMember;
    // cover-reader: two-sided — a face's cover is the region the claims over the face are proved on: the All door decides every point's stand-off Zero or past the band off the cover's range, so a looser cover leaves Zero sooner and a floor nearer zero, refusing more, and never proves a claim the face does not hold
    let cover =
        crate::cover::face_cover(body, face, band).map_err(|why| UncoveredFace { face, why })?;
    let vertices = crate::boolean::carrier_pair::face_witnesses(body, face)
        .unwrap_or_else(|| unreachable!("{face:?}'s cover read, so it resolves"));
    let f = body
        .face(face)
        .unwrap_or_else(|| unreachable!("{face:?}'s cover read, so it resolves"));
    let edges: Vec<_> = f
        .boundary()
        .filter_map(|member| match member {
            BoundaryMember::Edge { edge, .. } => {
                edge.certified().map(|c| (c.carrier(), c.params()))
            }
            BoundaryMember::Isolated { .. } => None,
        })
        .collect();
    // PROBE (oneround/face-pair-door-interior-probe, never merged): the
    // points of the face's carrier `face_placement` decides inside the
    // face, among the candidates `interior_candidates` names.
    let mut vertices = vertices;
    if inside {
        let surface = body.proven_face(face).surface().ok().cloned();
        if let Some(surface) = surface {
            for q in interior_candidates(&surface, &vertices, &edges) {
                if matches!(
                    crate::contain::face_placement(body, face, q, band, CARRIER_PAIR_INSIDE_POINT),
                    Ok(crate::contain::CurvedPlacement::Trim(Some(
                        crate::contain::FaceContainment::In
                    )))
                ) {
                    vertices.push(q);
                }
            }
        }
    }
    #[expect(
        clippy::disallowed_methods,
        reason = "known-point: the face's own boundary vertices and its boundary edges' certified carriers over their own spans, the geometry the face's region is bounded by"
    )]
    let region = Reach::of_face_region(cover, &vertices, &edges);
    Ok(region.ok().map(Arc::new))
}

/// PROBE: the foot of `p` on an analytic carrier (plane, sphere,
/// cylinder); `None` for every other kind, or where it has none.
fn probe_foot<T: geom_brep::ScalarLanes>(
    surface: &geom::Surface<T>,
    p: geom_core::Point3<T>,
) -> Option<geom_core::Point3<T>> {
    match surface {
        geom::Surface::Plane { frame } => {
            let n = frame.axis();
            Some(p - n * (p - frame.origin()).dot(n))
        }
        geom::Surface::Sphere { frame, radius } => {
            let d = p - frame.origin();
            let len = d.norm();
            probe_positive(len).then(|| frame.origin() + d * (radius.get() / len))
        }
        geom::Surface::Cylinder { frame, radius } => {
            let a = frame.axis();
            let d = p - frame.origin();
            let along = a * d.dot(a);
            let rej = d - along;
            let len = rej.norm();
            probe_positive(len).then(|| frame.origin() + along + rej * (radius.get() / len))
        }
        _ => None,
    }
}

/// PROBE: `x` read positive past the witness band.
fn probe_positive<T: geom_brep::ScalarLanes>(x: T) -> bool {
    let band = Band::linear(geom_core::Tol::witness()).expect("the witness band");
    matches!(x.sign_within(band), Ok(d) if d.sign == geom_core::Sign::Positive)
}

/// PROBE: the carrier's normal direction at `p` on it, by its foot.
fn probe_normal<T: geom_brep::ScalarLanes>(
    surface: &geom::Surface<T>,
    p: geom_core::Point3<T>,
) -> Option<geom_core::Vec3<T>> {
    match surface {
        geom::Surface::Plane { frame } => Some(frame.axis()),
        geom::Surface::Sphere { frame, .. } => Some((p - frame.origin()).normalize()),
        geom::Surface::Cylinder { frame, .. } => {
            let a = frame.axis();
            let d = p - frame.origin();
            Some((d - a * d.dot(a)).normalize())
        }
        _ => None,
    }
}

/// PROBE: the candidates for a point inside the face: the foot of the
/// mean of its boundary points (the window's middle, approximately), and
/// a step across each edge's middle into either side, a quarter of the
/// edge's chord (or of its half-chord where it closes), put on the
/// carrier.
fn interior_candidates<T: geom_brep::ScalarLanes>(
    surface: &geom::Surface<T>,
    vertices: &[geom_core::Point3<T>],
    edges: &[(&geom::Curve3<T>, (T, T))],
) -> Vec<geom_core::Point3<T>> {
    let mut out = Vec::new();
    let mut pts: Vec<geom_core::Point3<T>> = vertices.to_vec();
    for &(c, (t0, t1)) in edges {
        pts.extend([c.eval(t0), c.eval(geom_core::mid_param(t0, t1)), c.eval(t1)]);
    }
    if !pts.is_empty() {
        let n = T::from_f64(pts.len() as f64);
        let mut sum = geom_core::Vec3::new(T::from_f64(0.0), T::from_f64(0.0), T::from_f64(0.0));
        for p in &pts {
            sum = sum + (*p - geom_core::Point3::new(T::from_f64(0.0), T::from_f64(0.0), T::from_f64(0.0)));
        }
        let mean = geom_core::Point3::new(T::from_f64(0.0), T::from_f64(0.0), T::from_f64(0.0)) + sum * (T::from_f64(1.0) / n);
        out.extend(probe_foot(surface, mean));
    }
    for &(c, (t0, t1)) in edges {
        let tm = geom_core::mid_param(t0, t1);
        let dt = (t1 - t0) * T::from_f64(1e-3);
        let m = c.eval(tm);
        let tangent = c.eval(tm + dt) - c.eval(tm - dt);
        let (a, b) = (c.eval(t0), c.eval(t1));
        let chord = (b - a).norm();
        let half = (m - a).norm();
        let step = if probe_positive(chord - half * T::from_f64(0.5)) { chord } else { half } * T::from_f64(0.25);
        let Some(normal) = probe_normal(surface, m) else { continue };
        let across = normal.cross(tangent);
        if !probe_positive(across.norm()) {
            continue;
        }
        let across = across.normalize();
        for sign in [1.0, -1.0] {
            out.extend(probe_foot(surface, m + across * (step * T::from_f64(sign))));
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
            let (below, above) =
                crate::cover::face_axial_range(&body, face, at, geom_core::Vec3::unit_z(), wband())
                    .unwrap();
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
                    carrier: carrier.clone(),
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
    /// gates on `split_sector_extent` being definitely positive) and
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
