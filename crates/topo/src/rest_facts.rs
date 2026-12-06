//! **What tier 3 decided per entity, kept with its verdict**
//! (`docs/DESIGN.md` `[topology.tiers]`): the embedding question reads
//! these and decides none of them.
//!
//! - **An edge's class** ([`EdgeClass`]): what check 4's whole-edge fold
//!   read there. An edge check 4 exempts by kind (one beside a spline
//!   face) has none.
//! - **A face's singular vertices**: each pole or apex of its chart that
//!   check 6 placed on a vertex of its boundary.
//! - **A vertex's ties** ([`TiedVertex`]): each pair of its edges that
//!   leave it along one ray, decided apart one order down
//!   ([`crate::tied_vertex`]).
//!
//! Every fact is keyed by entity and is a fact of the shape up to
//! isometry, so a finished body moved by one keeps them, a tie's
//! directions moved with it and, under a reflection, its sides read off
//! the image's reversed loops ([`Tier3Facts::moved`]).

use std::sync::Arc;

use geom_core::Lever;
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};

/// **An edge's wedge as check 4 passed it**: the three verdicts a body
/// at rest can hold. A lamina, a mixed edge and an in-band reading
/// refuse at tier 3, so no kept class names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeClass {
    /// A corner along the whole edge, of this turn.
    Crease(geom_brep::Convexity),
    /// The wedge is π: the faces leave the edge in one tangent plane, to
    /// opposite sides.
    Seam,
    /// The wedge is 0 or 2π: the faces leave the edge in one tangent
    /// plane to one side, separating at second order.
    End(geom_brep::WedgeEnd),
}

impl EdgeClass {
    /// The class of a verdict check 4 passes; `None` for one it refuses.
    pub(crate) fn of(verdict: geom_brep::WedgeVerdict) -> Option<Self> {
        use geom_brep::WedgeVerdict as V;
        match verdict {
            V::Crease { convexity, .. } => Some(Self::Crease(convexity)),
            V::Seam { .. } => Some(Self::Seam),
            V::End { end, .. } => Some(Self::End(end)),
            V::Lamina | V::Mixed(_) | V::InBand(_) => None,
        }
    }
}

/// **Two sides that leave a vertex along one ray, decided apart one
/// order down**: the vertex analogue of [`EdgeClass::End`]. The second
/// side stands past the first toward [`Self::across`] by
/// `κ_rel·s²/2` at a distance `s` along [`Self::ray`], that sagitta
/// decided past the band at [`Self::arm`]. Where the two sides are one face's corner
/// the face is the horn between them or everything but it
/// ([`Self::horn`]).
#[derive(Clone, Copy, Debug)]
pub struct TiedVertex<T: geom_core::Real> {
    pub(crate) sides: [HalfEdgeKey; 2],
    pub(crate) edges: [EdgeKey; 2],
    pub(crate) ray: geom_core::Vec3<T>,
    pub(crate) kappa_rel: T,
    pub(crate) parting: geom_core::Vec3<T>,
    pub(crate) parting_dir: geom_core::Vec3<T>,
    pub(crate) arm: Lever<T>,
    pub(crate) horn: Option<Horn<T>>,
}

/// **A tie that is one face's corner**: the face, whether it is the horn
/// between the two sides or everything but it, and the in-plane
/// direction the second side stands past the first toward
/// ([`TiedVertex::across`]), which only a horn reads apart from
/// [`TiedVertex::parting_dir`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct Horn<T: geom_core::Real> {
    pub(crate) face: FaceKey,
    pub(crate) end: geom_brep::WedgeEnd,
    pub(crate) across: geom_core::Vec3<T>,
}

impl<T: geom_core::Real> TiedVertex<T> {
    /// The two half-edges leaving the vertex along one ray; a horn's
    /// leaving side first.
    #[must_use]
    pub fn sides(&self) -> [HalfEdgeKey; 2] {
        self.sides
    }

    /// The edges of [`Self::sides`], in their order.
    #[must_use]
    pub fn edges(&self) -> [EdgeKey; 2] {
        self.edges
    }

    /// The first side's unit direction out of the vertex.
    #[must_use]
    pub fn ray(&self) -> geom_core::Vec3<T> {
        self.ray
    }

    /// The unit direction square to [`Self::ray`] the second side
    /// stands past the first toward: at a horn, its part in the face's
    /// plane; off one, [`Self::parting_dir`] itself.
    #[must_use]
    pub fn across(&self) -> geom_core::Vec3<T> {
        self.horn.map_or(self.parting_dir, |h| h.across)
    }

    /// Their relative curvature along [`Self::across`]: a value at a
    /// point scalar and an enclosure at a box scalar. What was decided is
    /// its sagitta at [`Self::arm`], past the band; a reader that needs
    /// κ_rel bounded from below reads that bound off the enclosure. Its
    /// reciprocal is the tie's lever ([tolerance.epsilon]).
    #[must_use]
    pub fn kappa_rel(&self) -> T {
        self.kappa_rel
    }

    /// The whole parting: the second side's curvature vector less the
    /// first's, square to [`Self::ray`]. At a horn [`Self::across`] and
    /// [`Self::kappa_rel`] are its part in the face's plane; a reader in
    /// another plane (a second face's corner at an angle) reads it here.
    #[must_use]
    pub fn parting(&self) -> geom_core::Vec3<T> {
        self.parting
    }

    /// [`Self::parting`]'s unit direction: the direction the second side
    /// stands past the first, out of the horn's plane too. Read once,
    /// where the parting is.
    #[must_use]
    pub fn parting_dir(&self) -> geom_core::Vec3<T> {
        self.parting_dir
    }

    /// The arm it was decided at: the shorter side's extent from below.
    #[must_use]
    pub fn arm(&self) -> Lever<T> {
        self.arm
    }

    /// The face whose corner the two sides are, and whether it is the
    /// horn between them (`Cusp`, wedge 0) or the whole turn but it
    /// (`Slit`, wedge 2π); `None` where they are no face's corner.
    #[must_use]
    pub fn horn(&self) -> Option<(FaceKey, geom_brep::WedgeEnd)> {
        self.horn.map(|h| (h.face, h.end))
    }
}

/// Tier 3's kept facts on one body (module docs), at the body's scalar:
/// a tie's directions and curvature are values at a point scalar and
/// the family's enclosures at a box scalar.
#[derive(Clone, Debug)]
pub struct Tier3Facts<T: geom_core::Real> {
    classes: SecondaryMap<EdgeKey, EdgeClass>,
    singular: SecondaryMap<FaceKey, Vec<VertexKey>>,
    ties: SecondaryMap<VertexKey, Vec<TiedVertex<T>>>,
}

impl<T: geom_core::Real> Default for Tier3Facts<T> {
    fn default() -> Self {
        Self {
            classes: SecondaryMap::new(),
            singular: SecondaryMap::new(),
            ties: SecondaryMap::new(),
        }
    }
}

impl<T: geom_core::Real> Tier3Facts<T> {
    pub(crate) fn keep_class(&mut self, edge: EdgeKey, class: EdgeClass) {
        self.classes.insert(edge, class);
    }

    pub(crate) fn keep_singular(&mut self, face: FaceKey, vertex: VertexKey) {
        if !self.singular.contains_key(face) {
            self.singular.insert(face, Vec::new());
        }
        let held = &mut self.singular[face];
        if !held.contains(&vertex) {
            held.push(vertex);
        }
    }

    pub(crate) fn keep_tie(&mut self, vertex: VertexKey, tie: TiedVertex<T>) {
        if !self.ties.contains_key(vertex) {
            self.ties.insert(vertex, Vec::new());
        }
        self.ties[vertex].push(tie);
    }

    /// **These facts on `body`'s image under `map`**, an isometry's
    /// affine form; `reflected` where it reverses orientation. A tie's
    /// directions (its ray, the direction it parts along, the whole
    /// parting and its unit direction) move with the body, as vectors.
    /// Under a reflection the image's loops run the other way, each
    /// half-edge arriving where it left, so a tie's sides are the mates
    /// of its sides, in the other order: the image's corner leaves along
    /// the edge it arrived along. Its edges swap with them, and the
    /// directions from the first side to the second turn over. Every
    /// other fact is a length, a class or a key of an edge, a face or a
    /// vertex, the same on the image.
    ///
    /// # Errors
    ///
    /// [`crate::TransformError::Corrupt`] where, under a reflection, a
    /// tie's side has no mate on `body`: a kept tie names its body's
    /// half-edges, so that is a stored contradiction.
    pub(crate) fn moved(
        &self,
        body: &Body<T>,
        map: &geom_core::Affine3<T>,
        reflected: bool,
    ) -> Result<Self, crate::TransformError> {
        let mut moved = self.clone();
        let turned = |v: geom_core::Vec3<T>| {
            let v = map.transform_vec(v);
            if reflected { -v } else { v }
        };
        for (_, ties) in &mut moved.ties {
            for tie in ties {
                tie.ray = map.transform_vec(tie.ray);
                tie.parting = turned(tie.parting);
                tie.parting_dir = turned(tie.parting_dir);
                if let Some(horn) = &mut tie.horn {
                    horn.across = turned(horn.across);
                }
                if reflected {
                    let [a, b] = tie.sides;
                    let mate = |he| {
                        crate::validate::mate(body, he).ok_or(crate::TransformError::Corrupt {
                            found: "a kept tie's side with no mate",
                        })
                    };
                    tie.sides = [mate(b)?, mate(a)?];
                    tie.edges = [tie.edges[1], tie.edges[0]];
                }
            }
        }
        Ok(moved)
    }

    /// `vertex`'s ties: empty where no two of its sides leave it along
    /// one ray.
    #[must_use]
    pub fn ties(&self, vertex: VertexKey) -> &[TiedVertex<T>] {
        self.ties.get(vertex).map_or(&[], Vec::as_slice)
    }

    /// `edge`'s class; `None` where check 4 read none.
    #[must_use]
    pub fn class(&self, edge: EdgeKey) -> Option<EdgeClass> {
        self.classes.get(edge).copied()
    }

    /// `face`'s poles and apexes, as vertices of its boundary.
    #[must_use]
    pub fn singular(&self, face: FaceKey) -> &[VertexKey] {
        self.singular.get(face).map_or(&[], Vec::as_slice)
    }
}

/// **A body with tier 3's facts on it**: what the embedding question
/// takes ([`crate::clearance::embedded`]). Its facts are tier 3's read
/// of this body ([`crate::geometric`]), or of the body a finished one was
/// moved from, carried onto the image by the move ([`Tier3Facts::moved`],
/// [`crate::AtRestBody::geometric`]), so they are never read against a
/// body they do not describe.
#[derive(Clone, Debug)]
pub struct Geometric<'b, T: geom_core::Real> {
    body: &'b Body<T>,
    facts: Arc<Tier3Facts<T>>,
}

impl<'b, T: geom_core::Real> Geometric<'b, T> {
    pub(crate) fn new(body: &'b Body<T>, facts: Arc<Tier3Facts<T>>) -> Self {
        Self { body, facts }
    }

    /// **A hand-built body with no fact tier 3 decides on it**: no class,
    /// no singular vertex and no tie. For a row that asks the question of
    /// construction state tier 3 refuses (two open sheets, a lamina) to
    /// exercise a reading on it.
    ///
    /// **"No class" is a state no verdict holds on an edge between two
    /// analytic faces**: tier 3 classes every such edge or refuses the
    /// body. On a fixture every separator therefore runs across such an
    /// edge, the other face's carrier and the engine's own `cusp` reading
    /// among them, where a verdict would have barred some by the edge's
    /// class: a mitre's edge tier 3 refuses `MixedDihedral` is read so.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture(body: &'b Body<T>) -> Self {
        Self::new(body, Arc::new(Tier3Facts::default()))
    }

    /// The body.
    #[must_use]
    pub fn body(&self) -> &'b Body<T> {
        self.body
    }

    /// Tier 3's facts on it.
    #[must_use]
    pub fn facts(&self) -> &Tier3Facts<T> {
        &self.facts
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod rows {
    use geom_core::Tol;

    /// **Tier 3 keeps what it decided on a brick.** Every edge of a
    /// `2 × 3 × 5` brick is a convex crease, and no face has a singular
    /// vertex. Red if a class is dropped or a fact is invented.
    #[test]
    fn tier_3_keeps_a_bricks_classes() {
        let tol = Tol::witness();
        let brick: crate::Body<f64> =
            crate::test_support_fixtures::brick((0.0, 2.0), (0.0, 3.0), (0.0, 5.0), tol);
        let geometric = crate::geometric(&brick, tol).expect("a brick passes tier 3");
        let facts = geometric.facts();
        for (edge, _) in brick.edges() {
            assert_eq!(
                facts.class(edge),
                Some(crate::EdgeClass::Crease(geom_brep::Convexity::Convex)),
                "{edge:?}"
            );
        }
        for (face, _) in brick.faces() {
            assert!(facts.singular(face).is_empty(), "{face:?}");
        }
    }
}
