//! The ON-vertex neighbourhood: the vertex's [`Star`] read against the
//! split plane, each bound's side before rules (a) and (b).
//!
//! The walk, its convex sectors and their refinement are the star's
//! ([`crate::star`]); the plane is the datum it is refined against. What
//! is the split's here is its reading of each bound's side: a line edge's
//! from its far vertex's record (a straight edge's interior is its
//! chord), every other bound's through the one bound-side reading
//! ([`crate::bound_side::read_plane_side`], with its descent), its error
//! vocabulary, and the carriers it cuts (plane, cylinder of either
//! section, cone, spline).
//!
//! # Sector geometry under OUR conventions (derived, mirror-checked)
//!
//! The orbit ([`crate::Body::vertex_orbit`], step `next(mate(he))`)
//! visits the half-edges leaving the base vertex `v` **clockwise viewed
//! from outside**. For orbit-consecutive `he_i`, `he_{i+1}`, the sector
//! between them is the corner of the face traversed
//! `… mate(he_i) → he_{i+1} …` — so the **sector's face is
//! `face(loop(mate(he_i)))`** (equivalently `face(loop(he_{i+1}))`),
//! uniform for a divider because it shares `he_i`. By the interior-left
//! rule the sector's interior directions sweep **from `dir(he_{i+1})`
//! counterclockwise (around the face's outward normal `n`) to
//! `dir(he_i)`** — the corner between the loop's incoming direction
//! reversed and its outgoing direction.

use geom_core::{Band, Decide};
use slotmap::SecondaryMap;

use super::parallel_face::FaceClaims;
use super::rules;
use super::{SectorReading, SplitPlane, SplitReduceError};
use crate::PlaneSide;
use crate::body::Body;
use crate::entity::{HalfEdgeKey, VertexKey};
use crate::plane_side::{EntryFault, bound_reading};
use crate::sector_face::{SectorCarrier, SectorFaceError};
use crate::sector_shape::SlitTips;
use crate::star::{Around, Datum, Star, StarFault};
use geom_brep::sector_shape::SectorFault;

impl SectorFaceError {
    /// The split's refusal of `vertex`, whose sector the walk could not
    /// resolve: a kind the split does not cut, or a cone's apex undecided.
    ///
    /// A spline wall with no one normal at the vertex, or whose image of
    /// the corner was not read, refuses as the section of that wall not
    /// read ([`super::WallSectionFault::NoNormal`]).
    pub(in crate::splitting) fn split_refusal(self, vertex: VertexKey) -> SplitReduceError {
        match self {
            Self::Pending { face } => SplitReduceError::PendingFace { face },
            Self::Crease {
                face,
                kind: geom::SurfaceKind::Nurbs,
                ..
            }
            | Self::Unplaced {
                face,
                kind: geom::SurfaceKind::Nurbs,
            } => SplitReduceError::WallSection {
                face,
                why: super::WallSectionFault::NoNormal,
            },
            Self::Unsupported { face, kind }
            | Self::Crease { face, kind, .. }
            | Self::Unplaced { face, kind } => {
                SplitReduceError::CurvedBooleanUnsupported { face, kind }
            }
            Self::ApexUndecided { face, diag } => {
                SplitReduceError::ApexUndecided { vertex, face, diag }
            }
        }
    }
}

impl StarFault {
    /// The split's refusal of `vertex`, whose star the walk did not read.
    pub(in crate::splitting) fn split_refusal(
        self,
        vertex: VertexKey,
        band: Band,
    ) -> SplitReduceError {
        let sliver = |face, diag| SplitReduceError::SliverSector {
            vertex,
            face,
            reading: SectorReading::Escalated(diag),
        };
        match self {
            Self::Lone => SplitReduceError::LoneVertex { vertex },
            Self::NoCarrier(edge) => SplitReduceError::NoCarrierAtVertex { vertex, edge },
            Self::Face(e) => e.split_refusal(vertex),
            Self::NearAxis(face) => SplitReduceError::VertexNearConeAxis { vertex, face, band },
            Self::Shape(face, SectorFault::NonFiniteChord) => {
                SplitReduceError::NonFiniteSectorChord { vertex, face }
            }
            Self::Shape(face, SectorFault::UnderflowedChord) => {
                SplitReduceError::UnderflowedSectorChord { vertex, face }
            }
            Self::Shape(face, SectorFault::Rung { diag, .. }) => sliver(face, diag),
            Self::Cut(face, why) => sliver(face, why.erased()),
        }
    }
}

/// **The split's star of `vertex`**: its walk refined against the
/// plane, every sector's carrier one the split cuts (a sphere, a torus
/// and an approximated spline refuse here, C12.1, per arm: the shared
/// walk serves the Boolean's carriers, and the split's gate refuses those
/// kinds wherever the plane may meet them).
///
/// # Errors
///
/// [`StarFault::split_refusal`]'s, and the carrier refusals.
pub(super) fn split_star<T: Decide>(
    body: &Body<T>,
    normal: geom_core::Vec3<T>,
    vertex: VertexKey,
    tips: &SlitTips,
    band: Band,
) -> Result<Star<T>, SplitReduceError> {
    let refused = |fault: StarFault| fault.split_refusal(vertex, band);
    let mut star = Star::walk(body, vertex, tips, band).map_err(refused)?;
    for s in &star.sectors {
        let kind = match s.carrier {
            SectorCarrier::Plane
            | SectorCarrier::Cylinder
            | SectorCarrier::EllipticCylinder
            | SectorCarrier::Cone
            | SectorCarrier::Spline(geom::SurfaceKind::Nurbs) => continue,
            SectorCarrier::Sphere => geom::SurfaceKind::Sphere,
            SectorCarrier::Spheroid => geom::SurfaceKind::Spheroid,
            SectorCarrier::Torus => geom::SurfaceKind::Torus,
            SectorCarrier::Spline(kind) => kind,
        };
        return Err(SplitReduceError::CurvedBooleanUnsupported { face: s.face, kind });
    }
    crate::star::place(&mut [(body, &mut star)], Around::plane(normal), band);
    star.refine(&[Datum::Plane(normal)], band)
        .map_err(refused)?;
    Ok(star)
}

/// One ON vertex's classified neighbourhood: its star, each bound's side
/// (after rules (a) and (b)), and whether the plane held it before the
/// rules sent it to one.
pub(super) struct Classified<T: geom_core::Real> {
    pub star: Star<T>,
    pub classes: Vec<PlaneSide>,
    pub in_plane: Vec<bool>,
}

/// One bound of a classified neighbourhood: its orbit half-edge, whether
/// it is a real edge or a divider, and its side after rules (a) and (b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundClass {
    /// The orbit half-edge (starts at the base vertex): the bound's own
    /// edge, or the edge a divider's corner follows.
    pub he: HalfEdgeKey,
    /// Whether the bound is a real edge of the orbit, not a divider the
    /// walk cut a sector at.
    pub real: bool,
    /// The bound's side after rules (a) and (b).
    pub class: PlaneSide,
}

/// Builds and fully classifies ON vertex `vertex`'s neighbourhood: its
/// star against the plane, each bound's side ([`crate::plane_side::bound_side`]), then rule
/// (a) and rule (b) ([`rules`]). Public so tests and the joining step
/// can inspect classification independently of insertion.
///
/// # Errors
///
/// [`SplitReduceError`] — sliver escalations, the consecutive-ON
/// invariant, a `vertex` that does not resolve or is a lone vertex, a
/// far vertex `sides` holds no verdict for, a null edge at `vertex`
/// ([`SplitReduceError::NoCarrierAtVertex`]), or a vertex near a cone's
/// axis ([`SplitReduceError::VertexNearConeAxis`]).
pub fn classify_neighborhood<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    vertex: VertexKey,
    band: Band,
) -> Result<Vec<BoundClass>, SplitReduceError> {
    let mut claims = FaceClaims::new(plane, band);
    let tips = SlitTips::of(body);
    let hood = classify(body, plane, sides, vertex, (&tips, &mut claims), band)?;
    Ok(hood
        .star
        .bounds
        .iter()
        .zip(&hood.classes)
        .map(|(b, &class)| BoundClass {
            he: b.he,
            real: b.real(),
            class,
        })
        .collect())
}

/// [`classify_neighborhood`], keeping the star, `tips` the body's slit
/// tips and `claims` its faces against `plane`.
pub(super) fn classify<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    vertex: VertexKey,
    (tips, claims): (&SlitTips, &mut FaceClaims<T>),
    band: Band,
) -> Result<Classified<T>, SplitReduceError> {
    if body.get_vertex(vertex).is_none() {
        return Err(SplitReduceError::StaleVertex { vertex });
    }
    let star = split_star(body, plane.normal.get(), vertex, tips, band)?;
    let reference = geom_brep::ReferenceNormal::of_split_plane(plane.normal.get());
    let n = star.bounds.len();
    let mut classes = Vec::with_capacity(n);
    let mut unresolved = Vec::with_capacity(n);
    for (k, bound) in star.bounds.iter().enumerate() {
        // The bound lies between sector `k` and the one before it.
        let beside = [k, (k + n - 1) % n].map(|j| star.sectors[j].face);
        let in_plane = claims.beside(body, beside).is_some();
        let far = |far| {
            sides
                .get(far)
                .copied()
                .ok_or(SplitReduceError::UnrecordedSide { vertex: far })
        };
        let refuse = |reading| SplitReduceError::SliverSector {
            vertex,
            face: star.sectors[k].face,
            reading,
        };
        let (class, tie) =
            bound_reading(body, bound, (reference, in_plane), far, band).map_err(|fault| {
                match fault {
                    EntryFault::Far(e) => e,
                    EntryFault::Unread(why) => refuse(why.into()),
                }
            })?;
        // Every crossing is a vertex by now, so an edge that leaves on one
        // side ends there or on the plane.
        if bound.real() && class != PlaneSide::On {
            let end = body.proven_half_edge_end(bound.he);
            if far(end)? == class.opposite() {
                return Err(refuse(SectorReading::EdgeEndsAcross { far: end }));
            }
        }
        classes.push(class);
        unresolved.push(tie);
    }
    let in_plane: Vec<bool> = classes.iter().map(|&c| c == PlaneSide::On).collect();
    let read = classes.clone();
    let faces = rules::apply_rule_a(body, plane, &star, (&mut classes, claims), band)?;
    rules::apply_rule_b(
        body,
        &star,
        (&mut classes, &unresolved),
        (&faces, &read),
        band,
    )?;
    Ok(Classified {
        star,
        classes,
        in_plane,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Tol, Vec3};

    /// **A cylinder-graze divider reads its descended side, in the
    /// split** (the pierce's half is
    /// `boolean::sectors::tests::a_cylinder_graze_divider_reads_its_descended_side`):
    /// the oblique rim's straight corner on the wall holds a divider, and a
    /// plane tangent to the wall there reads it one order down, Below
    /// against the wall's outward normal and Above against its reverse,
    /// not `On` by convention.
    #[test]
    fn a_cylinder_graze_divider_reads_its_descended_side() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, wall, vertex) =
            crate::test_support_fixtures::oblique_rim_wall_from::<f64>(0.3, 1.0);
        let star = Star::walk(&body, vertex, &SlitTips::default(), band).unwrap();
        let k = (0..star.bounds.len())
            .find(|&k| !star.bounds[k].real() && star.sectors[k].face == wall)
            .expect("the wall's straight corner holds a divider");
        let crate::star::StarFace::Tangent(normal) = star.sectors[k].at else {
            panic!("the wall has a tangent plane at the rim")
        };
        for (n, want) in [
            (normal.vec(), PlaneSide::Below),
            (-normal.vec(), PlaneSide::Above),
        ] {
            let side = crate::plane_side::bound_side(
                &body,
                &star.bounds[k],
                (geom_brep::ReferenceNormal::of_split_plane(n), false),
                |_| Err::<PlaneSide, ()>(()),
                band,
            )
            .unwrap();
            assert_eq!(side, want, "n = {n:?}: descended");
        }
    }

    /// **A vertex near a cone's axis refuses, typed**: on a needle cone,
    /// a vertex a band's width off the axis and well off the apex has no
    /// tangent plane the split reads, and the star's fault is the split's
    /// [`SplitReduceError::VertexNearConeAxis`], naming the vertex, the
    /// face and the band.
    #[test]
    fn a_vertex_near_a_cones_axis_refuses_typed() {
        use crate::construction::{FaceSurface, MevSite};
        use geom_core::Point3;
        let alpha: f64 = 0.01;
        let at = |z: f64| Point3::new(z * alpha.tan(), 0.0, z);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(at(1e-5), geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: geom::Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    geom::ConeSlope::fixture_half_angle(alpha),
                )),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        body.mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            at(1.0),
            Tol::witness(),
        )
        .unwrap();
        let band = Band::new(1e-6, 1e-5).unwrap();
        let normal = Vec3::new(0.0, 1.0, 0.0);
        match split_star(&body, normal, seed.vertex, &SlitTips::of(&body), band) {
            Err(SplitReduceError::VertexNearConeAxis {
                vertex,
                face,
                band: b,
            }) => {
                assert_eq!((vertex, face), (seed.vertex, seed.face));
                assert_eq!(b, band);
            }
            other => panic!("expected the typed near-axis refusal, got {other:?}"),
        }
    }

    /// The split lane has no sphere arm and no spheroid's, and names the
    /// kind that it met, on the shared walk's report rather than by
    /// re-matching the surface.
    ///
    /// Mutant: a spheroid named as a sphere.
    #[test]
    fn a_sphere_or_spheroid_carried_sector_refuses_by_name() {
        let frame = geom::Frame::new(
            geom_core::Point3::new(2.0, 2.0, 2.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let sphere = geom::Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(12f64.sqrt(), Tol::witness()),
        };
        // `(8 + 4/4)` is the square of its lesser radius, so it holds the
        // corner that the sphere does.
        let spheroid = geom::Surface::Spheroid {
            frame,
            radii: geom::SpheroidRadii::fixture(3.0, 6.0, Tol::witness()),
        };
        for surface in [sphere, spheroid] {
            refuses_by_name(surface);
        }
    }

    fn refuses_by_name(surface: geom::Surface<f64>) {
        let kind = surface.kind();
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let vertex = body
            .vertices()
            .map(|(k, _)| k)
            .find(|&v| {
                body.resolve_vertex_point(v, crate::live::Proven)
                    .equals_exactly(geom_core::Point3::origin())
            })
            .unwrap();
        let orbit_he = body.vertex_orbit_linked(vertex)[0];
        let face = crate::sector_face::face_of(&body, vertex, orbit_he);
        body.set_face_surface(
            face,
            crate::construction::FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let band = Band::linear(Tol::witness()).unwrap();
        let normal = Vec3::new(0.0, 0.0, 1.0);
        match split_star(&body, normal, vertex, &SlitTips::of(&body), band) {
            Err(SplitReduceError::CurvedBooleanUnsupported {
                face: f,
                kind: named,
            }) => {
                assert_eq!(f, face);
                assert_eq!(named, kind);
            }
            other => panic!("expected the typed refusal of a {kind:?}, got {other:?}"),
        }
    }
}

/// **A spline leaves a vertex along its tangent, not its chord**: the
/// boolean sweep rows' Bézier sheet, whose arc leaves `(0, 0, 0)` along
/// `(1, 2, 0)` while its chord runs along `x̂`
/// (`boolean::sectors::spline_departure_rows`, the boolean walk's twin).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_departure_rows {
    use crate::test_support_fixtures::bezier_arc_sheet;
    use geom_core::Vec3;

    #[test]
    fn the_split_walk_reads_a_splines_tangent() {
        let (body, edge) = bezier_arc_sheet(1.0, 1.0, geom_core::Tol::witness());
        let he = body.get_edge(edge).unwrap().he_plus;
        let vertex = body.get_half_edge(he).unwrap().start;
        let departure = crate::star::Departure::of(&body, vertex, he).unwrap();
        let dir = departure.dir().get();
        let tangent = Vec3::new(1.0, 2.0, 0.0).normalize();
        assert!(
            (dir - tangent).norm() < 1e-12,
            "the arc leaves along its tangent (1, 2, 0)/√5, got {dir:?}"
        );
        // Its farthest point from the vertex is its end, 2 off: the
        // samples read that from below, its cover from above.
        let reach = departure.reach().outside_the_arm();
        assert!(
            (reach.below().length() - 2.0).abs() < 1e-12 && reach.above().length() >= 2.0,
            "its reach from the vertex is 2: {reach:?}"
        );
        assert!(
            matches!(departure.behind(), crate::star::Behind::CurvedEdge { .. }),
            "a curved edge carries its bend"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod star_refusal_rows {
    use super::*;
    use crate::entity::FaceKey;

    /// **A corner refusal keeps its kind through the split**: a star fault
    /// the section reading raises reaches the split as its own walk names
    /// it (the Boolean's half is
    /// `boolean::reduce::vertex_refusal_tests::a_star_fault_in_the_section_reading_is_the_booleans_own`).
    #[test]
    fn a_star_fault_in_the_section_reading_is_the_splits_own() {
        let (vertex, face) = (VertexKey::default(), FaceKey::default());
        let band = Band::new(1e-6, 1e-5).unwrap();
        let split = StarFault::NearAxis(face).split_refusal(vertex, band);
        assert!(
            matches!(
                split,
                SplitReduceError::VertexNearConeAxis { vertex: v, face: f, .. } if v == vertex && f == face
            ),
            "the split's: {split:?}"
        );
    }
}
