//! **The trihedron two edges make at a vertex**: the face both edges
//! bound, each one's other face, and the vertex's one other edge, whose
//! two faces are those two ([`Trihedron`]). It is read seeded by two
//! links ([`Trihedron::read`]) or by the third edge and its faces
//! ([`Trihedron::about`]). Either reading walks the vertex's edge
//! orbit ([`off_edge`]) and the edges' faces, and takes no geometric
//! decision. A reading that does not hold is a [`Misread`], which each
//! reader refuses in its own words. The orbit or an edge that does not
//! resolve is refused here, in one set of words.

use geom_core::Real;
use topo::{Body, EdgeKey, EntityId, FaceKey, VertexKey};

use super::BlendError;
use super::build::fan_at;
use super::chain::Link;
use super::surgery::{unresolved, unwalked};

/// **The trihedron two edges make at a vertex.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trihedron {
    /// The two edges it was seeded by, in the order read.
    pub edges: [EdgeKey; 2],
    /// The one face both `edges` bound.
    pub shared: FaceKey,
    /// Each of `edges`' other face, in their order.
    pub others: [FaceKey; 2],
    /// The vertex's one edge besides `edges`, between `others`.
    pub third: EdgeKey,
}

/// **Why two edges at a vertex make no [`Trihedron`].**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Misread {
    /// The two edges share no face.
    NoShared,
    /// The two edges lie on one pair of faces: one edge's two faces are
    /// both the other's.
    BothShared,
    /// The vertex carries other than one edge besides the two.
    Valence,
    /// The third edge's two faces are not the two edges' other faces.
    Astray,
}

/// The words for a vertex whose edge orbit does not walk.
const ORBIT: &str = "a vertex's edge orbit";
/// The words for an edge at a trihedron whose two faces do not read.
const SIDES: &str = "an edge's two faces at a vertex";
/// The words for a vertex that, read as intact, carries other than one
/// edge besides the edges read there.
pub(crate) const VALENCE: &str =
    "a vertex carries other than one edge besides the edges read there";

/// **The one face two edges with faces `a` and `b` share.**
///
/// # Errors
///
/// [`Misread::NoShared`] or [`Misread::BothShared`].
pub(crate) fn shared_face(a: [FaceKey; 2], b: [FaceKey; 2]) -> Result<FaceKey, Misread> {
    let within = |x: [FaceKey; 2], y: [FaceKey; 2]| x.iter().all(|f| y.contains(f));
    if within(a, b) || within(b, a) {
        return Err(Misread::BothShared);
    }
    a.into_iter()
        .find(|f| b.contains(f))
        .ok_or(Misread::NoShared)
}

/// **The vertex's one edge besides `besides`**, `None` where it carries
/// other than one.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when the vertex's edge orbit does not
/// walk.
pub(crate) fn off_edge<T: Real>(
    body: &Body<T>,
    vertex: VertexKey,
    besides: &[EdgeKey],
) -> Result<Option<EdgeKey>, BlendError> {
    let orbit = orbit(body, vertex)?;
    let rest: Vec<EdgeKey> = orbit.into_iter().filter(|e| !besides.contains(e)).collect();
    Ok(match rest[..] {
        [one] => Some(one),
        _ => None,
    })
}

fn orbit<T: Real>(body: &Body<T>, vertex: VertexKey) -> Result<Vec<EdgeKey>, BlendError> {
    fan_at(body.edges_of_vertex(vertex)).ok_or_else(|| unwalked(EntityId::Vertex(vertex), ORBIT))
}

pub(super) fn faces_of<T: Real>(body: &Body<T>, edge: EdgeKey) -> Result<[FaceKey; 2], BlendError> {
    let sides = topo::readback::edge_sides(body, edge)
        .map_err(|_| unresolved(EntityId::Edge(edge), SIDES))?;
    Ok([sides.plus.face, sides.minus.face])
}

impl Trihedron {
    /// **Read the trihedron `links` make at `vertex`**: the vertex's one
    /// edge besides theirs is the third.
    ///
    /// # Errors
    ///
    /// The outer error where the orbit or the third edge's faces do not
    /// read ([`BlendError::BodyNotIntact`]); the inner, the
    /// [`Misread`].
    pub(crate) fn read<T: Real, B>(
        body: &Body<T>,
        vertex: VertexKey,
        links: [&Link<T, B>; 2],
    ) -> Result<Result<Self, Misread>, BlendError> {
        let edges = links.map(|l| l.edge());
        let Some(third) = off_edge(body, vertex, &edges)? else {
            return Ok(Err(Misread::Valence));
        };
        Ok(Self::of(
            [0, 1].map(|i| (edges[i], links[i].supports())),
            (third, faces_of(body, third)?),
        ))
    }

    /// **Read the trihedron about `third`, whose faces are `faces`**:
    /// the vertex's two edges besides it, `third` among the vertex's
    /// edges, seed it.
    ///
    /// # Errors
    ///
    /// As [`Trihedron::read`]'s.
    pub(crate) fn about<T: Real>(
        body: &Body<T>,
        vertex: VertexKey,
        (third, faces): (EdgeKey, [FaceKey; 2]),
    ) -> Result<Result<Self, Misread>, BlendError> {
        let orbit = orbit(body, vertex)?;
        let rest: Vec<EdgeKey> = orbit.iter().copied().filter(|e| *e != third).collect();
        let [a, b] = rest[..] else {
            return Ok(Err(Misread::Valence));
        };
        if !orbit.contains(&third) {
            return Ok(Err(Misread::Valence));
        }
        Ok(Self::of(
            [(a, faces_of(body, a)?), (b, faces_of(body, b)?)],
            (third, faces),
        ))
    }

    /// The trihedron of two seeds and a third edge, each with its faces.
    fn of(
        seeds: [(EdgeKey, [FaceKey; 2]); 2],
        (third, faces): (EdgeKey, [FaceKey; 2]),
    ) -> Result<Self, Misread> {
        let [(ea, fa), (eb, fb)] = seeds;
        let shared = shared_face(fa, fb)?;
        let across = |f: [FaceKey; 2]| if f[0] == shared { f[1] } else { f[0] };
        let others = [across(fa), across(fb)];
        let (mut want, mut have) = (others, faces);
        want.sort_unstable();
        have.sort_unstable();
        if want != have {
            return Err(Misread::Astray);
        }
        Ok(Self {
            edges: [ea, eb],
            shared,
            others,
            third,
        })
    }

    /// The other face of `edge`, one of [`Trihedron::edges`].
    pub fn other_of(&self, edge: EdgeKey) -> Option<FaceKey> {
        let i = self.edges.iter().position(|e| *e == edge)?;
        Some(self.others[i])
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Band, Point2, Tol};
    use profile::{SketchPlane, test_support::bulge_loop};
    use topo::{Body, EdgeKey, FaceKey, VertexKey};

    use super::super::BlendKind;
    use super::super::battery::{Resolved, resolve_link};
    use super::super::chain::Link;
    use super::{Misread, Trihedron, shared_face};

    /// The unit cube, its corner at the origin's top, `(0, 0, 1)`, and
    /// that corner's three edges: along `x`, along `y`, and down.
    struct Cube {
        body: Body<f64>,
        corner: VertexKey,
        far: VertexKey,
        along_x: EdgeKey,
        along_y: EdgeKey,
        down: EdgeKey,
    }

    fn cube() -> Cube {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .to_vec();
        let body =
            crate::test_support::extruded(SketchPlane::xy(), vec![bulge_loop(square)], 1.0, tol);
        let point = |v: VertexKey| {
            let q = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            [q.x, q.y, q.z]
        };
        let vertex_at = |q: [f64; 3]| {
            topo::query::all_edges(&body)
                .into_iter()
                .flat_map(|e| {
                    let (a, b) = body.edge_vertices(e).unwrap();
                    [a, b]
                })
                .find(|v| point(*v) == q)
                .expect("a cube corner")
        };
        let corner = vertex_at([0.0, 0.0, 1.0]);
        let far = vertex_at([1.0, 1.0, 0.0]);
        let edge_to = |q: [f64; 3]| {
            topo::query::all_edges(&body)
                .into_iter()
                .find(|e| {
                    let (a, b) = body.edge_vertices(*e).unwrap();
                    let ends = [point(a), point(b)];
                    ends.contains(&q) && ends.contains(&[0.0, 0.0, 1.0])
                })
                .expect("a cube edge")
        };
        Cube {
            along_x: edge_to([1.0, 0.0, 1.0]),
            along_y: edge_to([0.0, 1.0, 1.0]),
            down: edge_to([0.0, 0.0, 0.0]),
            body,
            corner,
            far,
        }
    }

    fn link(body: &Body<f64>, e: EdgeKey) -> Link<f64, crate::blend::arms::ArmRecord<f64>> {
        let band = Band::linear(Tol::witness()).unwrap();
        match resolve_link(
            body,
            e,
            geom_core::Size::fixture(0.1),
            band,
            BlendKind::Fillet,
        ) {
            Ok(Resolved::Link(l)) => l,
            _ => panic!("a cube edge resolves as a link"),
        }
    }

    fn faces(body: &Body<f64>, e: EdgeKey) -> [FaceKey; 2] {
        let sides = topo::readback::edge_sides(body, e).unwrap();
        [sides.plus.face, sides.minus.face]
    }

    /// **Two links at a cube corner read as its trihedron**: the top
    /// they share, each one's wall, and the edge down between the walls.
    #[test]
    fn two_links_at_a_corner_read_as_its_trihedron() {
        let c = cube();
        let (x, y) = (link(&c.body, c.along_x), link(&c.body, c.along_y));
        let t = Trihedron::read(&c.body, c.corner, [&x, &y])
            .expect("the corner reads")
            .expect("the corner is a trihedron");
        assert_eq!(t.edges, [c.along_x, c.along_y], "seeded by the two links");
        assert_eq!(t.third, c.down, "the third edge is the one down");
        assert!(
            x.supports().contains(&t.shared) && y.supports().contains(&t.shared),
            "the shared face is both links'"
        );
        assert_eq!(
            t.others,
            [x.across(t.shared), y.across(t.shared)],
            "each link's other face, in link order"
        );
        let mut walls = faces(&c.body, c.down);
        walls.sort_unstable();
        let mut others = t.others;
        others.sort_unstable();
        assert_eq!(walls, others, "the third edge lies between the others");
        assert_eq!(t.other_of(c.along_y), Some(t.others[1]), "other_of by key");
        assert_eq!(t.other_of(c.down), None, "the third edge is no seed");
    }

    /// **Two links read at a vertex that is not theirs** leave other
    /// than one edge there: `Valence`.
    #[test]
    fn links_read_at_another_vertex_are_a_valence_misread() {
        let c = cube();
        let (x, y) = (link(&c.body, c.along_x), link(&c.body, c.along_y));
        let read = Trihedron::read(&c.body, c.far, [&x, &y]).expect("the far corner reads");
        assert_eq!(read, Err(Misread::Valence), "three edges besides the links");
    }

    /// **The trihedron about an edge, seeded by its faces**: the same
    /// corner read about the edge down has the top as its shared face
    /// and the two top edges as its seeds. Read about an edge not at the
    /// vertex it is `Valence`; with faces not the third edge's own, the
    /// seeds' others are not those faces: `Astray`.
    #[test]
    fn a_trihedron_about_an_edge_reads_its_two_rims() {
        let c = cube();
        let walls = faces(&c.body, c.down);
        let t = Trihedron::about(&c.body, c.corner, (c.down, walls))
            .expect("the corner reads")
            .expect("the corner is a trihedron about the edge down");
        let mut seeds = t.edges;
        seeds.sort_unstable();
        let mut want = [c.along_x, c.along_y];
        want.sort_unstable();
        assert_eq!(seeds, want, "the two top edges seed it");
        assert_eq!(t.third, c.down, "about the edge down");
        let x = link(&c.body, c.along_x);
        assert_eq!(
            t.other_of(c.along_x),
            Some(x.across(t.shared)),
            "the top is shared and each top edge's wall is its other face"
        );
        let elsewhere = Trihedron::about(&c.body, c.far, (c.down, walls)).expect("reads");
        assert_eq!(
            elsewhere,
            Err(Misread::Valence),
            "the edge is not at that vertex"
        );
        let top_and_wall = faces(&c.body, c.along_x);
        let astray = Trihedron::about(&c.body, c.corner, (c.down, top_and_wall)).expect("reads");
        assert_eq!(
            astray,
            Err(Misread::Astray),
            "the faces are not between the rims"
        );
    }

    /// **[`shared_face`]'s arms**: one shared face, none, and two edges
    /// on one pair, including an edge with one face on both sides.
    #[test]
    fn shared_face_reads_one_none_or_both() {
        let c = cube();
        let (fx, fy) = (faces(&c.body, c.along_x), faces(&c.body, c.along_y));
        let shared = fx.into_iter().find(|f| fy.contains(f)).unwrap();
        let other = |f: [FaceKey; 2]| if f[0] == shared { f[1] } else { f[0] };
        let (wx, wy) = (other(fx), other(fy));
        assert_eq!(shared_face([shared, wx], [shared, wy]), Ok(shared), "one");
        assert_eq!(
            shared_face([shared, wx], [wy, wy]),
            Err(Misread::NoShared),
            "none"
        );
        assert_eq!(
            shared_face([shared, wx], [wx, shared]),
            Err(Misread::BothShared),
            "both"
        );
        assert_eq!(
            shared_face([shared, shared], [shared, wx]),
            Err(Misread::BothShared),
            "a one-faced edge's two faces are both the other's"
        );
        assert_eq!(
            shared_face([shared, wx], [shared, shared]),
            Err(Misread::BothShared),
            "in either order"
        );
    }
}
