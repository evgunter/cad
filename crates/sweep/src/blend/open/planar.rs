//! **The planar open band** — the blank phase: a plane–plane link
//! carved LOCALLY on its two support faces, each of its two ends a
//! trivalent vertex whose edges the request names all — the corner
//! patch, at a vertex of one convexity, the fillet's sphere octant or
//! the chamfer's flat patch through the three trimline feet
//! ([`corner_plan`]), and at a vertex whose convexity mixes the link
//! resting on the shared face and the odd band ([`mixed_corner_plan`]) —
//! two: the mitre where the two bands meet
//! ([`turn_plan`]) — or one: the cut-off in the plane end face
//! ([`cut_off_plan`], [`super::end_face`]).
//!
//! The carve: per cut-off, its first step — both rims split at their
//! feet and the end curve `mef`'d across the end face; per turn, the
//! third edge split at its foot, and at an overrun the far band's
//! cut-off `mev`'d from there out to the mitre's end on the near band's
//! face ([`overrun_cut`]). Per support face,
//! one strut `mev` at each corner or turn station of its requested
//! edges, and one trimline `mef` per requested edge between the feet at
//! its two stations, carving the face into the SHRUNK face — every edge
//! the request does not name kept where it was — plus one strip per
//! requested edge. Per edge one `kef` merges the two strips across the
//! dying sharp edge; per corner three arc `mef`s, two `kef`s and one
//! `kev` fuse the corner triangles into the patch and retire the struts
//! and the sharp vertex (at a mixed corner, `E` takes two struts and the
//! link's arc between them first, and the fusion three `kef`s); per turn
//! the mitre `mef`'d across one band, a
//! `kef` and a `kev` retiring the strut, the third edge's piece and the
//! vertex ([`turn_fusion`]); per cut-off its last step folds the sliver into
//! the band and retires the old vertex; per junction
//! (two links on different supports, [`HostJunction`]) the edge between its
//! mates split at the mate foot before the struts, a strut on the host,
//! and after the link `kef`s one `kev` retiring the strut and the vertex
//! and leaving the split's piece as the section between the two links'
//! band faces ([`crate::blend::junction`]), or, across a cut between two
//! faces of one record, killing that piece too, so one band face runs on
//! over the cut ([`junction::carry_through`]). A torus or frustum link
//! carves its strips with its trim circles, between junctions and
//! cut-offs, and its supports are the curved ones the carve takes, its
//! feet on them lying on edges the carve has split. A face whose
//! every boundary edge is requested is the case where every vertex of
//! its cycle is a station, and the carve takes nothing else from it.
//!
//! The other open band is [`super::ruled`]; what the two share, and the
//! seam both rest on, is stated at [`super`].

use geom_core::UnitVec3;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use topo::construction::Construct;

use geom::Surface;
use geom_brep::intersect::{EqualCylinderSection, SectionError, cylinder_cylinder_section};
use geom_brep::{EdgeCurveSpec, ExtentBall};
use geom_core::{Band, Bounds, Decide, Point3, Real, Size, Tol, Vec3};
use topo::construction::{FaceSurface, MefSite, MevSite};
use topo::{Body, EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, VertexKey};

use super::end_face::{CapSliver, CutRims, EndCut, SpineAt, cut_off, fold_sliver};
use crate::blend::admit::{
    AdmittedOpen, CornerFaces, CornerLinks, Foot, HostJunction, OpenBand, PlannedStation,
    RequestedBoundary, StationKind,
};
use crate::blend::arms::{
    BallSection, BandRecord, RimStation, chamfer_corner_patch, corner_ball, corner_chart,
    frame_about, frame_along, line_meet, perp_unit,
};
use crate::blend::band_end::{EndSection, MixedVertex, Overrun, RoundCorner, Turn, TurnRunOut};
use crate::blend::battery::signed;
use crate::blend::build::{corner_missed, octant_chart, outward_of};
use crate::blend::chain::Link;
use crate::blend::junction::{self, Carried, JunctionReading, MixedTrim, strut_foot};
use crate::blend::naming::BlendNaming;
use crate::blend::surgery::{
    CORNER_SUPPORT_NOT_PLANAR, ContactCarrier, Described, ExpectedSource, SourceFaces, chord_site,
    disagrees, halves_of, host_side_half, invariant_broken, op, open_trimline, point_of,
    retire_fragment, split_fragment, unbuilt_end, unbuilt_geometry, unresolved, unwalked,
};
use crate::blend::trihedron::{VALENCE, off_edge};
use crate::blend::{
    BlendDecision, BlendError, BlendKind, BlendSite, UnbuiltEnd, carrier_frame_refused,
};
use geom_brep::Convexity;

/// One corner: a trivalent vertex all of whose edges are requested.
pub(in crate::blend) struct Corner<'a, T: Real> {
    /// The admitted open links terminating here — at least one
    /// ([`CornerLinks`]).
    pub(in crate::blend) links: CornerLinks<'a, T>,
    /// The three incident support faces, in orbit order.
    pub(in crate::blend) faces: CornerFaces,
    /// The bands' feet on each of [`Corner::faces`], in that same orbit
    /// order: where that support's two trimlines cross, and on a mixed
    /// corner's `E` each pair band's own foot ([`Foot::PerEdge`]). The
    /// struts every support face is carved with run out to its feet, so
    /// this array is the whole geometric difference between the two
    /// verbs' carves.
    pub(in crate::blend) feet: [Foot<T>; 3],
    /// What the corner patch's bounding edges are.
    arcs: CornerArcs<T>,
    /// The corner patch's surface: the sphere octant's chart (the
    /// order-free pick, [`octant_chart`]), the chamfer's plane through
    /// the three feet, or at a mixed corner the fillet's torus or the
    /// chamfer's plane through its four.
    pub(in crate::blend) surface: Surface<T>,
    /// The corner patch's orientation bit, read exactly as a blend reads its
    /// own — off the stored convexity verdict
    /// ([`blend_sense`](crate::blend::blend_sense)), never a sampled normal. A corner
    /// patch is a sphere about the rolling ball's rest centre whose
    /// chart normal is the outward radial, and the centre lies on the
    /// material side precisely when the corner is convex.
    ///
    /// **Any one incident link answers for all of them** at a uniform
    /// corner, and what makes that sound is the BATTERY, not this
    /// module's door: a termination reaches the carve only through
    /// predicate 6, which runs at every open chain's two ends and admits
    /// a corner patch only where its three edges carry ONE convexity, or
    /// the mixed corner where they do not. At a mixed corner it is the
    /// pair's, whose link the patch is.
    pub(in crate::blend) convexity: Convexity,
    /// The battery's mixed corner, where the three edges' convexity
    /// mixes: `None` at a uniform corner.
    pub(in crate::blend) mixed: Option<MixedVertex>,
    /// Whether a circular rim ends here ([`round_corner_plan`]): its trims
    /// run to the ball's feet, off the rim's own end.
    pub(in crate::blend) round: bool,
}

/// **What a corner patch's bounding edges are.**
pub(in crate::blend) enum CornerArcs<T: Real> {
    /// A chamfer's: straight chords.
    Chords,
    /// A uniform fillet's: every arc about the ball's rest centre, at
    /// its radius.
    Ball(Point3<T>, T),
    /// A mixed fillet's: each link's band meets the torus along that
    /// band's section, and the link's arc on `E` turns about its centre
    /// at its radius.
    Mixed {
        sections: [(EdgeKey, BallSection<T>); 3],
        host: (Point3<T>, T),
    },
}

/// **A mixed fillet's link** ([`CornerArcs::mixed_link`]).
pub(in crate::blend) struct MixedLink<T: Real> {
    /// Each pair edge with its ball's centre where its band meets the
    /// link.
    pub(in crate::blend) rests: [(EdgeKey, Point3<T>); 2],
    /// The odd band's section: the torus's centre, the odd band's axis,
    /// the ball's radius.
    pub(in crate::blend) odd: BallSection<T>,
    /// The torus's major radius: the radius its arc on `E` turns at.
    pub(in crate::blend) major: T,
}

impl<T: Real> CornerArcs<T> {
    /// A mixed fillet's link ([`MixedLink`]); `None` at any other
    /// corner.
    pub(in crate::blend) fn mixed_link(&self) -> Option<MixedLink<T>> {
        match self {
            Self::Mixed { sections, host } => Some(MixedLink {
                rests: [
                    (sections[0].0, sections[0].1.centre),
                    (sections[1].0, sections[1].1.centre),
                ],
                odd: sections[2].1,
                major: host.1,
            }),
            Self::Ball(..) | Self::Chords => None,
        }
    }
}

/// The corner patch at one fully-requested trivalent vertex: its
/// surface, and its foot on each of the three supports.
///
/// The two verbs differ here and only here at a corner.
///
/// - **Fillet**: the ball at rest touches all three supports, so its
///   foot on each is the ball centre projected onto it, and that point
///   lies on both of that support's trimlines because the centre is on
///   both incident spines ([`octant_chart`] picks the
///   octant's chart). The corner's convexity is ONE decision made in
///   three places that must agree — the ball's side, the feet's sign
///   (`centre + n·r` at a convex rest, `centre − n·r` at a concave
///   one, each the tangency point of ITS ball), and the chart's aim —
///   so all three fold the same verdict, read once below.
/// - **Chamfer**: there is no ball, so each foot is derived from the
///   trimlines directly — the two incident strips' trimlines on that
///   support, crossed in closed form ([`line_meet`]) — and the patch
///   is the plane through the three feet ([`chamfer_corner_patch`]).
///   Convexity does not appear in this arm at all: the feet come from
///   trimlines whose in-plane direction is read off the traversal, and
///   the patch's chart normal is folded outward against the supports'
///   own normal sum ([`crate::blend::arms`]).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the planar
// band, reading brackets only through the piece meters and seam_split_param's window test
pub(in crate::blend) fn corner_plan<'a, T: Decide + Bounds>(
    body: &Body<T>,
    links: CornerLinks<'a, T>,
    mixed: Option<MixedVertex>,
    size: Size<T>,
    kind: BlendKind,
    band: Band,
) -> Result<Corner<'a, T>, BlendError> {
    let radius = size.get();
    // Both corner tokens are derived from THIS vertex, here: the
    // faces two statements below, the links in the argument. That
    // pairing is what `octant_chart`'s agreement check reads, and it
    // is why that check cannot fire from this call site.
    let vertex = links.vertex();
    // The caller walked this vertex's edge orbit successfully, which
    // proves the orbit half of this walk; the `parent_loop` deref
    // `Body::faces_of_vertex` adds is a stored reference nothing here proves.
    // The valence the corner derivation needs is the FACE orbit's; on a
    // manifold body it is the edge valence the door checked, and a
    // disagreement is itself the refusal.
    let faces = CornerFaces::admit(body, vertex)?;
    let p = *body
        .get_vertex(vertex)
        .and_then(|x| body.get_point(x.point))
        .ok_or_else(|| unresolved(EntityId::Vertex(vertex), "a corner's stored point"))?;
    let mut normals = [Vec3::new(T::zero(), T::zero(), T::zero()); 3];
    for (slot, &f) in normals.iter_mut().zip(faces.as_slice()) {
        *slot = outward_of(body, f)
            .ok_or_else(|| unbuilt_geometry(EntityId::Face(f), CORNER_SUPPORT_NOT_PLANAR))?
            .vec();
    }
    if let Some(mixed) = mixed {
        return mixed_corner_plan(links, faces, mixed, (p, normals), (size, kind), band);
    }
    // Any one incident link answers for all of them (`Corner`'s field
    // doc): the battery's corner predicate admits a corner patch only
    // where all three of its edges carry one convexity.
    let convexity = links.first().convexity();
    let (arcs, feet, surface) = match kind {
        BlendKind::Fillet => {
            let ball = corner_ball([p; 3], normals, size, convexity, band)
                .map_err(corner_missed(vertex))?;
            // The ball at rest is at distance `radius` from every
            // support — inside the material at a convex corner, in the
            // void at a concave one — so its foot on each is the
            // centre displaced back TOWARD that support: along the
            // outward normal from a convex rest, against it from a
            // concave one. Either way the foot is on both of the
            // support's trimlines, because the centre is on both
            // incident spines.
            //
            // ONE fold, ONE home: `battery::signed` — the value the
            // plane–plane band arm folds into its feet and the
            // plane–sphere arm into its spine, and (as the side
            // `battery::ball_side`) what the shared sheet reduction
            // hands each trace (`battery::curved_arm`). `corner_ball`
            // alone needs its NEGATIVE, the rest DEPTH
            // (`c·n = p·n − toward`), the displacement's opposite by
            // definition of tangency, and spells it as `-signed(..)`.
            let toward = signed(convexity, radius);
            let mut feet = [ball.center; 3];
            for (foot, &n) in feet.iter_mut().zip(normals.iter()) {
                *foot = ball.center + n * toward;
            }
            let frame = octant_chart(body, &faces, &links, convexity, (ball.center, radius, band))?;
            (
                CornerArcs::Ball(ball.center, radius),
                feet.map(Foot::At),
                Surface::Sphere {
                    frame,
                    radius: crate::blend::arms::ball_radius(
                        ball.radius,
                        EntityId::Vertex(vertex),
                        band,
                    )?,
                },
            )
        }
        BlendKind::Chamfer => {
            let feet = chamfer_feet(&faces, &links, p)?;
            let outward = normals[0] + normals[1] + normals[2];
            (
                CornerArcs::Chords,
                feet.map(Foot::At),
                chamfer_corner_patch(feet, outward, band).map_err(carrier_frame_refused(
                    BlendSite::Joint { vertex },
                    EntityId::Vertex(vertex),
                ))?,
            )
        }
    };
    Ok(Corner {
        links,
        faces,
        feet,
        arcs,
        surface,
        convexity,
        mixed: None,
        round: false,
    })
}

/// **The patch at a corner with a round rim** ([`RoundCorner`]): the ball
/// at rest, as between three planes. Its foot on the face the rims share is
/// their trims' crossing, and on each wall the wall's nearest point to its
/// centre.
///
/// The sphere is charted with a pole at the foot on the shared face, a
/// vertex of the patch. A band about a circular rim ends on the ball's
/// meridian in the plane through its axis, and that axis is square to the
/// shared face, so the arc is a row of the torus's chart and of the
/// sphere's, which is how it is stated ([`ContactCarrier::Section`]).
///
/// # Errors
///
/// [`corner_missed`]'s where the ball's chart does not mint;
/// [`BlendError::UnsupportedGeometry`] where a wall is neither a plane nor
/// a cylinder.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the planar
// band, reading brackets only through the piece meters and seam_split_param's window test
pub(in crate::blend) fn round_corner_plan<'a, T: Decide + Bounds>(
    links: CornerLinks<'a, T>,
    body: &Body<T>,
    round: &RoundCorner<T>,
    size: Size<T>,
    band: Band,
) -> Result<Corner<'a, T>, BlendError> {
    let vertex = round.vertex;
    let faces = CornerFaces::admit(body, vertex)?;
    let (centre, radius) = (round.centre, size.get());
    let mut feet = [round.foot; 3];
    let mut walls = Vec::with_capacity(2);
    for (foot, &f) in feet.iter_mut().zip(faces.as_slice()) {
        if f == round.shared {
            continue;
        }
        let surface = body.face_surface(f).map_err(|miss| {
            crate::blend::surgery::surface_missed(f, "a round corner's wall", miss)
        })?;
        *foot = match *surface {
            Surface::Plane { frame } => {
                let n = frame.axis();
                centre - n * (centre - frame.origin()).dot(n)
            }
            Surface::Cylinder { frame, radius } => {
                let on = geom::Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                }
                .foot(centre);
                on + (centre - on).normalize() * radius.get()
            }
            _ => {
                return Err(unbuilt_geometry(
                    EntityId::Face(f),
                    "a wall at a corner with a round rim is neither a plane nor a cylinder",
                ));
            }
        };
        walls.push((*foot - centre) / radius);
    }
    let &[a, b] = &walls[..] else {
        return Err(disagrees(
            EntityId::Vertex(vertex),
            "a corner with a round rim does not hold two walls beside the face its rims share",
        ));
    };
    let frame = corner_chart(
        centre,
        [a, b, (round.foot - centre) / radius],
        crate::blend::battery::corner_arm(radius),
        band,
    )
    .map_err(corner_missed(vertex))?;
    let convexity = links.first().convexity();
    Ok(Corner {
        links,
        faces,
        feet: feet.map(Foot::At),
        arcs: CornerArcs::Ball(centre, radius),
        surface: Surface::Sphere {
            frame,
            radius: crate::blend::arms::ball_radius(size, EntityId::Vertex(vertex), band)?,
        },
        convexity,
        mixed: None,
        round: true,
    })
}

/// **The mixed corner's plan**, from the battery's verdict
/// ([`MixedVertex`]): three plane–plane links, `E` square to the odd
/// edge. The odd band is cut off in `E` and the pair runs on through the
/// link resting on `E` and on the odd band, which is the patch: its feet
/// on the two faces the odd edge lies in are where their trimlines
/// cross, and on `E` each pair band's trimline ends at its own foot,
/// the link's arc on `E` between them.
///
/// - **Fillet**: each pair band's ball comes to rest against the odd
///   band where its axis passes nearest the odd band's (`2r` from it,
///   the pair's ball and the odd band's on opposite sides of the face
///   they share); the patch is the torus about the odd band's axis
///   through those rests, centred `r` off `E`, major radius `2r`. Each
///   rest's foot on a support is the rest displaced toward it, as at a
///   uniform corner.
/// - **Chamfer**: on each face the odd edge lies in, the foot is where
///   its two strips' trimlines cross; on `E`, each pair strip's trimline
///   meets the chord strip's, the line `s` in from the chord the odd
///   strip leaves in `E`; the patch is the plane through the four.
fn mixed_corner_plan<'a, T: Decide>(
    links: CornerLinks<'a, T>,
    faces: CornerFaces,
    mixed: MixedVertex,
    at: (Point3<T>, [Vec3<T>; 3]),
    (size, kind): (Size<T>, BlendKind),
    band: Band,
) -> Result<Corner<'a, T>, BlendError> {
    let vertex = links.vertex();
    let (seed, others) = links.sorted();
    let all: Vec<&Link<T>> = core::iter::once(&seed)
        .chain(&others)
        .map(AdmittedOpen::link)
        .collect();
    let MixedGeometry {
        arcs,
        feet,
        surface,
        convexity,
        ..
    } = mixed_corner_geometry(
        (vertex, mixed),
        &all,
        faces.as_slice(),
        at,
        (size, kind),
        band,
    )?;
    Ok(Corner {
        links,
        faces,
        feet,
        arcs,
        surface,
        convexity,
        mixed: Some(mixed),
        round: false,
    })
}

/// **A mixed corner's patch** ([`mixed_corner_geometry`]).
pub(in crate::blend) struct MixedGeometry<T: Real> {
    /// Its bounding arcs.
    pub(in crate::blend) arcs: CornerArcs<T>,
    /// Its feet on each of the corner's faces, in their order.
    pub(in crate::blend) feet: [Foot<T>; 3],
    /// Its surface: the fillet's torus, the chamfer's plane.
    pub(in crate::blend) surface: Surface<T>,
    /// The pair's convexity: what the patch does to the material.
    pub(in crate::blend) convexity: Convexity,
    /// `E`'s outward normal.
    pub(in crate::blend) host_normal: Vec3<T>,
    /// Per pair band, where it meets the patch ([`PairFeet`]).
    pub(in crate::blend) pair: [PairFeet<T>; 2],
}

/// **Where one pair band meets a mixed corner's patch**: its foot on
/// the odd edge's face it stands on, and its own foot on `E`.
#[derive(Clone, Copy)]
pub(in crate::blend) struct PairFeet<T: Real> {
    pub(in crate::blend) edge: EdgeKey,
    pub(in crate::blend) wall: Point3<T>,
    pub(in crate::blend) host: Point3<T>,
}

/// **The mixed corner's geometry** ([`mixed_corner_plan`]), from its
/// three links, its faces and its vertex's point and outward normals:
/// the patch ([`MixedGeometry`]). The plan carves it, and the band's
/// reach meters it (`reach::mixed_corner_reach`).
pub(in crate::blend) fn mixed_corner_geometry<T: Decide>(
    (vertex, mixed): (VertexKey, MixedVertex),
    links: &[&Link<T>],
    faces: &[FaceKey],
    (p, normals): (Point3<T>, [Vec3<T>; 3]),
    (size, kind): (Size<T>, BlendKind),
    band: Band,
) -> Result<MixedGeometry<T>, BlendError> {
    let radius = size.get();
    // The odd link is the pair trihedron's third edge, and each pair
    // link's face of the odd edge is its other face there.
    let odd: Vec<&Link<T>> = links
        .iter()
        .copied()
        .filter(|l| l.edge() == mixed.pair.third)
        .collect();
    let pair: Vec<(&Link<T>, FaceKey)> = links
        .iter()
        .filter_map(|&l| mixed.pair.other_of(l.edge()).map(|f| (l, f)))
        .collect();
    let ([odd], [p1, p2]) = (&odd[..], &pair[..]) else {
        return Err(disagrees(
            EntityId::Vertex(vertex),
            "a mixed corner's links are not its odd edge's and two others",
        ));
    };
    let (odd, (p1, f1), (p2, f2)) = (*odd, *p1, *p2);
    let host = mixed.pair.shared;
    let slot = |f: FaceKey| {
        faces.iter().position(|g| *g == f).ok_or_else(|| {
            disagrees(
                EntityId::Vertex(vertex),
                "a mixed corner's link stands on a face the corner lacks",
            )
        })
    };
    let n_e = normals[slot(host)?];
    let mut feet = [Foot::At(p); 3];
    let (arcs, surface) = match kind {
        BlendKind::Fillet => {
            let axis_of = |l: &Link<T>| match l.blend.surface {
                Surface::Cylinder { frame, .. } => Ok((frame.origin(), frame.axis_unit())),
                _ => Err(disagrees(
                    EntityId::Vertex(vertex),
                    "a mixed corner's plane–plane fillet band is not a cylinder",
                )),
            };
            let (o_odd, a_odd_unit) = axis_of(odd)?;
            let a_odd = a_odd_unit.get();
            // The odd band's axis pierces `E` at `p_e`; the rests lie in
            // the plane `r` off `E` on the pair balls' side.
            let p_e = o_odd + a_odd * ((p - o_odd).dot(n_e) / a_odd.dot(n_e));
            let toward = signed(p1.convexity, radius);
            let q = p_e - n_e * toward;
            let section = |l: &Link<T>, centre: Point3<T>, normal: geom_core::UnitVec3<T>| {
                (
                    l.edge(),
                    BallSection {
                        centre,
                        normal,
                        radius,
                    },
                )
            };
            // Each pair ball's rest, where its axis passes nearest `q`.
            let rest = |l: &Link<T>| -> Result<(EdgeKey, BallSection<T>), BlendError> {
                let (o, a) = axis_of(l)?;
                Ok(section(l, o + a.get() * (q - o).dot(a.get()), a))
            };
            let rests = [rest(p1)?, rest(p2)?];
            for (f, (_, r)) in [f1, f2].into_iter().zip(rests) {
                feet[slot(f)?] = Foot::At(r.centre + normals[slot(f)?] * toward);
            }
            feet[slot(host)?] = Foot::PerEdge(rests.map(|(e, r)| (e, r.centre + n_e * toward)));
            // The patch's ring: `r + r` through the one mint, then decided a
            // ring on the run's band like any producer's torus.
            let at = EntityId::Vertex(vertex);
            let ring = crate::blend::arms::corner_ring(size, at, band)?;
            (
                CornerArcs::Mixed {
                    sections: [rests[0], rests[1], section(odd, q, a_odd_unit)],
                    host: (p_e, ring.major_radius()),
                },
                Surface::Torus {
                    frame: frame_about(q, a_odd_unit, rests[0].1.centre - q, band).map_err(
                        carrier_frame_refused(
                            BlendSite::Joint { vertex },
                            EntityId::Vertex(vertex),
                        ),
                    )?,
                    ring,
                },
            )
        }
        BlendKind::Chamfer => {
            let trim = |l: &Link<T>, f: FaceKey| {
                l.trim_on(f).and_then(|(c, _)| c.as_line()).ok_or_else(|| {
                    disagrees(
                        EntityId::Vertex(vertex),
                        "a mixed corner's chamfer trimline is not a line",
                    )
                })
            };
            let mut walls = [p; 2];
            for (wall, (l, f)) in walls.iter_mut().zip([(p1, f1), (p2, f2)]) {
                let (a, b) = (trim(l, f)?, trim(odd, f)?);
                *wall = line_meet(a, b, a.dir.get().cross(b.dir.get()));
                feet[slot(f)?] = Foot::At(*wall);
            }
            // The chord the odd strip leaves in `E`, between its two
            // trimlines' crossings of `E`, and the chord strip's trimline
            // `s` in from it, toward the vertex.
            let pierce = |f: FaceKey| -> Result<Point3<T>, BlendError> {
                let l = trim(odd, f)?;
                Ok(l.origin + l.dir.get() * ((p - l.origin).dot(n_e) / l.dir.get().dot(n_e)))
            };
            let (g1, g2) = (pierce(f1)?, pierce(f2)?);
            let d = UnitVec3::squared(g2 - g1);
            let w = perp_unit(p - g1, d);
            let chord_trim = geom::Line {
                origin: g1 + w * radius,
                dir: d,
            };
            let on_chord = |l: &Link<T>| -> Result<(EdgeKey, Point3<T>), BlendError> {
                let a = trim(l, host)?;
                Ok((
                    l.edge(),
                    line_meet(a, chord_trim, a.dir.get().cross(d.get())),
                ))
            };
            let host_feet = [on_chord(p1)?, on_chord(p2)?];
            feet[slot(host)?] = Foot::PerEdge(host_feet);
            let Surface::Plane { frame, .. } = odd.blend.surface else {
                return Err(disagrees(
                    EntityId::Vertex(vertex),
                    "a mixed corner's odd chamfer strip is not a plane",
                ));
            };
            let n_s = frame.axis();
            // The patch closes the corner on the side `E` and the odd
            // strip face out to.
            (
                CornerArcs::Chords,
                chamfer_corner_patch([walls[0], host_feet[0].1, walls[1]], n_e + n_s, band)
                    .map_err(carrier_frame_refused(
                        BlendSite::Joint { vertex },
                        EntityId::Vertex(vertex),
                    ))?,
            )
        }
    };
    let meets = |(l, f): (&Link<T>, FaceKey)| -> Result<PairFeet<T>, BlendError> {
        let (wall, on_e) = (feet[slot(f)?].of(l.edge()), feet[slot(host)?].of(l.edge()));
        let (Some(wall), Some(host)) = (wall, on_e) else {
            return Err(disagrees(
                EntityId::Vertex(vertex),
                "a mixed corner's pair band has no feet",
            ));
        };
        Ok(PairFeet {
            edge: l.edge(),
            wall,
            host,
        })
    };
    let pair = [meets((p1, f1))?, meets((p2, f2))?];
    Ok(MixedGeometry {
        arcs,
        feet,
        surface,
        convexity: p1.convexity,
        host_normal: n_e,
        pair,
    })
}

/// The chamfer's three feet at one corner: on each support, where the
/// two incident strips' trimlines on that support cross.
///
/// Exactly two of the corner's admitted links touch each support (the
/// corner is trivalent and fully requested), and each link's trimline
/// on that support is the one keyed to it by
/// `Link::face_a`/`Link::face_b` — read by support key, never by slot
/// order.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the planar
// band, reading brackets only through the piece meters and seam_split_param's window test
fn chamfer_feet<T: Decide + Bounds>(
    faces: &CornerFaces,
    links: &CornerLinks<'_, T>,
    vertex_point: Point3<T>,
) -> Result<[Point3<T>; 3], BlendError> {
    let (seed, others) = links.sorted();
    let mut feet = [vertex_point; 3];
    for (slot, &face) in faces.as_slice().iter().enumerate() {
        let mut on_face = core::iter::once(&seed)
            .chain(others.iter())
            .filter_map(|o| {
                let l = o.link();
                let (trim, _) = l.trim_on(face)?;
                match trim.as_line() {
                    Some(line) => Some(Ok(line)),
                    None => Some(Err(unbuilt_geometry(
                        EntityId::Edge(l.edge()),
                        "a chamfer strip's trimline is not a line",
                    ))),
                }
            });
        let (Some(first), Some(second)) = (on_face.next(), on_face.next()) else {
            return Err(invariant_broken(
                EntityId::Face(face),
                "a corner's support does not carry two requested edges",
            ));
        };
        let (a, b) = (first?, second?);
        // Both trimlines lie in this support, so their cross product
        // is the support's own normal up to a nonzero scale — and
        // `line_meet`'s ratio is invariant under that scale, so no
        // second reading of the face's stored plane is needed.
        feet[slot] = line_meet(a, b, a.dir.get().cross(b.dir.get()));
    }
    Ok(feet)
}

/// One junction, planned: the junction, the link its reading is read
/// off — the one whose host-side traversal starts there — and the
/// reading ([`junction::read`]).
pub(in crate::blend) struct JunctionPlan<'a, T: Real> {
    pub(in crate::blend) junction: &'a HostJunction,
    pub(in crate::blend) reader: EdgeKey,
    pub(in crate::blend) reading: JunctionReading<T>,
}

/// Plan a junction off the source.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when a link of the junction is not
/// among `opens`, or not exactly one starts there on the host's side;
/// [`junction::mixed_trims`]' and [`junction::read`]'s.
pub(in crate::blend) fn junction_plan<'a, T: Decide>(
    body: &Body<T>,
    junction: &'a HostJunction,
    opens: &[AdmittedOpen<'_, T>],
) -> Result<JunctionPlan<'a, T>, BlendError> {
    let vertex = junction.vertex();
    let host = junction.host();
    let [a, b] = junction.links().map(|e| {
        opens
            .iter()
            .map(AdmittedOpen::link)
            .find(|l| l.edge() == e)
            .ok_or_else(|| {
                disagrees(
                    EntityId::Vertex(vertex),
                    "a junction's link is not an admitted planar link",
                )
            })
    });
    let (a, b) = (a?, b?);
    let starts = |l: &Link<T>| {
        host_side_half(body, l, host)
            .and_then(|h| body.get_half_edge(h))
            .is_some_and(|h| h.start == vertex)
    };
    let (reader, other) = match (starts(a), starts(b)) {
        (true, false) => (a, b),
        (false, true) => (b, a),
        _ => {
            return Err(disagrees(
                EntityId::Vertex(vertex),
                "not exactly one of a junction's links starts there on the host's side",
            ));
        }
    };
    let p = point_of(body, vertex)
        .ok_or_else(|| unresolved(EntityId::Vertex(vertex), "a junction's stored point"))?;
    let trims = junction::mixed_trims(body, reader, host)?;
    Ok(JunctionPlan {
        junction,
        reader: reader.edge(),
        reading: junction::read(p, reader, &trims, other)?,
    })
}

/// One link of a band with junctions, or of a lone band about a circular
/// rim ([`own_trims`]), planned: its host, its two trims
/// ([`junction::mixed_trims`]) and the surface its run's band face
/// carries ([`junction::band_chart`]).
pub(in crate::blend) struct MixedLinkPlan<T: Real> {
    pub(in crate::blend) edge: EdgeKey,
    pub(in crate::blend) host: FaceKey,
    pub(in crate::blend) mate: FaceKey,
    pub(in crate::blend) trims: (MixedTrim<T>, MixedTrim<T>),
    pub(in crate::blend) surface: Surface<T>,
}

/// **Whether `open`'s links are planned one by one** ([`MixedLinkPlan`]):
/// a band with junctions, and a lone link about a circular rim, whose
/// trims are arcs and whose face needs its own chart.
pub(in crate::blend) fn own_trims<T: Decide>(open: &OpenBand<'_, T>) -> bool {
    !open.junctions().is_empty() || open.first().link().arm.is_coaxial()
}

/// Plan every link of `open` ([`own_trims`]) off the source: each link's
/// host is the face its junction shares, or `face_a` on a lone link,
/// where neither support is one; each run's band chart
/// ([`OpenBand::runs`]) is read at the first junction its first link
/// meets, if any.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] for a link of a band with junctions
/// meeting no planned one; [`junction::mixed_trims`]' and [`junction::band_chart`]'s.
pub(in crate::blend) fn mixed_link_plans<T: Decide>(
    body: &Body<T>,
    open: &OpenBand<'_, T>,
    junctions: &[JunctionPlan<'_, T>],
    band: Band,
) -> Result<Vec<MixedLinkPlan<T>>, BlendError> {
    let met = |l: &Link<T>| {
        junctions
            .iter()
            .find_map(|jp| jp.junction.mate_of(l.edge()).map(|mate| (jp, mate)))
            .ok_or_else(|| {
                disagrees(
                    EntityId::Edge(l.edge()),
                    "a link of a band with junctions meets no planned junction",
                )
            })
    };
    // A lone link meets no junction: its host is `face_a`, and its chart
    // is read at none.
    let lone = open.junctions().is_empty();
    let mut plans = Vec::new();
    for run in open.runs() {
        let links = run.map(AdmittedOpen::link);
        let reading = if lone {
            None
        } else {
            Some(&met(links.first())?.0.reading)
        };
        let surface = junction::band_chart(body, &links, reading, band)?;
        for &l in links.iter() {
            let (host, mate) = if lone {
                (l.face_a, l.face_b)
            } else {
                let (jp, mate) = met(l)?;
                (jp.junction.host(), mate)
            };
            plans.push(MixedLinkPlan {
                edge: l.edge(),
                host,
                mate,
                trims: junction::mixed_trims(body, l, host)?,
                surface: surface.clone(),
            });
        }
    }
    Ok(plans)
}

/// **Every planned station, as support admission reads them**
/// ([`PlannedStation`]): each corner on its three faces, each cut-off
/// on its band's two supports, each turn at the
/// trimlines' crossing on its shared face and at its foot on each of its
/// third edge's faces, and each junction at its host foot on the host
/// and its mate foot on each mate.
pub(in crate::blend) fn planned_stations<T: Real>(
    corners: &[Corner<'_, T>],
    cut_offs: &[CutOffPlan<'_, T>],
    turns: &[Turn<T>],
    junctions: &[JunctionPlan<'_, T>],
) -> Vec<PlannedStation<T>> {
    let mut planned = Vec::new();
    for c in corners {
        let kind = |f: FaceKey| match c.mixed {
            None => StationKind::Corner,
            Some(m) if m.pair.shared == f => StationKind::MixedHost,
            Some(_) => StationKind::MixedFoot,
        };
        let on = c.faces.as_slice().iter().zip(c.feet);
        planned.push(PlannedStation {
            vertex: c.links.vertex(),
            on: on.map(|(f, foot)| (*f, foot, kind(*f))).collect(),
        });
    }
    for c in cut_offs {
        let l = c.link.link();
        let on = [(l.face_a, c.end.foot_a), (l.face_b, c.end.foot_b)];
        planned.push(PlannedStation {
            vertex: c.end.vertex,
            on: on
                .map(|(f, p)| (f, Foot::At(p), StationKind::CutOff))
                .to_vec(),
        });
    }
    for t in turns {
        let shared = t.meet.trihedron.shared;
        let on = core::iter::once(shared)
            .chain(t.meet.trihedron.others)
            .filter_map(|f| {
                let kind = if f == shared {
                    StationKind::Mitre
                } else {
                    StationKind::TurnFoot
                };
                t.trim_end(f).map(|p| (f, Foot::At(p), kind))
            })
            .collect();
        planned.push(PlannedStation {
            vertex: t.vertex,
            on,
        });
    }
    for jp in junctions {
        let j = jp.junction;
        let mut on = vec![(
            j.host(),
            Foot::At(jp.reading.host_foot),
            StationKind::JunctionHost,
        )];
        on.extend(
            j.mates()
                .map(|f| (f, Foot::At(jp.reading.mate_foot), StationKind::JunctionMate)),
        );
        planned.push(PlannedStation {
            vertex: j.vertex(),
            on,
        });
    }
    planned
}

/// One cut-off end of a planar band, planned: the link that ends there
/// and the end ([`EndCut`]).
pub(in crate::blend) struct CutOffPlan<'a, T: Real> {
    pub(in crate::blend) link: AdmittedOpen<'a, T>,
    pub(in crate::blend) end: EndCut<T>,
}

/// Plan the cut-off of `link` at `vertex`: each support's trimline
/// carried along itself to the end face, and the end curve of the
/// `section` the battery picked — a chamfer's chord, a fillet's arc of
/// a circle or an ellipse about the spine's crossing. A band about a
/// circular rim ends square to it, so its trim circles are carried along
/// the rim's tangent at the vertex, from their ends there.
///
/// # Errors
///
/// [`EndCut::plan`]'s, and [`BlendError::UnsupportedGeometry`] when a
/// trimline is neither a line nor a rim's trim circle.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the planar
// band, reading brackets only through the piece meters and seam_split_param's window test
pub(in crate::blend) fn cut_off_plan<'a, T: Decide + Bounds>(
    body: &Body<T>,
    link: AdmittedOpen<'a, T>,
    vertex: VertexKey,
    section: EndSection<T>,
    band: Band,
) -> Result<CutOffPlan<'a, T>, BlendError> {
    let l = link.link();
    let ((q_a, q_b), along, spine) = if l.arm.is_coaxial() {
        let p = point_of(body, vertex)
            .ok_or_else(|| unresolved(EntityId::Vertex(vertex), "a cut-off's old vertex"))?;
        let (trim_a, trim_b) = junction::mixed_trims(body, l, l.face_a)?;
        let starts_on_a = host_side_half(body, l, l.face_a)
            .and_then(|h| body.get_half_edge(h))
            .is_some_and(|h| h.start == vertex);
        let q_a = trim_a.foot(p, starts_on_a);
        let RimStation { tangent, ball } =
            RimStation::of(&l.blend.record.band, p).ok_or_else(|| {
                disagrees(
                    EntityId::Edge(l.edge()),
                    "a band about a circular rim has no axis",
                )
            })?;
        let spine = match (l.blend.record.band, ball) {
            (BandRecord::Torus { tube, .. }, Some(ball)) => Some(SpineAt {
                point: ball.centre,
                radius: tube,
                toward_a: q_a - ball.centre,
                across: Some(ball.normal),
            }),
            _ => None,
        };
        ((q_a, trim_b.foot(p, !starts_on_a)), tangent.get(), spine)
    } else {
        let geom::Line {
            origin: q_a,
            dir: along,
        } = open_trimline(l, l.face_a)?;
        let q_b = open_trimline(l, l.face_b)?.origin;
        let spine = SpineAt::of_cylinder(&l.blend.surface);
        ((q_a, q_b), along.get(), spine)
    };
    let end = EndCut::plan(
        body,
        vertex,
        l.edge(),
        (l.face_a, l.face_b),
        (q_a, q_b),
        along,
        section,
        (spine, band),
    )?;
    Ok(CutOffPlan { link, end })
}

/// One turn, planned: the two links that end at it and what the carve
/// mints there.
pub(in crate::blend) struct TurnPlan<'a, T: Real> {
    /// The battery's turn.
    pub(in crate::blend) turn: &'a Turn<T>,
    /// The two links, in the order of the turn's trihedron edges.
    pub(in crate::blend) links: [AdmittedOpen<'a, T>; 2],
    /// The foot's parameter on the third edge's stored carrier, which
    /// every piece a split leaves of it shares.
    at: T,
    /// The mitre's carrier: the chord where two plane bands cross, or
    /// the ellipse where two cylinder bands do.
    mitre: ContactCarrier<T>,
    /// The turn's overrun with its planned cut-off, read through
    /// [`TurnPlan::overrun`]: minted in [`turn_plan`] by one match on the
    /// turn's run-out, which no other code writes.
    overrun: Option<PlannedOverrun<'a, T>>,
}

impl<'a, T: Real> TurnPlan<'a, T> {
    /// The turn's overrun, planned; `None` at a mitre.
    pub(in crate::blend) fn overrun(&self) -> Option<&PlannedOverrun<'a, T>> {
        self.overrun.as_ref()
    }
}

/// **An overrun with its far band's cut-off at the near band's face of
/// the third edge** ([`EndCut::plan`]).
pub(in crate::blend) struct PlannedOverrun<'a, T: Real> {
    /// The battery's overrun.
    pub(in crate::blend) of: &'a Overrun<T>,
    /// The overrun edge's carrier, a piece of the cut-off's end curve.
    pub(in crate::blend) carrier: ContactCarrier<T>,
    /// The cut-off's whole sliver at that face, which arm (c) meters.
    pub(in crate::blend) sliver: CapSliver<T>,
}

/// The refusal for a fillet turn whose two cylinders the section door
/// does not cut in an ellipse.
const MITRE_NOT_AN_ELLIPSE: &str = "a turn's two cylinder bands do not meet in an ellipse the \
     equal-cylinder section admits";

/// **Plan a turn**: the mitre between the bands, from the trimlines'
/// crossing on the shared face down to the foot on the third edge,
/// both read by the battery ([`Turn`]).
///
/// A chamfer's two plane bands cross in the line through both points,
/// each lying in both planes. A fillet's are two cylinders of the one
/// request's radius, each tangent to the shared face, so their axes
/// meet and the section is two ellipses in the axes' bisector planes.
/// The mitre is the one in the bisector plane through the axes' meeting
/// point whose normal is the difference of the two edges' unit
/// directions out of the vertex: the section door is handed each band's
/// cylinder with its axis along that direction, and its `a₁ − a₂`
/// ellipse is the mitre.
/// `at` is the foot's parameter on the third edge, read by the caller.
///
/// At an overrun the far band is planned cut off at the near band's
/// face of the third edge, as any cut-off is ([`EndCut::plan`]), in the
/// section the battery picked ([`Overrun::section`]): its feet are the
/// far foot on the third edge and its trimline on the shared face met
/// with the near band's requested edge, the overrun edge is its end
/// curve's piece from the mitre's end to the far foot, and the sliver
/// between the feet and the vertex is what the ring pass meters.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when the links are not the turn's two
/// requested edges or the vertex does not read;
/// [`BlendError::UnsupportedGeometry`] when a band is not the verb's
/// surface or the section door refuses the pair definitely;
/// [`BlendError::Escalated`] when it cannot decide the pair;
/// [`cut_off_plan`]'s for an overrun's cut-off.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the planar
// band, reading brackets only through the piece meters and seam_split_param's window test
pub(in crate::blend) fn turn_plan<'a, T: Decide + Bounds>(
    body: &Body<T>,
    turn: &'a Turn<T>,
    links: [AdmittedOpen<'a, T>; 2],
    at: T,
    kind: BlendKind,
    band: Band,
) -> Result<TurnPlan<'a, T>, BlendError> {
    let vertex = turn.vertex;
    let links = match links {
        [a, b] if [a.edge(), b.edge()] == turn.meet.trihedron.edges => [a, b],
        [a, b] if [b.edge(), a.edge()] == turn.meet.trihedron.edges => [b, a],
        _ => {
            return Err(disagrees(
                EntityId::Vertex(vertex),
                "a turn's admitted links are not its two requested edges",
            ));
        }
    };
    let mitre = match (turn.meet.seam, kind) {
        (Some(seam), _) => ContactCarrier::Seam {
            curve: seam
                .carrier(band.zero())
                .ok_or_else(|| unbuilt_end(UnbuiltEnd::SeamUnread { vertex, kind }))?,
            turn: vertex,
        },
        (None, BlendKind::Chamfer) => ContactCarrier::Chord,
        (None, BlendKind::Fillet) => {
            let unbuilt = || unbuilt_geometry(EntityId::Vertex(vertex), MITRE_NOT_AN_ELLIPSE);
            let p = point_of(body, vertex)
                .ok_or_else(|| unresolved(EntityId::Vertex(vertex), "a turn's vertex"))?;
            let cylinder = |l: &Link<T>, axis: Vec3<T>| match l.blend.surface {
                Surface::Cylinder {
                    frame: carrier_frame,
                    radius,
                    ..
                } => {
                    // The band's own cylinder, its axis turned out of the
                    // vertex along the edge's chord.
                    let frame =
                        frame_along(carrier_frame.origin(), axis, carrier_frame.u_ref(), band)
                            .map_err(carrier_frame_refused(
                                BlendSite::Joint { vertex },
                                EntityId::Vertex(vertex),
                            ))?;
                    Ok(Surface::Cylinder { frame, radius })
                }
                _ => Err(unbuilt()),
            };
            let [l1, l2] = [links[0].link(), links[1].link()];
            // The two radii are the one request's radius: equal by
            // construction, so the table's radius margin decides Zero.
            let section = cylinder_cylinder_section(
                &cylinder(l1, turn.meet.out[0])?,
                &cylinder(l2, turn.meet.out[1])?,
                &mitre_region(body, turn, [l1, l2], p),
                band,
            )
            .map_err(|e| match e {
                SectionError::Escalated(margin) => BlendError::Escalated {
                    site: BlendSite::Joint { vertex },
                    decision: BlendDecision::MitreSection,
                    source: margin.reading(),
                },
                // The bisector pose's closed form or its refusal: no cap
                // is reached here.
                _ => unbuilt(),
            })?;
            let EqualCylinderSection::TwoEllipses { e1, .. } = section else {
                return Err(unbuilt());
            };
            ContactCarrier::Transverse(e1)
        }
    };
    let overrun = match &turn.run_out {
        TurnRunOut::Mitre(_) => None,
        TurnRunOut::Overrun(of) => {
            let end = cut_off_plan(body, links[of.far], vertex, of.section.clone(), band)?.end;
            Some(PlannedOverrun {
                of,
                carrier: end.carrier(),
                sliver: end.sliver,
            })
        }
    };
    Ok(TurnPlan {
        turn,
        links,
        at,
        mitre,
        overrun,
    })
}

/// **The region a fillet turn's mitre section is consumed on**: the
/// ball a cover names ([`ExtentBall::of_cover`]) of the hull of each
/// band's edge cover and its two trimlines' covers, each trimline over
/// the window from the vertex `p` and the edge's far end to where the
/// turn ends it ([`Turn::trim_end`]). It holds both bands over their
/// edges' runs and the turn's run-out
/// (`a_turns_mitre_region_holds_both_bands`,
/// `an_asymmetric_overruns_mitre_region_holds_both_bands`). A run that
/// does not read reads the poison ball ([`ExtentBall::of_covered`]),
/// which the section door escalates.
fn mitre_region<T: Decide>(
    body: &Body<T>,
    turn: &Turn<T>,
    links: [&Link<T>; 2],
    p: Point3<T>,
) -> ExtentBall<T> {
    let band_cover = |l: &Link<T>| -> Option<geom::cover::Cover<T>> {
        let far = point_of(body, l.far_end(turn.vertex))?;
        // cover-reader: two-sided — each link's edge cover is hulled with its trimlines' covers as the region a fillet turn's mitre section is read across, which levers cc_axes_parallel: its Zero refuses the mitre (parallel rulings, no ellipse) and its nonzero serves the bisector ellipse, so a looser cover decides nonzero sooner and serves the ellipse on a tilt the band holds, and a tighter one decides parallel on a tilt the bands exceed
        let edge = topo::edge_cover(body, l.edge()).ok()?;
        l.supports().into_iter().try_fold(edge, |hull, face| {
            let ended = turn.trim_end(face)?;
            let curve = &l.trim_on(face)?.0;
            let line = curve.as_line()?;
            let [a, b, c] = [p, far, ended].map(|x| line.param(x));
            let window = geom::cover::ParamWindow::new(a.min(b).min(c), a.max(b).max(c));
            Some(hull.hull(curve.cover_over(window).ok()?))
        })
    };
    let [a, b] = links.map(band_cover);
    ExtentBall::of_covered(a.zip(b).map(|(a, b)| a.hull(b)).as_ref())
}

/// **What the plan read for the blank carve**, in one value because the
/// eight are one reading of one source body and travel together: the
/// PLANAR open bands and their links, the corners, cut-offs and turns
/// their ends terminate at, the junctions inside them, each
/// link of a band with junctions, and the support faces they are carved
/// along.
pub(in crate::blend) struct BlankPlan<'a, T: Real> {
    pub(in crate::blend) bands: &'a [&'a OpenBand<'a, T>],
    pub(in crate::blend) opens: &'a [AdmittedOpen<'a, T>],
    pub(in crate::blend) corners: &'a [Corner<'a, T>],
    pub(in crate::blend) cut_offs: &'a [CutOffPlan<'a, T>],
    pub(in crate::blend) turns: &'a [TurnPlan<'a, T>],
    pub(in crate::blend) junctions: &'a [JunctionPlan<'a, T>],
    pub(in crate::blend) mixed: &'a [MixedLinkPlan<T>],
    pub(in crate::blend) supports: &'a [RequestedBoundary<T>],
}

/// One band face the blank carve leaves: the link it is ordered and
/// named by, the face, and the surface it carries.
pub(in crate::blend) type BandRow<'a, T> = (AdmittedOpen<'a, T>, FaceKey, Surface<T>);

/// The one half-edge of `face`'s cycles that starts at `foot` — where a
/// trimline chord hangs. Read LIVE: each chord splits the face under it,
/// and a foot of valence one or two meets the shrinking face once.
fn half_from<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    foot: VertexKey,
) -> Result<HalfEdgeKey, BlendError> {
    let (he, _, _, _) = chord_site(body, face, |row| row.1 == foot, 0, 0)?;
    Ok(he)
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the planar
// band, reading brackets only through the piece meters and seam_split_param's window test
#[allow(clippy::type_complexity, clippy::too_many_lines)]
pub(in crate::blend) fn blank_phase<'a, T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    plan: &BlankPlan<'a, T>,
    sources: &SourceFaces,
    rec: &mut BlendNaming,
    tol: Tol,
    kind: BlendKind,
) -> Result<(Vec<BandRow<'a, T>>, Vec<FaceKey>, Described<T>), BlendError> {
    let (bands, opens, corners, cut_offs, turns, junctions, mixed, supports) = (
        plan.bands,
        plan.opens,
        plan.corners,
        plan.cut_offs,
        plan.turns,
        plan.junctions,
        plan.mixed,
        plan.supports,
    );
    // A link planned on its own ([`own_trims`]) reads its trims off that
    // plan, a straight one's as the arm's trimline and a torus's as its
    // circle.
    let mixed_trim = |edge: EdgeKey, face: FaceKey| -> Result<Option<&MixedTrim<T>>, BlendError> {
        let Some(m) = mixed.iter().find(|m| m.edge == edge) else {
            return Ok(None);
        };
        if m.host == face {
            Ok(Some(&m.trims.0))
        } else if m.mate == face {
            Ok(Some(&m.trims.1))
        } else {
            Err(disagrees(
                EntityId::Face(face),
                "a mixed link's trim is read on a face that is neither its host nor its mate",
            ))
        }
    };
    // The carve is one shape for both verbs — feet, trimline chords
    // between them, a kef per link, the corner fusion and the cut-offs'
    // folds. What differs is what each new edge IS: the fillet's band
    // touches its supports tangentially, turns its corner on an arc and
    // ends in an arc; the chamfer's meets them at an angle and closes
    // its corner and its ends on chords.
    let trim_carrier = |edge: EdgeKey, face: FaceKey| -> Result<ContactCarrier<T>, BlendError> {
        match kind {
            BlendKind::Fillet => {
                let l = opens
                    .iter()
                    .map(|o| o.link())
                    .find(|l| l.edge() == edge)
                    .ok_or_else(|| {
                        disagrees(EntityId::Edge(edge), "a support's chord is no open link")
                    })?;
                Ok(ContactCarrier::TrimLine(open_trimline(l, face)?))
            }
            BlendKind::Chamfer => Ok(ContactCarrier::Chord),
        }
    };
    let mut described: Described<T> = Vec::new();
    if opens.is_empty() {
        return Ok((Vec::new(), Vec::new(), described));
    }
    // Per (station vertex, support face): the foot vertex the carve
    // landed there — a strut's far end or a split rim's new vertex.
    let mut foot_of: BTreeMap<(VertexKey, FaceKey), VertexKey> = BTreeMap::new();
    let foot_at =
        |foot_of: &BTreeMap<(VertexKey, FaceKey), VertexKey>, v: VertexKey, f: FaceKey| {
            foot_of
                .get(&(v, f))
                .copied()
                .ok_or_else(|| disagrees(EntityId::Vertex(v), "a station's foot on its support"))
        };

    // ---- Per cut-off: both rims split at their feet and the end curve
    // `mef`'d across the end face ([`cut_off`]). ----
    let mut cuts: Vec<CutRims> = Vec::with_capacity(cut_offs.len());
    for c in cut_offs {
        let l = c.link.link();
        let (rims, row) = cut_off(body, &c.end, l.edge(), (l.face_a, l.face_b), rec, tol)?;
        described.push(row);
        once(
            &mut foot_of,
            (c.end.vertex, l.face_a),
            rims.a.vertex,
            EntityId::Vertex(c.end.vertex),
        )?;
        once(
            &mut foot_of,
            (c.end.vertex, l.face_b),
            rims.b.vertex,
            EntityId::Vertex(c.end.vertex),
        )?;
        cuts.push(rims);
    }

    // ---- Per turn: the third edge split at the foot, which both its
    // faces' trimlines reach there — or, at an overrun, the far band's;
    // the near band's starts at the mitre's end, out on its face at the
    // end of the far band's cut-off ([`overrun_cut`]). ----
    for t in turns {
        let foot = turn_split(body, t, rec, tol)?;
        let mut feet = [foot; 2];
        if let Some(o) = t.overrun() {
            feet[o.of.near()] = overrun_cut(body, t, o, foot, &mut described, rec, tol)?;
        }
        for (f, x) in t.turn.meet.trihedron.others.into_iter().zip(feet) {
            once(
                &mut foot_of,
                (t.turn.vertex, f),
                x,
                EntityId::Vertex(t.turn.vertex),
            )?;
        }
    }

    // ---- Per junction: the edge between its mates split at the mate
    // foot, which both mates' trimlines reach there
    // ([`junction::split_mate`]). ----
    let mut splits = Vec::with_capacity(junctions.len());
    for jp in junctions {
        let j = jp.junction;
        let split = junction::split_mate(
            body,
            j.vertex(),
            &j.links(),
            jp.reader,
            jp.reading.mate_foot,
            ExpectedSource {
                source: j.mate_edge(),
                chain: jp.reader,
            },
            rec,
            tol,
        )?;
        for f in j.mates() {
            once(
                &mut foot_of,
                (j.vertex(), f),
                split.vertex,
                EntityId::Vertex(j.vertex()),
            )?;
        }
        splits.push(split);
    }

    // ---- Per support face: a strut at every corner and turn station,
    // then a trimline chord per requested edge between its two feet. The
    // stations and the edges were walked, admitted and footed in the
    // plan phase ([`RequestedBoundary`]) — so this loop reads no source
    // geometry and has no coverage refusal of its own to make. ----
    // Per (edge, face): the half-edge of the edge now inside that
    // face's strip (for the kef), keyed structurally.
    let mut strip_half: BTreeMap<(EdgeKey, FaceKey), HalfEdgeKey> = BTreeMap::new();
    // Per vertex: its strut edges, one per support (for the corner and
    // turn fusions).
    let mut strut_of: BTreeMap<VertexKey, Vec<EdgeKey>> = BTreeMap::new();
    // Per (mixed corner, its host, pair edge): that pair band's foot there.
    let mut host_foot_of: BTreeMap<(VertexKey, FaceKey, EdgeKey), VertexKey> = BTreeMap::new();
    for support in supports {
        let f = support.face();
        for station in support.stations().iter().filter(|s| s.kind.spins_a_strut()) {
            // A mixed corner's host, below.
            let Foot::At(foot) = station.foot else {
                continue;
            };
            let v = station.vertex;
            // **NOT re-described at rest, and that is a REPORTED
            // finding rather than an oversight** (P-1b, #1116).
            //
            // This strut is a straight CHORD between two points of the
            // support surface, so on a CURVED support it is a secant —
            // it does not lie on the surface its two faces share, and
            // no chart image of that surface describes it. It therefore
            // reaches rest through the scaffolding door and tier 3's
            // transience fence names it. The fix is fillet-verb work
            // (put the strut ON the support), not a description change.
            //
            // An escalation stating the image once carried `margin:
            // Invalid` — the kernel's POISON outcome, the question never
            // validly posed — not a distance too large: on a PLANAR
            // support the f64 residual is exactly `0e0`. The class,
            // poison reaching the predicate at all, is #1143 and M10's;
            // this site is the witness for where poison enters
            // `geom_brep::EnvelopeRead::MapResidual` on a secant input.
            let created = strut_foot(body, station.half_edge, v, foot, "strut mev", tol)?;
            strut_of.entry(v).or_default().push(created.edge);
            // A junction's host foot is named with its section
            // ([`junction::record`]).
            if station.kind != StationKind::JunctionHost {
                rec.feet.push((created.vertex, v, f));
            }
            once(&mut foot_of, (v, f), created.vertex, EntityId::Vertex(v))?;
        }
        // A mixed corner's host: a strut to each pair band's foot, the
        // arriving band's first so the two lie in cycle order, then the
        // resting link's arc between them, which cuts the pocket at the
        // vertex off this face.
        for station in support.stations() {
            let Foot::PerEdge(mut order) = station.foot else {
                continue;
            };
            let v = station.vertex;
            let (c, m) = corners
                .iter()
                .find_map(|c| c.mixed.filter(|m| m.vertex == v).map(|m| (c, m)))
                .ok_or_else(|| {
                    disagrees(
                        EntityId::Vertex(v),
                        "a per-edge foot where no mixed corner is",
                    )
                })?;
            let arriving = support
                .chords()
                .iter()
                .find(|ch| ch.to == v)
                .map(|ch| ch.edge)
                .ok_or_else(|| {
                    disagrees(EntityId::Vertex(v), "a mixed corner's arriving pair edge")
                })?;
            if order[0].0 != arriving {
                order.swap(0, 1);
            }
            let mut ends = [v; 2];
            for (slot, (edge, foot)) in ends.iter_mut().zip(order) {
                let created = strut_foot(
                    body,
                    station.half_edge,
                    v,
                    foot,
                    "mixed host strut mev",
                    tol,
                )?;
                strut_of.entry(v).or_default().push(created.edge);
                rec.host_feet.push((created.vertex, v, edge));
                once(
                    &mut host_foot_of,
                    (v, f, edge),
                    created.vertex,
                    EntityId::Vertex(v),
                )?;
                *slot = created.vertex;
            }
            let (he1, he2) = (half_from(body, f, ends[0])?, half_from(body, f, ends[1])?);
            let (p1, p2) = (
                point_of(body, ends[0])
                    .ok_or_else(|| unresolved(EntityId::Vertex(ends[0]), "a foot"))?,
                point_of(body, ends[1])
                    .ok_or_else(|| unresolved(EntityId::Vertex(ends[1]), "a foot"))?,
            );
            let created = body
                .mef(
                    MefSite::Chords { he1, he2 },
                    EdgeCurveSpec::line_between(p1, p2),
                    FaceSurface::Inherit,
                    tol,
                )
                .map_err(|e| op("mixed host arc mef", e))?;
            described.push((
                created.edge,
                match c.arcs {
                    CornerArcs::Mixed {
                        host: (center, radius),
                        ..
                    } => ContactCarrier::CornerArc { center, radius },
                    CornerArcs::Ball(..) | CornerArcs::Chords => ContactCarrier::Chord,
                },
                crate::blend::chain::LinkAt::edge(m.pair.third),
            ));
            rec.trims.push((created.edge, m.pair.third, f));
        }
        for chord in support.chords() {
            // The strip is the run from the foot at `from` through the
            // edge to the foot at `to` (`MefSite::Chords` moves `he1`'s
            // side onto the new face), so the support keeps its key. A
            // pair band ends at its own foot on a mixed corner's host.
            let at = |v: VertexKey| match host_foot_of.get(&(v, f, chord.edge)) {
                Some(x) => Ok(*x),
                None => foot_at(&foot_of, v, f),
            };
            let (x, y) = (at(chord.from)?, at(chord.to)?);
            let (he1, he2) = (half_from(body, f, x)?, half_from(body, f, y)?);
            let (px, py) = (
                point_of(body, x).ok_or_else(|| unresolved(EntityId::Vertex(x), "a foot"))?,
                point_of(body, y).ok_or_else(|| unresolved(EntityId::Vertex(y), "a foot"))?,
            );
            let trim = match mixed_trim(chord.edge, f)? {
                Some(trim) => {
                    let turned = |v: VertexKey, p: Point3<T>| {
                        let round = turns
                            .iter()
                            .any(|t| t.turn.vertex == v && t.turn.meet.seam.is_some())
                            || corners.iter().any(|c| c.round && c.links.vertex() == v);
                        round.then_some(p)
                    };
                    let ends = [turned(chord.from, px), turned(chord.to, py)];
                    Some(trim.ending(ends).ok_or_else(|| {
                        disagrees(
                            EntityId::Edge(chord.edge),
                            "a turning band's trim has no end",
                        )
                    })?)
                }
                None => None,
            };
            let spec = match &trim {
                Some(trim) => trim.spec(px, py).ok_or_else(|| {
                    unbuilt_geometry(EntityId::Edge(chord.edge), "a band's trim arc on a support")
                })?,
                None => EdgeCurveSpec::line_between(px, py),
            };
            let created = body
                .mef(
                    MefSite::Chords { he1, he2 },
                    spec,
                    FaceSurface::Inherit,
                    tol,
                )
                .map_err(|e| op("trimline mef", e))?;
            described.push((
                created.edge,
                match &trim {
                    Some(trim) => trim.contact(),
                    None => trim_carrier(chord.edge, f)?,
                },
                crate::blend::chain::LinkAt::edge(chord.edge),
            ));
            // The chord runs foot(from) → foot(to): it parallels its
            // own source edge, in this support face. Birth data,
            // straight off the plan.
            rec.trims.push((created.edge, chord.edge, f));
            once(
                &mut strip_half,
                (chord.edge, f),
                chord.half_edge,
                EntityId::Edge(chord.edge),
            )?;
        }
    }

    // ---- Per link: merge the two strips across the dying edge. ----
    let mut hexagon: BTreeMap<EdgeKey, LoopKey> = BTreeMap::new();
    for o in opens {
        let e = o.link().edge();
        // `strip_half` holds a row per (boundary edge, support face)
        // carved above. A miss means the verdict's two support faces
        // for this link are not the faces whose boundary carries it.
        let half_on = |f: FaceKey| {
            strip_half
                .get(&(e, f))
                .copied()
                .ok_or_else(|| disagrees(EntityId::Face(f), "a link's support"))
        };
        let (half_a, half_b) = (half_on(o.link().face_a)?, half_on(o.link().face_b)?);
        let survivor_loop = body
            .get_half_edge(half_b)
            .map(|h| h.parent_loop)
            .ok_or_else(|| unresolved(EntityId::HalfEdge(half_b), "a carved strip's half"))?;
        sources.kef_minted(body, half_a, "edge-strip kef", tol)?;
        once(&mut hexagon, e, survivor_loop, EntityId::Edge(e))?;
    }

    // ---- Per junction: once both links' strips are merged, it passes
    // by its passage ([`junction::pass`]): the strut and the junction
    // vertex retire and the split's piece becomes the section, or the
    // band carries through the cut, the strips keyed to the loop that
    // died moving to the one that kept the face. ----
    for band in bands {
        let named: Vec<EdgeKey> = band.links().map(|o| o.edge()).collect();
        for j in band.junctions() {
            let v = j.vertex();
            let Some(ix) = junctions.iter().position(|jp| jp.junction.vertex() == v) else {
                return Err(disagrees(
                    EntityId::Vertex(v),
                    "an admitted junction is unplanned",
                ));
            };
            let strut = match strut_of.get(&v).map(Vec::as_slice) {
                Some(&[strut]) => strut,
                _ => {
                    return Err(invariant_broken(
                        EntityId::Vertex(v),
                        "a junction did not receive one strut, on the face its links share",
                    ));
                }
            };
            let at = junction::AtJunction {
                vertex: v,
                strut,
                host_foot: foot_at(&foot_of, v, j.host())?,
                split: &splits[ix],
                section: junctions[ix].reading.section,
                reader: junctions[ix].reader,
            };
            let carried = junction::pass(
                body,
                j.passage(),
                &at,
                &named,
                sources,
                &mut described,
                rec,
                tol,
            )?;
            if let Some(Carried { killed, kept }) = carried {
                for merged in hexagon.values_mut().filter(|l| **l == killed) {
                    *merged = kept;
                }
            }
        }
    }

    let hex_face = |body: &Body<T>, e: EdgeKey| -> Option<FaceKey> {
        Some(body.get_loop(*hexagon.get(&e)?)?.face)
    };

    // ---- Per corner: three arcs, then the corner fusion. ----
    let mut corner_faces = Vec::with_capacity(corners.len());
    for c in corners {
        let vertex = c.links.vertex();
        // One arc off one incident link's merged strip: the mint the
        // loop below runs once per link, hoisted so the SEEDED link and
        // the rest reach the same body of code.
        let arc_of = |body: &mut Body<T>,
                      o: &AdmittedOpen<'_, T>,
                      described: &mut Described<T>,
                      rec: &mut BlendNaming|
         -> Result<EdgeKey, BlendError> {
            let l = o.link();
            let f = hex_face(body, l.edge())
                .ok_or_else(|| unresolved(EntityId::Edge(l.edge()), "a merged strip's face"))?;
            // The arc spans the two feet flanking the corner in the
            // merged strip's cycle: from the foot whose half-edge ENDS
            // at the corner to the foot two positions on.
            let (he1, he2, v1, v2) = chord_site(
                body,
                f,
                |row| body.half_edge_end(row.0) == Some(vertex),
                0,
                2,
            )?;
            let (p1, p2) = (
                point_of(body, v1)
                    .ok_or_else(|| unresolved(EntityId::Vertex(v1), "an arc foot's vertex"))?,
                point_of(body, v2)
                    .ok_or_else(|| unresolved(EntityId::Vertex(v2), "an arc foot's vertex"))?,
            );
            let created = body
                .mef(
                    MefSite::Chords { he1, he2 },
                    EdgeCurveSpec::line_between(p1, p2),
                    FaceSurface::Inherit,
                    tol,
                )
                .map_err(|e| op("corner-arc mef", e))?;
            // A mixed corner's link meets each band along that band's
            // section, a row of both charts, as a junction's does.
            let carrier = match &c.arcs {
                CornerArcs::Mixed { sections, .. } => sections
                    .iter()
                    .find(|(e, _)| *e == l.edge())
                    .map(|(_, s)| ContactCarrier::Section(*s))
                    .ok_or_else(|| {
                        disagrees(EntityId::Edge(l.edge()), "a mixed corner's link section")
                    })?,
                CornerArcs::Ball(center, radius) => {
                    let section = l
                        .arm
                        .is_coaxial()
                        .then(|| BallSection::of(&l.blend.record.band, *center))
                        .flatten();
                    match section {
                        Some(section) => ContactCarrier::Section(section),
                        None => ContactCarrier::CornerArc {
                            center: *center,
                            radius: *radius,
                        },
                    }
                }
                CornerArcs::Chords => ContactCarrier::Chord,
            };
            described.push((
                created.edge,
                carrier,
                crate::blend::chain::LinkAt::edge(l.edge()),
            ));
            rec.arcs.push((created.edge, vertex, l.edge()));
            Ok(created.edge)
        };
        // The seed's arc is a VALUE: `sorted` keeps one link in a slot
        // of its own, so there is no "no arc was minted" state to
        // reach. The seed is the LOWEST-KEYED incident link, which is
        // the only thing read of it here and below.
        let (seed, others) = c.links.sorted();
        let first_arc = arc_of(body, &seed, &mut described, rec)?;
        for o in &others {
            arc_of(body, o, &mut described, rec)?;
        }
        // Fuse the corner's pieces: kef the struts that still separate
        // two faces (sorted), kev the last one together with the sharp
        // vertex.
        let mut struts_here: Vec<EdgeKey> = strut_of.get(&vertex).cloned().unwrap_or_default();
        struts_here.sort_unstable();
        // Also checked here rather than inherited: `strut_of` holds one
        // strut per (corner vertex, support face) — `foot_of`'s key
        // refuses a second — and at a mixed corner two more on `E`, one
        // per pair edge (`host_foot_of`'s key) — so a uniform corner's
        // three are one on each support and a mixed corner's four one on
        // each face the odd edge lies in and two on `E`, which is the
        // whole premise of the one-spur fusion below.
        let expected = if c.mixed.is_some() { 4 } else { 3 };
        if struts_here.len() != expected {
            return Err(invariant_broken(
                EntityId::Vertex(vertex),
                "a corner did not receive its struts: one on each support, and at a mixed \
                 corner two on the face the pair shares",
            ));
        }
        let mut spur: Option<EdgeKey> = None;
        for s in struts_here {
            // Every strut was minted by this phase's `mev` above and is
            // killed at most once, in this loop, by the `kef` below.
            let Some((hp, _)) = halves_of(body, s) else {
                unreachable!(
                    "corner fusion: a strut edge was minted by this phase's strut `mev` \
                     and has not been killed"
                )
            };
            if topo::readback::edge_sides(body, s).is_ok_and(|x| x.plus.face == x.minus.face) {
                if spur.replace(s).is_some() {
                    unreachable!(
                        "corner fusion: a SECOND strut survived the fusion — the corner's \
                         struts (counted immediately above) fuse to leave exactly one spur"
                    )
                }
                continue;
            }
            sources.kef_minted(body, hp, "corner-strut kef", tol)?;
        }
        // Row 0 (`D96`): NO, for both spur arms — the premise is a
        // COUNT this call checked immediately above, but WHICH strut
        // survives is the outcome of the Euler operators, not a
        // shape a type carries (`docs/SMELL-T-LOG.md`, `T-c`).
        let Some(s) = spur else {
            unreachable!(
                "corner fusion: NO strut survived the fusion — the corner's struts \
                 (counted immediately above) fuse to leave exactly one spur"
            )
        };
        let Some((hp, hm)) = halves_of(body, s) else {
            unreachable!(
                "corner fusion: the spur strut was minted by this phase and skipped \
                          by the `kef` above"
            )
        };
        // The spur's far vertex must be the sharp corner: kev from the
        // foot-side half.
        let dying = if body.half_edge_end(hm) == Some(vertex) {
            hm
        } else {
            hp
        };
        // A spur's far vertex has valence one, so the keys-only kill
        // merges no fan.
        debug_assert!(
            body.kev_merged_members(dying).is_ok_and(|m| m.is_empty()),
            "corner kev: the spur's far vertex has valence one"
        );
        body.kev(dying).map_err(|e| op("corner kev", e))?;
        // The corner patch is whatever face the first arc's non-blend
        // half now bounds.
        let Some((ahp, ahm)) = halves_of(body, first_arc) else {
            unreachable!(
                "corner fusion: the seed link's arc was minted above and nothing \
                          between here and there kills it"
            )
        };
        // `first_arc` was minted on the SEED's merged strip, so the
        // face it is not the patch of is that same strip. Read from
        // `seed`, never from `CornerLinks::first` — those are two
        // different links unless the caller happens to feed the
        // incidence lists in ascending edge order, which `sorted`
        // exists precisely not to depend on.
        let quad = hex_face(body, seed.edge());
        let patch = match (body.face_of_half_edge(ahp), body.face_of_half_edge(ahm)) {
            (Some(f1), Some(f2)) => {
                if Some(f1) == quad {
                    f2
                } else {
                    f1
                }
            }
            _ => unreachable!(
                "corner fusion: both halves of an arc this phase minted bound a face; \
                 `mef` mints the arc into two loops and the `kev` above kills neither"
            ),
        };
        rec.corners.push((patch, vertex));
        rec.dead.vertices.push(vertex);
        corner_faces.push(patch);
    }

    // ---- Per turn: the mitre across one band, then the strut and the
    // third edge's piece at the vertex retired ([`turn_fusion`]). ----
    for t in turns {
        let [b1, b2] = t.links.map(|o| hex_face(body, o.edge()));
        let (Some(b1), Some(b2)) = (b1, b2) else {
            return Err(unresolved(
                EntityId::Vertex(t.turn.vertex),
                "a turning band's merged strip face",
            ));
        };
        if b1 == b2 {
            return Err(disagrees(
                EntityId::Vertex(t.turn.vertex),
                "a turn's two links merged into one band face",
            ));
        }
        let strut = match strut_of.get(&t.turn.vertex).map(Vec::as_slice) {
            Some(&[strut]) => strut,
            _ => {
                return Err(invariant_broken(
                    EntityId::Vertex(t.turn.vertex),
                    "a turn did not receive one strut, on the face its bands share",
                ));
            }
        };
        // At an overrun the mitre is cut across the near band, whose
        // strip holds the overrun, and folded into the far one; it runs
        // from the crossing to that band's foot on its face of the third
        // edge (the mitre's end there).
        let near = t.overrun().map_or(0, |o| o.of.near());
        let v = t.turn.vertex;
        let ends = [
            foot_at(&foot_of, v, t.turn.meet.trihedron.shared)?,
            foot_at(&foot_of, v, t.turn.meet.trihedron.others[near])?,
        ];
        let cut = [b1, b2][near];
        turn_fusion(body, t, cut, strut, ends, sources, &mut described, rec, tol)?;
    }

    // ---- Per cut-off: fold the sliver into the band ([`fold_sliver`]). ----
    for (c, rims) in cut_offs.iter().zip(&cuts) {
        let e = c.link.edge();
        let band = hex_face(body, e)
            .ok_or_else(|| unresolved(EntityId::Edge(e), "a merged strip's face"))?;
        fold_sliver(body, sources, band, c.end.vertex, rims, rec, tol)?;
    }

    // One band face per run of links: a band of one link is its strip,
    // and a band with junctions keeps one face per run, the section
    // between each two. The source edges were excised across their
    // strips (the kefs above): they are gone from the result.
    let mut blend_faces = Vec::with_capacity(bands.len());
    for band in bands {
        let mut faces: Vec<FaceKey> = Vec::new();
        for run in band.runs() {
            let o = *run.first();
            let face_of = |e: EdgeKey| {
                hex_face(body, e)
                    .ok_or_else(|| unresolved(EntityId::Edge(e), "a merged strip's face"))
            };
            let f = face_of(o.edge())?;
            let surface = if !own_trims(band) {
                o.link().blend.surface.clone()
            } else {
                mixed
                    .iter()
                    .find(|m| m.edge == o.edge())
                    .map(|m| m.surface.clone())
                    .ok_or_else(|| {
                        disagrees(EntityId::Edge(o.edge()), "a mixed link is unplanned")
                    })?
            };
            for l in run.iter() {
                if face_of(l.edge())? != f {
                    return Err(disagrees(
                        EntityId::Edge(l.edge()),
                        "the links of a run across a cut carved into two faces",
                    ));
                }
                rec.dead.edges.push(l.edge());
            }
            if faces.contains(&f) {
                return Err(disagrees(
                    EntityId::Edge(o.edge()),
                    "two runs of a band with junctions merged into one face",
                ));
            }
            faces.push(f);
            junction::name_run(rec, f, &run.map(AdmittedOpen::edge));
            blend_faces.push((o, f, surface));
        }
    }
    Ok((blend_faces, corner_faces, described))
}

/// **A turn's first carve step**: split the third edge — the live piece
/// at the vertex, since a cut-off at its far end may have split it
/// already, which the plan's [`shared_rims_clear`] meters the foot
/// beyond — at the foot, and record the foot. The piece at the vertex
/// dies in [`turn_fusion`].
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when the vertex's third edge does not
/// read or is not a piece of the edge the verdict named;
/// [`BlendError::Op`] when the split refuses.
///
/// [`shared_rims_clear`]: super::end_face::shared_rims_clear
fn turn_split<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    t: &TurnPlan<'_, T>,
    rec: &mut BlendNaming,
    tol: Tol,
) -> Result<VertexKey, BlendError> {
    let linked = t.links.map(|o| o.edge());
    let Some(third) = off_edge(body, t.turn.vertex, &linked)? else {
        return Err(disagrees(EntityId::Vertex(t.turn.vertex), VALENCE));
    };
    let frag = split_fragment(
        body,
        third,
        t.turn.vertex,
        t.at,
        None,
        rec,
        "turn foot split",
        tol,
    )?;
    if frag.source != t.turn.meet.trihedron.third {
        return Err(disagrees(
            EntityId::Edge(third),
            "a turn's third edge is not a fragment of the edge the verdict named",
        ));
    }
    rec.turn_feet.push((frag.vertex, t.turn.vertex));
    retire_fragment(rec, frag.near, frag.source);
    Ok(frag.vertex)
}

/// **An overrun's cut, between the split and the trimlines**: `mev` the
/// far band's cut-off at the near band's face of the third edge, from
/// the turn foot `foot` on that edge out into the face to the mitre's
/// end, which is where the near band's trimline there starts. The edge
/// is the far band's end curve (a chamfer's chord, a fillet's arc of a
/// circle or an ellipse) and its end that band's foot on the face, as at
/// any cut-off. Returns the mitre's end.
///
/// # Errors
///
/// [`BlendError::Op`] when the `mev` refuses;
/// [`BlendError::BodyNotIntact`] where a cycle read disagrees with the
/// plan.
fn overrun_cut<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    t: &TurnPlan<'_, T>,
    planned: &PlannedOverrun<'_, T>,
    foot: VertexKey,
    described: &mut Described<T>,
    rec: &mut BlendNaming,
    tol: Tol,
) -> Result<VertexKey, BlendError> {
    let o = planned.of;
    let near = t.turn.meet.trihedron.others[o.near()];
    let he = half_from(body, near, foot)?;
    let p =
        point_of(body, foot).ok_or_else(|| unresolved(EntityId::Vertex(foot), "a turn foot"))?;
    let created = body
        .mev(
            MevSite::Fan { he1: he, he2: he },
            o.end,
            EdgeCurveSpec::line_between(p, o.end),
            tol,
        )
        .map_err(|e| op("overrun mev", e))?;
    let crease = t.links[o.far].edge();
    described.push((
        created.edge,
        planned.carrier.clone(),
        crate::blend::chain::LinkAt::edge(crease),
    ));
    rec.arcs.push((created.edge, t.turn.vertex, crease));
    rec.feet.push((created.vertex, t.turn.vertex, near));
    Ok(created.vertex)
}

/// **A turn's last carve step.** After the link `kef`s the vertex
/// carries two edges, the strut on the shared face and the third edge's
/// piece down to the foot, and both part the two band faces. The mitre
/// is `mef`'d across `band` between `ends`, the trimlines' crossing and
/// the foot, which moves the triangle of the two and the vertex onto a
/// new face; a
/// `kef` across the strut folds that triangle into the other band, and
/// the third edge's piece, now a spur, is `kev`'d with the vertex. At an
/// overrun `band` is the near band, the mitre runs to its end on that
/// band's trimline, and what it cuts off is a quadrilateral: the
/// triangle and the overrun beyond the turn foot.
///
/// # Errors
///
/// [`BlendError::Op`] when an Euler operator refuses;
/// [`BlendError::BodyNotIntact`] where a cycle read disagrees with the
/// plan; [`BlendError::SurgeryInvariant`] from the face-destroying door.
#[allow(clippy::too_many_arguments)] // the turn's plan and the carve's shared state.
fn turn_fusion<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    t: &TurnPlan<'_, T>,
    band: FaceKey,
    strut: EdgeKey,
    [crossing, end]: [VertexKey; 2],
    sources: &SourceFaces,
    described: &mut Described<T>,
    rec: &mut BlendNaming,
    tol: Tol,
) -> Result<(), BlendError> {
    let v = t.turn.vertex;
    // `MefSite::Chords` moves `he1`'s side onto the new face: the run
    // from one end through the vertex to the other.
    let (x, y) = if body.half_edge_end(half_from(body, band, crossing)?) == Some(v) {
        (crossing, end)
    } else {
        (end, crossing)
    };
    let (he1, he2) = (half_from(body, band, x)?, half_from(body, band, y)?);
    let (px, py) = (
        point_of(body, x).ok_or_else(|| unresolved(EntityId::Vertex(x), "a mitre's end"))?,
        point_of(body, y).ok_or_else(|| unresolved(EntityId::Vertex(y), "a mitre's end"))?,
    );
    let created = body
        .mef(
            MefSite::Chords { he1, he2 },
            EdgeCurveSpec::line_between(px, py),
            FaceSurface::Inherit,
            tol,
        )
        .map_err(|e| op("mitre mef", e))?;
    described.push((
        created.edge,
        t.mitre.clone(),
        crate::blend::chain::LinkAt::edge(t.links[0].edge()),
    ));
    rec.mitres.push((created.edge, v));
    let (sp, sm) = halves_of(body, strut)
        .ok_or_else(|| unresolved(EntityId::Edge(strut), "a turn's strut"))?;
    let triangle = created.face;
    let dying = if body.face_of_half_edge(sp) == Some(triangle) {
        sp
    } else {
        sm
    };
    if body.face_of_half_edge(dying) != Some(triangle) {
        return Err(disagrees(
            EntityId::Edge(strut),
            "a turn's strut does not bound the triangle the mitre cut off",
        ));
    }
    sources.kef_minted(body, dying, "turn strut kef", tol)?;
    let fan = body
        .edges_of_vertex(v)
        .ok_or_else(|| unwalked(EntityId::Vertex(v), "a turn's vertex orbit"))?;
    let [piece] = fan[..] else {
        return Err(disagrees(
            EntityId::Vertex(v),
            "a turn's vertex is not left with the third edge's piece alone",
        ));
    };
    let (hp, hm) = halves_of(body, piece)
        .ok_or_else(|| unresolved(EntityId::Edge(piece), "a turn's third edge's piece"))?;
    let spur = if body.half_edge_end(hm) == Some(v) {
        hm
    } else {
        hp
    };
    debug_assert!(
        body.kev_merged_members(spur).is_ok_and(|m| m.is_empty()),
        "turn kev: the third edge's piece is a spur at the vertex"
    );
    body.kev(spur).map_err(|e| op("turn kev", e))?;
    rec.dead.vertices.push(v);
    Ok(())
}

/// Record `value` under `key`, which the carve mints once: a second
/// row for one key is a plan the body disagrees with, refused rather
/// than overwritten.
fn once<K: Ord, V>(
    map: &mut BTreeMap<K, V>,
    key: K,
    value: V,
    at: EntityId,
) -> Result<(), BlendError> {
    match map.entry(key) {
        Entry::Vacant(slot) => {
            slot.insert(value);
            Ok(())
        }
        Entry::Occupied(_) => Err(disagrees(
            at,
            "the carve minted a second row for one station, strip or link",
        )),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Tol;

    use geom::Surface;

    use super::{AdmittedOpen, BlendKind, CornerLinks, Foot, OpenBand, corner_plan};
    use crate::blend::battery::blend_sense;
    use crate::blend::chain::{Chain, ChainClosure, Link};
    use crate::test_support::{L, R, all_links, cube};
    use geom_brep::Convexity;

    /// One open chain per link of a cube, so the door has something to
    /// admit. The fixture FALSIFIES nothing about the geometry — the
    /// convexity carried is the one `all_links` resolved.
    fn open_chain(link: Link<f64>) -> Chain<f64> {
        let (head, tail) = (link.start(), link.end());
        Chain::new(
            link,
            Vec::new(),
            Vec::new(),
            ChainClosure::Open { head, tail },
        )
    }

    /// **The corner plan FOLDS its links' convexity verdict — as one
    /// decision, at every site that reads its sign.** The same cube
    /// corner is planned twice: once under the verdict its links
    /// really carry (convex), once under the same links with the
    /// verdict FALSIFIED to concave. The two plans must disagree in
    /// exactly the mirrored ways — ball centre reflected to the other
    /// side of the vertex, feet reflected with it, sense bit flipped,
    /// chart pole flipped — and any single fold left convex-hardcoded
    /// breaks one of the four assertions while the others stay green,
    /// which is what makes each an independent pin.
    ///
    /// **The concave half of this probe is not a body.** The fixture
    /// falsifies the battery's stored verdict on a cube whose geometry
    /// is untouched — a lie about a convex body, not a concave one.
    /// What it pins is the PLAN's derivation as a function of the
    /// verdict. A real concave body carved end to end is the filleted
    /// vented cavity of the concave-fillet suite.
    #[test]
    fn a_corner_plan_takes_its_links_convexity() {
        let body = cube(L, Tol::witness());
        let links = all_links(&body, Tol::witness());
        let v = links[0].start();
        let plan_with = |flip: bool| {
            let flipped: Vec<Link<f64>> = links
                .iter()
                .cloned()
                .map(|mut l| {
                    if flip {
                        l.convexity = Convexity::Concave;
                    }
                    l
                })
                .collect();
            let chains: Vec<Chain<f64>> = flipped.into_iter().map(open_chain).collect();
            let admitted: Vec<AdmittedOpen<'_, f64>> = chains
                .iter()
                .map(|c| {
                    OpenBand::admit(
                        &body,
                        c,
                        &crate::blend::band_end::CutOffs::none(),
                        (&[], &[]),
                    )
                    .expect("a cube's links are plane–plane")
                    .first()
                })
                .collect();
            let mut here = admitted.iter().filter(|o| {
                let l = o.link();
                l.start() == v || l.end() == v
            });
            let first = *here.next().expect("the seed link of this corner");
            let mut corner_links = CornerLinks::seed(v, first).expect("the seed link touches v");
            for o in here {
                corner_links
                    .also(*o)
                    .expect("every filtered link touches v");
            }
            let corner = corner_plan(
                &body,
                corner_links,
                None,
                geom_core::Size::fixture(R),
                BlendKind::Fillet,
                geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
            )
            .expect("either verdict plans");
            let super::CornerArcs::Ball(centre, _) = corner.arcs else {
                panic!("a fillet corner plans an arc centre");
            };
            let Surface::Sphere { frame, .. } = corner.surface else {
                panic!("a fillet corner patch is a sphere");
            };
            let axis = frame.axis();
            let p = super::point_of(&body, v).expect("the corner's point");
            let feet = corner.feet.map(|f| match f {
                Foot::At(p) => p,
                Foot::PerEdge(_) => panic!("a uniform corner's foot is one point"),
            });
            (blend_sense(corner.convexity), centre, feet, axis, p)
        };
        let (conv_sense, cc, conv_feet, ax, p) = plan_with(false);
        let (conc_sense, kc, conc_feet, kx, _) = plan_with(true);
        assert_eq!(
            conv_sense,
            geom_brep::FaceSense::ALONG,
            "a convex octant is outward"
        );
        assert_eq!(
            conc_sense,
            geom_brep::FaceSense::AGAINST,
            "a concave octant faces its ball centre"
        );
        assert!(
            (kc - (p + (p - cc))).norm() < 1e-14,
            "the concave rest is the convex one reflected through the vertex"
        );
        for i in 0..3 {
            let mirrored = p + (p - conv_feet[i]);
            assert!(
                (conc_feet[i] - mirrored).norm() < 1e-14,
                "foot {i} reflects with the ball it touches"
            );
        }
        assert!(
            (ax + kx).norm() < 1e-14,
            "the two verdicts' chart poles are antipodal (the fold's sign)"
        );
    }

    /// **The flush mixed corner's links, admitted at its vertex**: the L
    /// prism 2 tall, its reflex vertical at the origin the odd edge and
    /// the floor's two edges from the origin the pair, through the
    /// battery at `size`, with the corner's mixed verdict.
    fn flush_corner(
        body: &topo::Body<f64>,
        size: f64,
    ) -> (crate::blend::battery::BatteryVerdict<f64>, topo::VertexKey) {
        let at = |q: (f64, f64, f64)| geom_core::Point3::new(q.0, q.1, q.2);
        let edge = |a: (f64, f64, f64), b: (f64, f64, f64)| {
            topo::query::all_edges(body)
                .into_iter()
                .find(|&e| {
                    let (u, v) = body.edge_vertices(e).expect("an edge's ends");
                    let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                    let near = |x: geom_core::Point3<f64>, y: geom_core::Point3<f64>| {
                        (x - y).norm() < 1e-12
                    };
                    (near(p(u), at(a)) && near(p(v), at(b)))
                        || (near(p(u), at(b)) && near(p(v), at(a)))
                })
                .expect("the fixture's edge")
        };
        let o = (0.0, 0.0, 0.0);
        let edges = vec![
            edge(o, (0.0, 0.0, 2.0)),
            edge(o, (1.0, 0.0, 0.0)),
            edge(o, (0.0, 1.0, 0.0)),
        ];
        let req = crate::blend::battery::BlendRequest {
            body,
            records: &topo::ContactRecords::default(),
            meets: crate::blend::Meet::edges(edges),
            size: geom_core::Size::fixture(size),
        };
        let band = geom_core::Band::linear(Tol::witness()).expect("the run's band");
        let verdict =
            crate::blend::battery::run_battery(&req, band).expect("the flush corner passes");
        let v = verdict.mixed.first().expect("the corner is mixed").vertex;
        (verdict, v)
    }

    /// **A mixed corner's ring is minted at its two halves, each the
    /// ball's `r`, decided a ring on the run's band, and then `R = r + r`.**
    /// The corner's links are
    /// the battery's at a buildable size; its torus is asked at a ball
    /// past half the float range, where `r + r` is no size, and at one
    /// inside the band, where the ring is not decided. Both refuse typed
    /// at the corner's vertex, the second as the premise it breaks
    /// (`RING_PAST_THE_BAND`), and the buildable size mints the ring at
    /// `2r` over `r`.
    ///
    /// The plan is called directly: from a request, a ring inside the band
    /// is a radius inside the band, which the battery's levered
    /// predicates escalate before any corner is planned, so the ring's
    /// refusal is not reachable through the doors before predicates 1
    /// and 2.
    ///
    /// Mutant: the corner torus stating its radii without
    /// `RingTorus::of_halves` builds the ring inside the band.
    #[test]
    fn a_mixed_corners_ring_is_minted_on_the_runs_band() {
        let body = crate::test_support::prism_at(
            crate::test_support::corners::<f64>(&[
                (
                    -1.5 * core::f64::consts::FRAC_1_SQRT_2,
                    -1.5 * core::f64::consts::FRAC_1_SQRT_2,
                ),
                (1.0, -1.0),
                (1.0, 0.0),
                (0.0, 0.0),
                (0.0, 1.0),
                (-1.0, 1.0),
            ]),
            0.0,
            2.0,
            Tol::witness(),
        );
        let (verdict, v) = flush_corner(&body, 0.1);
        let mixed = verdict.mixed[0];
        let band = geom_core::Band::linear(Tol::witness()).expect("the run's band");
        let plan = |size: f64| {
            let admitted: Vec<AdmittedOpen<'_, f64>> = verdict
                .chains
                .iter()
                .map(|c| {
                    OpenBand::admit(
                        &body,
                        c,
                        &crate::blend::band_end::CutOffs::none(),
                        (&[], &[]),
                    )
                    .expect("plane–plane links")
                    .first()
                })
                .collect();
            let mut here = admitted.iter().filter(|o| {
                let l = o.link();
                l.start() == v || l.end() == v
            });
            let mut links = CornerLinks::seed(v, *here.next().expect("a seed")).expect("at v");
            for o in here {
                links.also(*o).expect("at v");
            }
            corner_plan(
                &body,
                links,
                Some(mixed),
                geom_core::Size::fixture(size),
                BlendKind::Fillet,
                band,
            )
        };
        let built = plan(0.1).expect("the buildable size plans");
        let Surface::Torus { ring, .. } = built.surface else {
            panic!("a mixed fillet corner's patch is a torus");
        };
        assert_eq!(
            (ring.major_radius(), ring.minor_radius()),
            (0.2, 0.1),
            "the ring is 2r over r"
        );
        let huge = 1.5e308_f64;
        assert!((huge + huge).is_infinite(), "the premise: r + r overflows");
        match plan(huge).map(|c| c.surface) {
            Err(crate::blend::BlendError::ComputedSize {
                at: topo::EntityId::Vertex(at),
                size: crate::blend::arms::ArmSize::CornerRing,
                refusal: geom_core::SizeRefusal::Unbounded { .. },
            }) => assert_eq!(at, v, "the refusal names the corner"),
            other => panic!("r + r past the float range refuses at the corner, got {other:?}"),
        }
        let tiny = band.zero() / 2.0;
        match plan(tiny).map(|c| c.surface) {
            Err(crate::blend::BlendError::SurgeryInvariant {
                at: topo::EntityId::Vertex(at),
                detail,
            }) => {
                assert_eq!(at, v, "the refusal names the corner");
                assert_eq!(detail, crate::blend::arms::RING_PAST_THE_BAND);
            }
            other => panic!("a ring inside the band refuses at the corner, got {other:?}"),
        }
        // The refusal as a caller reads it: one sentence, single-spaced.
        let rendered = match plan(tiny) {
            Err(e) => e.to_string(),
            Ok(_) => panic!("a ring inside the band refuses at the corner"),
        };
        assert!(
            rendered.starts_with(
                "a corner torus's ring, whose tube and ring half are the request's size the \
                 size gate decided past the band, was not decided a ring where its surface is \
                 minted — at "
            ),
            "{rendered}"
        );
        assert!(!rendered.contains("  "), "no run of spaces: {rendered}");
    }

    /// **A frustum over `[0, 2]²`, its walls leaning out by `-s` per unit
    /// height** (`s < 0`): `x, y ∈ [s z, 2 − s z]`, `z ∈ [0, 1]`, two
    /// prisms on its trapezoids met. Its top edges' dihedral is
    /// `90° − atan |s|`, acute, so a fillet's trimlines stand farther
    /// than its radius off the edge.
    fn overhung_frustum(s: f64) -> topo::Body<f64> {
        use geom_core::{Point2, Point3, Vec3};
        let trapezoid = |(z0, z1): (f64, f64)| {
            vec![
                (Point2::new(s * z0, z0), 0.0),
                (Point2::new(2.0 - s * z0, z0), 0.0),
                (Point2::new(2.0 - s * z1, z1), 0.0),
                (Point2::new(s * z1, z1), 0.0),
            ]
        };
        let prism = |o: Point3<f64>, u: Vec3<f64>, z: (f64, f64)| {
            crate::test_support::prism_on(
                crate::test_support::sketch_from_axes(
                    o,
                    u,
                    Vec3::new(0.0, 0.0, 1.0),
                    Tol::witness(),
                ),
                trapezoid(z),
                10.0,
                Tol::witness(),
            )
        };
        // The second reaches past the first's top and bottom, so the two
        // share no face plane.
        let along_y = prism(
            Point3::new(0.0, 5.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            (0.0, 1.0),
        );
        let along_x = prism(
            Point3::new(-5.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            (-0.25, 1.5),
        );
        crate::test_support::realized(
            topo::boolean::BooleanOp::Intersect,
            &along_y,
            &along_x,
            Tol::witness(),
        )
    }

    /// **A mitred fillet turn's section is read over a ball holding both
    /// bands.** Each fixture is a symmetric turn at `p`, both top edges
    /// from it filleted at `r`, so its mitre lies in the plane through
    /// `p` normal to `u₁ − u₂`. Each band is sampled over its whole run
    /// and past `p`: at each station, the arc about the band's axis
    /// between its feet on its two trimlines, kept on its side of the
    /// mitre. Every sample stands in [`super::mitre_region`]'s ball.
    ///
    /// The samples reach past the links' arms about `p` (the far end's
    /// arc stands off the edge's end), so a ball read off the arms does
    /// not hold them; on the overhung frustum they stand past the
    /// radius off the edge (the trimlines stand `r·cot(θ/2)` off).
    #[test]
    fn a_turns_mitre_region_holds_both_bands() {
        use geom_core::{Point3, Vec3};
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).expect("the run's band");
        let fixtures = [
            (
                "a box's top corner",
                crate::test_support::brick((0.0, 2.0), (0.0, 1.5), (0.0, 1.0), tol),
                0.1,
                [0.0, 0.0, 1.0],
                [[2.0, 0.0, 1.0], [0.0, 1.5, 1.0]],
            ),
            (
                "an overhung frustum's top corner",
                overhung_frustum(-2.0),
                0.3,
                [-2.0, -2.0, 1.0],
                [[4.0, -2.0, 1.0], [-2.0, 4.0, 1.0]],
            ),
        ];
        for (what, body, r, corner, ends) in fixtures {
            let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let near =
                |x: Point3<f64>, y: [f64; 3]| (x - Point3::new(y[0], y[1], y[2])).norm() < 1e-9;
            let edge = |b: [f64; 3]| {
                topo::query::all_edges(&body)
                    .into_iter()
                    .find(|&e| {
                        let (u, v) = body.edge_vertices(e).unwrap();
                        (near(point(u), corner) && near(point(v), b))
                            || (near(point(u), b) && near(point(v), corner))
                    })
                    .unwrap_or_else(|| panic!("{what}: the edge to {b:?}"))
            };
            let req = crate::blend::battery::BlendRequest {
                body: &body,
                records: &topo::ContactRecords::default(),
                meets: crate::blend::Meet::edges(ends.iter().map(|&b| edge(b))),
                size: geom_core::Size::fixture(r),
            };
            let verdict = crate::blend::battery::run_battery(&req, band)
                .unwrap_or_else(|e| panic!("{what}: the battery passes, got {e:?}"));
            let [turn] = &verdict.turns[..] else {
                panic!("{what}: one turn, got {}", verdict.turns.len());
            };
            assert!(turn.coincidence().is_some(), "{what}: the turn mitres");
            let links = turn.meet.trihedron.edges.map(|e| {
                verdict
                    .chains
                    .iter()
                    .flat_map(|c| c.links())
                    .find(|l| l.edge() == e)
                    .unwrap_or_else(|| panic!("{what}: a link of the turn's edge"))
            });
            let p = point(turn.vertex);
            let region = super::mitre_region(&body, turn, links, p)
                .readable()
                .unwrap_or_else(|| panic!("{what}: the mitre region reads"));
            let out = turn.meet.out;
            let reach = (turn.meet.crossing - p).norm().max((turn.foot - p).norm());
            let (mut sampled, mut far, mut stray) = (0, 0.0_f64, 0.0_f64);
            for (i, l) in links.iter().enumerate() {
                let Surface::Cylinder { frame, radius } = l.blend.surface else {
                    panic!("{what}: a fillet band is a cylinder");
                };
                let axis = geom::Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                };
                let feet = l.supports().map(|f| match l.trim_on(f).unwrap().0 {
                    geom::Curve3::Line(line) => line,
                    _ => panic!("{what}: a plane band's trimline is a line"),
                });
                let run = (point(l.far_end(turn.vertex)) - p).norm();
                let mitre = out[i] - out[1 - i];
                for k in 0..=80 {
                    let t = -2.0 * reach + (run + 2.0 * reach) * f64::from(k) / 80.0;
                    let e = p + out[i] * t.min(run);
                    let c = axis.foot(e);
                    let [a, b]: [Vec3<f64>; 2] = feet.map(|f| f.foot(e) - c);
                    for j in 0..=16 {
                        let w = f64::from(j) / 16.0;
                        let x = c + (a * (1.0 - w) + b * w).normalize() * radius.get();
                        if (x - p).dot(mitre) < 0.0 {
                            continue;
                        }
                        sampled += 1;
                        far = far.max((x - p).norm());
                        stray = stray.max(region.stand_off(x));
                    }
                }
            }
            let arms = links[0].arm_len.max(links[1].arm_len).length();
            assert!(
                sampled > 500 && far > arms,
                "{what}: {sampled} band points, the farthest {far} from p against the arms' {arms}"
            );
            assert!(
                stray <= 1e-12,
                "{what}: a band point stands {stray} outside the mitre's region {region:?}"
            );
        }
    }

    /// **A leaning prism's top corner** (review probe): the trapezoid
    /// `(0,0), (2,0), (2,1), (s,1)` in the `xz` plane extruded to
    /// `y = −1.5`, so `x ≥ s z`. Its top corner `(s, 0, 1)` turns the
    /// edges to `(2, 0, 1)` (dihedral 90°) and to `(s, −1.5, 1)`
    /// (dihedral `90° + atan s`): an asymmetric turn, and for `s > 0`
    /// the third edge leaves `p` at an obtuse face angle to the first.
    fn leaning(s: f64) -> topo::Body<f64> {
        use geom_core::{Point2, Point3, Vec3};
        crate::test_support::prism_on(
            crate::test_support::sketch_from_axes(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Tol::witness(),
            ),
            vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(4.0, 0.0), 0.0),
                (Point2::new(4.0, 1.0), 0.0),
                (Point2::new(s, 1.0), 0.0),
            ],
            1.5,
            Tol::witness(),
        )
    }

    /// **An asymmetric overrun's mitre region holds both bands, the
    /// run-out behind `p` included.** On [`leaning`] at lean `s`, the
    /// two top edges from `(s, 0, 1)` filleted at `r`: unequal dihedrals
    /// (90° and `90° + atan s`), so the mitre plane misses `p`, and an
    /// overrun (for `s > 0`) whose far band's foot on the third edge
    /// stands `s·r` behind `p` along the first edge, past the radius off
    /// either edge. Each band is sampled at every station along its edge and
    /// behind `p`, its arc between its feet kept where it lies in the
    /// body and outside the other band's removed prism (the kite less
    /// the disc: `tests/band_turn_overrun_fillet.rs`' oracle). Every
    /// sample stands in [`super::mitre_region`]'s ball.
    ///
    /// Red on two mutants the symmetric fixtures leave green: the
    /// trimline windows over the edge span only (no run-out), and the
    /// edges' covers widened by `r`.
    #[test]
    fn an_asymmetric_overruns_mitre_region_holds_both_bands() {
        use geom_core::{Point3, Vec3};
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).expect("the run's band");
        for (s, r) in [(3.0, 0.3), (-0.5, 0.3)] {
            let body = leaning(s);
            let corner = [s, 0.0, 1.0];
            let ends = [[4.0, 0.0, 1.0], [s, -1.5, 1.0]];
            let halves: [(Vec3<f64>, f64); 6] = [
                (Vec3::new(0.0, 0.0, 1.0), 1.0),
                (Vec3::new(0.0, 0.0, -1.0), 0.0),
                (Vec3::new(0.0, 1.0, 0.0), 0.0),
                (Vec3::new(0.0, -1.0, 0.0), 1.5),
                (Vec3::new(1.0, 0.0, 0.0), 4.0),
                (Vec3::new(-1.0, 0.0, s), 0.0),
            ];
            let inside = |x: Point3<f64>| {
                halves
                    .iter()
                    .all(|(n, d)| n.dot(x - Point3::origin()) <= d + 1e-9)
            };
            let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let near =
                |x: Point3<f64>, y: [f64; 3]| (x - Point3::new(y[0], y[1], y[2])).norm() < 1e-9;
            let edge = |b: [f64; 3]| {
                topo::query::all_edges(&body)
                    .into_iter()
                    .find(|&e| {
                        let (u, v) = body.edge_vertices(e).unwrap();
                        (near(point(u), corner) && near(point(v), b))
                            || (near(point(u), b) && near(point(v), corner))
                    })
                    .unwrap_or_else(|| panic!("s {s}: the edge to {b:?}"))
            };
            let req = crate::blend::battery::BlendRequest {
                body: &body,
                records: &topo::ContactRecords::default(),
                meets: crate::blend::Meet::edges(ends.iter().map(|&b| edge(b))),
                size: geom_core::Size::fixture(r),
            };
            let verdict = crate::blend::battery::run_battery(&req, band)
                .unwrap_or_else(|e| panic!("s {s}: the battery passes, got {e:?}"));
            let [turn] = &verdict.turns[..] else {
                panic!("s {s}: one turn, got {}", verdict.turns.len());
            };
            assert!(turn.overrun().is_some(), "s {s}: the turn overruns");
            let links = turn.meet.trihedron.edges.map(|e| {
                verdict
                    .chains
                    .iter()
                    .flat_map(|c| c.links())
                    .find(|l| l.edge() == e)
                    .unwrap()
            });
            let p = point(turn.vertex);
            // A poison ball's stand-off is NaN, which `f64::max` drops:
            // read it first, or the containment below passes on it.
            let region = super::mitre_region(&body, turn, links, p)
                .readable()
                .unwrap_or_else(|| panic!("s {s}: the mitre region reads"));
            let cylinder = |l: &Link<f64>| {
                let Surface::Cylinder { frame, radius } = l.blend.surface else {
                    panic!("s {s}: a fillet band is a cylinder");
                };
                let axis = geom::Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                };
                (axis, radius.get())
            };
            let trims = |l: &Link<f64>| {
                l.supports()
                    .map(|f| l.trim_on(f).unwrap().0.as_line().expect("a line trimline"))
            };
            // Inside band `j`'s removed prism: on the edge's side of both
            // its trimlines and off its cylinder.
            let removed = |j: usize, x: Point3<f64>| {
                let (axis, radius) = cylinder(links[j]);
                let u = axis.dir.get();
                trims(links[j]).iter().all(|line| {
                    let t = line.foot(p);
                    let w = (t - p) - u * (t - p).dot(u);
                    (x - t).dot(w) < -1e-9
                }) && (x - axis.foot(x)).norm() > radius + 1e-9
            };
            let (mut sampled, mut behind, mut stray) = (0, 0.0_f64, 0.0_f64);
            for (i, l) in links.iter().enumerate() {
                let (axis, radius) = cylinder(l);
                let feet = trims(l);
                for k in 0..=240 {
                    let t = -4.0 + 8.0 * f64::from(k) / 240.0;
                    let e = p + turn.meet.out[i] * t;
                    let c = axis.foot(e);
                    let [a, b]: [Vec3<f64>; 2] = feet.map(|f| f.foot(e) - c);
                    for j in 0..=16 {
                        let w = f64::from(j) / 16.0;
                        let x = c + (a * (1.0 - w) + b * w).normalize() * radius;
                        if !inside(x) || removed(1 - i, x) {
                            continue;
                        }
                        sampled += 1;
                        behind = behind.min((x - p).dot(turn.meet.out[i]));
                        stray = stray.max(region.stand_off(x));
                    }
                }
            }
            assert!(sampled > 1000, "s {s}: {sampled} band points");
            if s > 0.0 {
                assert!(
                    behind < -2.0 * r,
                    "s {s}: the run-out reaches {behind} behind p, not past twice the radius"
                );
            }
            assert!(
                stray <= 1e-12,
                "s {s}: a band point stands {stray} outside the mitre's region {region:?}"
            );
        }
    }
}
