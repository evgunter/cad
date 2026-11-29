//! **A rim is selected by what the fixture's author wrote**: the record
//! its builder returns, never a coordinate scan. A revolve's rim is
//! "loop `l`, authored vertex `v`" ([`RevolvedBody::rim`]); an
//! extrusion's is "loop `l`, its top or bottom cap"
//! ([`ExtrudedBody::cap_rim`]); a boolean's is a row of its
//! [`BooleanNaming`](topo::boolean::BooleanNaming) ([`RealizedBody`]).
//! The record names one seed edge and [`topo::query::rim_of`] completes
//! the rim, so a rim a chart seam has split into arcs comes back whole.
//!
//! Coordinates appear only in assertions about where the kernel put an
//! edge, each with its own stated tolerance, which is a statement about
//! the kernel rather than a way of finding the edge.

use geom_core::Real;
use profile::CanonicalStructure;
use topo::boolean::{BooleanNaming, OperandKeys};
use topo::{Body, EdgeKey, FaceKey};

/// **A fixture revolve and the rims its door recorded**: the body as
/// construction state, and the revolve's `rims` table read through the
/// profile's [`CanonicalStructure`], so a caller names a rim by the
/// author's loop and vertex and never by a canonical index.
#[derive(Debug)]
pub struct RevolvedBody<T: Real> {
    /// The revolved body.
    pub body: Body<T>,
    /// [`crate::Revolved::rims`], per canonical loop and vertex.
    pub(crate) rims: Vec<Vec<Option<EdgeKey>>>,
    /// How validation canonicalized the authored profile.
    pub(crate) structure: CanonicalStructure,
}

impl<T: Real> RevolvedBody<T> {
    /// The one latitude edge the revolve recorded at authored vertex
    /// `vertex` of authored loop `loop_`: a full revolve's closed rim
    /// edge, a partial revolve's wedge arc.
    ///
    /// # Panics
    ///
    /// Where the vertex was not authored, or has no latitude edge (it
    /// lies on the axis, or inside a run of one carrier) — a fixture
    /// asking for a rim it does not have.
    #[must_use]
    pub fn rim_seed(&self, loop_: usize, vertex: usize) -> EdgeKey {
        let (l, v) = self
            .structure
            .canonical_vertex(loop_, vertex)
            .unwrap_or_else(|| panic!("the fixture authored no vertex {vertex} of loop {loop_}"));
        self.rims[l][v].unwrap_or_else(|| {
            panic!("authored vertex {vertex} of loop {loop_} revolves to no latitude edge")
        })
    }

    /// **The rim at authored vertex `vertex` of loop `loop_`, whole**:
    /// [`Self::rim_seed`] completed by [`topo::query::rim_of`], in the
    /// door's order.
    ///
    /// # Panics
    ///
    /// As [`Self::rim_seed`], and where the door refuses the seed (a
    /// partial revolve's open arc is no rim): a statement about the
    /// fixture, louder here than as an empty answer.
    #[must_use]
    pub fn rim(&self, loop_: usize, vertex: usize) -> Vec<EdgeKey> {
        rim_whole(&self.body, self.rim_seed(loop_, vertex), || {
            format!("the rim at vertex {vertex} of loop {loop_}")
        })
    }

    /// [`Self::rim`] for a rim that is one closed edge, in the shape a
    /// caller holding one key needs.
    ///
    /// # Panics
    ///
    /// As [`Self::rim`], and where the rim is not exactly one edge.
    #[must_use]
    pub fn one_edge_rim(&self, loop_: usize, vertex: usize) -> EdgeKey {
        one_edge(&self.rim(loop_, vertex), || {
            format!("the rim at vertex {vertex} of loop {loop_}")
        })
    }
}

/// Which cap of an extrusion ([`crate::Extruded::top`],
/// [`crate::Extruded::bottom`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    /// The cap at the far end of the sweep.
    Top,
    /// The cap on the sketch plane.
    Bottom,
}

/// **A fixture extrusion and the faces its door recorded**: the body as
/// construction state, its two caps, and each loop's walls, so a rim
/// is "loop `l`'s edge on cap `c`" — the edges that cap shares with
/// the loop's walls ([`topo::query::edges_between`]).
#[derive(Debug)]
pub struct ExtrudedBody<T: Real> {
    /// The extruded body.
    pub body: Body<T>,
    /// [`crate::Extruded::top`].
    pub top: FaceKey,
    /// [`crate::Extruded::bottom`].
    pub bottom: FaceKey,
    /// The wall faces of each canonical loop ([`crate::Extruded::walls`]).
    pub(crate) walls: Vec<Vec<FaceKey>>,
    /// How validation canonicalized the authored profile.
    pub(crate) structure: CanonicalStructure,
}

impl<T: Real> ExtrudedBody<T> {
    /// The cap face `cap` names.
    #[must_use]
    pub fn cap(&self, cap: Cap) -> FaceKey {
        match cap {
            Cap::Top => self.top,
            Cap::Bottom => self.bottom,
        }
    }

    /// The walls authored loop `loop_` sweeps, in the door's order.
    ///
    /// # Panics
    ///
    /// Where the fixture authored no loop `loop_`.
    #[must_use]
    pub fn walls(&self, loop_: usize) -> &[FaceKey] {
        let (l, _) = self
            .structure
            .canonical_vertex(loop_, 0)
            .unwrap_or_else(|| panic!("the fixture authored no loop {loop_}"));
        &self.walls[l]
    }

    /// **Every edge of authored loop `loop_` on cap `cap`**, wall by
    /// wall in the door's order: the loop's whole outline on that cap,
    /// lines and arcs alike.
    ///
    /// # Panics
    ///
    /// As [`Self::walls`].
    #[must_use]
    pub fn cap_edges(&self, loop_: usize, cap: Cap) -> Vec<EdgeKey> {
        let face = self.cap(cap);
        self.walls(loop_)
            .iter()
            .flat_map(|&w| {
                topo::query::edges_between(&self.body, face, w).expect("the cap is a live face")
            })
            .collect()
    }

    /// **The circle rim authored loop `loop_` leaves on cap `cap`,
    /// whole**, in [`topo::query::rim_of`]'s order: for a loop authored
    /// as arcs of one circle, its whole outline on that cap.
    ///
    /// # Panics
    ///
    /// As [`Self::walls`]; where the door refuses the outline's first
    /// edge; and where the rim it hands back is not the loop's whole
    /// outline on the cap — a loop with straight legs has no one rim.
    #[must_use]
    pub fn cap_rim(&self, loop_: usize, cap: Cap) -> Vec<EdgeKey> {
        let outline = self.cap_edges(loop_, cap);
        let seed = *outline
            .first()
            .unwrap_or_else(|| panic!("loop {loop_} has edges on the {cap:?} cap"));
        let rim = rim_whole(&self.body, seed, || {
            format!("loop {loop_}'s rim on the {cap:?} cap")
        });
        assert_eq!(
            sorted(&rim),
            sorted(&outline),
            "loop {loop_}'s rim on the {cap:?} cap is its whole outline there"
        );
        rim
    }
}

/// **A fixture boolean and its naming record**: the realized body as
/// construction state, and the [`BooleanNaming`] its door returned, so
/// a rim of the result is a row of the record — a seam the operation
/// minted ([`Self::seam_rim`]) or an operand rim it kept
/// ([`Self::b_rim`]).
#[derive(Debug)]
pub struct RealizedBody {
    /// The boolean's result body.
    pub body: Body<f64>,
    /// The door's naming record.
    pub naming: BooleanNaming,
}

impl RealizedBody {
    /// The seam edges the boolean minted that are still live, in the
    /// record's order ([`BooleanNaming::seam_edges`]).
    #[must_use]
    pub fn seam_edges(&self) -> Vec<EdgeKey> {
        self.naming
            .seam_edges
            .iter()
            .copied()
            .filter(|&e| self.body.get_edge(e).is_some())
            .collect()
    }

    /// **The seam as one rim, whole**: for a boolean whose seam is one
    /// closed circle (a boss through a face, a pocket's mouth).
    ///
    /// # Panics
    ///
    /// Where the seam is empty, the door refuses its first edge, or the
    /// rim is not every live seam edge.
    #[must_use]
    pub fn seam_rim(&self) -> Vec<EdgeKey> {
        let seam = self.seam_edges();
        let seed = *seam.first().expect("the boolean minted a seam");
        let rim = rim_whole(&self.body, seed, || "the boolean's seam".to_owned());
        assert_eq!(sorted(&rim), sorted(&seam), "the boolean's seam is one rim");
        rim
    }

    /// **The seam rim the boolean minted in face `face`** (a result
    /// key: an operand's face read through [`Self::a_face`] or
    /// [`Self::b_face`]), whole — for a boolean whose seam is several
    /// rims, each in its own face (a drill through a plate: its mouth
    /// in the top, its exit in the bottom).
    ///
    /// # Panics
    ///
    /// Where no live seam edge bounds `face`, the door refuses the
    /// first that does, or the rim is not every seam edge bounding it.
    #[must_use]
    pub fn seam_rim_in(&self, face: FaceKey) -> Vec<EdgeKey> {
        let on: Vec<EdgeKey> = self
            .seam_edges()
            .into_iter()
            .filter(|&e| {
                let (a, b) = topo::readback::edge_sides(&self.body, e)
                    .expect("a live seam edge has two sides")
                    .faces();
                a == face || b == face
            })
            .collect();
        let seed = *on
            .first()
            .unwrap_or_else(|| panic!("a seam edge bounds face {face:?}"));
        let rim = rim_whole(&self.body, seed, || format!("the seam in face {face:?}"));
        assert_eq!(
            sorted(&rim),
            sorted(&on),
            "the seam in face {face:?} is one rim"
        );
        rim
    }

    /// Operand A's face `face` as the result names it, as
    /// [`Self::b_edge`] reads B's edges.
    #[must_use]
    pub fn a_face(&self, face: FaceKey) -> Option<FaceKey> {
        let k = match self.naming.a_keys {
            OperandKeys::Direct => Some(face),
            OperandKeys::Grafted | OperandKeys::Absent => None,
        }?;
        self.body.get_face(k).is_some().then_some(k)
    }

    /// Operand B's face `face` as the result names it, as
    /// [`Self::b_edge`] reads B's edges.
    #[must_use]
    pub fn b_face(&self, face: FaceKey) -> Option<FaceKey> {
        let k = match self.naming.b_keys {
            OperandKeys::Direct => Some(face),
            OperandKeys::Grafted => self
                .naming
                .graft_faces
                .iter()
                .find_map(|&(b, r)| (b == face).then_some(r)),
            OperandKeys::Absent => None,
        }?;
        self.body.get_face(k).is_some().then_some(k)
    }

    /// Operand B's edge `edge` as the result names it: itself where the
    /// result is B's arena, its graft row where B was grafted. `None`
    /// where B's material is absent or the edge did not survive.
    #[must_use]
    pub fn b_edge(&self, edge: EdgeKey) -> Option<EdgeKey> {
        let k = match self.naming.b_keys {
            OperandKeys::Direct => Some(edge),
            OperandKeys::Grafted => self
                .naming
                .graft_edges
                .iter()
                .find_map(|&(b, r)| (b == edge).then_some(r)),
            OperandKeys::Absent => None,
        }?;
        self.body.get_edge(k).is_some().then_some(k)
    }

    /// **Operand B's rim through `edges`, as the result holds it,
    /// whole**: B's edges carried into the result ([`Self::b_edge`]),
    /// the first of them completed by [`topo::query::rim_of`].
    ///
    /// # Panics
    ///
    /// Where none of `edges` survived, where the door refuses the seed,
    /// or where the rim is not every survivor.
    #[must_use]
    pub fn b_rim(&self, edges: &[EdgeKey]) -> Vec<EdgeKey> {
        let kept: Vec<EdgeKey> = edges.iter().filter_map(|&e| self.b_edge(e)).collect();
        let seed = *kept.first().expect("operand B's rim survives the boolean");
        let rim = rim_whole(&self.body, seed, || "operand B's rim".to_owned());
        assert_eq!(
            sorted(&rim),
            sorted(&kept),
            "operand B's rim is the edges it kept"
        );
        rim
    }
}

/// `seed`'s rim, whole, or a panic naming `what`.
fn rim_whole<T: Real>(body: &Body<T>, seed: EdgeKey, what: impl Fn() -> String) -> Vec<EdgeKey> {
    topo::query::rim_of(body, seed).unwrap_or_else(|e| panic!("{} is one rim, got {e}", what()))
}

/// The one edge of `rim`, or a panic naming `what`.
fn one_edge(rim: &[EdgeKey], what: impl Fn() -> String) -> EdgeKey {
    match rim {
        [only] => *only,
        many => panic!("{} is one closed edge, got {many:?}", what()),
    }
}

fn sorted(keys: &[EdgeKey]) -> Vec<EdgeKey> {
    let mut v = keys.to_vec();
    v.sort();
    v
}

/// **Edge `edge` of `body` is a certified circle of radius `radius`
/// about `centre`, its axis along `axis`** (either sense), each within
/// `within` — an assertion about where the kernel PUT an edge a record
/// named, never a way of finding one. Hands the certified curve back
/// for the row's further reads.
///
/// `within` is the caller's, with the caller's reason: how far the
/// operation that minted the edge may move a value the fixture stated
/// analytically.
///
/// The place is read where the edge IS — points of its carrier across
/// its span, each at distance `radius` from `centre` in the plane
/// through `centre` normal to `axis` — rather than off the circle's
/// stored centre, so a carrier whose frame is right and whose span is
/// not is still read.
///
/// # Panics
///
/// Where the edge does not resolve, carries no certified curve, its
/// carrier is not a circle, or any read misses.
#[track_caller]
pub fn assert_circle<'b>(
    body: &'b Body<f64>,
    edge: EdgeKey,
    (centre, axis, radius): (geom_core::Point3<f64>, geom_core::Vec3<f64>, f64),
    within: f64,
    what: &str,
) -> &'b geom_brep::EdgeCurve<f64> {
    let e = body
        .get_edge(edge)
        .unwrap_or_else(|| panic!("{what}: edge {edge:?} is live"));
    let c = body
        .get_curve_geom(e.curve)
        .and_then(|g| g.certified())
        .unwrap_or_else(|| panic!("{what}: edge {edge:?} carries a certified curve"));
    let geom::Curve3::Circle(k) = *c.carrier() else {
        panic!("{what}: edge {edge:?} is a circle, got {:?}", c.carrier())
    };
    let (got_a, got_r) = (k.axis().normalize(), k.radius());
    let axis = axis.normalize();
    assert!(
        (got_r - radius).abs() < within,
        "{what}: edge {edge:?}'s radius is {radius} within {within:e}, got {got_r}"
    );
    assert!(
        got_a.cross(axis).norm() < within,
        "{what}: edge {edge:?}'s axis is along {axis:?} within {within:e}, got {got_a:?}"
    );
    let (t0, t1) = c.params();
    for i in 0..=4 {
        let p = c.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 4.0) - centre;
        let (off_plane, off_axis) = (p.dot(axis), (p - axis * p.dot(axis)).norm());
        assert!(
            off_plane.abs() < within && (off_axis - radius).abs() < within,
            "{what}: edge {edge:?} runs on the circle {radius} about {centre:?} within \
             {within:e}, but a point stands {off_plane:e} off its plane and {off_axis} off its axis"
        );
    }
    c
}

/// Every edge bounding face `f`, each once, in its boundary's order —
/// the edges a split's section face ([`topo::splitting::SplitNaming::sections`])
/// is cut along.
#[must_use]
pub fn face_edges<T: Real>(body: &Body<T>, f: FaceKey) -> Vec<EdgeKey> {
    let mut out: Vec<EdgeKey> = Vec::new();
    for he in body.face(f).expect("a live face").half_edges() {
        let e = body.get_half_edge(he).expect("a live half-edge").edge;
        if !out.contains(&e) {
            out.push(e);
        }
    }
    out
}
