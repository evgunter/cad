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
//! one strut `mev` at each corner, joint or turn station of its requested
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
//! the band and retires the old vertex; per joint (two links of one
//! chain on the same two supports, [`Joint`]) one `kef` and one `kev`
//! fuse the two links' strips into one band face and retire the joint
//! vertex, leaving its two feet on the band's trimlines; per junction
//! (two links on different supports, [`HostJunction`]) the edge between its
//! mates split at the mate foot before the struts, a strut on the host,
//! and after the link `kef`s one `kev` retiring the strut and the vertex
//! and leaving the split's piece as the section between the two links'
//! band faces ([`crate::blend::junction`]). A torus link between two
//! junctions carves its strips with its trim circles, its mate the one
//! curved support the carve takes. A face whose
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

use super::end_face::{CapSliver, CutRims, EndCut, cut_off, fold_sliver};
use crate::blend::admit::{
    AdmittedOpen, CornerFaces, CornerLinks, Foot, HostJunction, Joint, OpenBand, PlannedStation,
    RequestedBoundary, StationKind,
};
use crate::blend::arms::{
    BallSection, chamfer_corner_patch, corner_ball, frame_about, frame_along, line_meet, perp_unit,
};
use crate::blend::band_end::{EndSection, MixedVertex, Overrun, Turn, TurnRunOut};
use crate::blend::battery::{Convexity, signed};
use crate::blend::build::{corner_missed, octant_chart, outward_of};
use crate::blend::chain::Link;
use crate::blend::junction::{self, JunctionReading, MixedTrim, strut_foot};
use crate::blend::naming::BlendNaming;
use crate::blend::surgery::{
    CORNER_SUPPORT_NOT_PLANAR, ContactCarrier, Described, ExpectedSource, SourceFaces, chord_site,
    disagrees, halves_of, host_side_half, invariant_broken, op, open_trimline, point_of,
    retire_fragment, split_fragment, unbuilt_geometry, unresolved, unwalked,
};
use crate::blend::trihedron::{VALENCE, off_edge};
use crate::blend::{BlendDecision, BlendError, BlendKind, BlendSite, carrier_frame_refused};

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
        .filter(|l| l.edge == mixed.pair.third)
        .collect();
    let pair: Vec<(&Link<T>, FaceKey)> = links
        .iter()
        .filter_map(|&l| mixed.pair.other_of(l.edge).map(|f| (l, f)))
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
                    l.edge,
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
                Ok((l.edge, line_meet(a, chord_trim, a.dir.get().cross(d.get()))))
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
        let (wall, on_e) = (feet[slot(f)?].of(l.edge), feet[slot(host)?].of(l.edge));
        let (Some(wall), Some(host)) = (wall, on_e) else {
            return Err(disagrees(
                EntityId::Vertex(vertex),
                "a mixed corner's pair band has no feet",
            ));
        };
        Ok(PairFeet {
            edge: l.edge,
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
                        EntityId::Edge(l.edge),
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

/// One joint, planned: the joint and its foot on each of its two
/// supports, in [`Joint::faces`] order.
pub(in crate::blend) struct JointPlan<'a, T: Real> {
    pub(in crate::blend) joint: &'a Joint,
    pub(in crate::blend) feet: [Point3<T>; 2],
}

/// Plan a joint: its foot on each support is the joint vertex
/// projected onto the arriving link's trimline there.
///
/// Both links' arms are one function of the same two planes, so their
/// trimlines on a support are one line and the projection lands on
/// both; the arriving link's is read because the joint names it. The
/// same derivation serves both verbs — a fillet's trimline and a
/// chamfer's are each a line parallel to the edge — so, unlike a
/// corner, a joint has no per-verb arm.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when the joint's arriving link is not
/// among `opens` or its vertex has no point;
/// [`BlendError::UnsupportedGeometry`] when a trimline is not a line.
pub(in crate::blend) fn joint_plan<'a, T: Decide>(
    body: &Body<T>,
    joint: &'a Joint,
    opens: &[AdmittedOpen<'_, T>],
) -> Result<JointPlan<'a, T>, BlendError> {
    let vertex = joint.vertex();
    let link = opens
        .iter()
        .find(|o| o.edge() == joint.arriving())
        .map(AdmittedOpen::link)
        .ok_or_else(|| {
            disagrees(
                EntityId::Vertex(vertex),
                "a joint's arriving link is not an admitted planar link",
            )
        })?;
    let p = point_of(body, vertex)
        .ok_or_else(|| unresolved(EntityId::Vertex(vertex), "a joint's stored point"))?;
    let mut feet = [p; 2];
    for (foot, face) in feet.iter_mut().zip(joint.faces()) {
        let Some((trim, _)) = link.trim_on(face) else {
            return Err(disagrees(
                EntityId::Vertex(vertex),
                "a joint's face is not a support of its arriving link",
            ));
        };
        let Some(line) = trim.as_line() else {
            return Err(unbuilt_geometry(
                EntityId::Edge(link.edge),
                "a planar band's trimline is not a line",
            ));
        };
        *foot = line.foot(p);
    }
    Ok(JointPlan { joint, feet })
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
            .find(|l| l.edge == e)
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
        reader: reader.edge,
        reading: junction::read(p, reader, &trims, other)?,
    })
}

/// One link of a band with junctions, planned: its host, its two trims
/// ([`junction::mixed_trims`]) and the surface its own band face carries
/// ([`junction::band_chart`]).
pub(in crate::blend) struct MixedLinkPlan<T: Real> {
    pub(in crate::blend) edge: EdgeKey,
    pub(in crate::blend) host: FaceKey,
    pub(in crate::blend) mate: FaceKey,
    pub(in crate::blend) trims: (MixedTrim<T>, MixedTrim<T>),
    pub(in crate::blend) surface: Surface<T>,
}

/// Plan every link of `open`, a band with junctions, off the source:
/// each link's host is the face its junction shares, and a cylinder's
/// chart is read at the first junction it meets.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] for a link meeting no planned
/// junction; [`junction::mixed_trims`]' and [`junction::band_chart`]'s.
pub(in crate::blend) fn mixed_link_plans<T: Decide>(
    body: &Body<T>,
    open: &OpenBand<'_, T>,
    junctions: &[JunctionPlan<'_, T>],
    band: Band,
) -> Result<Vec<MixedLinkPlan<T>>, BlendError> {
    open.links()
        .map(|o| {
            let l = o.link();
            let (jp, mate) = junctions
                .iter()
                .find_map(|jp| jp.junction.mate_of(l.edge).map(|mate| (jp, mate)))
                .ok_or_else(|| {
                    disagrees(
                        EntityId::Edge(l.edge),
                        "a link of a band with junctions meets no planned junction",
                    )
                })?;
            let host = jp.junction.host();
            Ok(MixedLinkPlan {
                edge: l.edge,
                host,
                mate,
                trims: junction::mixed_trims(body, l, host)?,
                surface: junction::band_chart(body, l, Some(&jp.reading), band)?,
            })
        })
        .collect()
}

/// **Every planned station, as support admission reads them**
/// ([`PlannedStation`]): each corner on its three faces, each joint on
/// its two, each cut-off on its band's two supports, each turn at the
/// trimlines' crossing on its shared face and at its foot on each of its
/// third edge's faces, and each junction at its host foot on the host
/// and its mate foot on each mate.
pub(in crate::blend) fn planned_stations<T: Real>(
    corners: &[Corner<'_, T>],
    joints: &[JointPlan<'_, T>],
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
    for j in joints {
        let on = j.joint.faces().into_iter().zip(j.feet);
        planned.push(PlannedStation {
            vertex: j.joint.vertex(),
            on: on
                .map(|(f, p)| (f, Foot::At(p), StationKind::Joint))
                .collect(),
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
        let mut on = vec![(
            t.meet.trihedron.shared,
            Foot::At(t.meet.crossing),
            StationKind::Mitre,
        )];
        on.extend(t.meet.trihedron.others.iter().filter_map(|&f| {
            t.foot_on(f)
                .map(|p| (f, Foot::At(p), StationKind::TurnFoot))
        }));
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
/// a circle or an ellipse about the spine's crossing.
///
/// # Errors
///
/// [`EndCut::plan`]'s, and [`BlendError::UnsupportedGeometry`] when a
/// trimline is not a line or a fillet's band is not a cylinder.
pub(in crate::blend) fn cut_off_plan<'a, T: Decide + Bounds>(
    body: &Body<T>,
    link: AdmittedOpen<'a, T>,
    vertex: VertexKey,
    section: EndSection<T>,
    band: Band,
) -> Result<CutOffPlan<'a, T>, BlendError> {
    let l = link.link();
    let geom::Line {
        origin: q_a,
        dir: along,
    } = open_trimline(l, l.face_a)?;
    let q_b = open_trimline(l, l.face_b)?.origin;
    let end = EndCut::plan(
        body,
        vertex,
        l.edge,
        (l.face_a, l.face_b),
        (q_a, q_b),
        along.get(),
        section,
        (&l.blend.surface, band),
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
/// The mitre is the one in the trihedron's plane of symmetry, whose
/// normal is the difference of the two edges' unit directions out of
/// the vertex: the section door is handed each band's cylinder with its
/// axis along that direction, and its `a₁ − a₂` ellipse is the mitre.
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
    let mitre = match kind {
        BlendKind::Chamfer => ContactCarrier::Chord,
        BlendKind::Fillet => {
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
                // Unsourced lever: the links' sampled diameters
                // (`Link::arm_len`) taken as a radius about the turn's
                // vertex, a ball through the edges' samples rather than
                // one read to enclose the edges; an edge-span read would
                // move it.
                &ExtentBall::unsourced(p, l1.arm_len.max(l2.arm_len).length()),
                band,
            )
            .map_err(|e| match e {
                SectionError::Escalated(source) => BlendError::Escalated {
                    site: BlendSite::Joint { vertex },
                    decision: BlendDecision::MitreSection,
                    source,
                },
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

/// **What the plan read for the blank carve**, in one value because the
/// eight are one reading of one source body and travel together: the
/// PLANAR open bands and their links, the corners, cut-offs and turns
/// their ends terminate at, the joints and junctions inside them, each
/// link of a band with junctions, and the support faces they are carved
/// along.
pub(in crate::blend) struct BlankPlan<'a, T: Real> {
    pub(in crate::blend) bands: &'a [&'a OpenBand<'a, T>],
    pub(in crate::blend) opens: &'a [AdmittedOpen<'a, T>],
    pub(in crate::blend) corners: &'a [Corner<'a, T>],
    pub(in crate::blend) cut_offs: &'a [CutOffPlan<'a, T>],
    pub(in crate::blend) turns: &'a [TurnPlan<'a, T>],
    pub(in crate::blend) joints: &'a [JointPlan<'a, T>],
    pub(in crate::blend) junctions: &'a [JunctionPlan<'a, T>],
    pub(in crate::blend) mixed: &'a [MixedLinkPlan<T>],
    pub(in crate::blend) supports: &'a [RequestedBoundary<T>],
}

/// One band face the blank carve leaves: the link it is ordered and
/// named by — a band's lowest-keyed link, or each link of a band with
/// junctions — the face, and the surface it carries.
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

#[allow(clippy::type_complexity, clippy::too_many_lines)]
pub(in crate::blend) fn blank_phase<'a, T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    plan: &BlankPlan<'a, T>,
    sources: &SourceFaces,
    rec: &mut BlendNaming,
    tol: Tol,
    kind: BlendKind,
) -> Result<(Vec<BandRow<'a, T>>, Vec<FaceKey>, Described<T>), BlendError> {
    let (bands, opens, corners, cut_offs, turns, joints, junctions, mixed, supports) = (
        plan.bands,
        plan.opens,
        plan.corners,
        plan.cut_offs,
        plan.turns,
        plan.joints,
        plan.junctions,
        plan.mixed,
        plan.supports,
    );
    // A link of a band with junctions reads its trims off its own plan,
    // a straight one's as the arm's trimline and a torus's as its circle.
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
        if let Some(trim) = mixed_trim(edge, face)? {
            return Ok(trim.contact());
        }
        match kind {
            BlendKind::Fillet => {
                let l = opens
                    .iter()
                    .map(|o| o.link())
                    .find(|l| l.edge == edge)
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
        let (rims, row) = cut_off(body, &c.end, l.edge, (l.face_a, l.face_b), rec, tol)?;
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

    // ---- Per support face: a strut at every corner and joint station,
    // then a trimline chord per requested edge between its two feet. The
    // stations and the edges were walked, admitted and footed in the
    // plan phase ([`RequestedBoundary`]) — so this loop reads no source
    // geometry and has no coverage refusal of its own to make. ----
    // Per (edge, face): the half-edge of the edge now inside that
    // face's strip (for the kef), keyed structurally.
    let mut strip_half: BTreeMap<(EdgeKey, FaceKey), HalfEdgeKey> = BTreeMap::new();
    // Per vertex: its strut edges, one per support (for the corner and
    // joint fusions).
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
            // `pcurve_map_residual` on a secant input.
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
                m.pair.third,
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
            let spec = match mixed_trim(chord.edge, f)? {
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
            described.push((created.edge, trim_carrier(chord.edge, f)?, chord.edge));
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
        let e = o.link().edge;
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
    let hex_face = |body: &Body<T>, e: EdgeKey| -> Option<FaceKey> {
        Some(body.get_loop(*hexagon.get(&e)?)?.face)
    };

    // ---- Per junction: once both links' strips are merged, the strut
    // and the junction vertex retire and the split's piece becomes the
    // section ([`junction::retire`]). ----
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
            junction::retire(body, strut, v, splits[ix].near, "junction kev", tol)?;
            junction::record(
                &mut described,
                rec,
                &splits[ix],
                foot_at(&foot_of, v, j.host())?,
                v,
                junctions[ix].reading.section,
                junctions[ix].reader,
                &named,
            );
        }
    }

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
            let f = hex_face(body, l.edge)
                .ok_or_else(|| unresolved(EntityId::Edge(l.edge), "a merged strip's face"))?;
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
                    .find(|(e, _)| *e == l.edge)
                    .map(|(_, s)| ContactCarrier::Section(*s))
                    .ok_or_else(|| {
                        disagrees(EntityId::Edge(l.edge), "a mixed corner's link section")
                    })?,
                CornerArcs::Ball(center, radius) => ContactCarrier::CornerArc {
                    center: *center,
                    radius: *radius,
                },
                CornerArcs::Chords => ContactCarrier::Chord,
            };
            described.push((created.edge, carrier, l.edge));
            rec.arcs.push((created.edge, vertex, l.edge));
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

    // ---- Per cut-off: fold the sliver into the band ([`fold_sliver`]),
    // before the joints' kefs retire any link's merged strip loop. ----
    for (c, rims) in cut_offs.iter().zip(&cuts) {
        let e = c.link.edge();
        let band = hex_face(body, e)
            .ok_or_else(|| unresolved(EntityId::Edge(e), "a merged strip's face"))?;
        fold_sliver(body, sources, band, c.end.vertex, rims, rec, tol)?;
    }

    // ---- Per joint: fuse the two links' strips into one band face.
    // After the link kefs the joint vertex carries only its two struts,
    // each separating the arriving link's strip from the leaving one's;
    // a kef across the lower-keyed one merges the strips, and the other
    // is left a spur whose far vertex is the joint. ----
    for jp in joints {
        let vertex = jp.joint.vertex();
        let mut struts_here: Vec<EdgeKey> = strut_of.get(&vertex).cloned().unwrap_or_default();
        struts_here.sort_unstable();
        let [merge, spur] = struts_here[..] else {
            return Err(invariant_broken(
                EntityId::Vertex(vertex),
                "a joint did not receive a strut on each of its two supports",
            ));
        };
        let Some((hp, _)) = halves_of(body, merge) else {
            unreachable!("joint fusion: a strut edge was minted by this phase's strut `mev`")
        };
        sources.kef_minted(body, hp, "joint-strut kef", tol)?;
        let Some((hp, hm)) = halves_of(body, spur) else {
            unreachable!(
                "joint fusion: the spur strut was minted by this phase and the kef above \
                 killed the other strut"
            )
        };
        let dying = if body.half_edge_end(hm) == Some(vertex) {
            hm
        } else {
            hp
        };
        debug_assert!(
            body.kev_merged_members(dying).is_ok_and(|m| m.is_empty()),
            "joint kev: the spur's far vertex has valence one"
        );
        body.kev(dying).map_err(|e| op("joint kev", e))?;
        rec.dead.vertices.push(vertex);
    }

    // One band face per band: the face every link's surviving strip
    // loop now belongs to — a joint's kef killed one of each pair. A band
    // with junctions keeps one face per link, the section between each
    // two.
    let mut blend_faces = Vec::with_capacity(bands.len());
    for band in bands {
        if !band.junctions().is_empty() {
            let mut faces: Vec<FaceKey> = Vec::new();
            for o in band.links() {
                let e = o.edge();
                let f = hex_face(body, e)
                    .ok_or_else(|| unresolved(EntityId::Edge(e), "a merged strip's face"))?;
                let surface = mixed
                    .iter()
                    .find(|m| m.edge == e)
                    .map(|m| m.surface.clone())
                    .ok_or_else(|| disagrees(EntityId::Edge(e), "a mixed link is unplanned"))?;
                if faces.contains(&f) {
                    return Err(disagrees(
                        EntityId::Edge(e),
                        "two links of a band with junctions merged into one face",
                    ));
                }
                faces.push(f);
                rec.dead.edges.push(e);
                rec.blends.push((f, e));
                blend_faces.push((o, f, surface));
            }
            continue;
        }
        let mut live = band.links().filter_map(|o| hex_face(body, o.edge()));
        let first = band.first().edge();
        let f = live
            .next()
            .ok_or_else(|| unresolved(EntityId::Edge(first), "a merged strip's face"))?;
        if live.any(|g| g != f) {
            return Err(disagrees(
                EntityId::Edge(first),
                "a band's links did not fuse into one face across their joints",
            ));
        }
        let edges: Vec<EdgeKey> = band.links().map(|o| o.edge()).collect();
        // The source edges were excised across their strips (the kefs
        // above): they are gone from the result.
        rec.dead.edges.extend(edges.iter().copied());
        if let [edge] = edges[..] {
            rec.blends.push((f, edge));
        } else {
            rec.joined_blends.push((f, edges));
        }
        let lowest = band.lowest();
        blend_faces.push((lowest, f, lowest.link().blend.surface.clone()));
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
    described.push((created.edge, planned.carrier.clone(), crease));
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
    described.push((created.edge, t.mitre.clone(), t.links[0].edge()));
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
    use crate::blend::battery::{Convexity, blend_sense};
    use crate::blend::chain::{Chain, ChainClosure, Link};
    use crate::test_support::{L, R, all_links, cube};

    /// One open chain per link of a cube, so the door has something to
    /// admit. The fixture FALSIFIES nothing about the geometry — the
    /// convexity carried is the one `all_links` resolved.
    fn open_chain(link: Link<f64>) -> Chain<f64> {
        let (head, tail) = (link.start, link.end);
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
        let v = links[0].start;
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
                    OpenBand::admit(&body, c)
                        .expect("a cube's links are plane–plane")
                        .first()
                })
                .collect();
            let mut here = admitted.iter().filter(|o| {
                let l = o.link();
                l.start == v || l.end == v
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
        assert!(conv_sense, "a convex octant is outward");
        assert!(!conc_sense, "a concave octant faces its ball centre");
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
            edges,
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
                    OpenBand::admit(&body, c)
                        .expect("plane–plane links")
                        .first()
                })
                .collect();
            let mut here = admitted.iter().filter(|o| {
                let l = o.link();
                l.start == v || l.end == v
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
}
