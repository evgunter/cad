//! **A rim is selected by what the fixture's author wrote**: the record
//! its builder returns, never a coordinate scan. A revolve's rim is
//! "loop `l`, authored vertex `v`" ([`RevolvedBody::rim`]); an
//! extrusion's is "loop `l`, its top or bottom cap"
//! ([`ExtrudedBody::cap_rim`]); a boolean's is a row of its
//! [`BooleanNaming`] ([`RealizedBody`]). The record names one seed edge
//! and [`topo::query::rim_of`] completes the rim, so a rim a chart seam
//! has split into arcs comes back whole.
//!
//! **Each record type is a door's result plus nothing only a fixture
//! can supply**: [`RevolvedBody::new`] takes any [`crate::revolve()`]
//! result (any loop set, any axis) and the [`CanonicalStructure`] its
//! profile's validation recorded, [`ExtrudedBody::new`] any
//! [`crate::extrude()`] result likewise, and [`RealizedBody`]'s two
//! fields are a boolean door's own. A suite with its own profile builds
//! the same record the fixtures here return.
//!
//! **A record derefs to its body** ([`Deref`]), so a caller that only
//! wants the body reads it as one. Mutating the body in place
//! ([`DerefMut`]) leaves the record as the door wrote it: every read
//! below resolves a recorded key in the body as it now is and panics on
//! a key that has died, so a read after a mutation is a statement about
//! the mutated body or a loud refusal, never a stale answer. A body
//! derived by value (a fillet's output, a posed copy) is read through
//! the `_in` methods, which take that body.
//!
//! Coordinates appear only in assertions about where the kernel put an
//! edge, each with its own stated tolerance, which is a statement about
//! the kernel rather than a way of finding the edge.

use core::ops::{Deref, DerefMut};
use geom_core::{Decide, Real};
use profile::CanonicalStructure;
use topo::boolean::{BooleanNaming, OperandKeys};
use topo::{Body, EdgeKey, FaceKey, FinishedBody as _, LeafBody as _};

use crate::SideWall;

/// [`Deref`]/[`DerefMut`] to the `body` field, `into_body`, and
/// [`topo::test_support::Finishing`] through the body, for a record
/// type.
macro_rules! derefs_to_body {
    ($ty:ident) => {
        impl<T: Real> Deref for $ty<T> {
            type Target = Body<T>;
            fn deref(&self) -> &Body<T> {
                &self.body
            }
        }
        impl<T: Real> DerefMut for $ty<T> {
            fn deref_mut(&mut self) -> &mut Body<T> {
                &mut self.body
            }
        }
        impl<T: topo::AtRestPolicy> topo::test_support::Finishing for $ty<T> {
            type Scalar = T;
            #[track_caller]
            fn finished(self, what: &str, tol: geom_core::Tol) -> T::Finished {
                topo::test_support::Finishing::finished(self.body, what, tol)
            }
        }
        impl<T: Real> $ty<T> {
            /// The body, the record given up.
            #[must_use]
            pub fn into_body(self) -> Body<T> {
                self.body
            }
        }
    };
}

/// **A revolve and the rims its door recorded**: the body as
/// construction state, and the revolve's `rims` table read through the
/// profile's [`CanonicalStructure`], so a caller names a rim by the
/// author's loop and vertex and never by a canonical index.
///
/// "Authored" is [`profile::CanonicalStructure::canonical_vertex`]'s:
/// the loops and vertices handed to validation.
#[derive(Debug)]
pub struct RevolvedBody<T: Real> {
    /// The revolved body.
    pub body: Body<T>,
    /// [`crate::Revolved::rims`], per canonical loop and vertex.
    rims: Vec<Vec<Option<EdgeKey>>>,
    /// How validation canonicalized the authored profile.
    structure: CanonicalStructure,
}

derefs_to_body!(RevolvedBody);

impl<T: Decide + topo::AtRestPolicy> RevolvedBody<T> {
    /// **The record of `made`**, a [`crate::revolve()`] result, read
    /// through `structure`, the [`CanonicalStructure`] validation
    /// recorded for the profile it revolved
    /// ([`profile::Profile::validate_recording`]).
    #[must_use]
    pub fn new(made: crate::Revolved<T>, structure: CanonicalStructure) -> Self {
        Self {
            body: made.body.into_body(),
            rims: made.rims,
            structure,
        }
    }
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
    /// As [`Self::rim_in`] on this record's own body.
    #[must_use]
    pub fn rim(&self, loop_: usize, vertex: usize) -> Vec<EdgeKey> {
        self.rim_in(&self.body, loop_, vertex)
    }

    /// **The rim through the recorded edge at authored vertex `vertex`
    /// of loop `loop_`, in `derived`** — a body made from this one by
    /// an operation that keeps the recorded key (a fillet of another
    /// rim, a repair, a rigid pose, a clone): the one spelling of
    /// `rim_of(derived, self.rim_seed(..))`.
    ///
    /// # Panics
    ///
    /// As [`Self::rim_seed`], and where `derived` refuses the seed (it
    /// died, or a partial revolve's open arc is no rim): a statement
    /// about the fixture, louder here than as an empty answer.
    #[must_use]
    pub fn rim_in(&self, derived: &Body<T>, loop_: usize, vertex: usize) -> Vec<EdgeKey> {
        rim_whole(derived, self.rim_seed(loop_, vertex), || {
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
        self.one_edge_rim_in(&self.body, loop_, vertex)
    }

    /// [`Self::rim_in`] for a rim that is one closed edge.
    ///
    /// # Panics
    ///
    /// As [`Self::rim_in`], and where the rim is not exactly one edge.
    #[must_use]
    pub fn one_edge_rim_in(&self, derived: &Body<T>, loop_: usize, vertex: usize) -> EdgeKey {
        one_edge(&self.rim_in(derived, loop_, vertex), || {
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

/// **An extrusion and what its door recorded**: the body as
/// construction state, its two caps, and each loop's walls with the
/// rim each wall leaves on each cap ([`SideWall::top_rim`],
/// [`SideWall::bottom_rim`]), so a rim is "loop `l`'s edges on cap `c`"
/// read off the record.
#[derive(Debug)]
pub struct ExtrudedBody<T: Real> {
    /// The extruded body.
    pub body: Body<T>,
    /// [`crate::Extruded::top`].
    top: FaceKey,
    /// [`crate::Extruded::bottom`].
    bottom: FaceKey,
    /// [`crate::Extruded::walls`], per canonical loop.
    walls: Vec<Vec<SideWall>>,
    /// How validation canonicalized the authored profile.
    structure: CanonicalStructure,
}

derefs_to_body!(ExtrudedBody);

impl<T: Decide + topo::AtRestPolicy> ExtrudedBody<T> {
    /// **The record of `made`**, a [`crate::extrude()`] result, read
    /// through `structure`, the [`CanonicalStructure`] validation
    /// recorded for the profile it swept.
    #[must_use]
    pub fn new(made: crate::Extruded<T>, structure: CanonicalStructure) -> Self {
        Self {
            top: made.top,
            bottom: made.bottom,
            walls: made.walls,
            body: made.body.into_body(),
            structure,
        }
    }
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

    /// The side walls authored loop `loop_` sweeps, in the door's
    /// order.
    ///
    /// # Panics
    ///
    /// Where the fixture authored no loop `loop_`.
    #[must_use]
    pub fn side_walls(&self, loop_: usize) -> &[SideWall] {
        let l = self
            .structure
            .canonical_loop(loop_)
            .unwrap_or_else(|| panic!("the fixture authored no loop {loop_}"));
        &self.walls[l]
    }

    /// The wall faces authored loop `loop_` sweeps, in the door's order.
    ///
    /// # Panics
    ///
    /// As [`Self::side_walls`].
    #[must_use]
    pub fn walls(&self, loop_: usize) -> Vec<FaceKey> {
        self.side_walls(loop_).iter().map(|w| w.face).collect()
    }

    /// **Every edge authored loop `loop_` leaves on cap `cap`, as the
    /// door recorded them**: one per wall, in the door's order — the
    /// loop's whole outline on that cap, lines and arcs alike.
    ///
    /// # Panics
    ///
    /// As [`Self::side_walls`].
    #[must_use]
    pub fn cap_edges(&self, loop_: usize, cap: Cap) -> Vec<EdgeKey> {
        self.side_walls(loop_)
            .iter()
            .map(|w| match cap {
                Cap::Top => w.top_rim,
                Cap::Bottom => w.bottom_rim,
            })
            .collect()
    }

    /// **The circle rim authored loop `loop_` leaves on cap `cap`,
    /// whole**, in [`topo::query::rim_of`]'s order: for a loop authored
    /// as arcs of one circle, its whole outline on that cap.
    ///
    /// # Panics
    ///
    /// As [`Self::cap_rim_in`] on this record's own body.
    #[must_use]
    pub fn cap_rim(&self, loop_: usize, cap: Cap) -> Vec<EdgeKey> {
        self.cap_rim_in(&self.body, loop_, cap)
    }

    /// [`Self::cap_rim`] in `derived`, a body made from this one by an
    /// operation that keeps the recorded keys.
    ///
    /// # Panics
    ///
    /// As [`Self::side_walls`]; where `derived` refuses the outline's
    /// first edge; and where the rim it hands back is not every
    /// recorded edge — a loop with straight legs has no one rim.
    #[must_use]
    pub fn cap_rim_in(&self, derived: &Body<T>, loop_: usize, cap: Cap) -> Vec<EdgeKey> {
        let outline = self.cap_edges(loop_, cap);
        let seed = *outline
            .first()
            .unwrap_or_else(|| panic!("loop {loop_} has edges on the {cap:?} cap"));
        let rim = rim_whole(derived, seed, || {
            format!("loop {loop_}'s rim on the {cap:?} cap")
        });
        assert_eq!(
            sorted(&rim),
            sorted(&outline),
            "loop {loop_}'s rim on the {cap:?} cap is its whole recorded outline there"
        );
        rim
    }
}

/// **A boolean and its naming record**: the result body as
/// construction state, and the [`BooleanNaming`] its door returned, so
/// a rim of the result is a row of the record — a seam the operation
/// minted ([`Self::seam_rim`]) or an operand rim it kept
/// ([`Self::b_rim`]). Both fields are the door's own, so any caller of
/// a boolean fills one, at any scalar the door takes.
#[derive(Debug)]
pub struct RealizedBody<T: Real = f64> {
    /// The boolean's result body.
    pub body: Body<T>,
    /// The door's naming record.
    pub naming: BooleanNaming,
}

derefs_to_body!(RealizedBody);

impl<T: topo::AtRestPolicy> RealizedBody<T> {
    /// **The record of `made`**, a boolean door's result body.
    #[must_use]
    pub fn new(made: topo::boolean::BooleanBody<T>) -> Self {
        Self {
            body: made.body.into_body(),
            naming: made.naming,
        }
    }

    /// The record of a boolean door's `result`, or `None` where it is
    /// empty.
    #[must_use]
    pub fn of(result: topo::boolean::BooleanResult<T>) -> Option<Self> {
        match result {
            topo::boolean::BooleanResult::Body(made) => Some(Self::new(made)),
            topo::boolean::BooleanResult::Empty => None,
        }
    }
}

impl<T: Real> RealizedBody<T> {
    /// **The live seam**: the seam edges the boolean minted that are
    /// still live, in the record's order. [`BooleanNaming::seam_edges`]
    /// lists consumed rows too; this is the one spelling of the filter.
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

    /// Operand A's edge `edge` as the result names it: itself where the
    /// result is A's arena. `None` where A's material is absent or the
    /// edge did not survive.
    #[must_use]
    pub fn a_edge(&self, edge: EdgeKey) -> Option<EdgeKey> {
        let k = match self.naming.a_keys {
            OperandKeys::Direct => Some(edge),
            OperandKeys::Grafted | OperandKeys::Absent => None,
        }?;
        self.body.get_edge(k).is_some().then_some(k)
    }

    /// **Operand A's rim through `edges`, as the result holds it,
    /// whole**, as [`Self::b_rim`] reads B's.
    ///
    /// # Panics
    ///
    /// As [`Self::b_rim`].
    #[must_use]
    pub fn a_rim(&self, edges: &[EdgeKey]) -> Vec<EdgeKey> {
        let kept: Vec<EdgeKey> = edges.iter().filter_map(|&e| self.a_edge(e)).collect();
        let seed = *kept.first().expect("operand A's rim survives the boolean");
        let rim = rim_whole(&self.body, seed, || "operand A's rim".to_owned());
        assert_eq!(
            sorted(&rim),
            sorted(&kept),
            "operand A's rim is the edges it kept"
        );
        rim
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

/// A circle a fixture states analytically: where an assertion expects
/// the kernel to have put an edge.
#[derive(Clone, Copy, Debug)]
pub struct CircleAt {
    /// Its centre.
    pub centre: geom_core::Point3<f64>,
    /// Its axis, either sense, any length.
    pub axis: geom_core::Vec3<f64>,
    /// Its radius.
    pub radius: f64,
}

/// **How far an operation may move what a fixture stated**, the
/// caller's with the caller's reason, in two units because a place and
/// a direction are different reads.
#[derive(Clone, Copy, Debug)]
pub struct Within {
    /// A distance in the body's length unit: a radius, a point off the
    /// circle.
    pub length: f64,
    /// Dimensionless: the sine of the angle between two directions in
    /// [`assert_circle`]; an angle in radians in
    /// [`assert_closed_circle`]'s sum of turns.
    pub angle: f64,
}

/// **Edge `edge` of `body` lies on the circle `at`** — an assertion
/// about where the kernel PUT an edge a record named, never a way of
/// finding one. Hands the certified curve back for the row's further
/// reads.
///
/// What it reads, all off the edge's stored certified curve: the
/// carrier is a circle; its stored radius is `at.radius` within
/// `within.length`; its stored axis is along `at.axis` within
/// `within.angle`; and five points of the carrier, evaluated across the
/// curve's stored parameter span, each stand within `within.length` of
/// the circle `at` (in its plane, at its radius from its centre). The
/// points place the circle without reading its centre door, which the
/// conic-centre gate holds closed.
///
/// What it does not read: which part of the circle the edge covers
/// (any span of the right circle passes) and the edge's vertices.
/// Where a census claims a closed circle, [`assert_closed_circle`]
/// reads the cover.
///
/// It stays at `f64`: at an interval scalar "within" is a decision
/// about enclosures (`Decide`), not a `<`, and no interval suite asks
/// it yet.
///
/// # Panics
///
/// Where the edge does not resolve, carries no certified curve, its
/// carrier is not a circle, or any read misses.
#[track_caller]
pub fn assert_circle<'b>(
    body: &'b Body<f64>,
    edge: EdgeKey,
    at: CircleAt,
    within: Within,
    what: &str,
) -> &'b geom_brep::EdgeCurve<f64> {
    let e = body
        .get_edge(edge)
        .unwrap_or_else(|| panic!("{what}: edge {edge:?} is live"));
    let c = body
        .get_curve_geom(e.curve)
        .and_then(|g| g.certified())
        .unwrap_or_else(|| panic!("{what}: edge {edge:?} carries a certified curve"));
    if let Err(miss) = on_circle(c, at, within) {
        panic!("{what}: edge {edge:?} {miss}");
    }
    c
}

/// [`assert_circle`]'s reads of one certified curve, the miss named.
fn on_circle(c: &geom_brep::EdgeCurve<f64>, at: CircleAt, within: Within) -> Result<(), String> {
    let geom::Curve3::Circle(k) = *c.carrier() else {
        return Err(format!("is a circle, got {:?}", c.carrier()));
    };
    let CircleAt {
        centre,
        axis,
        radius,
    } = at;
    let (got_a, got_r) = (k.axis().normalize(), k.radius());
    let axis = axis.normalize();
    if (got_r - radius).abs() >= within.length {
        return Err(format!(
            "has radius {radius} within {:e}, got {got_r}",
            within.length
        ));
    }
    if got_a.cross(axis).norm() >= within.angle {
        return Err(format!(
            "has its axis along {axis:?} within sine {:e}, got {got_a:?}",
            within.angle
        ));
    }
    let (t0, t1) = c.params();
    for i in 0..=4 {
        let p = c.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 4.0) - centre;
        let (off_plane, off_axis) = (p.dot(axis), (p - axis * p.dot(axis)).norm());
        if off_plane.abs() >= within.length || (off_axis - radius).abs() >= within.length {
            return Err(format!(
                "runs on the circle {radius} about {centre:?} within {:e}, but a point stands \
                 {off_plane:e} off its plane and {off_axis} off its axis",
                within.length
            ));
        }
    }
    Ok(())
}

/// **Every live edge of `body` that lies on the circle `at`**, by
/// [`assert_circle`]'s reads, in arena order — a census's body-wide
/// count, to stand beside the record it checks so that an edge the
/// record does not name is still seen. An assertion's count, never a
/// way of selecting an edge to operate on.
#[must_use]
pub fn circle_edges_on(body: &Body<f64>, at: CircleAt, within: Within) -> Vec<EdgeKey> {
    body.edges()
        .filter(|(_, e)| {
            body.get_curve_geom(e.curve)
                .and_then(|g| g.certified())
                .is_some_and(|c| on_circle(c, at, within).is_ok())
        })
        .map(|(k, _)| k)
        .collect()
}

/// **The census of the circle `at` is exactly `named`**: the edges the
/// record named are every edge of the body on that circle
/// ([`circle_edges_on`]), so a stray the record misses fails here.
///
/// # Panics
///
/// Where the two sets differ.
#[track_caller]
pub fn assert_circle_census(
    body: &Body<f64>,
    named: &[EdgeKey],
    at: CircleAt,
    within: Within,
    what: &str,
) {
    assert_eq!(
        sorted(&circle_edges_on(body, at, within)),
        sorted(named),
        "{what}: the edges on the circle are the record's, no more and no fewer"
    );
}

/// **The edges `rim` cover the circle `at` exactly once**: each lies on
/// it ([`assert_circle`]), and their stored parameter spans sum to one
/// full turn (the carrier's own period, [`geom::Curve3::period`]),
/// within `within.angle` radians. With the chain
/// [`topo::query::rim_of`] hands back closing, a sum of one turn is a
/// cover with no gap and no lap.
///
/// # Panics
///
/// As [`assert_circle`] on any edge, and where the spans do not sum to
/// one turn.
#[track_caller]
pub fn assert_closed_circle(
    body: &Body<f64>,
    rim: &[EdgeKey],
    at: CircleAt,
    within: Within,
    what: &str,
) {
    let mut turn = None;
    let turned: f64 = rim
        .iter()
        .map(|&e| {
            let c = assert_circle(body, e, at, within, what);
            turn = turn.or_else(|| c.carrier().period().map(|p| p.length()));
            let (t0, t1) = c.params();
            (t1 - t0).abs()
        })
        .sum();
    let turn = turn.unwrap_or_else(|| panic!("{what}: the rim has a circle to turn round"));
    assert!(
        (turned - turn).abs() < within.angle,
        "{what}: the rim's {} arcs cover the circle once ({turn} rad), but they turn {turned} rad",
        rim.len()
    );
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

/// **The one rim trim of `out` that lies on the circle `at`**: of the
/// trim circles a fillet's birth record names
/// ([`crate::blend::naming::BlendNaming::rim_trims`]), the one on `at`,
/// and every edge of the body on `at` ([`assert_circle_census`]) — so a
/// stray circle there, or a trim that missed it, fails.
///
/// # Panics
///
/// Where `out` carries no birth record, where no or several trims lie
/// on `at`, or where the census misses.
#[track_caller]
pub fn rim_trim_on(
    out: &crate::blend::build::Blended<f64>,
    at: CircleAt,
    within: Within,
    what: &str,
) -> EdgeKey {
    let on = circle_edges_on(&out.body, at, within);
    let named: Vec<EdgeKey> = out
        .naming
        .as_ref()
        .unwrap_or_else(|| panic!("{what}: the fillet wrote its birth records"))
        .rim_trims
        .iter()
        .map(|&(trim, _, _)| trim)
        .filter(|t| on.contains(t))
        .collect();
    assert_circle_census(&out.body, &named, at, within, what);
    one_edge(&named, || format!("{what}: the rim trim on its circle"))
}

/// **The census of a `z`-poled rim of `n` arcs**: `rim`, which a
/// record named, is `n` edges, and they are every edge of `body` on the
/// circle of `radius` about `centre` in the plane `z = centre.z`
/// ([`assert_circle_census`]) — the body-wide count beside the record,
/// for the N-arc fixtures ([`super::disc_of_arcs`] and its kin), which
/// state their circles analytically: `1e-9` is far inside the distance
/// to every other circle they carry.
///
/// # Panics
///
/// Where the count or the census misses.
#[track_caller]
pub fn assert_z_rim_census(
    body: &Body<f64>,
    rim: &[EdgeKey],
    centre: geom_core::Point3<f64>,
    radius: f64,
    n: usize,
    what: &str,
) {
    assert_eq!(rim.len(), n, "{what}: the rim is the {n} arcs authored");
    assert_circle_census(
        body,
        rim,
        CircleAt {
            centre,
            axis: geom_core::Vec3::new(0.0, 0.0, 1.0),
            radius,
        },
        Within {
            length: 1e-9,
            angle: 1e-9,
        },
        what,
    );
}
