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
//!    inside the face;
//! 4. one point of each curved face's relative interior: the first
//!    candidate the face's own containment certifies strictly inside it
//!    ([`curved_offer`]).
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
//! of each end face does not. Half a ball against the other half reaches
//! the fourth: its flat face, its rim and its poles lie on the other half,
//! and the inside of its round face does not.
//!
//! The fourth rung is read where no other answers, and it can only add a
//! side. A refusal about one of its points is left beside the reading, as
//! an unread candidate is, and is not one of the [`Tally`]'s: a complex
//! whose every other witness lies on the probed surface is still that.

use geom_core::UnitVec3;
use geom_core::k_stats::{
    self, Answered, AttemptEnd, CandidateRead, SearchSite, ask, asked_bare, mark_search,
    read_candidate,
};
use geom_core::{Band, Decide, Margin, Point3, Sign, SizedPass, Tol, Vec3};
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
        /// A shell's witness lies on another shell, asked of every shell it is
        /// probed against together.
        OnShell,
        /// A shell's witness, on no other, lies inside another.
        InsideShell,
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

/// The point a cell offers the ladder, and what looking for it left.
#[derive(Debug)]
pub(crate) struct Offered<T: geom_core::Real> {
    /// `None` where it offers none.
    pub(crate) at: Option<Point3<T>>,
    /// What was left undecided ahead of it, or of the search's end.
    pub(crate) left: Left,
}

/// **What a search for a face's point left undecided**, said by the search
/// itself, since not every such refusal leaves an escalation
/// ([`certified_in_face`]). Of several, the greatest: one refusal that the
/// record does not show is not made good by others that it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Left {
    /// Nothing: each point tried is in the face or not.
    Nothing,
    /// Points refused on a margin, each of which left its escalation. Whether a
    /// member decides one is what the escalations say
    /// ([`geom_core::Indeterminate::terminal_sliver`]).
    InBand,
    /// A point refused on no margin, of which the record says nothing.
    Unshown,
}

/// One rung of the witness ladder: a cell whose witness is read.
#[derive(Clone, Copy)]
enum Cell {
    Vertex(HalfEdgeKey),
    Edge(HalfEdgeKey),
    /// A planar face; a curved one offers nothing here.
    Face(FaceKey),
    /// A curved face; a planar one offers nothing here.
    Curved(FaceKey),
}

impl Cell {
    /// Its rung in the ladder's ascending dimension (module docs): a
    /// vertex before an edge before a face, and a planar face before a
    /// curved one.
    fn rung(&self) -> usize {
        match self {
            Self::Vertex(_) => 0,
            Self::Edge(_) => 1,
            Self::Face(_) => 2,
            Self::Curved(_) => 3,
        }
    }
}

/// Which rungs of the ladder a reader climbs (module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rungs {
    /// Every rung.
    All,
    /// The first three, with no point inside a curved face: for a reader
    /// that has another reading to try ahead of the fourth.
    BelowCurved,
    /// The fourth alone, by that reader, where nothing else answered.
    CurvedAlone,
}

/// The cells of the complex `faces` on `rungs` in ladder order (module
/// docs), and the reader of each cell's witness: none for a cell already read.
#[allow(clippy::type_complexity)]
fn cells<'a, T: crate::props::AtRestPolicy>(
    body: &'a Body<T>,
    faces: &'a [FaceKey],
    rungs: Rungs,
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
    let mut completed = None;
    let witness = move |cell: Cell| -> Result<Offered<T>, LadderRefusal> {
        let at = match cell {
            Cell::Vertex(he) => {
                let v = half(he).start;
                let new = seen_vertex.insert(v, ()).is_none();
                new.then(|| body.resolve_vertex_point(v, Proven))
            }
            Cell::Edge(he) => {
                let e = half(he).edge;
                let new = seen_edge.insert(e, ()).is_none();
                let curve = new.then(|| witnessed_curve(body, e)).flatten();
                curve.map(|curve| curve.mid_point())
            }
            Cell::Face(face) => return planar_interior_point(body, face, band),
            Cell::Curved(face) => return curved_offer(body, face, (faces, &mut completed), band),
        };
        Ok(Offered {
            at,
            left: Left::Nothing,
        })
    };
    let cells = (halves.iter().map(|&he| Cell::Vertex(he)))
        .chain(halves.iter().map(|&he| Cell::Edge(he)))
        .chain(faces.iter().map(|&f| Cell::Face(f)))
        .chain(faces.iter().map(|&f| Cell::Curved(f)))
        .filter(|cell| match rungs {
            Rungs::All => true,
            Rungs::BelowCurved => !matches!(cell, Cell::Curved(_)),
            Rungs::CurvedAlone => matches!(cell, Cell::Curved(_)),
        })
        .collect();
    Ok((cells, witness))
}

/// One witness as a rung: a decisive side answers, one on a probed
/// surface passes, an inconclusive reading is kept, and a refusal about
/// the complex or the probed surface aborts. `on_boundary` and
/// `in_band` count the witnesses read on a surface and in band.
fn witness_rung<T: Decide, S, K, E>(
    q: Point3<T>,
    probe: &mut impl FnMut(Point3<T>) -> Result<Witness<S, K>, E>,
    (on_boundary, in_band): (&mut usize, &mut usize),
) -> Rung<Result<S, E>, K> {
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

/// The points tried for a face's interior, under [`Route::Dropped`].
const FACE_POINTS: SearchSite = SearchSite::new(
    "face_points",
    "the points tried inside the faces of a complex",
);

/// **What a reader of [`ladder`] leaves on the record.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// The reader asks its ladder as one question, whose record is the side
    /// ([`geom_core::k_stats::asked`]). So nothing may be left open by what
    /// the side does not rest on: where a face's point reads one, that goes
    /// for whatever the search for the point left undecided.
    Dropped,
    /// Each reading stays, in order.
    Kept,
}

/// **The witness ladder** over the cell complex `faces` of `body`
/// (module docs), climbed over `rungs`: each witness is handed to `probe`, and the first
/// decisive one is the reading. It is the ladder
/// ([`climb_evidence`]) whose answer is a side, and which a refusal that
/// propagates aborts ([`Rung::Aborts`]). One decisive witness names
/// every side under the premise that the complex crosses no probed
/// surface (module docs), so a witness set aside ahead of it is
/// superseded in the record ([`Answering::Any`]); ahead of an abort it
/// stays live. A witness is found inside its rung, so the readings that
/// find it (a face's interior point) are recorded in rung order with the
/// probe's. A question for which that premise is the thing checked
/// reads [`ladder_agreeing`] instead.
///
/// **What the search for a face's point left undecided**, under
/// [`Route::Dropped`], goes with the point's own reading. The premise is
/// about the points off the probed surfaces: where the point given reads a
/// side, any other of the face could only have read the same one, and the
/// search is superseded. Where it lies on a surface, or none is given, a
/// point left undecided might have read a side, so the face is a rung set
/// aside ([`Rung::Unsettled`]): superseded by a later side, and live where
/// none answers. No witness was refused there, so it is in no [`Tally`]: its
/// escalation says it, or, where the search ran out on no margin, a candidate
/// left unread ([`CandidateRead::Unread`]), which the reader door keeps beside
/// its answer. A drive splits a leaf that leaves one unread, whatever its
/// witness left.
///
/// # Errors
///
/// `probe`'s refusal, verbatim; the ladder's own ([`LadderRefusal`])
/// where the complex does not walk or a face's interior candidate
/// refuses other than in band.
pub(crate) fn ladder<T: crate::props::AtRestPolicy, S, E: From<LadderRefusal>>(
    body: &Body<T>,
    faces: &[FaceKey],
    (rungs, route): (Rungs, Route),
    band: Band,
    probe: impl FnMut(Point3<T>) -> Result<Witness<S>, E>,
) -> Result<Reading<S>, E> {
    let (cells, witness) = cells(body, faces, rungs, band).map_err(E::from)?;
    climb_cells(cells, witness, route, probe)
}

/// [`ladder`] over `cells`, each offering what `witness` reads of it.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: the search for a face's point decides nothing once that point has read a side, and stands whole where it has not"
)]
fn climb_cells<T: Decide, S, E: From<LadderRefusal>>(
    cells: Vec<Cell>,
    mut witness: impl FnMut(Cell) -> Result<Offered<T>, LadderRefusal>,
    route: Route,
    mut probe: impl FnMut(Point3<T>) -> Result<Witness<S>, E>,
) -> Result<Reading<S>, E> {
    let (mut on_boundary, mut in_band, mut unread) = (0, 0, false);
    // any-climb: pin — a_cylinder_wall_turned_off_the_ruling_is_no_tangency
    let climbed = climb_evidence(Answering::Any, cells, |cell| {
        let (point, search) = k_stats::detached(|| witness(cell));
        let left = match &point {
            Ok(offered) if route == Route::Dropped => offered.left,
            _ => Left::Nothing,
        };
        let (rung, read) = k_stats::detached(|| match point {
            Ok(Offered { at: Some(q), .. }) => {
                witness_rung(q, &mut probe, (&mut on_boundary, &mut in_band)).map_kept(Some)
            }
            Ok(Offered { at: None, .. }) => Rung::Passes,
            Err(refusal) => Rung::Aborts(Err(E::from(refusal))),
        });
        if left != Left::Nothing && matches!(rung, Rung::Answers(Ok(_))) {
            k_stats::splice_superseded(search);
        } else {
            k_stats::splice(search);
        }
        k_stats::splice(read);
        match rung {
            // A curved face's point only adds a side (module docs).
            Rung::Blocked(_) | Rung::InBand(_) if matches!(cell, Cell::Curved(_)) => {
                unread |= route == Route::Dropped;
                Rung::Unsettled(None)
            }
            // `None`: no witness was refused, so whatever the search left ranks
            // after one that was.
            Rung::Passes if left != Left::Nothing => {
                unread |= left == Left::Unshown;
                Rung::Unsettled(None)
            }
            rung => rung,
        }
    });
    let ranked = match climbed {
        Ok((_, answer)) => return answer.map(Reading::Side),
        Err(kept) => kept.ranked(),
    };
    if unread {
        // Left undecided on no margin: named, so that the record says that
        // the question was not answered of every point.
        mark_search(FACE_POINTS);
        read_candidate(FACE_POINTS, [0, 0], || (CandidateRead::Unread, ()));
    }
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
/// **The search for a face's point is a rung of its own**, ahead of its
/// point's: one that left a point undecided is kept, whatever the point after
/// it reads, since the point left might read the other side. So over a box no
/// other witness answers past it, unless each point left is in band at every
/// member, which then leaves it too; and at a point any that decides does
/// ([`geom_core::ladder::climb_agreeing`]).
///
/// # Errors
///
/// As [`ladder`]: a refusal about the complex or the probed surface
/// stops the reading.
pub(crate) fn ladder_agreeing<T: crate::props::AtRestPolicy, S, E: From<LadderRefusal>>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
    probe: impl FnMut(Point3<T>) -> Result<Witness<S>, E>,
    agree: impl Fn(&S, &S) -> bool,
) -> Result<Agreed<S>, E> {
    let (cells, witness) = cells(body, faces, Rungs::All, band).map_err(E::from)?;
    agree_cells(cells, witness, probe, agree)
}

/// A witness's two rungs in [`ladder_agreeing`].
enum Step<T: geom_core::Real> {
    /// What the search for the cell's point left, or its refusal.
    Searched(Result<Left, LadderRefusal>),
    /// The point it offered, to be probed.
    Read(Option<Point3<T>>),
}

/// [`ladder_agreeing`] over `cells`, each offering what `witness` reads of it.
fn agree_cells<T: Decide, S, E: From<LadderRefusal>>(
    cells: Vec<Cell>,
    mut witness: impl FnMut(Cell) -> Result<Offered<T>, LadderRefusal>,
    mut probe: impl FnMut(Point3<T>) -> Result<Witness<S>, E>,
    agree: impl Fn(&S, &S) -> bool,
) -> Result<Agreed<S>, E> {
    // One rung at a time, in ascending dimension (module docs). A rung
    // whose witnesses place decisively answers, and the next is never
    // read: every one of a rung's witnesses is read (`climb_agreeing`
    // does not stop at the first), so a crossing a rung can see is a
    // disagreement within it, and a crossing it cannot — a face poking
    // across between vertices all on one side — is a higher cell's,
    // whose own check reads it (the census's, as a loop's edge crossing
    // between agreeing vertices is in [`crate::one_region`]). At a point the
    // next rung is read only where this one placed nothing, which keeps a
    // valid body from probing every edge midpoint and face interior once its
    // vertices agree. Over a box it is read too where one witness left this
    // rung open, which is on the record and splits the leaf.
    let mut by_rung: [Vec<Cell>; 4] = [const { Vec::new() }; 4];
    for cell in cells {
        by_rung[cell.rung()].push(cell);
    }
    for rung in by_rung {
        // Found as its first rung is asked for, so that the search's readings
        // are that rung's.
        let steps = rung.into_iter().flat_map(|cell| match witness(cell) {
            Ok(Offered { at, left }) => [Step::Searched(Ok(left)), Step::Read(at)],
            Err(refusal) => [Step::Searched(Err(refusal)), Step::Read(None)],
        });
        // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
        let climbed = geom_core::ladder::climb_agreeing::<T, _, _, _>(
            steps,
            |step| match step {
                // `None`: no witness was refused.
                Step::Searched(Ok(Left::InBand)) => Rung::InBand(None),
                Step::Searched(Ok(Left::Unshown)) => Rung::Unsettled(None),
                Step::Searched(Ok(Left::Nothing)) | Step::Read(None) => Rung::Passes,
                Step::Searched(Err(refusal)) => Rung::Aborts(Err(E::from(refusal))),
                Step::Read(Some(q)) => witness_rung(q, &mut probe, (&mut 0, &mut 0)).map_kept(Some),
            },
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
/// outward plane, with what the search for it left. No point for a curved
/// face, which offers none, and for a planar face no candidate of which
/// certifies.
///
/// # Errors
///
/// [`LadderRefusal`] where the face does not walk or its in-face walk
/// refuses other than in band.
pub(crate) fn planar_interior_point<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Offered<T>, LadderRefusal> {
    match face_plane(body, face) {
        Some(geom_brep::PlaneDesc { normal, .. }) => face_interior_point(body, face, normal, band),
        None => Ok(Offered {
            at: None,
            left: Left::Nothing,
        }),
    }
}

/// **A point certified strictly inside curved `face`** (module docs, rung
/// 4), on its carrier. A plane offers none.
///
/// On a spline face the candidates are a grid over its chart
/// ([`crate::spline_region::point_inside`]). On any other each edge offers,
/// from its midpoint `m`, the feet on the carrier of the points `m + s·w`,
/// `w` the tangent into the face there ([`inward`]). `s` starts at the
/// farthest any corner or edge midpoint of the face stands from `m` and
/// halves down to the band's escalation, short of which nothing is clear of
/// the edge; every edge is asked at one length before any is at the next.
/// So a face as wide as `w` at some edge's middle has a step that falls
/// inside it, whatever its shape elsewhere. Each is a hint, and
/// [`crate::curved_face_containment`] is what certifies one.
///
/// **In the middle of an operation a spline face may hold edges with no
/// chart image yet**, and its trim is not read without them. It is then
/// read on a copy of the body with the images of the complex's spline
/// `faces` filled in, taken once for all of them, in `completed`
/// ([`crate::pcurves::completed_copy`]).
///
/// It offers none for a face with no edge, for a carrier with no foot (a
/// torus that meets itself), and for a face narrower than its candidates
/// find; a caller reads that as no claim.
///
/// # Errors
///
/// [`LadderRefusal::Desync`] where the face does not walk. A containment
/// that refuses, whether of the one point or of the face, leaves the search
/// open and no more: this rung only adds a side.
fn curved_offer<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    (faces, completed): (&[FaceKey], &mut Option<Body<T>>),
    band: Band,
) -> Result<Offered<T>, LadderRefusal> {
    let none = Offered {
        at: None,
        left: Left::Nothing,
    };
    let view = body.face(face).ok_or(LadderRefusal::Desync {
        face,
        what: "face no longer resolves",
    })?;
    let Ok(surface) = view.surface() else {
        return Ok(none);
    };
    if matches!(surface, geom::Surface::Plane { .. }) {
        return Ok(none);
    }
    if surface.spline_chart().is_some() {
        let inside = |body: &Body<T>| crate::spline_region::point_inside(body, face, band);
        let found = inside(body).or_else(|| {
            inside(completed.get_or_insert_with(|| {
                let splines: Vec<FaceKey> = (faces.iter().copied())
                    .filter(|&f| {
                        let surface = body.face(f).and_then(|view| view.surface().ok());
                        surface.is_some_and(|s| s.spline_chart().is_some())
                    })
                    .collect();
                crate::pcurves::completed_copy(body, &splines, band)
            }))
        });
        let (at, open) = found.unwrap_or((None, true));
        let left = if open { Left::Unshown } else { Left::Nothing };
        return Ok(Offered { at, left });
    }
    let sense = view.record().sense;
    let mut marks: Vec<Point3<T>> = face_loop_points(body, face)?.concat();
    let mut lines: Vec<geom::Line<T>> = Vec::new();
    for he in face_loops(body, face)?.into_iter().flatten() {
        let e = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let Some(curve) = witnessed_curve(body, e) else {
            continue;
        };
        let m = curve.mid_point();
        marks.push(m);
        let plus = proven(&body.edges, e, EntityId::Edge).he_plus == he;
        let (t0, t1) = curve.params();
        let t = curve.carrier().deriv(geom::mid_param(t0, t1));
        let normal = crate::face_normal::surface_outward_normal(surface, m, sense).vec();
        let dir = UnitVec3::along(inward(normal, if plus { t } else { -t }));
        if [dir.get().x, dir.get().y, dir.get().z]
            .iter()
            .all(|c| !c.is_poison())
        {
            lines.push(geom::Line { origin: m, dir });
        }
    }
    let far = |m: Point3<T>| {
        marks
            .iter()
            .map(|&p| (p - m).norm().value_channel())
            .fold(0.0, f64::max)
    };
    let mut steps: Vec<(geom::Line<T>, f64)> = lines
        .into_iter()
        .map(|line| (line, far(line.origin)))
        .collect();
    let mut left = Left::Nothing;
    loop {
        steps.retain(|&(_, s)| s.is_finite() && s > band.escalate());
        if steps.is_empty() {
            return Ok(Offered { at: None, left });
        }
        for (line, s) in &mut steps {
            let ahead = line.origin + line.dir.get() * step_ahead(*s);
            *s *= 0.5;
            let Some(near) = geom_brep::curve_face::carrier_distance::foot(surface, ahead) else {
                continue;
            };
            let q = near.foot;
            // A containment that refuses is held as undecided.
            match crate::contain::curved_face_containment(body, face, q, band) {
                Ok(Some(crate::contain::FaceContainment::In)) => {
                    return Ok(Offered { at: Some(q), left });
                }
                Ok(Some(_)) => {}
                Ok(None) | Err(_) => left = Left::Unshown,
            }
        }
    }
}

/// A step length that [`curved_offer`] chose, at the scalar it is taken in.
fn step_ahead<T: Decide>(s: f64) -> T {
    T::from_place(s)
}

/// The first candidate strictly inside planar `face` (module docs,
/// rung 3): each consecutive vertex triple's centroid, then the
/// midpoint of each pair of the face's vertices, over its outer loop
/// and every ring, then the points across its edges ([`across_edges`]).
/// No point when no candidate certifies. Whether one ahead of the answer was
/// left undecided is said beside it ([`Offered`]): another point of the face
/// might have been the one read, and [`ladder`] says when that is no matter.
fn face_interior_point<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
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
    let mut left = Left::Nothing;
    for q in triples.chain(chords) {
        // question-mark: not-a-search — face_interior_point's reads carry only refusals of the
        // whole query (certified_in_face hands back every inconclusive refusal as undecided, and
        // the face walks' Desync aborts).
        match certified_in_face(body, face, normal, q, band)? {
            Ok(true) => return Ok(Offered { at: Some(q), left }),
            Ok(false) => {}
            Err(refused) => left = left.max(refused),
        }
    }
    let across = across_edges(body, face, normal, band)?;
    left = left.max(across.left);
    for q in across.points {
        // question-mark: not-a-search — face_interior_point's reads carry only refusals of the
        // whole query (certified_in_face hands back every inconclusive refusal as undecided, and
        // the face walks' Desync aborts).
        match certified_in_face(body, face, normal, q, band)? {
            Ok(true) => return Ok(Offered { at: Some(q), left }),
            Ok(false) => {}
            Err(refused) => left = left.max(refused),
        }
    }
    Ok(Offered { at: None, left })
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

/// The points [`across_edges`] proposes.
struct Across<T: geom_core::Real> {
    points: Vec<Point3<T>>,
    /// What of its meetings was left undecided.
    left: Left,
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
/// may refuse. A meeting decided not beyond the band proposes nothing, and
/// one undecided leaves the search open.
///
/// **A line that runs along the other edge proposes nothing**, which is
/// decided of the sine between them (`StandsRead::AcrossParallel`, over the
/// other edge's length) before the meeting that divides by it is read. It is
/// asked at every scalar, so that every member of a box passes the lines that
/// the box does. In a face that slides or turns the sine of two square sides
/// is an identity's zero: the decision hears it, and the quotient does not. A
/// sine left undecided leaves the search open.
///
/// An edge with no direction at its midpoint offers no line: a direction is
/// poison where its length is exactly zero, and one whose length reaches zero
/// over a box is unbounded, and so is left undecided.
///
/// Spiric and spline carriers yield no meetings, so a face whose nearest
/// boundary along every such line is one of them offers none; so does an
/// edge with no certified carrier.
fn across_edges<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    band: Band,
) -> Result<Across<T>, LadderRefusal> {
    // Each carrier, and how far its edge's ends stand apart.
    let mut carriers: Vec<(&geom::Curve3<T>, geom_core::Lever<T>)> = Vec::new();
    let mut inward_lines: Vec<geom::Line<T>> = Vec::new();
    for he in face_loops(body, face)?.into_iter().flatten() {
        let e = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let Some(curve) = witnessed_curve(body, e) else {
            continue;
        };
        let plus = proven(&body.edges, e, EntityId::Edge).he_plus == he;
        let (t0, t1) = curve.params();
        let ends = [t0, t1].map(|t| curve.carrier().eval(t));
        // cover-reader: examines — a longer reach reads fewer lines as parallel,
        // and a line not so read is read by its meeting.
        let reach = crate::cover::point_reach(ends[0], ends[1]);
        carriers.push((curve.carrier(), reach));
        let t = curve.carrier().deriv(geom::mid_param(t0, t1));
        let w = UnitVec3::along(inward(normal, if plus { t } else { -t }));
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
    let mut out = Across {
        points: Vec::new(),
        left: Left::Nothing,
    };
    // Each reading stays on the record, undecided or not: what is proposed
    // rests on it.
    let shown = |test: k_stats::OneSided| {
        let sign = test.prunes(SizedPass::AnySign);
        let _on_record = test.rests();
        sign
    };
    for &line @ geom::Line { origin: m, dir: w } in &inward_lines {
        for &(c, reach) in &carriers {
            if let Some(sine) = line_sine(c, normal, w) {
                let sine = Margin::levered(sine, reach);
                let why = "a proof: on the record either way, and a line not shown to cross proposes no point";
                match shown(k_stats::one_sided(
                    StandsRead::AcrossParallel,
                    sine,
                    band,
                    why,
                )) {
                    Some(Sign::Zero) => continue,
                    Some(_) => {}
                    None => out.left = out.left.max(Left::InBand),
                }
            }
            for s in line_meetings(c, normal, line) {
                // Of a line decided to cross, a meeting that is no number is the
                // box's width: a member may have it.
                if !geom_core::is_finite_length(s) {
                    out.left = Left::Unshown;
                    continue;
                }
                match shown(past_the_edge(s, band)) {
                    Some(Sign::Positive) => out.points.push(m + w.get() * (s * half)),
                    Some(Sign::Zero | Sign::Negative) => {}
                    None => out.left = out.left.max(Left::InBand),
                }
            }
        }
    }
    Ok(out)
}

/// Whether a meeting `s` metres along an inward line is past the band. A zero,
/// such as an edge's own carrier at its midpoint, says nothing, so at `Sym` no
/// proof of one is asked ([`Margin::zero_as_read`]). An undecided one leaves
/// the search open, and is asked in full.
fn past_the_edge<T: Decide>(s: T, band: Band) -> k_stats::OneSided {
    k_stats::one_sided(
        StandsRead::AcrossMeeting,
        Margin::of(s).zero_as_read(),
        band,
        "a proof: on the record either way, and a line not shown past the band proposes no point",
    )
}

/// The sine between the unit `w`, in the plane normal to `normal`, and the
/// carrier `c` where it is a line, which [`line_meetings`] divides by; `None`
/// for any other, whose meetings divide by no sine.
fn line_sine<T: Decide>(c: &geom::Curve3<T>, normal: Vec3<T>, w: UnitVec3<T>) -> Option<T> {
    let geom::Curve3::Line(line) = c else {
        return None;
    };
    Some(w.get().cross(line.dir.get()).dot(normal))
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

/// Whether [`point_in_face`] certifies `p` strictly inside planar `face`:
/// `false` outside it or on a loop, and what is left ([`Left`]) where it
/// refuses about the one point ([`PointInSolidError::inconclusive`]). Any other
/// refusal is an error.
///
/// **Each such refusal is undecided and none is a limit of every scalar**,
/// whether or not it leaves an escalation. The walk has a reading for every
/// kind of edge. It refuses in band; where the pieces of a spiric or spline
/// edge ran out before they placed `p`
/// ([`PointInSolidError::EdgeCarrierUnsupported`]); and where no ray settled
/// (`RayExhausted`), an edge's piece unsettled at its depth among the grazes.
/// The last two leave no escalation ([`Left::Unshown`]), and a member of a box
/// may settle what the box ran out on.
fn certified_in_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    p: Point3<T>,
    band: Band,
) -> Result<Result<bool, Left>, LadderRefusal> {
    use crate::containment::PointInLoopError;
    match point_in_face(body, face, normal, p, band) {
        Ok(verdict) => Ok(Ok(verdict == Some(true))),
        Err(
            PointInSolidError::Escalated { .. }
            | PointInSolidError::Loop(PointInLoopError::Escalated { .. }),
        ) => Ok(Err(Left::InBand)),
        Err(e) if e.inconclusive() => Ok(Err(Left::Unshown)),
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
    // Not one question: its caller's record holds each reading.
    match ladder(
        sel.body(),
        sel.faces(),
        (Rungs::All, Route::Kept),
        band,
        probe,
    ) {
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
///
/// First one question, [`StandsRead::OnShell`]: whether the witness lies on any
/// of them, which is all that a witness on one says. A witness on one over a
/// box is on it at every member, whatever another shell left undecided. Then,
/// where it lies on none, every shell is read, and each that encloses it is a
/// question of its own, [`StandsRead::InsideShell`], under that shell's name in
/// the search.
fn insides_at<T: Decide + crate::props::AtRestPolicy>(
    i: usize,
    reads: &[ShellRead<'_, T>],
    may_enclose: &dyn Fn(usize) -> bool,
    q: Point3<T>,
    band: Band,
    tol: Tol,
) -> Result<Witness<Vec<bool>>, PointInSolidError> {
    let probed = (reads.iter().enumerate()).filter(|&(t, _)| t != i && may_enclose(t));
    let mut sides = vec![None; reads.len()];
    // On any shell probed, the witness says nothing about nesting,
    // whatever another shell read ([`climb_evidence`],
    // [`Answering::Any`]: a theorem). A shell read in band or at a limit
    // is kept, and the witness is that reading only where it lies on no
    // shell; a refusal about more than the point aborts.
    let on = || {
        // `Witness` read the other way up from the witness ladder's table
        // (`witness_rung`): here `On` answers and a side passes.
        // any-climb: pin — a_witness_on_a_shell_answers_past_one_in_band
        let on = climb_evidence(Answering::Any, probed.clone(), |(t, other)| {
            // Read inside its own name, which then says whether it was left
            // undecided on a margin or on none.
            read_candidate(SHELL_ENCLOSERS, [i, t], || {
                match Witness::of(point_in_solid_faces(&other.sel, q, band, tol)) {
                    Ok(Witness::Side(side)) => {
                        sides[t] = Some(side);
                        (CandidateRead::Clear, Rung::Passes)
                    }
                    Ok(Witness::On) => (CandidateRead::Stands, Rung::Answers(Ok(()))),
                    Ok(Witness::Blocked(e)) => (CandidateRead::Unread, Rung::Blocked(e)),
                    Ok(Witness::InBand(e)) => (CandidateRead::Unread, Rung::InBand(e)),
                    Err(e) => (CandidateRead::Unread, Rung::Aborts(Err(e))),
                }
            })
        });
        match on {
            Ok((_, on)) => on.map(|()| true).map_err(Err),
            Err(kept) => match kept.ranked() {
                Ranked::Neither => Ok(false),
                Ranked::Blocked(e) => Err(Ok(Witness::Blocked(e))),
                Ranked::InBand(e) => Err(Ok(Witness::InBand(e))),
                Ranked::Unsettled(_) | Ranked::Capped(_) => {
                    unreachable!("a shell's rung is kept blocked or in band alone")
                }
            },
        }
        .map(Answered::<bool, ()>::bare)
    };
    match ask(StandsRead::OnShell, on, |_| AttemptEnd::Unread) {
        Ok(Answered { answer: true, .. }) => return Ok(Witness::On),
        Ok(Answered { answer: false, .. }) => {}
        Err(unread) => return unread,
    }
    // Off every shell, and on a side of each. What the question above read of
    // each comes out of it beside its answer, and is put on the record here,
    // shell by shell, before anything goes on from it.
    mark_search(SHELL_ENCLOSERS);
    let mut inside = vec![false; reads.len()];
    for (t, other) in probed {
        let Some(side) = sides[t] else {
            unreachable!("a witness on no shell has a side of every shell probed")
        };
        let outside = match other.role {
            ShellRole::Outer => Strict::Out,
            ShellRole::Void => Strict::In,
        };
        inside[t] = read_candidate(SHELL_ENCLOSERS, [i, t], || {
            let Ok(within) = asked_bare(StandsRead::InsideShell, || {
                Ok::<_, core::convert::Infallible>(side != outside)
            });
            let read = if within {
                CandidateRead::Stands
            } else {
                CandidateRead::Clear
            };
            (read, within)
        });
    }
    Ok(Witness::Side(inside))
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
        let spec = geom_brep::EdgeCurveSpec::arc_of_circle(
            geom_brep::StatedCurve::new(circle),
            0.0,
            core::f64::consts::TAU,
        )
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
        face_interior_point(body, face, normal, band).unwrap().at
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

    /// **What a meeting leaves on the record does not depend on the box's
    /// width**: a disc's inward line from its edge's middle meets the disc's
    /// own rim at zero, which proposes nothing, and again across it. Over a
    /// box of width the zero is proved, since an escalation left there would
    /// have a drive split the box; over none its number says it, and no proof
    /// is asked. Red where the meeting is decided as a bound, and where its
    /// zero is asked for a proof.
    #[test]
    fn a_meeting_leaves_one_record_at_every_width() {
        use geom_core::k_stats::Bracket;
        use geom_core::sym::{ParamSymbol, SymBudget, profile, with_session};
        use geom_core::{Interval, Sign};
        type S = geom_core::Sym<Interval>;
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 32,
        };
        for half in [0.0, 1e-4, 1e-2] {
            let ((signs, escalations, walks), _) = with_session(budget, || {
                let p = |id, x: f64| {
                    let (lo, hi) = (x - half, x + half);
                    S::param_over(ParamSymbol::new(id), Interval::from_bounds(lo, hi), lo, hi)
                };
                let c = geom_core::test_support::fixture::<S>;
                let up = Vec3::new(c(0.0), c(0.0), c(1.0));
                let centre = Point3::new(p(2, 1.0), c(1.0), c(1.0));
                let aside = Vec3::new(c(1.0), c(0.0), c(0.0));
                let rim =
                    geom::Curve3::circle(centre, up, geom_core::Size::fixture(p(1, 0.25)), aside);
                let line = geom::Line {
                    origin: rim.eval(c(0.0)),
                    dir: UnitVec3::along(inward(up, rim.deriv(c(0.0)))),
                };
                let band = Band::linear(Tol::witness()).unwrap();
                let meetings = line_meetings(&rim, up, line);
                profile::start_profile();
                let bracket = Bracket::open();
                for s in meetings {
                    let _on_record = past_the_edge(s, band).rests();
                }
                let left = bracket.finish();
                let signs: Vec<_> = left.verdicts.iter().map(|v| v.sign).collect();
                let walks = profile::take_profile().walk_ledger();
                (signs, left.escalations.len(), walks)
            });
            let mut signs = signs;
            signs.sort_by_key(|s| *s == Sign::Positive);
            assert_eq!(signs, [Sign::Zero, Sign::Positive], "half width {half}");
            assert_eq!(escalations, 0, "half width {half}");
            assert_eq!(walks.is_empty(), half == 0.0, "half width {half}: {walks}");
        }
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
    /// face that answers**, for a reader that asks its ladder as one question.
    /// The first is a strip twelve ε wide, each candidate of which stands in
    /// band of its long edges; the second a wall a metre long. The strip alone
    /// offers no witness, and its escalation is what says so. A reader that
    /// keeps its route keeps what the search left.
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
        let read = |route: Route, faces: &[FaceKey]| {
            let log = geom_core::k_stats::Bracket::open();
            let read = ladder(&body, faces, (Rungs::All, route), band, |q: Point3<f64>| {
                let on = [0.0, 0.25, 0.5].contains(&q.z);
                Ok::<_, PointInSolidError>(if on { Witness::On } else { Witness::Side(()) })
            });
            (read.unwrap(), log.finish().escalations.len())
        };
        let (both, open) = read(Route::Dropped, &[top, wall]);
        assert!(matches!(both, Reading::Side(())), "{both:?}");
        assert_eq!(open, 0, "the wall answers past the strip");
        let (both, open) = read(Route::Kept, &[top, wall]);
        assert!(matches!(both, Reading::Side(())), "{both:?}");
        assert!(open > 0, "the route keeps the strip's search");
        let (alone, open) = read(Route::Dropped, &[top]);
        assert!(
            matches!(&alone, Reading::Undecided(t) if t.kept.is_empty()),
            "no witness of the strip was refused: {alone:?}"
        );
        assert!(open > 0, "the strip's search is open");
    }

    /// **A curved face offers a point of its own inside**: a sphere's cap
    /// below a rim, from one a millimetre deep to all but one, a low wall of
    /// a cylinder, and a spline top. The point is on the face's carrier and past the band from its
    /// edges, by closed form.
    ///
    /// Red where the tangent into the face is turned, on the small caps: no
    /// step out of the rim comes back into one; and where a candidate is
    /// taken unasked, on the low wall.
    #[test]
    fn a_curved_face_offers_a_point_of_its_own_inside() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let offered = |body: &Body<f64>, face| {
            let none = planar_interior_point(body, face, band).unwrap();
            assert!(
                none.at.is_none() && none.left == Left::Nothing,
                "rung 3 passes it"
            );
            let offered = curved_offer(body, face, (&[face], &mut None), band).unwrap();
            offered.at.expect("a point of the face")
        };
        for z in [-0.999, -0.5, 0.0, 0.9, 0.999] {
            let (body, cap) = crate::test_support_fixtures::sphere_cap(z, tol);
            let q = offered(&body, cap);
            let r = (q - Point3::origin()).norm();
            assert!((r - 1.0).abs() < 1e-12, "z = {z}: off the sphere, {r}");
            assert!(q.z < z - band.escalate(), "z = {z}: {q:?} is not below");
        }
        // A wall ten times as long as it is high: a step as long as the
        // wall runs out past its other rim.
        let mut body = Body::<f64>::new();
        let sense = geom_brep::FaceSense::ALONG;
        let (wall, _) = crate::test_support_fixtures::unit_cyl_sheet(
            &mut body,
            None,
            (1.0, 2.0),
            (0.0, 0.1),
            sense,
            tol,
        );
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        let q = offered(&body, wall);
        let (r, u) = (q.x.hypot(q.y), q.y.atan2(q.x));
        assert!((r - 1.0).abs() < 1e-12, "off the cylinder, {r}");
        let (low, high) = (band.escalate(), 0.1 - band.escalate());
        assert!(low < q.z && q.z < high && 1.0 < u && u < 2.0, "{q:?}");
        let net = crate::test_support_fixtures::dome();
        let (body, top) = crate::test_support_fixtures::cube_topped_at(net.clone(), tol);
        let q = offered(&body, top);
        let inside = |c: f64| band.escalate() < c && c < 1.0 - band.escalate();
        assert!(inside(q.x) && inside(q.y), "{q:?} is not over the cube");
        let on_net = (net.eval(q.x, q.y) - q).norm();
        assert!(on_net < 1e-12, "{q:?} is {on_net} off the net");
        let flat = body.faces().map(|(f, _)| f).find(|&f| f != top).unwrap();
        let none = curved_offer(&body, flat, (&[flat], &mut None), band).unwrap();
        assert!(
            none.at.is_none() && none.left == Left::Nothing,
            "a plane's is rung 3's"
        );
    }

    /// **A curved face's point is read last, and only adds a side.** A ball
    /// below a plane against a probe its whole rim lies on: with the flat
    /// face off that surface the round one is never asked; with the flat
    /// face on it the round one names the side; and where that point too is
    /// on it, or is refused, the complex has no side and no refusal to name,
    /// the refused one left on the record as unread.
    ///
    /// Red where curved faces are read ahead of planar ones, and where a
    /// refused point of one is kept as a witness refused.
    #[test]
    fn a_curved_faces_point_is_read_last_and_only_adds_a_side() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (body, cap) = crate::test_support_fixtures::sphere_cap(0.3, tol);
        let flat = body.faces().map(|(f, _)| f).find(|&f| f != cap).unwrap();
        let on_rim = |q: Point3<f64>| {
            let r = q.x.hypot(q.y);
            (q.z - 0.3).abs() < 1e-9 && (r - 0.91_f64.sqrt()).abs() < 1e-9
        };
        let read = |flat_says: fn() -> Witness<char>, round_says: fn() -> Witness<char>| {
            let log = geom_core::k_stats::Bracket::open();
            let mut round = 0;
            let read = ladder(
                &body,
                &[cap, flat],
                (Rungs::All, Route::Dropped),
                band,
                |q| {
                    Ok::<_, PointInSolidError>(if on_rim(q) {
                        Witness::On
                    } else if (q.z - 0.3).abs() < 1e-9 {
                        flat_says()
                    } else {
                        round += 1;
                        round_says()
                    })
                },
            );
            let unread = left_unread(&log.finish());
            (read.unwrap(), round, unread)
        };
        let on = || Witness::On;
        let (said, round, _) = read(|| Witness::Side('f'), || Witness::Side('r'));
        assert!(matches!(said, Reading::Side('f')) && round == 0, "{said:?}");
        let (said, round, unread) = read(on, || Witness::Side('r'));
        assert!(matches!(said, Reading::Side('r')) && round == 1, "{said:?}");
        assert!(!unread);
        let none =
            |said: &Reading<char>| matches!(said, Reading::Undecided(t) if t.kept.is_empty());
        let (said, round, unread) = read(on, on);
        assert!(none(&said) && round == 1 && !unread, "{said:?}");
        let refused: [fn() -> Witness<char>; 2] = [
            || Witness::InBand(PointInSolidError::RayExhausted),
            || Witness::Blocked(PointInSolidError::VolumeUncertified),
        ];
        for refused in refused {
            let (said, round, unread) = read(on, refused);
            assert!(none(&said) && round == 1 && unread, "{said:?}");
        }
    }

    /// Whether a record holds a search's candidate left unread.
    fn left_unread(record: &k_stats::Recorded) -> bool {
        (record.marks.iter()).any(|mark| {
            matches!(
                mark.item,
                k_stats::MarkItem::Named(CandidateRead::Unread, _)
            )
        })
    }

    /// Whether [`climb_cells`] over two faces read a side, and whether its
    /// question answers with nothing left open beside it. The first face's
    /// search is left open on no margin where `open`, and offers no point; the
    /// second offers one, read `then`.
    fn asked(route: Route, open: bool, then: Witness<Strict>) -> (bool, bool) {
        let band = Band::linear(Tol::witness()).unwrap();
        let body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let faces: Vec<FaceKey> = body.faces.keys().collect();
        let mut left = [open, false]
            .map(|open| if open { Left::Unshown } else { Left::Nothing })
            .into_iter();
        let mut then = Some(then);
        let log = geom_core::k_stats::Bracket::open();
        let read = climb_cells::<f64, _, LadderRefusal>(
            faces[..2].iter().map(|&f| Cell::Face(f)).collect(),
            |cell| {
                let Cell::Face(face) = cell else {
                    unreachable!("two faces")
                };
                let offered = planar_interior_point(&body, face, band)?;
                let left = left.next().unwrap();
                let at = offered.at.filter(|_| left == Left::Nothing);
                Ok(Offered { at, left })
            },
            route,
            |_| Ok(then.take().unwrap_or(Witness::On)),
        );
        let record = log.finish();
        assert!(record.escalations.is_empty(), "nothing was in band");
        let unread = left_unread(&record);
        (matches!(read, Ok(Reading::Side(_))), !unread)
    }

    /// **A search left open on no margin is on the record where no side is
    /// read.** Red where the ladder asks whether an escalation is live.
    #[test]
    fn a_search_that_runs_out_with_no_escalation_is_left_open_on_the_record() {
        let dropped = |open, then| asked(Route::Dropped, open, then);
        assert_eq!(dropped(true, Witness::On), (false, false), "left open");
        assert_eq!(dropped(false, Witness::On), (false, true), "every point on");
        let side = Witness::Side(Strict::In);
        assert_eq!(dropped(true, side), (true, true), "a later side is enough");
    }

    /// What a synthetic face offers [`agree_cells`]: a point at some height or
    /// none, what its search left, and how far short of the band's top a reading
    /// stands that the search leaves on the record.
    type Face = (Option<f64>, Left, Option<f64>);

    /// What [`agree_cells`] reads over `faces`, whose side is that of the height,
    /// and what the record holds: a candidate left unread, and escalations.
    fn agreed<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
        faces: &[Face],
    ) -> (Agreed<Sign>, bool, usize) {
        let band = Band::linear(Tol::witness()).unwrap();
        let row = crate::rows::TestRead::RayWalkOn;
        let keys = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let keys = keys.faces.keys().collect::<Vec<_>>();
        let mut offers = faces.iter();
        let log = geom_core::k_stats::Bracket::open();
        let read = agree_cells::<T, _, LadderRefusal>(
            keys[..faces.len()].iter().map(|&f| Cell::Face(f)).collect(),
            |_| {
                let &(at, left, short) = offers.next().unwrap();
                if let Some(short) = short {
                    let gap = T::from_f64(band.escalate() * (1.0 - short));
                    assert!(k_stats::decide(row, Margin::of(gap), band).is_err());
                }
                let at = at.map(|z| Point3::new(T::zero(), T::zero(), T::from_f64(z)));
                Ok(Offered { at, left })
            },
            |q| {
                Ok(Witness::Side(
                    k_stats::decide(row, Margin::of(q.z), band).unwrap(),
                ))
            },
            |a, b| a == b,
        );
        let record = log.finish();
        let unread = left_unread(&record);
        (read.unwrap(), unread, record.escalations.len())
    }

    /// **A search left open on no margin is not answered past over a box**,
    /// whichever face comes first and whether or not the open one goes on to
    /// offer a point: a member may read that point on the other side. The record
    /// names it, or holds the reading in band that stands beside it. At a point
    /// there is no other member, and a face that answers does. Two faces that
    /// differ are a crossing in either case. Red where the ladder drops what a
    /// search left, and where one refused in silence is taken for one in band.
    #[test]
    fn an_agreeing_ladder_keeps_a_face_whose_search_was_left_open() {
        let done = |z| (Some(z), Left::Nothing, None);
        let (up, down) = (done(1.0), done(-1.0));
        for at in [None, Some(1.0)] {
            for short in [None, Some(0.4)] {
                let open = (at, Left::Unshown, short);
                for faces in [[open, up], [up, open]] {
                    let (read, unread, left) = agreed::<geom_core::Interval>(&faces);
                    assert!(matches!(read, Agreed::Undecided), "{faces:?}: {read:?}");
                    assert_eq!((unread, left > 0), (short.is_none(), short.is_some()));
                    let (read, unread, left) = agreed::<f64>(&faces);
                    assert!(matches!(read, Agreed::Side(Sign::Positive)), "{read:?}");
                    assert!(!unread && left == 0, "{faces:?}: nothing at a point");
                }
                let both = [
                    agreed::<f64>(&[up, open, down]).0,
                    agreed::<geom_core::Interval>(&[up, open, down]).0,
                ];
                for read in both {
                    assert!(matches!(read, Agreed::Disagree { .. }), "{read:?}");
                }
            }
        }
        let none = agreed::<f64>(&[(None, Left::Unshown, None)]);
        assert!(matches!(none, (Agreed::Undecided, true, 0)), "{none:?}");
        let none = (None, Left::Nothing, None);
        let (read, unread, _) = agreed::<geom_core::Interval>(&[up, none]);
        assert!(matches!(read, Agreed::Side(Sign::Positive)) && !unread);
    }

    /// **A search each of whose refusals is in band at every member is answered
    /// past**, over a box as at a point, with nothing left: a strip 1.2 of the
    /// band's top wide, whose every vertex and edge lies on the other shell,
    /// beside a wall that reads a side. No smaller box would decide more. Red
    /// where it is kept as one refused in silence is.
    #[test]
    fn a_search_in_band_at_every_member_is_answered_past() {
        fn read<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
            at: impl Fn(f64) -> T,
        ) -> (Agreed<()>, usize) {
            let band = Band::linear(Tol::witness()).unwrap();
            let wide = 1.2 * band.escalate();
            let mut body = Body::new();
            let ops = crate::test_support_fixtures::prism_ops(
                &mut body,
                &[(0.0, 0.0), (1.0, 0.0), (1.0, wide), (0.0, wide)],
                (0.0, 0.5),
                |x, y, z| Point3::new(T::from_f64(x), at(y), T::from_f64(z)),
                crate::test_support_fixtures::FaceGeometry::Certified,
                Tol::witness(),
            );
            let top = ops.seed.face;
            let south = |&f: &FaceKey| {
                let normal = face_plane(&body, f).unwrap().normal;
                let row = crate::rows::TestRead::RayWalkOn;
                f != top
                    && k_stats::decide(row, Margin::of(normal.y), band).unwrap() == Sign::Negative
            };
            let wall = body.faces().map(|(f, _)| f).find(south).unwrap();
            let offered = planar_interior_point(&body, top, band).unwrap();
            assert!(offered.at.is_none() && offered.left == Left::InBand);
            // The two faces' vertices and edges, which come first.
            let mut on = 6 + 7;
            let log = geom_core::k_stats::Bracket::open();
            let probe = |_| {
                let on_the_other = on > 0;
                on = u32::saturating_sub(on, 1);
                let side = if on_the_other {
                    Witness::On
                } else {
                    Witness::Side(())
                };
                Ok::<_, LadderRefusal>(side)
            };
            let read = ladder_agreeing(&body, &[top, wall], band, probe, |(), ()| true);
            (read.unwrap(), log.finish().escalations.len())
        }
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let at_a_point = read::<f64>(|y| y);
        assert!(
            matches!(at_a_point, (Agreed::Side(()), 0)),
            "{at_a_point:?}"
        );
        for half in [0.0, 1e-4 * zero, 1e-2 * zero] {
            let boxed = read(|y| geom_core::Interval::from_bounds(y - half, y + half));
            assert!(matches!(boxed, (Agreed::Side(()), 0)), "{half}: {boxed:?}");
        }
    }

    /// **A real search refused in silence leaves the agreeing ladder open**,
    /// though readings in band stand beside it: a cap whose points tried are
    /// under a spline that outruns its halving, and whose vertices and edges are
    /// on the other shell. Over a box none of what it leaves is final. Under a
    /// shorter spline the search refuses nothing, and what its answers read past
    /// stays as it was. Red where a silent refusal is taken for one in band.
    #[test]
    fn a_cap_whose_search_ran_out_leaves_an_agreeing_ladder_open() {
        use crate::containment::spline_cap_rows::{RUNS_OUT, to_and_fro};
        let band = Band::linear(Tol::witness()).unwrap();
        for (spans, left) in [(10, Left::Nothing), (RUNS_OUT, Left::Unshown)] {
            let (body, face) = to_and_fro::<geom_core::Interval>(spans, false);
            let offered = planar_interior_point(&body, face, band).unwrap();
            assert_eq!(offered.left, left, "{spans}");
            let log = geom_core::k_stats::Bracket::open();
            let on = |_| Ok::<Witness<()>, LadderRefusal>(Witness::On);
            let read = ladder_agreeing(&body, &[face], band, on, |(), ()| true).unwrap();
            assert!(matches!(read, Agreed::Undecided), "{spans}: {read:?}");
            let open = log.finish().escalations;
            let last = open.iter().filter(|e| e.source.terminal_sliver).count();
            let want = if left == Left::Unshown { 0 } else { open.len() };
            assert!(!open.is_empty() && last == want, "{spans}: {last} final");
        }
    }

    /// **What a face's lines leave undecided is part of its search**: a disc of
    /// one vertex has no other candidate. Its radius runs from within the band to
    /// a quarter, so its line meets the far side past the edge by a margin at some
    /// members and in the band at others: the search is open because the members
    /// differ, which no sharper enclosure changes. Red where the search drops what
    /// the lines leave.
    #[test]
    fn a_disc_whose_line_is_left_undecided_leaves_its_search_open() {
        use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
        fn search<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
            radius: T,
            up: Vec3<T>,
        ) -> (usize, Left, Left) {
            let band = Band::linear(Tol::witness()).unwrap();
            let (body, face) = disc(radius);
            let across = across_edges(&body, face, up, band).unwrap();
            let whole = face_interior_point(&body, face, up, band).unwrap();
            assert!(whole.at.is_none() || !across.points.is_empty());
            (across.points.len(), across.left, whole.left)
        }
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 32,
        };
        // The loop runs the way that faces it down `z`.
        let at_a_point = [-Vec3::unit_z(), Vec3::unit_z()].map(|up| search(0.25_f64, up));
        let nothing = Left::Nothing;
        assert_eq!(
            at_a_point,
            [(1, nothing, nothing), (0, nothing, nothing)],
            "from its back the line runs outward"
        );
        let least = 2.0 * Band::linear(Tol::witness()).unwrap().zero();
        geom_core::sym::with_session(budget, || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("disc_radius"));
            let over = Interval::from_bounds(least, 0.25);
            let radius = Sym::param_over(symbol, over, least, 0.25);
            let boxed = [Vec3::unit_z(), -Vec3::unit_z()].map(|up| search(radius, up));
            assert_eq!(boxed, [(0, Left::InBand, Left::InBand); 2]);
        });
    }

    /// A disc of `radius` about the origin in `z = 0`, one vertex on its rim.
    fn disc<T: Decide + crate::props::AtRestPolicy>(radius: T) -> (Body<T>, FaceKey) {
        use crate::euler::{FaceSurface, MefSite};
        let tol = Tol::witness();
        let x = Vec3::unit_x();
        let mut body = Body::new();
        let sense = geom_brep::FaceSense::ALONG;
        let seed = body.mvfs(Point3::origin() + x * radius, sense).unwrap();
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let circle = || {
            let rim = geom::Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(radius),
                x,
            );
            let rim = geom_brep::StatedCurve::new(rim);
            geom_brep::EdgeCurveSpec::arc_of_circle(rim, T::zero(), T::tau()).unwrap()
        };
        let site = MefSite::Lone {
            r#loop: seed.r#loop,
        };
        let surface = FaceSurface::New {
            surface: plane,
            sense,
        };
        let disc = body.mef(site, circle(), surface, tol).unwrap();
        let chart = body.get_face(disc.face).unwrap().surface;
        let described = circle().at_rest_in_chart(chart, false);
        body.set_edge_curve(disc.edge, described, tol).unwrap();
        (body, disc.face)
    }

    /// **A point a spline edge's pieces ran out on is undecided, and nothing
    /// else says so**: under a spline that runs to and fro over one segment
    /// two hundred times, and not under one that does ten times. No smaller box
    /// settles it: it is so at a point, and over a box of any width about it.
    #[test]
    fn a_point_a_spline_edge_ran_out_on_is_undecided_with_no_escalation() {
        use crate::containment::spline_cap_rows::{RUNS_OUT, to_and_fro};
        fn read<T: Decide + crate::props::AtRestPolicy + geom_core::SpanLocate>(
            spans: u32,
            x: T,
        ) -> (Result<bool, Left>, usize) {
            let band = Band::linear(Tol::witness()).unwrap();
            let (body, face) = to_and_fro::<T>(spans, true);
            let at = Point3::new(x, T::zero(), T::zero());
            let log = geom_core::k_stats::Bracket::open();
            let read = certified_in_face(&body, face, -Vec3::unit_z(), at, band).unwrap();
            (read, log.finish().escalations.len())
        }
        assert_eq!(read(10, 0.0), (Ok(false), 0), "placed");
        assert_eq!(read(RUNS_OUT, 0.0), (Err(Left::Unshown), 0));
        let height = 10.0 * Band::linear(Tol::witness()).unwrap().escalate();
        for wide in [0.0, 1e-3, 0.1] {
            let x = geom_core::Interval::from_bounds(-wide * height, wide * height);
            assert_eq!(read(10, x), (Ok(false), 0), "{wide}: placed");
            assert_eq!(read(RUNS_OUT, x), (Err(Left::Unshown), 0), "{wide}");
        }
    }

    /// Whether [`across_edges`] leaves a meeting undecided on the top face of
    /// the prism over the unit square's corners as `at` places them, over the
    /// parameter `[-1e-3, 1e-3]`.
    fn open_over(
        at: impl Fn(
            geom_core::Sym<geom_core::Interval>,
            [f64; 2],
        ) -> [geom_core::Sym<geom_core::Interval>; 2],
    ) -> bool {
        use geom_core::{Interval, ParamSymbol, Real, Sym, SymBudget};
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 8,
        };
        let read = || {
            let p = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("across_edges")),
                Interval::from_bounds(-1e-3, 1e-3),
                -1e-3,
                1e-3,
            );
            let (tol, mut body) = (Tol::witness(), Body::new());
            let ops = crate::test_support_fixtures::prism_ops(
                &mut body,
                &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
                (0.0, 0.5),
                |x, y, z| {
                    let [x, y] = at(p, [x, y]);
                    Point3::new(x, y, Sym::from_f64(z))
                },
                crate::test_support_fixtures::FaceGeometry::Certified,
                tol,
            );
            let normal = Vec3::unit_z();
            let band = Band::linear(tol).unwrap();
            across_edges(&body, ops.seed.face, normal, band)
                .unwrap()
                .left
                != Left::Nothing
        };
        geom_core::sym::with_session(budget, read).0
    }

    /// **A line that runs along another edge at some members alone leaves the
    /// search open, and one that does so at each does not.** In the
    /// quadrilateral `(0,0) (1,0) (1+p,1) (0,1)` the line in from the first
    /// side runs along the second at `p = 0`; in the square that slides by `p`,
    /// or turns by it, each such line does at every `p`. A direction whose
    /// length reaches zero over a box is no poison, so its lines are read too.
    #[test]
    fn a_line_parallel_at_some_members_alone_leaves_the_search_open() {
        use geom_core::{Interval, Real, Sym};
        let f = Sym::<Interval>::from_f64;
        assert!(open_over(|p, [x, y]| [f(x) + p * f(x * y), f(y)]), "leans");
        assert!(!open_over(|_, at| at.map(f)), "still");
        assert!(!open_over(|p, [x, y]| [f(x) + p, f(y)]), "slides");
        assert!(
            !open_over(|p, [x, y]| [
                p.cos() * f(x) - p.sin() * f(y),
                p.sin() * f(x) + p.cos() * f(y),
            ]),
            "turns"
        );
        let reaches_zero = Vec3::new(
            Interval::from_bounds(-1.0, 1.0),
            Interval::zero(),
            Interval::zero(),
        );
        let w = UnitVec3::along(reaches_zero).get();
        assert!([w.x, w.y, w.z].iter().all(|c| !c.is_poison()), "{w:?}");
    }
}

#[cfg(test)]
#[path = "insides_question_rows.rs"]
mod insides_question_rows;
