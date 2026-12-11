//! **The band at a line contact** — one band per void crescent of a
//! contact the battery lowered ([`crate::blend::contact`]), carved across
//! the two pieces the contact parts and cut off at its plane caps.
//!
//! The walk, per contact, its two crescents read together:
//!
//! 1. Two solids become one: the second side's solid is folded into the
//!    first's ([`topo::construction::Construct::fold_solid_into`]).
//! 2. Per crescent, end and side: the cap's rim splits at the foot, where
//!    the support's trimline crosses the cap's plane.
//! 3. Per crescent and side: the trimline `mef` along the ruling between
//!    the two feet. The new face is the side toward the line, the STRIP;
//!    the support keeps its key.
//! 4. Per end: the two caps become one face, a cross-shell `kfmrh`
//!    fusing the shells where they are two faces; then per crescent the
//!    end arc in that face between its two feet, an `mekr` where the feet
//!    stand in two of its loops and an `mef` (its new face the side
//!    toward the line, the SLIVER) where they stand in one. A face of the
//!    cap left beside the cap, a loop round the void a self-touching cap
//!    enclosed, becomes the cap's ring (`kfmrh`).
//! 5. The strips and slivers, every face holding a cell that reaches the
//!    line, are one annulus between the two crescents' bands: every edge
//!    between two of them dies (`kev` a spur, `kef` two faces, `kemr` one
//!    face), and the annulus's ring becomes the second band's face
//!    (`mfkrh`).
//! 6. A support the trimlines left in two faces across its own seam is
//!    one face again (`kef` of the seam).
//!
//! Every new edge's carrier is described in the shared description pass:
//! the trimlines as the band's tangent contact with its support, the end
//! arcs as its transverse section by the cap. What the carve made of each
//! source cell is stated in [`ContactCarve`]: a support or a cap divided,
//! its strip or sliver removed; a rim divided at its feet, its middle
//! removed; every edge and vertex on the line removed. The contact's
//! records lie on removed members alone, and the carry consumes them.

use std::collections::BTreeMap;

use geom::{Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::{Band, Bounds, Decide, Point3, Real, Tol, Vec3};
use topo::construction::{Construct, FaceSurface, MefSite};
use topo::{Body, Cell, Contact, EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, VertexKey};

use crate::blend::BlendError;
use crate::blend::chain::{ContactEnd, Link, LinkEnds, Meet};
use crate::blend::naming::BlendNaming;
use crate::blend::surgery::{
    ContactCarrier, Described, SourceFaces, disagrees, halves_of, op, open_trimline, point_of,
    split_param_in_span, unbuilt_geometry, unresolved,
};

/// **One contact's bands, planned**: its two crescents' links, its ends,
/// and per crescent, end and side the foot, per crescent and end the
/// arc. Read off the source body before any mutation.
pub(in crate::blend) struct ContactPlan<'a, T: Real> {
    contact: Contact,
    /// The band the plan's readings are decided at.
    band: Band,
    links: [&'a Link<T>; 2],
    ends: [ContactEnd<T>; 2],
    /// `[crescent][end][side]`.
    feet: [[[Point3<T>; 2]; 2]; 2],
    /// `[crescent][end]`, run from the side-0 foot to the side-1 foot.
    arcs: [[Curve3<T>; 2]; 2],
}

impl<'a, T: Decide + Bounds> ContactPlan<'a, T> {
    /// Plan the bands of the contact `links` (its two crescents, in
    /// crescent order) lowered to.
    ///
    /// # Errors
    ///
    /// [`BlendError::BodyNotIntact`] where the links are not one
    /// contact's two crescents; [`BlendError::UnsupportedGeometry`] where
    /// a band is not a cylinder or a trimline not a line;
    /// [`BlendError::Escalated`]-class frame refusals where an end arc's
    /// frame is not decided.
    pub(in crate::blend) fn plan(links: [&'a Link<T>; 2], band: Band) -> Result<Self, BlendError> {
        let Meet::Contact(contact) = links[0].meet else {
            unreachable!("a contact plan is handed a contact's links");
        };
        let at = links[0].meet.entity();
        if links[1].meet != links[0].meet || links[0].crescent != 0 || links[1].crescent != 1 {
            return Err(disagrees(
                at,
                "a contact's links are its two crescents, in order",
            ));
        }
        let LinkEnds::Contact(ends) = &links[0].ends else {
            unreachable!("a contact link holds a contact's ends");
        };
        let ends = **ends;
        let mut feet = [[[Point3::new(T::zero(), T::zero(), T::zero()); 2]; 2]; 2];
        let mut arcs: Vec<[Curve3<T>; 2]> = Vec::with_capacity(2);
        for (c, l) in links.iter().enumerate() {
            let Surface::Cylinder { frame, radius } = l.blend.surface else {
                return Err(unbuilt_geometry(
                    at,
                    "a contact's band is not a cylinder about its line",
                ));
            };
            let axis = frame.axis();
            let trims = [open_trimline(l, l.face_a)?, open_trimline(l, l.face_b)?];
            let mut per_end: Vec<Curve3<T>> = Vec::with_capacity(2);
            for (j, end) in ends.iter().enumerate() {
                let along = |q: Point3<T>, d: Vec3<T>| q + d * ((end.point - q).dot(d) / d.dot(d));
                for (k, trim) in trims.iter().enumerate() {
                    feet[c][j][k] = along(trim.origin, trim.dir.get());
                }
                let center = along(frame.origin(), axis);
                let circle_frame =
                    crate::blend::arms::frame_along(center, axis, frame.u_ref(), band)
                        .map_err(crate::blend::carrier_frame_refused(l.site(), at))?;
                let circle = Curve3::Circle(geom::Circle::new(circle_frame, radius.size()));
                let [fa, fb] = feet[c][j];
                let backward = (fa - center).cross(fb - center).dot(axis).hi() < 0.0;
                per_end.push(if backward {
                    circle
                        .reversed()
                        .ok_or_else(|| unbuilt_geometry(at, "a contact band's end arc"))?
                } else {
                    circle
                });
            }
            let Ok(per_end) = <[Curve3<T>; 2]>::try_from(per_end) else {
                unreachable!("one arc per end of two")
            };
            arcs.push(per_end);
        }
        let Ok(arcs) = <[[Curve3<T>; 2]; 2]>::try_from(arcs) else {
            unreachable!("one arc pair per crescent of two")
        };
        Ok(Self {
            contact,
            band,
            links,
            ends,
            feet,
            arcs,
        })
    }

    /// The contact's two ends.
    pub(in crate::blend) fn ends(&self) -> &[ContactEnd<T>; 2] {
        &self.ends
    }
}

/// **What one contact's carve made of the source** — the minted cells
/// each band and arc and trimline are, and the fate of every source cell
/// it changed — and the faces the second half of the walk kills.
pub(in crate::blend) struct ContactCarve {
    contact: Contact,
    /// The band face per crescent, once carved.
    pub(in crate::blend) bands: Vec<FaceKey>,
    /// `[crescent][side]`.
    trims: [[EdgeKey; 2]; 2],
    /// `[crescent][side]`: the source support each trimline lies on.
    support_of_trim: [[FaceKey; 2]; 2],
    /// `[crescent][end]`.
    arcs: [[EdgeKey; 2]; 2],
    /// `[crescent][end][side]`.
    feet: [[[VertexKey; 2]; 2]; 2],
    /// Each minted face, with the source face it was cut from.
    minted_from: BTreeMap<FaceKey, FaceKey>,
    /// Each split rim piece, with the source edge it is a piece of.
    piece_of: BTreeMap<EdgeKey, EdgeKey>,
    /// The cap face each end ended with.
    caps: [FaceKey; 2],
    /// The source caps.
    source_caps: [[FaceKey; 2]; 2],
    /// The faces step 5 merges into the bands: every face holding a cell
    /// that reaches the line.
    annulus: Vec<FaceKey>,
    /// Each face step 6 killed, with the face it merged into.
    merged_into: BTreeMap<FaceKey, FaceKey>,
    /// The supports' rest faces step 6 merges.
    rest: Vec<FaceKey>,
}

/// Every half-edge whose face is `face`.
fn half_edges_of<T: Real>(body: &Body<T>, face: FaceKey) -> Vec<HalfEdgeKey> {
    body.half_edges()
        .map(|(k, _)| k)
        .filter(|&k| body.face_of_half_edge(k) == Some(face))
        .collect()
}

/// The half-edge of `face` that starts at `v`.
fn he_from<T: Real>(
    body: &Body<T>,
    face: FaceKey,
    v: VertexKey,
) -> Result<HalfEdgeKey, BlendError> {
    half_edges_of(body, face)
        .into_iter()
        .find(|&h| body.get_half_edge(h).is_some_and(|x| x.start == v))
        .ok_or_else(|| {
            disagrees(
                EntityId::Vertex(v),
                "a foot on the face the contact carve reads",
            )
        })
}

fn edge_of<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Result<EdgeKey, BlendError> {
    body.get_half_edge(he).map(|h| h.edge).ok_or_else(|| {
        unresolved(
            EntityId::HalfEdge(he),
            "a half-edge the contact carve walks",
        )
    })
}

fn loop_of<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Result<LoopKey, BlendError> {
    body.get_half_edge(he)
        .map(|h| h.parent_loop)
        .ok_or_else(|| {
            unresolved(
                EntityId::HalfEdge(he),
                "a half-edge the contact carve walks",
            )
        })
}

fn faces_of<T: Decide>(body: &Body<T>, edge: EdgeKey) -> Result<[FaceKey; 2], BlendError> {
    let (hp, hm) = halves_of(body, edge)
        .ok_or_else(|| unresolved(EntityId::Edge(edge), "an edge the contact carve walks"))?;
    match (body.face_of_half_edge(hp), body.face_of_half_edge(hm)) {
        (Some(a), Some(b)) => Ok([a, b]),
        _ => Err(unresolved(EntityId::Edge(edge), "an edge's two faces")),
    }
}

impl<T: Decide + Bounds> ContactPlan<'_, T> {
    /// Whether `edge` reaches the touch line: an end of it is a vertex an
    /// end record names, or the line's end lies inside its span.
    fn reaches_line(&self, body: &Body<T>, edge: EdgeKey) -> Result<bool, BlendError> {
        let Some((v0, v1)) = body.edge_vertices(edge) else {
            return Err(unresolved(
                EntityId::Edge(edge),
                "an edge the contact carve walks",
            ));
        };
        let on_line = |v: VertexKey| {
            self.ends
                .iter()
                .any(|e| e.record.cells().contains(&Cell::Vertex(v)))
                || self.contact.cells().iter().any(|c| match *c {
                    Cell::Edge(e) => body.edge_vertices(e).is_some_and(|(a, b)| a == v || b == v),
                    _ => false,
                })
        };
        if on_line(v0) || on_line(v1) {
            return Ok(true);
        }
        let (carrier, _, _) = crate::blend::battery::carrier_of(body, edge)?;
        for end in &self.ends {
            if let Some(t) = split_param_in_span(body, edge, end.point)?
                && (carrier.eval(t) - end.point).norm().hi() <= self.band.escalate()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The face holding both `x` and `y`.
    fn common_face(
        &self,
        body: &Body<T>,
        x: VertexKey,
        y: VertexKey,
    ) -> Result<FaceKey, BlendError> {
        let fx = body.faces_of_vertex(x).unwrap_or_default();
        let fy = body.faces_of_vertex(y).unwrap_or_default();
        let mut common = fx.into_iter().filter(|f| fy.contains(f));
        match (common.next(), common.next()) {
            (Some(f), None) => Ok(f),
            _ => Err(disagrees(
                EntityId::Vertex(x),
                "a trimline's two feet stand on one face the contact carve reads",
            )),
        }
    }

    /// **Steps 1–4** of the walk (module docs) on `body`.
    ///
    /// # Errors
    ///
    /// [`BlendError::Op`] where an Euler operator refuses;
    /// [`BlendError::UnbuiltEnd`]-class geometry refusals where a foot
    /// lands on no rim of its cap; [`BlendError::BodyNotIntact`] where a
    /// cycle read disagrees with the plan.
    pub(in crate::blend) fn carve_ends(
        &self,
        body: &mut Body<T>,
        rec: &mut BlendNaming,
        described: &mut Described<T>,
        tol: Tol,
    ) -> Result<ContactCarve, BlendError>
    where
        T: topo::AtRestPolicy,
    {
        let at = Meet::Contact(self.contact).entity();
        let support = |c: usize, k: usize| {
            let l = self.links[c];
            if k == 0 { l.face_a } else { l.face_b }
        };
        let mut minted_from: BTreeMap<FaceKey, FaceKey> = BTreeMap::new();
        let mut piece_of: BTreeMap<EdgeKey, EdgeKey> = BTreeMap::new();
        let source_of = |f: FaceKey, minted_from: &BTreeMap<FaceKey, FaceKey>| {
            *minted_from.get(&f).unwrap_or(&f)
        };

        // ---- (1) One solid.
        let solid = |f: FaceKey| {
            body.solid_of_face(f)
                .ok_or_else(|| unresolved(EntityId::Face(f), "a contact's support face"))
        };
        let (s0, s1) = (solid(support(0, 0))?, solid(support(0, 1))?);
        if s0 != s1 {
            body.fold_solid_into(s1, s0)
                .map_err(|e| op("contact solid fold", e))?;
        }

        // ---- (2) The feet.
        let mut feet = [[[VertexKey::default(); 2]; 2]; 2];
        #[allow(clippy::needless_range_loop)] // `[crescent][end][side]`, three arrays read alike.
        for c in 0..2 {
            for (j, end) in self.ends.iter().enumerate() {
                for k in 0..2 {
                    let f = support(c, k);
                    let cap = end.caps[k];
                    let foot = self.feet[c][j][k];
                    let mut rims: Vec<EdgeKey> = half_edges_of(body, cap)
                        .into_iter()
                        .map(|h| edge_of(body, h))
                        .collect::<Result<_, _>>()?;
                    rims.retain(|&e| {
                        faces_of(body, e)
                            .is_ok_and(|fs| fs.iter().any(|&g| source_of(g, &minted_from) == f))
                    });
                    rims.sort_unstable();
                    rims.dedup();
                    let mut split = None;
                    for rim in rims {
                        if let Some(t) = split_param_in_span(body, rim, foot)? {
                            split = Some((rim, t));
                            break;
                        }
                    }
                    let Some((rim, t)) = split else {
                        return Err(unbuilt_geometry(
                            at,
                            "a contact band's foot lands on no rim of its cap: its trimline runs \
                             into another face",
                        ));
                    };
                    let created = body
                        .split_edge(rim, t, tol)
                        .map_err(|e| op("contact rim split", e))?;
                    let source = *piece_of.get(&rim).unwrap_or(&rim);
                    piece_of.insert(rim, source);
                    piece_of.insert(created.new_edge, source);
                    feet[c][j][k] = created.vertex;
                    rec.contact_feet.push((created.vertex, self.contact, f));
                }
            }
        }

        // ---- (3) The trimlines, the strip the new face.
        let mut trims = [[EdgeKey::default(); 2]; 2];
        for c in 0..2 {
            for k in 0..2 {
                let (x, y) = (feet[c][0][k], feet[c][1][k]);
                let face = self.common_face(body, x, y)?;
                let (hx, hy) = (he_from(body, face, x)?, he_from(body, face, y)?);
                let (he1, he2, from, to) = if self.reaches_line(body, edge_of(body, hx)?)? {
                    (hx, hy, x, y)
                } else {
                    (hy, hx, y, x)
                };
                let (px, py) = (
                    point_of(body, from)
                        .ok_or_else(|| unresolved(EntityId::Vertex(from), "a foot"))?,
                    point_of(body, to).ok_or_else(|| unresolved(EntityId::Vertex(to), "a foot"))?,
                );
                let created = body
                    .mef(
                        MefSite::Chords { he1, he2 },
                        EdgeCurveSpec::line_between(px, py),
                        FaceSurface::Inherit,
                        tol,
                    )
                    .map_err(|e| op("contact trimline mef", e))?;
                let l = self.links[c];
                let s = support(c, k);
                minted_from.insert(created.face, source_of(face, &minted_from));
                described.push((
                    created.edge,
                    ContactCarrier::TrimLine(open_trimline(l, s)?),
                    l.at(),
                ));
                rec.contact_trims.push((created.edge, self.contact, s));
                trims[c][k] = created.edge;
            }
        }

        // ---- (4) Per end: one cap, the arcs across it.
        let mut arcs = [[EdgeKey::default(); 2]; 2];
        let mut caps = [FaceKey::default(); 2];
        let mut source_caps = [[FaceKey::default(); 2]; 2];
        for (j, end) in self.ends.iter().enumerate() {
            let [cap0, cap1] = end.caps;
            source_caps[j] = [cap0, cap1];
            if cap0 != cap1 {
                body.kfmrh_minting(cap0, cap1, tol)
                    .map_err(|e| op("contact cap kfmrh", e))?;
            }
            let mut beside: Vec<FaceKey> = Vec::new();
            for c in 0..2 {
                let (x, y) = (feet[c][j][0], feet[c][j][1]);
                let (px, py) = (
                    point_of(body, x).ok_or_else(|| unresolved(EntityId::Vertex(x), "a foot"))?,
                    point_of(body, y).ok_or_else(|| unresolved(EntityId::Vertex(y), "a foot"))?,
                );
                let face = self.common_face(body, x, y)?;
                let (hx, hy) = (he_from(body, face, x)?, he_from(body, face, y)?);
                let edge = if loop_of(body, hx)? == loop_of(body, hy)? {
                    let (he1, he2, from, to) = if self.reaches_line(body, edge_of(body, hx)?)? {
                        (hx, hy, px, py)
                    } else {
                        (hy, hx, py, px)
                    };
                    let created = body
                        .mef(
                            MefSite::Chords { he1, he2 },
                            EdgeCurveSpec::line_between(from, to),
                            FaceSurface::Inherit,
                            tol,
                        )
                        .map_err(|e| op("contact end arc mef", e))?;
                    minted_from.insert(created.face, cap0);
                    created.edge
                } else {
                    body.mekr(
                        topo::construction::MekrSite::Cycles {
                            target: hx,
                            ring: hy,
                        },
                        EdgeCurveSpec::line_between(px, py),
                        tol,
                    )
                    .map_err(|e| op("contact end arc mekr", e))?
                    .edge
                };
                described.push((
                    edge,
                    ContactCarrier::Transverse(self.arcs[c][j].clone()),
                    self.links[c].at(),
                ));
                rec.contact_arcs.push((edge, self.contact));
                arcs[c][j] = edge;
                for f in faces_of(body, edge)? {
                    if !self.holds_line(body, f)? && !beside.contains(&f) {
                        beside.push(f);
                    }
                }
            }
            // The cap, and a face beside it round the void a
            // self-touching cap enclosed: the smaller becomes its ring.
            caps[j] = match beside[..] {
                [cap] => cap,
                [a, b] => {
                    let (outer, inner) = if loop_area(body, a)? >= loop_area(body, b)? {
                        (a, b)
                    } else {
                        (b, a)
                    };
                    body.kfmrh_minting(outer, inner, tol)
                        .map_err(|e| op("contact cap ring kfmrh", e))?;
                    outer
                }
                _ => {
                    return Err(disagrees(
                        at,
                        "a contact's end arcs leave its cap one face, or two round a void",
                    ));
                }
            };
        }

        let annulus: Vec<FaceKey> = {
            let mut faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
            faces.retain(|&f| !caps.contains(&f));
            let mut held = Vec::new();
            for f in faces {
                if self.holds_line(body, f)? {
                    held.push(f);
                }
            }
            held
        };
        Ok(ContactCarve {
            contact: self.contact,
            bands: Vec::new(),
            trims,
            support_of_trim: [
                [support(0, 0), support(0, 1)],
                [support(1, 0), support(1, 1)],
            ],
            arcs,
            feet,
            minted_from,
            piece_of,
            caps,
            source_caps,
            annulus,
            merged_into: BTreeMap::new(),
            rest: Vec::new(),
        })
    }

    /// Whether `face` holds an edge that reaches the line.
    fn holds_line(&self, body: &Body<T>, face: FaceKey) -> Result<bool, BlendError> {
        for h in half_edges_of(body, face) {
            if self.reaches_line(body, edge_of(body, h)?)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// The magnitude of the area `face`'s outer loop encloses, read off its
/// vertices: which of two faces is the cap and which the loop round a
/// void inside it.
fn loop_area<T: Decide + Bounds>(body: &Body<T>, face: FaceKey) -> Result<f64, BlendError> {
    let points: Vec<Point3<T>> = half_edges_of(body, face)
        .into_iter()
        .filter_map(|h| body.get_half_edge(h).map(|x| x.start))
        .filter_map(|v| point_of(body, v))
        .collect();
    let Some(&first) = points.first() else {
        return Err(unresolved(EntityId::Face(face), "a cap face's loop"));
    };
    let mut twice = Vec3::new(T::zero(), T::zero(), T::zero());
    for w in points.windows(2) {
        twice = twice + (w[0] - first).cross(w[1] - first);
    }
    Ok(twice.norm().hi())
}

impl ContactCarve {
    /// **Steps 5 and 6** of the walk (module docs): the annulus merged and
    /// split into the two bands, each support whole again, and the fates.
    ///
    /// # Errors
    ///
    /// [`BlendError::Op`] where an Euler operator refuses;
    /// [`BlendError::BodyNotIntact`] where the annulus is not one.
    pub(in crate::blend) fn carve_bands<T: Decide + topo::AtRestPolicy>(
        &mut self,
        body: &mut Body<T>,
        source: &Body<T>,
        sources: &SourceFaces,
        rec: &mut BlendNaming,
        tol: Tol,
    ) -> Result<(), BlendError> {
        let at = Meet::Contact(self.contact).entity();
        let mut annulus = self.annulus.clone();
        // ---- (5) Every edge between two annulus faces dies.
        loop {
            let inner = body.edges().map(|(e, _)| e).find(|&e| {
                faces_of(body, e).is_ok_and(|fs| fs.iter().all(|f| annulus.contains(f)))
            });
            let Some(edge) = inner else { break };
            let (hp, hm) = halves_of(body, edge)
                .ok_or_else(|| unresolved(EntityId::Edge(edge), "an annulus edge"))?;
            let (v0, v1) = body
                .edge_vertices(edge)
                .ok_or_else(|| unresolved(EntityId::Edge(edge), "an annulus edge"))?;
            let degree = |v: VertexKey| body.edges_of_vertex(v).map_or(0, |es| es.len());
            let [fp, fm] = faces_of(body, edge)?;
            if source.get_edge(edge).is_some() && !self.piece_of.contains_key(&edge) {
                rec.dead.edges.push(edge);
            }
            if degree(v1) == 1 || degree(v0) == 1 {
                let he = if degree(v1) == 1 { hp } else { hm };
                let killed = body.kev(he).map_err(|e| op("contact annulus kev", e))?;
                if source.get_vertex(killed.killed_vertex).is_some() {
                    rec.dead.vertices.push(killed.killed_vertex);
                }
            } else if fp != fm {
                sources.kef_minted(body, hp, "contact annulus kef", tol)?;
                annulus.retain(|f| *f != fp);
            } else if loop_of(body, hp)? == loop_of(body, hm)? {
                body.kemr_minting(hp, hm, tol)
                    .map_err(|e| op("contact annulus kemr", e))?;
            } else {
                return Err(disagrees(
                    EntityId::Edge(edge),
                    "an edge between two loops of one annulus face",
                ));
            }
        }
        let [face] = annulus[..] else {
            return Err(disagrees(
                at,
                "a contact's strips and slivers merge into one annulus",
            ));
        };
        let rings = body
            .get_face(face)
            .map(|f| f.rings.clone())
            .ok_or_else(|| unresolved(EntityId::Face(face), "the annulus"))?;
        let [ring] = rings[..] else {
            return Err(disagrees(
                at,
                "a contact's annulus has two boundaries, one per band",
            ));
        };
        let second = body
            .mfkrh_minting(ring, FaceSurface::Inherit, tol)
            .map_err(|e| op("contact band mfkrh", e))?
            .face;
        // Each band is the face its crescent's trimline bounds.
        let mut bands = Vec::with_capacity(2);
        for c in 0..2 {
            let fs = faces_of(body, self.trims[c][0])?;
            let band = [face, second]
                .into_iter()
                .find(|f| fs.contains(f))
                .ok_or_else(|| disagrees(at, "a crescent's trimline bounds one of the bands"))?;
            bands.push(band);
            rec.contact_bands.push((band, self.contact));
        }
        if bands[0] == bands[1] {
            return Err(disagrees(at, "a contact's two crescents carve two bands"));
        }
        // ---- (6) Each side's rest is one face wherever two of its faces
        // lie on one stored surface facing one way across an edge: a
        // support the trimlines left in two pieces across its own seam,
        // or a surface's two halves whose other seam was the line. The
        // later face dies, a minted one before a source one.
        for c in 0..2 {
            for k in 0..2 {
                for f in faces_of(body, self.trims[c][k])? {
                    if !bands.contains(&f) && !self.rest.contains(&f) {
                        self.rest.push(f);
                    }
                }
            }
        }
        loop {
            self.rest.retain(|f| body.get_face(*f).is_some());
            let rest = self.rest.clone();
            let mut merge = None;
            'pairs: for &f in &rest {
                for h in half_edges_of(body, f) {
                    let edge = edge_of(body, h)?;
                    let [a, b] = faces_of(body, edge)?;
                    let other = if a == f { b } else { a };
                    let alike = |x: FaceKey, y: FaceKey| match (body.get_face(x), body.get_face(y))
                    {
                        (Some(x), Some(y)) => x.surface == y.surface && x.sense == y.sense,
                        _ => false,
                    };
                    if other != f && !bands.contains(&other) && alike(f, other) {
                        // The dying side: a minted face before a source one,
                        // else the greater key.
                        let dies = match (
                            source.get_face(f).is_some(),
                            source.get_face(other).is_some(),
                        ) {
                            (false, true) => f,
                            (true, false) => other,
                            _ => f.max(other),
                        };
                        let he = if dies == f {
                            h
                        } else {
                            let (p, m) = halves_of(body, edge)
                                .ok_or_else(|| unresolved(EntityId::Edge(edge), "a seam"))?;
                            if p == h { m } else { p }
                        };
                        merge = Some((edge, he, dies, if dies == f { other } else { f }));
                        break 'pairs;
                    }
                }
            }
            let Some((edge, he, dies, keeps)) = merge else {
                break;
            };
            if source.get_edge(edge).is_some() && !self.piece_of.contains_key(&edge) {
                rec.dead.edges.push(edge);
            }
            sources.kef_merging(body, he, "contact rest kef", tol)?;
            self.merged_into.insert(dies, keeps);
            if !self.rest.contains(&keeps) {
                self.rest.push(keeps);
            }
        }
        self.bands = bands;
        Ok(())
    }

    /// **What the carve made of each source cell it changed** (module
    /// docs), read against `result`, the body the carve left: a support
    /// or a cap divided into the face that holds it now and the edges
    /// minted in it, a rim into its surviving pieces and the feet that
    /// split it. A cell the contact or an end record names lost the
    /// touch the record held: its removed member is the cell itself, read
    /// in the source, so the carry consumes the record there and only
    /// where the touch lands on no piece of the result.
    pub(in crate::blend) fn fates<T: Decide>(
        &self,
        result: &Body<T>,
        ends: &[ContactEnd<T>; 2],
    ) -> Vec<(Cell, topo::Fate)> {
        use topo::{Division, Fate};
        let on_line: Vec<Cell> = self
            .contact
            .cells()
            .into_iter()
            .chain(ends.iter().flat_map(|e| e.record.cells()))
            .collect();
        let lost = |cell: Cell| {
            if on_line.contains(&cell) {
                vec![cell]
            } else {
                Vec::new()
            }
        };
        let mut fates: Vec<(Cell, Fate)> = Vec::new();
        let is_cap = |s: FaceKey| self.source_caps.iter().flatten().any(|c| *c == s);
        let mut sources: Vec<FaceKey> = self.minted_from.values().copied().collect();
        sources.extend(self.source_caps.iter().flatten());
        sources.sort_unstable();
        sources.dedup();
        for s in sources {
            let mut held = if is_cap(s) {
                self.source_caps
                    .iter()
                    .zip(self.caps)
                    .find(|(cs, _)| cs.contains(&s))
                    .map_or(s, |(_, cap)| cap)
            } else {
                // The support's rest: the face across a trimline from its
                // band, on the side the support lay.
                self.rest_of(result, s).unwrap_or(s)
            };
            while let Some(&next) = self.merged_into.get(&held) {
                held = next;
            }
            let mut minted: Vec<Cell> = Vec::new();
            for c in 0..2 {
                for k in 0..2 {
                    minted.push(Cell::Edge(self.trims[c][k]));
                }
                for j in 0..2 {
                    minted.push(Cell::Edge(self.arcs[c][j]));
                }
            }
            minted.retain(|cell| match *cell {
                Cell::Edge(e) => result.get_edge(e).is_some() && edge_bounds(result, e, held),
                _ => false,
            });
            fates.push((
                Cell::Face(s),
                Fate::Divided(Division {
                    pieces: vec![Cell::Face(held)],
                    minted,
                    removed: lost(Cell::Face(s)),
                }),
            ));
        }
        // A source face step 6 merged into another: held by it.
        for &dies in self.merged_into.keys() {
            if fates.iter().any(|(c, _)| *c == Cell::Face(dies))
                || self.minted_from.contains_key(&dies)
            {
                continue;
            }
            let mut held = dies;
            while let Some(&next) = self.merged_into.get(&held) {
                held = next;
            }
            fates.push((
                Cell::Face(dies),
                Fate::Divided(Division {
                    pieces: vec![Cell::Face(held)],
                    minted: Vec::new(),
                    removed: Vec::new(),
                }),
            ));
        }
        let mut rims: Vec<EdgeKey> = self.piece_of.values().copied().collect();
        rims.sort_unstable();
        rims.dedup();
        for rim in rims {
            let pieces: Vec<EdgeKey> = self
                .piece_of
                .iter()
                .filter(|(p, s)| **s == rim && result.get_edge(**p).is_some())
                .map(|(p, _)| *p)
                .collect();
            let feet: Vec<Cell> = self
                .feet
                .iter()
                .flatten()
                .flatten()
                .filter(|&&v| {
                    self.piece_of.iter().any(|(&p, &s)| {
                        s == rim
                            && result.get_vertex(v).is_some()
                            && result
                                .edge_vertices(p)
                                .is_some_and(|(a, b)| a == v || b == v)
                    })
                })
                .map(|&v| Cell::Vertex(v))
                .collect();
            fates.push((
                Cell::Edge(rim),
                Fate::Divided(Division {
                    pieces: pieces.into_iter().map(Cell::Edge).collect(),
                    minted: feet,
                    removed: lost(Cell::Edge(rim)),
                }),
            ));
        }
        fates
    }

    /// The face of `result` a support `s` rests in now: across one of its
    /// trimlines from the band.
    fn rest_of<T: Decide>(&self, result: &Body<T>, s: FaceKey) -> Option<FaceKey> {
        for c in 0..2 {
            for k in 0..2 {
                let t = self.trims[c][k];
                let from = self.support_of_trim[c][k];
                if from != s {
                    continue;
                }
                let (a, b) = halves_of(result, t)?;
                for f in [result.face_of_half_edge(a)?, result.face_of_half_edge(b)?] {
                    if !self.bands.contains(&f) {
                        return Some(f);
                    }
                }
            }
        }
        None
    }
}

/// Whether `edge` bounds `face` in `body`.
fn edge_bounds<T: Decide>(body: &Body<T>, edge: EdgeKey, face: FaceKey) -> bool {
    halves_of(body, edge).is_some_and(|(a, b)| {
        body.face_of_half_edge(a) == Some(face) || body.face_of_half_edge(b) == Some(face)
    })
}

/// **The clearance of a contact's bands, screened by boxes**: each
/// crescent's horn lies in the prism of the triangles its line's end
/// points and feet span at the two ends (each support bulges away from
/// the void, and the ball's arc toward the line), so a face whose
/// certified box misses that prism's box is clear of it. The contact's
/// own supports and caps bound the horn and are carved; any other face
/// whose box meets it refuses ([`ContactUnbuilt::Clearance`]): the exact
/// reach a chain's band is read by is not built for a contact's.
///
/// # Errors
///
/// [`BlendError::ContactUnbuilt`] as above; whatever
/// [`open_trimline`] refuses.
pub(in crate::blend) fn clear<T: geom_brep::ScalarLanes + Bounds>(
    source: &Body<T>,
    links: [&Link<T>; 2],
    band: Band,
) -> Result<(), BlendError> {
    const SITE: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
        "blend_contact_clearance",
        "a contact band's horn prism",
    );
    let Meet::Contact(contact) = links[0].meet else {
        unreachable!("a contact's clearance is read for a contact's links");
    };
    let LinkEnds::Contact(ends) = &links[0].ends else {
        unreachable!("a contact link holds a contact's ends");
    };
    let mut bounding: Vec<FaceKey> = ends.iter().flat_map(|e| e.caps).collect();
    for cell in contact.cells() {
        match cell {
            Cell::Face(f) => bounding.push(f),
            Cell::Edge(e) => bounding.extend(faces_of(source, e)?),
            Cell::Vertex(_) => {}
        }
    }
    let boxes = topo::FaceBoxes::of(source, band);
    for l in links {
        let trims = [open_trimline(l, l.face_a)?, open_trimline(l, l.face_b)?];
        let mut points: Vec<Point3<T>> = Vec::with_capacity(6);
        for end in ends.iter() {
            points.push(end.point);
            for trim in &trims {
                let d = trim.dir.get();
                points.push(trim.origin + d * ((end.point - trim.origin).dot(d) / d.dot(d)));
            }
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in &points {
            for (i, x) in [p.x, p.y, p.z].into_iter().enumerate() {
                lo[i] = lo[i].min(x.lo());
                hi[i] = hi[i].max(x.hi());
            }
        }
        for (face, _) in boxes.meeting(SITE, lo, hi) {
            if !bounding.contains(&face) {
                return Err(BlendError::ContactUnbuilt {
                    contact,
                    why: crate::blend::ContactUnbuilt::Clearance,
                });
            }
        }
    }
    Ok(())
}

/// The band faces' link, for the surface pass.
pub(in crate::blend) fn band_links<'a, T: Real>(
    plan: &ContactPlan<'a, T>,
    carve: &ContactCarve,
) -> Vec<(FaceKey, &'a Link<T>)> {
    carve.bands.iter().copied().zip(plan.links).collect()
}
