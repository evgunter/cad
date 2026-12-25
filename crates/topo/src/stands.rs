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
//! 3. one point of each planar face's relative interior: the first
//!    candidate — a consecutive vertex triple's centroid, the
//!    midpoint of two of the face's vertices, then the midpoint of a
//!    line run inward from an edge's midpoint to a carrier it meets
//!    ([`across_edges`]) — that [`point_in_face`] certifies strictly
//!    inside the face.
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
use geom_core::k_stats::{CandidateRead, SearchSite, mark_search, read_candidate};
use geom_core::{Band, Decide, Margin, Point3, Sign, Tol, Vec3};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, ShellKey, VertexKey};
use crate::face_normal::face_plane;
use crate::live::{Proven, proven};
use crate::props::ShellRole;
use crate::solid_contain::PointInSolidError;
use crate::solid_contain::SolidContainment;
use crate::solid_contain::{SolidFaces, point_in_face, point_in_solid_faces};
use crate::validate::decide;
use geom_core::ladder::{Answering, Climb, Disagree, Ranked, Rung, climb, climb_evidence};

geom_core::decisions! {
    /// Whether faces met at an edge stand on it.
    pub enum StandsRead {
        /// A face stands across the meeting.
        AcrossMeeting,
        /// The line in from one edge runs along another.
        AcrossParallel,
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

/// What a cell offers the ladder to read it at.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Offered<T: geom_core::Real> {
    /// A point of it.
    At(Point3<T>),
    /// None, at any member of a box that offers none.
    Nothing,
    /// None, with something left undecided that a member may decide: the
    /// escalation that says so is live.
    Open,
}

/// One rung of the witness ladder: a cell whose witness is read.
enum Cell {
    Vertex(HalfEdgeKey),
    Edge(HalfEdgeKey),
    Face(FaceKey),
}

impl Cell {
    /// Its rung in the ladder's ascending dimension (module docs): a
    /// vertex before an edge before a face.
    fn rung(&self) -> usize {
        match self {
            Self::Vertex(_) => 0,
            Self::Edge(_) => 1,
            Self::Face(_) => 2,
        }
    }
}

/// The cells of the complex `faces` in ladder order (module docs), and
/// the reader of each cell's witness: [`Offered::Nothing`] for a cell already
/// read or one that offers none. `read` is [`face_interior_point`]'s.
#[allow(clippy::type_complexity)]
fn cells<'a, T: geom_brep::ScalarLanes>(
    body: &'a Body<T>,
    faces: &'a [FaceKey],
    read: PointRead,
    band: Band,
) -> Result<
    (
        Vec<Cell>,
        impl FnMut(Cell) -> Result<Offered<T>, LadderRefusal> + 'a,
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
    let witness = move |cell: Cell| -> Result<Offered<T>, LadderRefusal> {
        Ok(match cell {
            Cell::Vertex(he) => {
                let v = half(he).start;
                if seen_vertex.insert(v, ()).is_some() {
                    return Ok(Offered::Nothing);
                }
                Offered::At(body.resolve_vertex_point(v, Proven))
            }
            Cell::Edge(he) => {
                let e = half(he).edge;
                if seen_edge.insert(e, ()).is_some() {
                    return Ok(Offered::Nothing);
                }
                witnessed_curve(body, e)
                    .map_or(Offered::Nothing, |curve| Offered::At(curve.mid_point()))
            }
            Cell::Face(face) => planar_interior_point(body, face, read, band)?,
        })
    };
    let cells = (halves.iter().map(|&he| Cell::Vertex(he)))
        .chain(halves.iter().map(|&he| Cell::Edge(he)))
        .chain(faces.iter().map(|&f| Cell::Face(f)))
        .collect();
    Ok((cells, witness))
}

/// One witness as a rung: a decisive side answers, one on a probed
/// surface passes, an inconclusive reading is kept, and a refusal about
/// the complex or the probed surface aborts. A cell that offers none
/// passes, whatever its search left live ([`Offered::Open`]); [`ladder`]
/// takes that rung itself. `on_boundary` and `in_band` count the witnesses
/// read on a surface and in band.
fn witness_rung<T: Decide, S, K, E: From<LadderRefusal>>(
    witness: Result<Offered<T>, LadderRefusal>,
    probe: &mut impl FnMut(Point3<T>) -> Result<Witness<S, K>, E>,
    (on_boundary, in_band): (&mut usize, &mut usize),
) -> Rung<Result<S, E>, K> {
    let q = match witness {
        Ok(Offered::At(q)) => q,
        Ok(Offered::Nothing | Offered::Open) => return Rung::Passes,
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

/// **The witness ladder** over the cell complex `faces` of `body`
/// (module docs): each witness is handed to `probe`, and the first
/// decisive one is the reading. It is the ladder
/// ([`climb_evidence`]) whose answer is a side, and which a refusal that
/// propagates aborts ([`Rung::Aborts`]). One decisive witness names
/// every side under the premise that the complex crosses no probed
/// surface (module docs), so a witness set aside ahead of it is
/// superseded in the record ([`Answering::Any`]); ahead of an abort it
/// stays live. A face whose search for a point left something undecided is
/// a rung set aside too, but no witness was refused there, so it is in no
/// [`Tally`]: its escalation is what says it, where nothing answers. A
/// witness is found inside its rung, so the readings that
/// find it (a face's interior point) are recorded in rung order with the
/// probe's. A question for which that premise is the thing checked
/// reads [`ladder_agreeing`] instead.
///
/// # Errors
///
/// `probe`'s refusal, verbatim; the ladder's own ([`LadderRefusal`])
/// where the complex does not walk or a face's interior candidate
/// refuses other than in band.
pub(crate) fn ladder<T: geom_brep::ScalarLanes, S, E: From<LadderRefusal>>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
    mut probe: impl FnMut(Point3<T>) -> Result<Witness<S>, E>,
) -> Result<Reading<S>, E> {
    // Under the premise every point of a face says the one side, so which
    // one the face is read at is no matter.
    let (cells, mut witness) = cells(body, faces, PointRead::Alike, band).map_err(E::from)?;
    let (mut on_boundary, mut in_band) = (0, 0);
    // any-climb: pin — a_cylinder_wall_turned_off_the_ruling_is_no_tangency
    // `None` where no witness was refused: the face's search was left open.
    let climbed = climb_evidence(Answering::Any, cells, |cell| match witness(cell) {
        Ok(Offered::Open) => Rung::Unsettled(None),
        offered => {
            witness_rung(offered, &mut probe, (&mut on_boundary, &mut in_band)).map_kept(Some)
        }
    });
    let ranked = match climbed {
        Ok((_, answer)) => return answer.map(Reading::Side),
        Err(kept) => kept.ranked(),
    };
    // The one the ranking names is all a reader takes of what was kept.
    let mut kept = geom_core::ladder::Evidence::default();
    match ranked {
        Ranked::Blocked(Some(e)) => kept.blocked(e),
        Ranked::InBand(Some(e)) => kept.in_band(e),
        Ranked::Unsettled(None) | Ranked::Neither => {}
        Ranked::Capped(_)
        | Ranked::Blocked(None)
        | Ranked::InBand(None)
        | Ranked::Unsettled(Some(_)) => {
            unreachable!("a witness is kept blocked or in band, and a face's search unsettled")
        }
    }
    Ok(Reading::Undecided(Box::new(Tally {
        on_boundary,
        in_band,
        kept,
    })))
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
/// complex's witnesses are those [`ladder`] reads, and every one is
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
    // Where the premise is checked, two points of a face may read two
    // sides, so a point passed undecided may be the one that a member reads.
    let (cells, mut witness) = cells(body, faces, PointRead::Itself, band).map_err(E::from)?;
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
    let mut by_rung: [Vec<Cell>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for cell in cells {
        by_rung[cell.rung()].push(cell);
    }
    for rung in by_rung {
        // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
        let climbed = geom_core::ladder::climb_agreeing(
            rung,
            |cell| witness_rung(witness(cell), &mut probe, (&mut 0, &mut 0)),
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

/// **A point certified strictly inside `face`, where `face` is planar**
/// (module docs, rung 3): [`face_interior_point`] over the face's
/// outward plane. [`Offered::Nothing`] for a curved face, which offers
/// none. `read` is [`face_interior_point`]'s.
///
/// # Errors
///
/// [`LadderRefusal`] where the face does not walk or its in-face walk
/// refuses other than in band.
pub(crate) fn planar_interior_point<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    read: PointRead,
    band: Band,
) -> Result<Offered<T>, LadderRefusal> {
    let Some(geom_brep::PlaneDesc { normal, .. }) = face_plane(body, face) else {
        return Ok(Offered::Nothing);
    };
    face_interior_point(body, face, normal, read, band)
}

/// What a reader of a face's interior point makes of which one it is handed
/// ([`face_interior_point`]).
#[derive(Clone, Copy)]
pub(crate) enum PointRead {
    /// Any point of the face serves alike, so a candidate left undecided
    /// ahead of the one that certifies is superseded.
    Alike,
    /// Which one it is may matter, so what the candidates ahead of it left
    /// undecided stands.
    Itself,
}

/// The first candidate strictly inside planar `face` (module docs,
/// rung 3): each consecutive vertex triple's centroid, then the
/// midpoint of each pair of the face's vertices, over its outer loop
/// and every ring, then the points across its edges ([`across_edges`]).
/// Where no candidate certifies, [`Offered::Nothing`] if each was decided,
/// and otherwise [`Offered::Open`].
fn face_interior_point<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    read: PointRead,
    band: Band,
) -> Result<Offered<T>, LadderRefusal> {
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
    let across = core::iter::once_with(|| across_edges(body, face, normal, band));
    let candidates =
        (triples.chain(chords).map(|q| Ok(Some(q)))).chain(across.flat_map(|candidates| {
            let (candidates, refused) = match candidates {
                Ok(candidates) => (Some(candidates), None),
                Err(refusal) => (None, Some(Err(refusal))),
            };
            candidates.into_iter().flatten().map(Ok).chain(refused)
        }));
    let certify = |q| {
        let q = match q {
            Ok(Some(q)) => q,
            Ok(None) => return Rung::InBand(()),
            Err(refusal) => return Rung::Aborts(Err(refusal)),
        };
        match point_in_face(body, face, normal, q, band) {
            Ok(Some(true)) => Rung::Answers(Ok(q)),
            // Outside the face, or on a loop of it.
            Ok(Some(false) | None) => Rung::Passes,
            // About the one point, an edge of `face` whose carrier the walk
            // cannot cross among them: such a face offers no candidate, as a
            // curved face offers none.
            Err(e) if e.inconclusive() => Rung::InBand(()),
            Err(e) => Rung::Aborts(Err(LadderRefusal::Containment(e))),
        }
    };
    let climbed = match read {
        // any-climb: pin — a_candidate_in_band_is_passed_for_one_that_certifies
        PointRead::Alike => climb(Answering::Any, candidates, certify),
        PointRead::Itself => climb(Answering::First, candidates, certify),
    };
    match climbed {
        Climb::Answered { answer, .. } => answer.map(Offered::At),
        Climb::Passed => Ok(Offered::Nothing),
        Climb::Undecided(()) => Ok(Offered::Open),
    }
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
/// may refuse. Spiric and spline carriers yield no meetings, so a face
/// whose nearest boundary along every such line is one of them offers
/// none; so does an edge with no certified carrier.
///
/// `None` is a meeting left undecided, its escalation on the record. A
/// meeting with no finite length says nothing by itself: at a point the
/// line runs along the other edge, and over a box it may, or its place may
/// only be wider than any number. So the sine between the two is asked
/// there (`StandsRead::AcrossParallel`, over the other edge's length), and
/// zero proposes nothing: a member whose sine is not quite zero meets the
/// edge's line far past the face. An edge with no direction at its middle
/// says at no scalar which way the face lies, and is undecided. Each
/// candidate is decided as it is asked for.
fn across_edges<'a, T: Decide>(
    body: &'a Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    band: Band,
) -> Result<impl Iterator<Item = Option<Point3<T>>> + 'a, LadderRefusal> {
    // Each carrier, and how far its edge's ends stand apart.
    let mut carriers: Vec<(&'a geom::Curve3<T>, geom_core::Lever<T>)> = Vec::new();
    let mut inward_lines: Vec<geom::Line<T>> = Vec::new();
    for he in face_loops(body, face)?.into_iter().flatten() {
        let e = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let Some(curve) = witnessed_curve(body, e) else {
            continue;
        };
        let plus = proven(&body.edges, e, EntityId::Edge).he_plus == he;
        let (t0, t1) = curve.params();
        let ends = (curve.carrier().eval(t0), curve.carrier().eval(t1));
        carriers.push((curve.carrier(), crate::cover::point_reach(ends.0, ends.1)));
        let t = curve.carrier().deriv(geom::mid_param(t0, t1));
        let w = UnitVec3::squared(inward(normal, if plus { t } else { -t }));
        inward_lines.push(geom::Line {
            origin: curve.mid_point(),
            dir: w,
        });
    }
    let half = T::from_f64(0.5);
    let meetings = inward_lines.into_iter().flat_map(move |line| {
        let met = carriers.iter().flat_map(|&(c, reach)| {
            let met = line_meetings(c, normal, line).into_iter();
            met.map(move |met| (line, met, reach))
        });
        met.collect::<Vec<_>>()
    });
    Ok(meetings.filter_map(move |(line, met, reach)| {
        let geom::Line { origin: m, dir: w } = line;
        let Meeting { s, sine } = met;
        let read = if geom_core::is_finite_length(s) {
            decide(StandsRead::AcrossMeeting, Margin::of(s), band)
        } else {
            let sine = Margin::levered(sine, reach);
            match decide(StandsRead::AcrossParallel, sine, band) {
                Ok(Sign::Zero) => return None,
                // The lines meet, and where is no number: poison, which
                // decides nothing.
                Ok(_) => decide(
                    StandsRead::AcrossMeeting,
                    Margin::of(geom_core::width(s)),
                    band,
                ),
                undecided => undecided,
            }
        };
        match read {
            Ok(Sign::Positive) => Some(Some(m + w.get() * (s * half))),
            Ok(Sign::Zero | Sign::Negative) => None,
            Err(_) => Some(None),
        }
    }))
}

/// Where a line in from an edge meets a carrier ([`line_meetings`]).
#[derive(Clone, Copy)]
struct Meeting<T> {
    /// How far along the line, no finite length where `sine` may be zero.
    s: T,
    /// The sine between the line and a line it meets, which `s` divides by.
    /// One for a conic, whose roots divide by no sine.
    sine: T,
}

/// Where the line `m + s·w` (unit `w`, in the plane normal to `normal`)
/// meets carrier `c`, where `c` is a line or a conic in that plane: the
/// line's one meeting, both roots of a conic's quadratic (one double root
/// where the line misses it, read at its nearest
/// approach). Empty for a spiric or a spline.
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn line_meetings<T: Decide>(
    c: &geom::Curve3<T>,
    normal: Vec3<T>,
    geom::Line { origin: m, dir: w }: geom::Line<T>,
) -> Vec<Meeting<T>> {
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
        let at = |s| Meeting { s, sine: T::one() };
        vec![at((-qb - root) / twice), at((-qb + root) / twice)]
    };
    match *c {
        geom::Curve3::Line(geom::Line { origin, dir }) => {
            let sine = w.get().cross(dir.get()).dot(normal);
            vec![Meeting {
                s: (origin - m).cross(dir.get()).dot(normal) / sine,
                sine,
            }]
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
/// and whether a candidate is in the face is [`face_interior_point`]'s
/// to read.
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
        planted_at(Point3::new(1.0, 1.0, 1.0))
    }

    /// [`planted`] with its disc about `center`.
    fn planted_at(center: Point3<f64>) -> (Body<f64>, FaceKey, FaceKey, Point3<f64>) {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        let prism = prism_z::<f64>(&square, 0.0, 1.0, tol);
        let mut body = prism.body;
        let outer = body.get_face(prism.top_face).unwrap().outer;
        let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
        else {
            panic!("the top face's outer loop is a cycle");
        };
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

    fn at(offered: Offered<f64>) -> Option<Point3<f64>> {
        match offered {
            Offered::At(q) => Some(q),
            Offered::Nothing | Offered::Open => None,
        }
    }

    fn interior(body: &Body<f64>, face: FaceKey) -> Option<Point3<f64>> {
        let band = Band::linear(Tol::witness()).unwrap();
        let normal = face_plane(body, face).unwrap().normal;
        at(face_interior_point(body, face, normal, PointRead::Alike, band).unwrap())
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

    /// **A face whose search for a point is left open is passed for a later
    /// face that answers.** The first is a strip twelve ε wide, each
    /// candidate of which stands in band of its long edges; the second a wall
    /// a metre long. Read in turn, the wall's point answers and nothing of
    /// the strip is left undecided. The strip alone offers no witness, and
    /// its escalation is what says so.
    #[test]
    fn a_face_left_open_is_passed_for_a_later_face_that_answers() {
        let band = Band::linear(Tol::witness()).unwrap();
        let wide = 1.2 * band.escalate();
        let strip = [(0.0, 0.0), (1.0, 0.0), (1.0, wide), (0.0, wide)];
        let prism = prism_z::<f64>(&strip, 0.0, 0.5, Tol::witness());
        let (body, top) = (prism.body, prism.top_face);
        let wall = body
            .faces()
            .map(|(face, _)| face)
            .find(|&face| face_plane(&body, face).unwrap().normal.y < -0.5)
            .unwrap();
        // Every vertex and edge middle stands on the probed surface.
        let read = |faces: &[FaceKey]| {
            let log = geom_core::k_stats::Bracket::open();
            let read = ladder(&body, faces, band, |q: Point3<f64>| {
                let on = [0.0, 0.25, 0.5].contains(&q.z);
                Ok::<_, PointInSolidError>(if on { Witness::On } else { Witness::Side(()) })
            });
            (read.unwrap(), log.finish().escalations.len())
        };
        let (both, open) = read(&[top, wall]);
        assert!(matches!(both, Reading::Side(())), "{both:?}");
        assert_eq!(open, 0, "the wall answers past the strip");
        let (alone, open) = read(&[top]);
        assert!(
            matches!(&alone, Reading::Undecided(t) if t.kept.is_empty()),
            "no witness of the strip was refused: {alone:?}"
        );
        assert!(open > 0, "the strip's search is open");
    }

    /// The meetings [`across_edges`] left undecided on the top face of the
    /// prism over the unit square's corners as `at` places them, with the
    /// escalations they left.
    fn left_open<T: Decide + crate::props::AtRestPolicy>(
        at: impl Fn(f64, f64) -> (T, T),
    ) -> (usize, usize) {
        let (tol, mut body) = (Tol::witness(), Body::<T>::new());
        let ops = crate::test_support_fixtures::prism_ops(
            &mut body,
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            (0.0, 0.5),
            |x, y, z| {
                let (x, y) = at(x, y);
                Point3::new(x, y, T::from_f64(z))
            },
            crate::test_support_fixtures::FaceGeometry::Certified,
            tol,
        );
        let (top, band) = (ops.seed.face, Band::linear(tol).unwrap());
        // The cap's normal as a sweep states it, exact; the fixture's is fitted
        // to the corners.
        let normal = Vec3::unit_z().map(T::from_f64);
        let log = geom_core::k_stats::Bracket::open();
        let candidates = across_edges(&body, top, normal, band).unwrap();
        let open = candidates.filter(Option::is_none).count();
        (open, log.finish().escalations.len())
    }

    /// [`left_open`] over the parameter `[-1e-3, 1e-3]`.
    fn left_open_over(
        at: impl Fn(
            geom_core::Sym<geom_core::Interval>,
            f64,
            f64,
        ) -> [geom_core::Sym<geom_core::Interval>; 2],
    ) -> (usize, usize) {
        use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 8,
        };
        geom_core::sym::with_session(budget, || {
            let p = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("across_edges")),
                Interval::from_bounds(-1e-3, 1e-3),
                -1e-3,
                1e-3,
            );
            left_open(|x, y| {
                let [x, y] = at(p, x, y);
                (x, y)
            })
        })
        .0
    }

    fn leaning<T: Decide>(p: T, x: f64, y: f64) -> [T; 2] {
        let lean = if x == 1.0 && y == 1.0 { p } else { T::zero() };
        [T::from_f64(x) + lean, T::from_f64(y)]
    }

    fn turned<T: Decide>(p: T, x: f64, y: f64) -> [T; 2] {
        let (x, y) = (T::from_f64(x), T::from_f64(y));
        [x * p.cos() - y * p.sin(), x * p.sin() + y * p.cos()]
    }

    /// **A meeting that only a box leaves without a length is left open, not
    /// passed as parallel.** The quadrilateral `(0,0) (1,0) (1+p,1) (0,1)`:
    /// the line in from its first side runs along its second at `p = 0`
    /// alone. At a point there it proposes nothing and is decided; over a box
    /// about it the search says that it was left open.
    #[test]
    fn a_line_that_may_be_parallel_over_a_box_is_left_open() {
        for p in [0.0, 1e-3] {
            let at = |x, y| leaning(p, x, y).into();
            assert_eq!(left_open::<f64>(at), (0, 0), "decided at the point {p}");
        }
        let (open, escalated) = left_open_over(leaning);
        assert!(
            open > 0 && escalated >= open,
            "{open} open, {escalated} said"
        );
    }

    /// **A line that runs along the other edge at every member is decided**,
    /// though the sine between them is an identity's zero and no point: the
    /// square turned by the box's angle.
    #[test]
    fn a_line_parallel_at_every_member_proposes_nothing() {
        assert_eq!(left_open_over(turned), (0, 0));
    }

    /// **A candidate in band of a loop is passed for one that certifies**:
    /// the disc's rim stands in band of the top face's first corner triple's
    /// centroid. The face's witness is a later candidate. Where any point of
    /// the face serves alike, nothing of the first is left undecided; where
    /// the point may matter, it is.
    #[test]
    fn a_candidate_in_band_is_passed_for_one_that_certifies() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, top, _, middle) = planted();
        let corners = &face_loop_points(&body, top).unwrap()[0];
        let first = triple_centroid(corners[0], corners[1], corners[2]);
        let gap = 0.5 * (band.zero() + band.escalate());
        let center = first + (middle - first).normalize() * (0.2 + gap);
        let (body, top, _, _) = planted_at(center);
        let normal = face_plane(&body, top).unwrap().normal;
        for (read, open) in [(PointRead::Alike, false), (PointRead::Itself, true)] {
            let log = geom_core::k_stats::Bracket::open();
            let q = face_interior_point(&body, top, normal, read, band).unwrap();
            let log = log.finish();
            let q = at(q).expect("a later candidate certifies");
            assert!((q - first).norm() > 0.1, "{q:?} is the first candidate");
            assert_eq!(!log.escalations.is_empty(), open, "{:?}", log.escalations);
        }
    }
}
