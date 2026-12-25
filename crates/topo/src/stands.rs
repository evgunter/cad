//! **Where a shell stands against another closed surface** — the
//! crate's one witness ladder.
//!
//! Three questions read it: tier 3's check 10 (the winding the other
//! shells of a solid put on each of its shells), the result sort
//! ([`crate::pieces`], which piece's material surrounds a shell), and
//! the boolean's uncut-shell verdict (which side of the other operand an
//! uncut cell complex lies on, `boolean::shell_witness`). A fourth asks
//! it and does not read it yet: the census's cross-solid material probe
//! (`census::sweep_cross_solid_backstop`), which reads vertices only and
//! refuses where all of them touch
//! (`work/inside/the-census-material-probe-reads-only-vertices-so-a-flush-nested-solid-is-undecided.md`).
//! The reader of the side at infinity (`solid_contain`
//! `side_at_infinity`) reads its third rung alone, [`planar_interior_point`],
//! as points to aim at rather than witnesses to probe.
//! The result sort, the uncut-shell verdict and the census ask it under
//! the premise that the complex crosses no surface it is probed
//! against, so it meets one only where it lies ON it, every point of it
//! off those surfaces is on one side of each, and one decisive witness
//! names every side; a second could only agree ([`ladder`]). Check 10's
//! premise is the thing it checks, so it reads every witness
//! ([`ladder_agreeing`]), and two that disagree are a crossing.
//!
//! # The ladder
//!
//! The witnesses are the complex's own points, one per cell, in
//! increasing dimension:
//!
//! 1. each vertex;
//! 2. each edge's carrier at its parameter midpoint
//!    ([`geom_brep::EdgeCurve::mid_point`]), a point ON the edge
//!    whatever its kind;
//! 3. points of each planar face ([`face_points`]). Where every edge is a
//!    line or a circle arc, one stepped in from each edge of the outer
//!    loop in turn, found by evaluation alone ([`edge_aims`]). Another
//!    face offers one, searched for: the first candidate — a consecutive
//!    vertex triple's centroid, the midpoint of two of the face's
//!    vertices, then the midpoint of a line run inward from an edge's
//!    midpoint to a carrier it meets ([`across_edges`]) — that
//!    [`point_in_face`] certifies strictly inside the face.
//!
//! The probe is the caller's ([`ladder`]): it reads one witness against
//! whatever the question is about, and answers a side, [`Witness::On`]
//! (the witness lies on a probed surface), or a refusal about that one
//! point ([`PointInSolidError::inconclusive`]): [`Witness::Blocked`] (a
//! limit no tolerance moves — a face the door cannot read near the
//! witness, or a volume that could not side its rays) or
//! [`Witness::InBand`]. Each of the last three is inconclusive and the
//! next witness is read; any other refusal is about the probed surface
//! rather than the point, and propagates. The first decisive witness
//! decides. When none does, the [`Tally`] says how many read on a surface
//! and how many in band, and keeps the refusals ranked as one point's
//! rays are ([`geom_core::ladder::Evidence`]), limit first; the caller
//! decides what that means.
//!
//! A block inside another, flush on four walls, reaches the third rung:
//! its vertices and edges all lie on the other boundary, and the interior
//! of each end face does not. Curved faces offer no interior witness, so
//! a complex every point of which on a planar face, an edge or a vertex
//! lies on another surface reads nothing.

use geom_core::UnitVec3;
use geom_core::k_stats::{
    self, Answered, AttemptEnd, CandidateRead, SearchSite, mark_search, read_candidate,
};
use geom_core::{Band, Decide, Point3, Sign, Tol, Vec3};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, ShellKey, VertexKey};
use crate::face_normal::face_plane;
use crate::live::{Proven, proven};
use crate::props::ShellRole;
use crate::solid_contain::PointInSolidError;
use crate::solid_contain::SolidContainment;
use crate::solid_contain::{SolidFaces, point_in_face, point_in_solid_faces};
use geom_core::ladder::{Answering, Climb, Disagree, Ranked, Rung, climb_evidence};

geom_core::decisions! {
    /// Whether faces met at an edge stand on it.
    pub enum StandsRead {
        /// A face stands across the meeting.
        AcrossMeeting,
        /// Whether a point of a planar face reads a side of a surface the
        /// face does not cross, whichever of its points reads it.
        FacePoint,
        /// Which side of the surface the face's point reads.
        FaceSide,
    }
}

/// **What the points of one planar face read** ([`face_rung`]). Two of
/// them differ by the sign of the one verdict that states them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FaceStand {
    /// One of them reads a side.
    Side,
    /// Each lies on a probed surface.
    On,
    /// The face offers none.
    Nowhere,
}

impl k_stats::Answer for FaceStand {
    fn says(self) -> k_stats::Says {
        match self {
            Self::Side => Sign::Positive,
            Self::On => Sign::Zero,
            Self::Nowhere => Sign::Negative,
        }
        .says()
    }
}

/// **A side the ladder reads, as the record holds it** where a face's
/// points are attempts at it ([`face_rung`]).
pub(crate) trait Stood {
    /// Records the side ([`k_stats::answered`], [`StandsRead::FaceSide`]):
    /// two sides that differ, differ by a sign.
    fn record(&self);
}

/// Per shell of a reading, whether the point lies inside it.
impl Stood for Vec<bool> {
    fn record(&self) {
        for &inside in self {
            let side = Strict::of_inside(inside);
            k_stats::answered(StandsRead::FaceSide, side.sign());
        }
    }
}

/// What one witness read against the probed surfaces, `K` the refusal a
/// probe keeps (the point-in-solid walk's).
#[derive(Debug)]
pub(crate) enum Witness<S, K = PointInSolidError> {
    /// A decisive reading.
    Side(S),
    /// The witness lies on a probed surface.
    On,
    /// A limit met near the witness (the walk's `confined` and
    /// `sideless` refusals).
    Blocked(K),
    /// The reading was in band (the walk's `in_band` refusal).
    InBand(K),
}

/// **Which side of a boundary a point off it lies**: the two-valued
/// answer of every reader of [`crate::ray_walk::walk`] (a solid, a planar
/// loop, a chart polygon, a face's region) and of the side reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Strict {
    /// Inside: in the material, the loop or the face.
    In,
    /// Outside it.
    Out,
}

impl Strict {
    /// The side of a point a parity or a region reading says is `inside`.
    pub(crate) const fn of_inside(inside: bool) -> Self {
        if inside { Self::In } else { Self::Out }
    }

    /// The side as the sign a reader door records: inside negative,
    /// outside positive.
    pub(crate) const fn sign(self) -> geom_core::Sign {
        match self {
            Self::In => geom_core::Sign::Negative,
            Self::Out => geom_core::Sign::Positive,
        }
    }

    /// [`Self::sign`]'s inverse, on the sign a reader door hands back.
    ///
    /// # Panics
    ///
    /// On `Zero`, which no side states: a kernel defect.
    pub(crate) const fn of_sign(sign: geom_core::Sign) -> Self {
        match sign {
            geom_core::Sign::Negative => Self::In,
            geom_core::Sign::Positive => Self::Out,
            geom_core::Sign::Zero => unreachable!(),
        }
    }
}

impl From<ShellRole> for Strict {
    /// The side at infinity of a shell of this role: an `Outer` boundary
    /// leaves infinity outside its material, a `Void` one inside.
    fn from(role: ShellRole) -> Self {
        match role {
            ShellRole::Outer => Self::Out,
            ShellRole::Void => Self::In,
        }
    }
}

impl From<Strict> for SolidContainment {
    fn from(side: Strict) -> Self {
        match side {
            Strict::In => Self::In,
            Strict::Out => Self::Out,
        }
    }
}

impl Witness<Strict> {
    /// One point-in-solid reading as a witness: `In` and `Out` decide,
    /// `OnBoundary` and a refusal about the point are inconclusive, and
    /// any other refusal propagates.
    pub(crate) fn of(
        read: Result<SolidContainment, PointInSolidError>,
    ) -> Result<Self, PointInSolidError> {
        match read {
            Ok(SolidContainment::In) => Ok(Self::Side(Strict::In)),
            Ok(SolidContainment::Out) => Ok(Self::Side(Strict::Out)),
            Ok(SolidContainment::OnBoundary) => Ok(Self::On),
            Err(e) if e.confined() || e.sideless() => Ok(Self::Blocked(e)),
            Err(e) if e.inconclusive() => Ok(Self::InBand(e)),
            Err(e) => Err(e),
        }
    }
}

/// What the ladder read off a complex.
#[derive(Debug)]
pub(crate) enum Reading<S> {
    /// The first decisive witness's side.
    Side(S),
    /// No witness decided.
    Undecided(Box<Tally>),
}

/// The witnesses of a complex none of which decided.
#[derive(Debug, Default)]
pub(crate) struct Tally {
    /// Witnesses that read [`Witness::On`].
    pub(crate) on_boundary: usize,
    /// Witnesses that read [`Witness::InBand`].
    pub(crate) in_band: usize,
    /// What the refused witnesses kept, ranked as one point's rays are
    /// ([`geom_core::ladder::Evidence`]): a limit before an in-band
    /// reading.
    pub(crate) kept: geom_core::ladder::Evidence<PointInSolidError>,
}

/// The ladder's own refusals, which each caller types as its own
/// (`E: From<LadderRefusal>`).
#[derive(Debug)]
pub(crate) enum LadderRefusal {
    /// The complex does not walk: an entity it names is lost.
    Desync {
        /// The face whose walk failed.
        face: FaceKey,
        /// What did not resolve.
        what: &'static str,
    },
    /// A face's plane or in-face walk refused other than in band.
    Containment(PointInSolidError),
}

impl From<LadderRefusal> for PointInSolidError {
    fn from(refusal: LadderRefusal) -> Self {
        match refusal {
            LadderRefusal::Desync { face, .. } => Self::CorruptFace { face },
            LadderRefusal::Containment(e) => e,
        }
    }
}

/// A cell of the witness ladder's first two rungs, which is one witness.
enum Cell {
    Vertex(HalfEdgeKey),
    Edge(HalfEdgeKey),
}

/// The vertices and the edges of the complex `faces` in ladder order
/// (module docs), and the reader of each one's witness: `None` for a cell
/// already read or one that offers none. The third rung's points are each
/// face's own ([`face_points`]).
#[allow(clippy::type_complexity)]
fn cells<'a, T: geom_brep::ScalarLanes>(
    body: &'a Body<T>,
    faces: &[FaceKey],
) -> Result<
    (
        [Vec<Cell>; 2],
        impl FnMut(Cell) -> Result<Option<Point3<T>>, LadderRefusal> + 'a,
    ),
    LadderRefusal,
> {
    let mut halves: Vec<HalfEdgeKey> = Vec::new();
    for &face in faces {
        halves.extend(face_loops(body, face)?.into_iter().flatten());
    }
    // Every half-edge is one the face walk read, so each hop from it is
    // a link.
    let half = move |he: HalfEdgeKey| proven(&body.half_edges, he, EntityId::HalfEdge);
    let mut seen_vertex: SecondaryMap<VertexKey, ()> = SecondaryMap::new();
    let mut seen_edge: SecondaryMap<EdgeKey, ()> = SecondaryMap::new();
    let witness = move |cell: Cell| -> Result<Option<Point3<T>>, LadderRefusal> {
        Ok(match cell {
            Cell::Vertex(he) => {
                let v = half(he).start;
                if seen_vertex.insert(v, ()).is_some() {
                    return Ok(None);
                }
                Some(body.resolve_vertex_point(v, Proven))
            }
            Cell::Edge(he) => {
                let e = half(he).edge;
                if seen_edge.insert(e, ()).is_some() {
                    return Ok(None);
                }
                witnessed_curve(body, e).map(|curve| curve.mid_point())
            }
        })
    };
    let vertices = halves.iter().map(|&he| Cell::Vertex(he)).collect();
    let edges = halves.iter().map(|&he| Cell::Edge(he)).collect();
    Ok(([vertices, edges], witness))
}

/// One witness as a rung: a decisive side answers, one on a probed
/// surface passes, an inconclusive reading is kept, and a refusal about
/// the complex or the probed surface aborts. `on_boundary` and
/// `in_band` count the witnesses read on a surface and in band.
fn witness_rung<T: Decide, S, K, E: From<LadderRefusal>>(
    witness: Result<Option<Point3<T>>, LadderRefusal>,
    probe: &mut impl FnMut(Point3<T>) -> Result<Witness<S, K>, E>,
    (on_boundary, in_band): (&mut usize, &mut usize),
) -> Rung<Result<S, E>, K> {
    let q = match witness {
        Ok(Some(q)) => q,
        Ok(None) => return Rung::Passes,
        Err(refusal) => return Rung::Aborts(Err(E::from(refusal))),
    };
    // The witness ladder's table. `insides_at` reads `Witness` the other
    // way up (`On` answers, a side passes and is recorded): one table
    // with the inversion as a parameter would have to carry both the
    // tallies here and the inside recording there.
    match probe(q) {
        Ok(Witness::Side(s)) => Rung::Answers(Ok(s)),
        Ok(Witness::On) => {
            *on_boundary += 1;
            Rung::Passes
        }
        Ok(Witness::Blocked(e)) => Rung::Blocked(e),
        Ok(Witness::InBand(e)) => {
            *in_band += 1;
            Rung::InBand(e)
        }
        Err(e) => Rung::Aborts(Err(e)),
    }
}

/// **One planar face as a rung of [`ladder`]**: which side of the probed
/// surfaces it stands on, its points ([`face_points`]) probed in turn to
/// the first that reads one. `None` of a curved face asks nothing.
///
/// **The points are attempts at one question.** The complex crosses no
/// probed surface ([`ladder`]'s premise) and each point is one of the
/// face, so every point off those surfaces reads the same side, and which
/// one was read says nothing. A point on a surface at one member and off
/// it at another is another route to that side. So the record holds the
/// face's answer ([`FaceStand`], then the side) and no point's reading. A
/// face none of whose points reads a side, with one undecided, is an
/// escalation, and splits a leaf.
///
/// [`ladder_agreeing`] checks that premise, so it asks no such question:
/// each point is a witness of its own there.
fn face_rung<T: geom_brep::ScalarLanes, S: Stood, E: From<LadderRefusal>>(
    (body, face): (&Body<T>, FaceKey),
    band: Band,
    probe: &mut impl FnMut(Point3<T>) -> Result<Witness<S>, E>,
    (on_boundary, in_band): (&mut usize, &mut usize),
) -> Rung<Result<S, E>, PointInSolidError> {
    let Some(geom_brep::PlaneDesc { normal, .. }) = face_plane(body, face) else {
        return Rung::Passes;
    };
    let mut side = None;
    let read = k_stats::ask(
        StandsRead::FacePoint,
        || {
            let mut points = match face_points(body, face, normal, band) {
                Ok(points) => points.peekable(),
                Err(refusal) => return Err(Rung::Aborts(Err(E::from(refusal)))),
            };
            if points.peek().is_none() {
                return Ok(Answered::<_, ()>::bare(FaceStand::Nowhere));
            }
            // any-climb: pin — a_face_that_starts_in_a_neck_stands_where_a_later_aim_reads
            let climbed = climb_evidence(Answering::Any, points, |q| {
                witness_rung(Ok(Some(q)), probe, (&mut 0, &mut 0))
            });
            let kept = match climbed {
                Ok((_, Ok(read))) => {
                    side = Some(read);
                    return Ok(Answered::bare(FaceStand::Side));
                }
                Ok((_, Err(e))) => return Err(Rung::Aborts(Err(e))),
                Err(kept) => kept,
            };
            Err(match kept.ranked() {
                Ranked::Neither => return Ok(Answered::bare(FaceStand::On)),
                Ranked::Blocked(e) => Rung::Blocked(e),
                Ranked::InBand(e) => Rung::InBand(e),
                Ranked::Unsettled(_) | Ranked::Capped(_) => {
                    unreachable!("a witness is kept blocked or in band alone")
                }
            })
        },
        |_| AttemptEnd::Unread,
    );
    match read.map(|read| read.answer) {
        Ok(FaceStand::Side) => {
            let side: S = side.unwrap_or_else(|| unreachable!("the point that answered read it"));
            // What the attempt handed out is on the record before anything
            // is built from it.
            side.record();
            Rung::Answers(Ok(side))
        }
        Ok(FaceStand::On) => {
            *on_boundary += 1;
            Rung::Passes
        }
        Ok(FaceStand::Nowhere) => Rung::Passes,
        Err(refused) => {
            if matches!(refused, Rung::InBand(_)) {
                *in_band += 1;
            }
            refused
        }
    }
}

/// **The witness ladder** over the cell complex `faces` of `body`
/// (module docs): each witness is handed to `probe`, and the first
/// decisive one is the reading. It is the ladder
/// ([`climb_evidence`]) whose answer is a side, and which a refusal that
/// propagates aborts ([`Rung::Aborts`]). One decisive witness names
/// every side under the premise that the complex crosses no probed
/// surface (module docs), so a witness set aside ahead of it is
/// superseded in the record ([`Answering::Any`]); ahead of an abort it
/// stays live. A face's points are attempts at one question
/// ([`face_rung`]). A question for which that premise is the thing checked
/// reads [`ladder_agreeing`] instead.
///
/// # Errors
///
/// `probe`'s refusal, verbatim; the ladder's own ([`LadderRefusal`])
/// where the complex does not walk or a face's interior candidate
/// refuses other than in band.
pub(crate) fn ladder<T: geom_brep::ScalarLanes, S: Stood, E: From<LadderRefusal>>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
    mut probe: impl FnMut(Point3<T>) -> Result<Witness<S>, E>,
) -> Result<Reading<S>, E> {
    enum Read {
        Cell(Cell),
        Face(FaceKey),
    }
    let ([vertices, edges], mut witness) = cells(body, faces).map_err(E::from)?;
    let rungs = (vertices.into_iter().chain(edges).map(Read::Cell))
        .chain(faces.iter().map(|&face| Read::Face(face)));
    let (mut on_boundary, mut in_band) = (0, 0);
    // any-climb: pin — a_cylinder_wall_turned_off_the_ruling_is_no_tangency
    let climbed = climb_evidence(Answering::Any, rungs, |rung| {
        let tally = (&mut on_boundary, &mut in_band);
        match rung {
            Read::Cell(cell) => witness_rung(witness(cell), &mut probe, tally),
            Read::Face(face) => face_rung((body, face), band, &mut probe, tally),
        }
    });
    match climbed {
        Ok((_, answer)) => answer.map(Reading::Side),
        Err(kept) => Ok(Reading::Undecided(Box::new(Tally {
            on_boundary,
            in_band,
            kept,
        }))),
    }
}

/// What every witness of a complex read ([`ladder_agreeing`]).
#[derive(Debug)]
pub(crate) enum Agreed<S> {
    /// Every decisive witness read this side.
    Side(S),
    /// Two decisive witnesses read different sides: the complex crosses
    /// a probed surface. The first side read, and the one that differed.
    Disagree {
        /// The first decisive side.
        first: S,
        /// A later side that differs from it.
        other: S,
    },
    /// No witness decided: each lay on a probed surface or was read in
    /// band or at a limit.
    Undecided,
}

/// **The witness ladder read at every witness** (module docs), for a
/// question whose no-crossing premise is the thing checked: the
/// complex's witnesses are those [`ladder`] reads, each point of a face
/// ([`face_points`]) a witness of its own, and every one is
/// probed ([`geom_core::ladder::climb_agreeing`]). Where every decisive
/// witness reads one side by `agree`, that side; where two differ, the
/// complex crosses a probed surface ([`Agreed::Disagree`]). Its verdict
/// does not depend on the order the witnesses are read in.
///
/// # Errors
///
/// As [`ladder`]: a refusal about the complex or the probed surface
/// stops the reading.
pub(crate) fn ladder_agreeing<T: geom_brep::ScalarLanes, S, E: From<LadderRefusal>>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
    mut probe: impl FnMut(Point3<T>) -> Result<Witness<S>, E>,
    agree: impl Fn(&S, &S) -> bool,
) -> Result<Agreed<S>, E> {
    let ([vertices, edges], mut witness) = cells(body, faces).map_err(E::from)?;
    // One rung at a time, in ascending dimension (module docs). A rung
    // whose witnesses place decisively answers, and the next is never
    // read: every one of a rung's witnesses is read (`climb_agreeing`
    // does not stop at the first), so a crossing a rung can see is a
    // disagreement within it, and a crossing it cannot — a face poking
    // across between vertices all on one side — is a higher cell's,
    // whose own check reads it (the census's, as a loop's edge crossing
    // between agreeing vertices is in [`crate::one_region`]). Reading the
    // next rung only where this one placed nothing is what keeps a valid
    // body from probing every edge midpoint and face interior once its
    // vertices agree.
    let points = faces.iter().flat_map(|&face| {
        let (points, refused) = match face_plane(body, face)
            .map(|plane| face_points(body, face, plane.normal, band))
            .transpose()
        {
            Ok(points) => (points, None),
            Err(refusal) => (None, Some(Err(refusal))),
        };
        (points.into_iter().flatten().map(|q| Ok(Some(q)))).chain(refused)
    });
    let mut witness = |cells: Vec<Cell>| cells.into_iter().map(&mut witness).collect::<Vec<_>>();
    let rungs: [Box<dyn Iterator<Item = _> + '_>; 3] = [
        Box::new(witness(vertices).into_iter()),
        Box::new(witness(edges).into_iter()),
        Box::new(points),
    ];
    for rung in rungs {
        // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
        let climbed = geom_core::ladder::climb_agreeing(
            rung,
            |q| witness_rung(q, &mut probe, (&mut 0, &mut 0)),
            |a, b| match (a, b) {
                (Ok(a), Ok(b)) => agree(a, b),
                _ => true,
            },
        );
        match climbed {
            Ok(Climb::Answered { answer, .. }) => return answer.map(Agreed::Side),
            Ok(Climb::Passed | Climb::Undecided(_)) => {}
            Err(Disagree { first, other }) => {
                return Ok(Agreed::Disagree {
                    first: first?,
                    other: other?,
                });
            }
        }
    }
    Ok(Agreed::Undecided)
}

/// **A point of `face`, where `face` is planar**: the first of
/// [`face_points`]. `None` for a face that offers none.
///
/// # Errors
///
/// As [`face_points`].
pub(crate) fn planar_interior_point<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    band: Band,
) -> Result<Option<Point3<T>>, LadderRefusal> {
    face_points(body, face, normal, band).map(|mut points| points.next())
}

/// **The points a planar `face` of outward `normal` offers** (module docs,
/// rung 3): its edges' aims ([`edge_aims`]), each found as it is asked
/// for, or, where an edge is neither a line nor a circle arc, the one point
/// [`face_interior_point`] certifies, if any.
///
/// # Errors
///
/// [`LadderRefusal`] where the face does not walk or its in-face walk
/// refuses other than in band.
fn face_points<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    band: Band,
) -> Result<impl Iterator<Item = Point3<T>>, LadderRefusal> {
    let aims = edge_aims(body, face, normal);
    let searched = match aims {
        Some(_) => None,
        None => face_interior_point(body, face, normal, band)?,
    };
    Ok(aims.into_iter().flatten().chain(searched))
}

/// **A point of planar `face` beside each edge of its outer loop**, in
/// walk order, where every edge of the face is a line or a circle arc
/// ([`edge_aim`]). `None` for a face with another edge, or one whose outer
/// loop has none.
///
/// One edge's aim can stand in the band of another edge, where the face is
/// a neck there, and the face be wide beyond it; so a reader that needs a
/// point off a surface asks each in turn. Which edge is first is the
/// walk's, and a body rebuilt with another first half-edge aims elsewhere.
fn edge_aims<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
) -> Option<impl Iterator<Item = Point3<T>>> {
    let edges = body.proven_face(face).edges();
    let outer = proven(&body.faces, face, EntityId::Face).outer;
    let of_outer = edges
        .iter()
        .take_while(|e| proven(&body.half_edges, e.half, EntityId::HalfEdge).parent_loop == outer)
        .count();
    let aim = move |k: usize| edge_aim(body, face, normal, &edges, k);
    let first = (of_outer > 0).then(|| aim(0)).flatten()?;
    // Every edge that bounds the face reads, since the first aim's room was
    // read against each. An edge the face lies on both sides of was not
    // read there, and one of another kind offers no aim.
    Some(core::iter::once(first).chain((1..of_outer).filter_map(aim)))
}

/// **The aim beside edge `k` of planar `face`**, one of its `edges`, a line
/// or a circle arc, found by evaluation alone: the edge's point `m` at the
/// golden section of its span ([`geom_core::GOLDEN_SECTION`]), stepped into
/// the face along `normal × τ` ([`inward`]) by half a lower bound on `m`'s
/// distance from every other edge of every loop, read in the face's plane
/// ([`crate::solid_contain::edge_clearance`], across the normal), and by at
/// most half its own arc's radius. The step's path meets no edge, so the
/// aim is a point of the face, off its middles and its boundary. It asks
/// nothing.
///
/// **A step of zero is the edge's own point `m`**, still a point of the
/// face: a face narrower than the rounding there steps nowhere. Over a box
/// the step encloses each member's, which is never past half its own room,
/// so the aim encloses a point of the face at every member, and what is
/// decided of the enclosure is true of each. A step that may be zero
/// encloses points of the edge, which a reader decides nothing about where
/// the edge lies on what it reads.
///
/// `None` where an edge it reads is neither a line nor a circle arc.
fn edge_aim<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    edges: &[crate::live::FaceEdge],
    k: usize,
) -> Option<Point3<T>> {
    let own = &edges[k];
    let curve = body.proven_edge(own.edge).certified()?;
    let (m, tau) =
        crate::solid_contain::along_half(body, own.half, 1.0 - geom_core::GOLDEN_SECTION)?;
    let half = T::from_f64(0.5);
    let mut step = match *curve.carrier() {
        geom::Curve3::Line(_) => None,
        geom::Curve3::Circle(circle) => Some(circle.radius() * half),
        _ => return None,
    };
    for e in edges {
        if e.edge == own.edge || e.across == face {
            continue;
        }
        let room = crate::solid_contain::edge_clearance(body, e, m, Some(normal))? * half;
        step = Some(step.map_or(room, |s: T| s.min(room)));
    }
    let into = inward(normal, tau);
    Some(m + into.normalize() * step.unwrap_or(T::zero()).max(T::zero()))
}

/// The first candidate strictly inside planar `face` (module docs,
/// rung 3): each consecutive vertex triple's centroid, then the
/// midpoint of each pair of the face's vertices, over its outer loop
/// and every ring, then the points across its edges ([`across_edges`]).
/// `None` when no candidate certifies.
fn face_interior_point<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    band: Band,
) -> Result<Option<Point3<T>>, LadderRefusal> {
    let loops = face_loop_points(body, face)?;
    let triples = loops.iter().filter(|p| p.len() >= 3).flat_map(|p| {
        let n = p.len();
        (0..n).map(move |i| triple_centroid(p[i], p[(i + 1) % n], p[(i + 2) % n]))
    });
    let vertices: Vec<Point3<T>> = loops.concat();
    let chords = vertices
        .iter()
        .enumerate()
        .flat_map(|(i, &a)| vertices[i + 1..].iter().map(move |&b| chord_midpoint(a, b)));
    for q in triples.chain(chords) {
        // question-mark: not-a-search — face_interior_point's reads carry only refusals of the
        // whole query (certified_in_face reads every inconclusive refusal as `false` itself, and
        // the face walks' Desync aborts).
        if certified_in_face(body, face, normal, q, band)? {
            return Ok(Some(q));
        }
    }
    // question-mark: not-a-search — face_interior_point's reads carry only refusals of the whole
    // query (certified_in_face reads every inconclusive refusal as `false` itself, and the face
    // walks' Desync aborts).
    for q in across_edges(body, face, normal, band)? {
        // question-mark: not-a-search — face_interior_point's reads carry only refusals of the
        // whole query (certified_in_face reads every inconclusive refusal as `false` itself, and
        // the face walks' Desync aborts).
        if certified_in_face(body, face, normal, q, band)? {
            return Ok(Some(q));
        }
    }
    Ok(None)
}

/// The certified curve of edge `e`, met on `face`'s walk; `None` for
/// null scaffolding, which has no carrier to read.
#[track_caller]
fn witnessed_curve<T: Decide>(body: &Body<T>, e: EdgeKey) -> Option<&geom_brep::EdgeCurve<T>> {
    body.proven_edge(e).certified()
}

/// The direction into a face from a half-edge of it running along `t`,
/// about the face's outward `normal`: a face's interior lies to the left
/// of each of its half-edges.
pub(crate) fn inward<T: Decide>(normal: Vec3<T>, t: Vec3<T>) -> Vec3<T> {
    normal.cross(t)
}

/// Face-interior candidates that need no vertex (module docs, rung 3).
/// From each edge's midpoint `m` ([`geom_brep::EdgeCurve::mid_point`])
/// runs the line along the inward in-plane normal `w = normal × t`,
/// `t` the edge's direction as its half-edge in `face` walks it: a
/// face's interior lies to the left of each of its half-edges about its
/// outward normal. For each meeting `m + s·w` of that line with a line
/// or conic carrier of the face's loops, `s` decided positive, the
/// candidate is `m + (s/2)·w`. The nearest meeting is no farther than
/// the line's first exit from the face, so its candidate is inside the
/// face however thin the face is; the others are hints the certifier
/// may refuse. A meeting not finite (a parallel line) or not decided
/// beyond the band proposes nothing. Spiric and spline carriers yield
/// no meetings, so a face whose nearest boundary along every such line
/// is one of them offers none; so does an edge with no certified
/// carrier, or with no direction at its midpoint.
fn across_edges<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    band: Band,
) -> Result<Vec<Point3<T>>, LadderRefusal> {
    let mut carriers: Vec<&geom::Curve3<T>> = Vec::new();
    let mut inward_lines: Vec<geom::Line<T>> = Vec::new();
    for he in face_loops(body, face)?.into_iter().flatten() {
        let e = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let Some(curve) = witnessed_curve(body, e) else {
            continue;
        };
        let plus = proven(&body.edges, e, EntityId::Edge).he_plus == he;
        carriers.push(curve.carrier());
        let (t0, t1) = curve.params();
        let t = curve.carrier().deriv(geom::mid_param(t0, t1));
        let w = UnitVec3::squared(inward(normal, if plus { t } else { -t }));
        if [w.get().x, w.get().y, w.get().z]
            .iter()
            .all(|c| !c.is_poison())
        {
            inward_lines.push(geom::Line {
                origin: curve.mid_point(),
                dir: w,
            });
        }
    }
    let half = T::from_f64(0.5);
    let mut out = Vec::new();
    for &line @ geom::Line { origin: m, dir: w } in &inward_lines {
        for c in &carriers {
            for s in line_meetings(c, normal, line) {
                if geom_core::is_finite_length(s)
                    && crate::validate::definitely_positive(StandsRead::AcrossMeeting, s, band)
                {
                    out.push(m + w.get() * (s * half));
                }
            }
        }
    }
    Ok(out)
}

/// The parameters `s` at which the line `m + s·w` (unit `w`, in the
/// plane normal to `normal`) meets carrier `c`, where `c` is a line or
/// a conic in that plane: the line's one meeting (not finite where the
/// two lines are parallel), both roots of a conic's quadratic (one
/// double root where the line misses it, read at its nearest
/// approach). Empty for a spiric or a spline.
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn line_meetings<T: Decide>(
    c: &geom::Curve3<T>,
    normal: Vec3<T>,
    geom::Line { origin: m, dir: w }: geom::Line<T>,
) -> Vec<T> {
    let conic = |center: Point3<T>, axis: Vec3<T>, u: Vec3<T>, a: T, b: T| {
        let v = axis.cross(u);
        let r = m - center;
        let (x0, y0) = (r.dot(u) / a, r.dot(v) / b);
        let (xw, yw) = (w.get().dot(u) / a, w.get().dot(v) / b);
        let qa = xw.powi(2) + yw.powi(2);
        let qb = (x0 * xw + y0 * yw) * T::from_f64(2.0);
        let qc = x0.powi(2) + y0.powi(2) - T::one();
        let root = (qb.powi(2) - qa * qc * T::from_f64(4.0))
            .max(T::zero())
            .sqrt();
        let twice = qa * T::from_f64(2.0);
        vec![(-qb - root) / twice, (-qb + root) / twice]
    };
    match *c {
        geom::Curve3::Line(geom::Line { origin, dir }) => {
            vec![(origin - m).cross(dir.get()).dot(normal) / w.get().cross(dir.get()).dot(normal)]
        }
        geom::Curve3::Circle(circle) => {
            let (center, axis, u_ref) = (circle.frame().origin(), circle.axis(), circle.u_ref());
            let radius = circle.radius();
            conic(center, axis, u_ref, radius, radius)
        }
        geom::Curve3::Ellipse(ellipse) => {
            let (center, axis, u_ref) = (
                ellipse.frame().origin(),
                ellipse.axis(),
                ellipse.plane_basis().0,
            );
            let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
            conic(center, axis, u_ref, semi_u, semi_v)
        }
        geom::Curve3::Spiric { .. } | geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => {
            Vec::new()
        }
    }
}

/// Each walkable loop of `face` — its outer loop, then every ring — as
/// its half-edge cycle ([`crate::live::FaceView::cycles`], every hop past
/// the face a link). A lone vertex has no half-edge, so it is left out.
/// No caller asks what area a loop bounds: they ask for cells to
/// witness, carriers to cross and corners to propose a candidate from,
/// and whether a candidate is in the face is [`certified_in_face`]'s to
/// read.
fn face_loops<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Vec<Vec<HalfEdgeKey>>, LadderRefusal> {
    let f = body.face(face).ok_or(LadderRefusal::Desync {
        face,
        what: "face no longer resolves",
    })?;
    Ok(f.cycles().map(|(_, cycle)| cycle).collect())
}

/// [`face_loops`] as each half-edge's start point.
fn face_loop_points<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Vec<Vec<Point3<T>>>, LadderRefusal> {
    Ok(face_loops(body, face)?
        .into_iter()
        .map(|cycle| {
            cycle
                .into_iter()
                .map(|he| {
                    let start = proven(&body.half_edges, he, EntityId::HalfEdge).start;
                    body.resolve_vertex_point(start, Proven)
                })
                .collect()
        })
        .collect())
}

/// The centroid of three consecutive loop vertices: a face-interior
/// candidate, inside the face only where the corner at `b` is convex.
fn triple_centroid<T: Decide>(a: Point3<T>, b: Point3<T>, c: Point3<T>) -> Point3<T> {
    a + ((b - a) + (c - a)) * T::from_f64(1.0 / 3.0)
}

/// The midpoint of two of a face's vertices: a face-interior candidate
/// wherever the chord between them is a diagonal of the face.
fn chord_midpoint<T: Decide>(a: Point3<T>, b: Point3<T>) -> Point3<T> {
    a.mid(b)
}

/// Does [`point_in_face`] certify `p` strictly inside planar `face`?
/// `false` discards the candidate unprobed: outside, on a loop, or an
/// [`PointInSolidError::inconclusive`] reading — an edge of `face` whose
/// carrier the walk cannot cross among them, and that face then offers
/// no candidate, as a curved face offers none. Any other refusal is an
/// error.
fn certified_in_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    p: Point3<T>,
    band: Band,
) -> Result<bool, LadderRefusal> {
    match point_in_face(body, face, normal, p, band) {
        Ok(verdict) => Ok(verdict == Some(true)),
        Err(e) if e.inconclusive() => Ok(false),
        Err(e) => Err(LadderRefusal::Containment(e)),
    }
}

/// One shell of a solid, read for nesting: its key, its role
/// ([`crate::props::shell_role`]) and its faces as a point-in-solid
/// selection, read once and probed many times.
pub(crate) struct ShellRead<'b, T: geom_core::Real> {
    /// The shell.
    pub(crate) shell: ShellKey,
    /// Its decided role.
    pub(crate) role: ShellRole,
    /// Its faces, as the walk's selection.
    pub(crate) sel: SolidFaces<'b, T>,
}

impl<'b, T: crate::props::AtRestPolicy> ShellRead<'b, T> {
    /// `shell` read, or the shell's typed refusal where its role cannot
    /// be ([`crate::props::shell_role`]).
    pub(crate) fn of(
        body: &'b Body<T>,
        shell: ShellKey,
        band: Band,
        tol: Tol,
        quad: Option<T::QuadLane>,
    ) -> Result<Self, crate::props::ShellClassifyError> {
        crate::props::shell_role(body, shell, band, tol, quad).map(|role| Self {
            shell,
            role,
            sel: SolidFaces::of_shell(body, shell).with_role(role),
        })
    }
}

/// Where one shell stands among the others of its reading.
pub(crate) enum Insides {
    /// Per shell of the reading, in its order: whether the shell lies
    /// inside that shell's closed surface (`false` for the shell
    /// itself).
    Read(Vec<bool>),
    /// Every witness of the shell lies on another shell, and none was
    /// refused.
    Touching,
    /// A walk refused, or no witness decided and one was refused (the
    /// [`Tally`]'s ranking: the first limit met, else the first in-band
    /// reading).
    Refused(PointInSolidError),
}

/// **Where shell `reads[i]` stands among the others** — the ladder over
/// its faces, each witness probed against every other shell alone with
/// the crate's one point-in-solid walk over that shell's faces. The walk
/// answers whether the point is in the material the selection alone
/// bounds: for an `Outer` shell that is its inside, so `In` is inside;
/// for a `Void` the faces point INTO the cavity, so the material is the
/// cavity's complement and `Out` is inside. A witness is decisive only
/// where it is off every shell probed: on one, it says nothing about
/// nesting, and the next is read.
///
/// `may_enclose` is the caller's screen: a shell it rules out is read
/// as not enclosing this one and is not probed. It must be sound — a
/// shell that could enclose must pass — so only a certificate of
/// disjointness rules one out (the result sort's padded boxes).
pub(crate) fn witness_insides<T: Decide + crate::props::AtRestPolicy>(
    i: usize,
    reads: &[ShellRead<'_, T>],
    may_enclose: &dyn Fn(usize) -> bool,
    band: Band,
    tol: Tol,
) -> Insides {
    let sel = &reads[i].sel;
    let probe = |q| insides_at(i, reads, may_enclose, q, band, tol);
    match ladder(sel.body(), sel.faces(), band, probe) {
        Ok(Reading::Side(inside)) => Insides::Read(inside),
        Ok(Reading::Undecided(t)) => t.kept.refusal().map_or(Insides::Touching, Insides::Refused),
        Err(e) => Insides::Refused(e),
    }
}

/// Where shell `reads[i]` stands among the others, read at every
/// witness ([`ladder_agreeing`]): check 10's reading, whose premise —
/// no shell crosses another — is the thing checked.
pub(crate) enum EveryInside {
    /// Every decisive witness reads these insides ([`Insides::Read`]).
    Read(Vec<bool>),
    /// Two witnesses read different insides: the shell crosses another.
    /// The first read, and the one that differed.
    Crosses(Vec<bool>, Vec<bool>),
    /// No witness decided: every one lies on another shell
    /// ([`Insides::Touching`]), or a walk refused ([`Insides::Refused`]).
    Unread,
}

/// **Where shell `reads[i]` stands among the others, at every witness**:
/// [`witness_insides`] with no screen, every witness probed against
/// every other shell, and two witnesses that disagree read as
/// [`EveryInside::Crosses`].
pub(crate) fn witness_insides_everywhere<T: Decide + crate::props::AtRestPolicy>(
    i: usize,
    reads: &[ShellRead<'_, T>],
    band: Band,
    tol: Tol,
) -> EveryInside {
    let sel = &reads[i].sel;
    let probe = |q| insides_at(i, reads, &|_| true, q, band, tol);
    match ladder_agreeing(sel.body(), sel.faces(), band, probe, |a, b| a == b) {
        Ok(Agreed::Side(inside)) => EveryInside::Read(inside),
        Ok(Agreed::Disagree { first, other }) => EveryInside::Crosses(first, other),
        Ok(Agreed::Undecided) | Err(_) => EveryInside::Unread,
    }
}

/// [`insides_at`]'s search.
const SHELL_ENCLOSERS: SearchSite =
    SearchSite::new("shell_enclosers", "the shells that may enclose another");

/// One witness `q` of shell `reads[i]` probed against every other shell
/// `may_enclose` admits (module docs): per shell, whether `q` lies
/// inside its closed surface.
fn insides_at<T: Decide + crate::props::AtRestPolicy>(
    i: usize,
    reads: &[ShellRead<'_, T>],
    may_enclose: &dyn Fn(usize) -> bool,
    q: Point3<T>,
    band: Band,
    tol: Tol,
) -> Result<Witness<Vec<bool>>, PointInSolidError> {
    let mut inside = vec![false; reads.len()];
    mark_search(SHELL_ENCLOSERS);
    // On any shell probed, the witness says nothing about nesting,
    // whatever another shell read ([`climb_evidence`],
    // [`Answering::Any`]: a theorem). A shell read in band or at a limit
    // is kept, and the witness is that reading only where it lies on no
    // shell; a refusal about more than the point aborts.
    let probed = reads
        .iter()
        .enumerate()
        .filter(|&(t, _)| t != i && may_enclose(t));
    // `Witness` read the other way up from the witness ladder's table
    // (`witness_rung`): here `On` answers and a side passes.
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let on = climb_evidence(Answering::Any, probed, |(t, other)| {
        let probed = read_candidate(SHELL_ENCLOSERS, [i, t], || {
            let probed = Witness::of(point_in_solid_faces(&other.sel, q, band, tol));
            let outside = match other.role {
                ShellRole::Outer => Strict::Out,
                ShellRole::Void => Strict::In,
            };
            let read = match &probed {
                Ok(Witness::Side(side)) if *side == outside => CandidateRead::Clear,
                Ok(Witness::Side(_) | Witness::On) => CandidateRead::Stands,
                Ok(Witness::Blocked(_) | Witness::InBand(_)) | Err(_) => CandidateRead::Unread,
            };
            (read, probed)
        });
        match probed {
            Ok(Witness::Side(side)) => {
                inside[t] = match side {
                    Strict::In => other.role == ShellRole::Outer,
                    Strict::Out => other.role == ShellRole::Void,
                };
                Rung::Passes
            }
            Ok(Witness::On) => Rung::Answers(Ok(())),
            Ok(Witness::Blocked(e)) => Rung::Blocked(e),
            Ok(Witness::InBand(e)) => Rung::InBand(e),
            Err(e) => Rung::Aborts(Err(e)),
        }
    });
    match on {
        Ok((_, on)) => on.map(|()| Witness::On),
        Err(kept) => Ok(match kept.ranked() {
            Ranked::Neither => Witness::Side(inside),
            Ranked::Blocked(e) => Witness::Blocked(e),
            Ranked::InBand(e) => Witness::InBand(e),
            Ranked::Unsettled(_) | Ranked::Capped(_) => {
                unreachable!("a shell's rung is kept blocked or in band alone")
            }
        }),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rung_three_rows {
    use super::*;
    use crate::test_support_fixtures::{plant_disc_face, prism_z};

    /// The box `[0, 2]² × [0, 1]` with a disc of radius 0.2 about
    /// `(1, 1, 1)` planted in its top face: the top face (four corners
    /// and a one-vertex ring), the disc (one vertex, one closed edge),
    /// and the disc's centre.
    fn planted() -> (Body<f64>, FaceKey, FaceKey, Point3<f64>) {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        let prism = prism_z::<f64>(&square, 0.0, 1.0, tol);
        let mut body = prism.body;
        let outer = body.get_face(prism.top_face).unwrap().outer;
        let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
        else {
            panic!("the top face's outer loop is a cycle");
        };
        let center = Point3::new(1.0, 1.0, 1.0);
        let planted = plant_disc_face(&mut body, first, center, 0.2, tol);
        let disc = planted.face;
        // The planted circle is a whole-turn scaffold, which the in-face
        // walk refuses to read (a null self-loop is certified so); at
        // rest it is described in the top face's chart.
        let chart = body.get_face(prism.top_face).unwrap().surface;
        let circle = geom::Curve3::circle(
            center,
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(0.2),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let spec = geom_brep::EdgeCurveSpec::arc_of_circle(circle, 0.0, core::f64::consts::TAU)
            .unwrap()
            .at_rest_in_chart(chart, false);
        body.set_edge_curve(planted.edge, spec, tol).unwrap();
        // The planted disc's loop winds clockwise about the host's
        // normal; its sense turned, it winds counter-clockwise about its
        // own outward normal, as every face's outer loop does at rest.
        let fd = body.get_face(disc).unwrap().clone();
        let surface = body.get_surface(fd.surface).unwrap().clone();
        body.set_face_surface_unvouched_for_tests(
            disc,
            crate::euler::FaceSurface::New {
                surface,
                sense: !fd.sense,
            },
        )
        .unwrap();
        (body, prism.top_face, disc, center)
    }

    fn interior(body: &Body<f64>, face: FaceKey) -> Option<Point3<f64>> {
        let band = Band::linear(Tol::witness()).unwrap();
        let normal = face_plane(body, face).unwrap().normal;
        face_interior_point(body, face, normal, band).unwrap()
    }

    /// **A disc of one vertex is witnessed at its centre**: no vertex
    /// candidate exists, and the inward line from its edge's midpoint
    /// meets its own circle again across the diameter. Run outward, the
    /// line meets nothing ahead, so a reversed sense offers no witness.
    #[test]
    fn a_one_vertex_disc_is_witnessed_at_its_centre() {
        let (body, _, disc, center) = planted();
        let q = interior(&body, disc).expect("the disc offers a witness");
        assert!(
            (q - center).norm() < 1e-12,
            "the disc's witness {q:?}, not its centre"
        );
    }

    /// **A face whose vertex candidate certifies keeps it**: the top
    /// face's witness is its first corner triple's centroid, ahead of
    /// every candidate across its edges.
    #[test]
    fn a_vertex_candidate_comes_before_the_edges() {
        let (body, top, _, _) = planted();
        let corners = &face_loop_points(&body, top).unwrap()[0];
        let first = triple_centroid(corners[0], corners[1], corners[2]);
        let q = interior(&body, top).expect("the top face offers a witness");
        assert!(
            q.equals_exactly(first),
            "the top face's witness {q:?}, not {first:?}"
        );
    }
}

/// Which point of a face reads its side ([`face_rung`]), and where its
/// edges' aims stand ([`edge_aims`]).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod face_point_rows {
    use super::*;
    use crate::solid_contain::point_in_solid;
    use crate::test_support_fixtures::{FaceGeometry, plant_disc_face, prism_ops, prism_z};
    use geom_core::k_stats::Bracket;
    use geom_core::{Interval, Real};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The prism over `profile` from `z = 0` to `0.5`, its top face, and the
    /// prism over it from `-1` to `1`: the face's vertices and edges lie on
    /// the longer prism, and its interior inside. Each corner is `at`'s.
    fn section<T: Decide + crate::props::AtRestPolicy>(
        profile: &[(f64, f64)],
        at: impl Fn(f64, f64) -> (T, T) + Copy,
    ) -> (Body<T>, FaceKey, Body<T>) {
        let prism = |z: (f64, f64)| {
            let mut body = Body::<T>::new();
            let ops = prism_ops(
                &mut body,
                profile,
                z,
                |x, y, z| {
                    let (x, y) = at(x, y);
                    Point3::new(x, y, T::from_f64(z))
                },
                FaceGeometry::Certified,
                Tol::witness(),
            );
            (body, ops.seed.face)
        };
        let (short, top) = prism((0.0, 0.5));
        (short, top, prism((-1.0, 1.0)).0)
    }

    /// The ladder over `face` alone against `other`.
    fn stands<T: Decide + crate::props::AtRestPolicy>(
        (body, face, other): &(Body<T>, FaceKey, Body<T>),
    ) -> Reading<Vec<bool>> {
        ladder(body, &[*face], band(), |q| {
            let read = Witness::of(point_in_solid(other, q, band(), Tol::witness()))?;
            Ok::<_, PointInSolidError>(match read {
                Witness::Side(side) => Witness::Side(vec![side == Strict::In]),
                Witness::On => Witness::On,
                Witness::Blocked(e) => Witness::Blocked(e),
                Witness::InBand(e) => Witness::InBand(e),
            })
        })
        .unwrap()
    }

    fn aims<T: geom_brep::ScalarLanes>(body: &Body<T>, face: FaceKey) -> Vec<Point3<T>> {
        let normal = face_plane(body, face).unwrap().normal;
        edge_aims(body, face, normal).unwrap().collect()
    }

    /// A room `[1, 2] × [-1, 1]` with a neck `[0, 1] × [0, w]` off its left
    /// side, the neck's lower edge first.
    fn necked(w: f64) -> [(f64, f64); 8] {
        [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, -1.0),
            (2.0, -1.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, w),
            (0.0, w),
        ]
    }

    /// **A face that starts in a neck stands where a later aim reads.** The
    /// neck is six ε wide, so the aim beside the first edge is three ε from
    /// both its walls, in band; the room's edges aim into the room. Red with
    /// the first edge's aim alone, and under a ladder that refuses at its
    /// first kept rung.
    #[test]
    fn a_face_that_starts_in_a_neck_stands_where_a_later_aim_reads() {
        let (zero, escalate) = (band().zero(), band().escalate());
        let w = zero + escalate;
        let posed = section::<f64>(&necked(w), |x, y| (x, y));
        let first = aims(&posed.0, posed.1)[0];
        let wall = first.y.min(w - first.y);
        assert!(
            first.x < 1.0 && zero < wall && wall < escalate,
            "the premise: the first aim {first:?} stands in band of the neck's walls"
        );
        let log = Bracket::open();
        let read = stands(&posed);
        let log = log.finish();
        assert!(
            matches!(&read, Reading::Side(side) if side == &[true]),
            "{read:?}"
        );
        assert!(log.escalations.is_empty(), "nothing undecided is left");
    }

    /// **An aim keeps clear of a ring near its edge**: a disc of radius 0.2
    /// whose rim stands 0.01 off the first edge at the edge's golden
    /// section. The aim stands half way to it, and every aim is in the face.
    #[test]
    fn an_aim_beside_a_ring_stands_between_the_edge_and_the_ring() {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        let prism = prism_z::<f64>(&square, 0.0, 1.0, tol);
        let (mut body, top) = (prism.body, prism.top_face);
        let m = {
            let first = body.proven_face(top).edges()[0].half;
            crate::solid_contain::along_half(&body, first, 1.0 - geom_core::GOLDEN_SECTION)
                .unwrap()
                .0
        };
        let into = inward(face_plane(&body, top).unwrap().normal, {
            let first = body.proven_face(top).edges()[0].half;
            crate::solid_contain::along_half(&body, first, 0.5)
                .unwrap()
                .1
        })
        .normalize();
        let center = m + into * 0.21;
        let first = body.proven_face(top).edges()[0].half;
        plant_disc_face(&mut body, first, center, 0.2, tol);
        let aims = aims(&body, top);
        assert!(
            ((aims[0] - m).norm() - 0.005).abs() < 1e-12,
            "the first aim {:?} stands half way from {m:?} to the rim",
            aims[0]
        );
        for q in aims {
            let inside = |x: f64| (0.0..2.0).contains(&x);
            assert!(
                inside(q.x) && inside(q.y) && (q - center).norm() > 0.2,
                "{q:?} is off the face"
            );
        }
    }

    /// **An aim beside an arc that bends into the face stays in the face**:
    /// the disc's own ring, walked from the face around it, is such an arc,
    /// and the disc's outer loop one that bends round its face. The disc is
    /// aimed at inside its rim, and no farther in than half its radius.
    #[test]
    fn an_aim_beside_an_arc_stands_on_the_faces_side_of_it() {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        let prism = prism_z::<f64>(&square, 0.0, 1.0, tol);
        let (mut body, top) = (prism.body, prism.top_face);
        let first = body.proven_face(top).edges()[0].half;
        let center = Point3::new(1.0, 1.0, 1.0);
        let disc = plant_disc_face(&mut body, first, center, 0.2, tol).face;
        let out = |face: FaceKey, q: Point3<f64>, k: usize| {
            let normal = face_plane(&body, face).unwrap().normal;
            let edges = body.proven_face(face).edges();
            let aim = edge_aim(&body, face, normal, &edges, k).unwrap();
            ((aim - q).norm(), edges.len())
        };
        let ring = body.proven_face(top).edges().len() - 1;
        let (from_ring, _) = out(top, center, ring);
        assert!(
            from_ring > 0.2 && from_ring < 1.0,
            "beside the ring the aim is outside the disc: {from_ring} from its centre"
        );
        // The planted disc's loop winds as its host's ring does until its
        // sense is turned, so its inward side is read off that turned face.
        let normal = -face_plane(&body, disc).unwrap().normal;
        let edges = body.proven_face(disc).edges();
        let aim = edge_aim(&body, disc, normal, &edges, 0).unwrap();
        assert!(
            ((aim - center).norm() - 0.1).abs() < 1e-12,
            "the disc's aim {aim:?} is half its radius in"
        );
    }

    /// **A face that may be narrow splits its leaf**: the strip
    /// `[0, 1] × [0, h]`. Over a box whose least `h` puts each aim's step in
    /// band, the aim encloses points in band of the strip's walls, and the
    /// ladder is undecided on a reading that a smaller box decides. Its members read `In`, as
    /// does the box `[0.9, 1]`.
    #[test]
    fn a_step_that_may_be_zero_answers_nothing() {
        let strip = |lo: f64, hi: f64| {
            section::<Interval>(
                &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
                move |x, y| {
                    let h = Interval::from_bounds(lo, hi);
                    (
                        Interval::from_f64(x),
                        if y == 0.0 { Interval::zero() } else { h },
                    )
                },
            )
        };
        let read = |lo, hi| {
            let posed = strip(lo, hi);
            let log = Bracket::open();
            let read = stands(&posed);
            (read, log.finish())
        };
        let (wide, log) = read(1.2 * band().escalate(), 1.0);
        assert!(matches!(&wide, Reading::Undecided(_)), "{wide:?}");
        assert!(
            log.escalations.iter().any(|e| !e.source.terminal_sliver),
            "the leaf splits: {:?}",
            log.escalations
        );
        for h in [0.25, 1.0] {
            let (member, _) = read(h, h);
            assert!(
                matches!(&member, Reading::Side(side) if side == &[true]),
                "{h}: {member:?}"
            );
        }
        let (half, _) = read(0.9, 1.0);
        assert!(
            matches!(&half, Reading::Side(side) if side == &[true]),
            "{half:?}"
        );
    }

    /// **The record holds the side a face stands on, and nothing of which of
    /// its points read it**: the first point on the surface, the first in
    /// band, and the first off it leave one record. All of them on it leave
    /// another, and one in band with none that reads a side an escalation.
    #[test]
    fn which_point_reads_the_side_is_on_no_record() {
        let prism = prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            Tol::witness(),
        );
        let normal = face_plane(&prism.body, prism.top_face).unwrap().normal;
        // One point's reading: `None` in band, else its distance.
        let recorded = |margins: [f64; 4]| {
            let mut margins = margins.into_iter();
            let log = Bracket::open();
            let mut probe = |_: Point3<f64>| {
                let margin = margins.next().unwrap();
                Ok::<_, PointInSolidError>(
                    match crate::validate::decide(
                        geom_core::test_support::StandIn::Reading,
                        geom_core::Margin::of(margin),
                        band(),
                    ) {
                        Ok(Sign::Zero) => Witness::On,
                        Ok(_) => Witness::Side(vec![true]),
                        Err(diag) => Witness::InBand(PointInSolidError::Escalated {
                            face: prism.top_face,
                            diag: diag.erased(),
                        }),
                    },
                )
            };
            let face = (&prism.body, prism.top_face);
            let rung = face_rung(face, band(), &mut probe, (&mut 0, &mut 0));
            let log = log.finish();
            (rung, log)
        };
        assert_eq!(aims(&prism.body, prism.top_face).len(), 4, "{normal:?}");
        let gap = 0.5 * (band().zero() + band().escalate());
        let said = |margins| {
            let (rung, log) = recorded(margins);
            assert!(matches!(rung, Rung::Answers(Ok(_))), "{rung:?}");
            assert!(log.escalations.is_empty(), "{:?}", log.escalations);
            format!("{:?}", log.verdicts)
        };
        let one = said([1.0; 4]);
        assert_eq!(
            one,
            said([0.0, 1.0, 1.0, 1.0]),
            "the first point on the surface"
        );
        assert_eq!(one, said([gap, 0.0, 1.0, 1.0]), "the first point in band");
        let (rung, log) = recorded([0.0; 4]);
        assert!(matches!(rung, Rung::Passes) && log.escalations.is_empty());
        assert_ne!(
            one,
            format!("{:?}", log.verdicts),
            "a face that lies on the surface"
        );
        let (rung, log) = recorded([0.0, gap, 0.0, 0.0]);
        assert!(
            matches!(rung, Rung::InBand(_)) && log.escalations.len() == 1,
            "{rung:?}"
        );
    }
}
