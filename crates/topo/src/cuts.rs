//! **The straight cuts of a round wall, laid again where a move changes
//! what they meet.**
//!
//! A cut is an edge that both sides of lie on one chart: a cylinder's or a
//! cone's seam, or a ruling that parts two faces of one wall. The author
//! put it at an angle, and an offset keeps it at that angle. The loops it
//! runs between do not keep theirs: a hole grows over a cut that stood
//! clear of it, a cut slides past the corner it ended beside, or off the
//! loop it ended on.
//!
//! **A line of cuts comes off only where the move refuses on it.** The
//! offset door moves the body as it stands, and its own readings of the moved
//! corners and edges find a cut that no longer meets what it met.
//! [`refused_on`] reads which cut a refusal names. So a body whose cuts all
//! meet what they met is moved with every cut on.
//!
//! **One loop for every door** ([`move_past_cuts`]): a door hands it its own
//! move and the translation that move gives a line, and has no taking off or
//! laying of its own.
//!
//! **Lines do not nest.** [`TakenOff::of`] takes the cuts of every line found
//! so far off one clone of the caller's body, the door moves what is left,
//! and [`TakenOff::lay`] lays each line at its own angle between the loops it
//! meets on the moved wall. Where the move refuses on a further line, the
//! clone is dropped and the next takes that one off too. The move in between
//! keeps every key, so between the two calls no key that [`TakenOff`] holds
//! dies. Where two cuts pass each other on a loop, either one off lets the
//! other move, so where the first leaves a corner between two arcs that do not
//! join, the other comes off in its place ([`TakenOff::unjoined`]). While the
//! lines are laid only the parts of a wall change, and each line looks its
//! wall's parts up afresh ([`Walls`]).
//!
//! **The moved wall need not have the faces the wall had.** A hole that grows
//! over a face between two cuts parts it, one that shrinks from between two
//! faces makes them one, and a face can be used up with the cuts beside it.
//! Which old faces a part is of is read once every line is down: off the cuts
//! laid beside it ([`TakenOff::parts_are`]), and then off the places it lies
//! over ([`TakenOff::lies_over`]), as a face can outlive every cut it had.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use geom::{Curve3, Line};
use geom_brep::curve_pair::{Hit, MeetingKind, Span, SpanEnd};
use geom_brep::{EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, MappedCurve};
use geom_core::k_stats::decide;
use geom_core::period::Period;
use geom_core::{Band, Decide, Margin, Point3, Sign, Tol, Vec3};

use crate::EdgeJoin;
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, VertexKey};
use crate::euler::{EulerOpError, FaceSurface, MefSite};
use crate::euler_ring::MekrSite;
use crate::geometry::SurfaceKey;
use crate::live::proven;
use crate::moved_cells::{MovedCells, NewCorner, Trace};
use crate::replace_face::{MayTurnOn, MovedEdgeCause, PassCause, ReplaceFaceError};
use crate::validate::WedgeSide;
use crate::wedge_reach::edge_faces;

geom_core::decisions! {
    /// How a straight cut of a round wall stands to what is on the wall.
    pub enum CutRead {
        /// Two cuts are on one line.
        OneLine,
        /// One place on the line is past another.
        Order,
        /// The cut comes onto the wall where it crosses an edge, or leaves it.
        Enters,
        /// The cut leaves a corner's first bound inward.
        AfterLeaving,
        /// The cut is short of the corner's second bound.
        BeforeArriving,
        /// The corner turns under or over a half turn.
        Turn,
        /// A corner of no turn is straight, or a spike.
        Straight,
        /// A side read at its arm's two bounds disagrees.
        Straddle,
        /// The cut along a bound leaves it to one side.
        Bend,
        /// That side read at its arm's two bounds disagrees.
        BendStraddle,
    }
}

/// Why a cut could not be laid again on the moved wall
/// ([`ReplaceFaceError::CutNotLaid`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutTrouble {
    /// The cut touches an edge of the moved wall, or crosses it so shallowly
    /// that it all but does.
    Touches,
    /// The cut would end so near another corner that the short edge between
    /// them is not certified.
    TooNear,
    /// Two arcs that the cut parted do not run on into each other: a file
    /// states each on a curve of its own.
    ArcsUnjoined,
    /// The cut has a loose end, or runs between two holes of its wall.
    Loose,
    /// The moved wall's edges do not agree where the cut is on it.
    Disagree,
    /// Which side of the cut a hole is on is not read.
    HoleSide,
    /// Which of two loops of the wall is a hole in the other is not read.
    WhichHole,
    /// An edge of the wall has no image in the wall's chart.
    NoImage,
    /// Which of the wall's old faces a part of the moved wall is of is not
    /// read.
    WhichFace,
}

impl CutTrouble {
    /// The refusal as a person reads it, `other` the other size to try.
    pub(crate) fn write(self, f: &mut core::fmt::Formatter<'_>, other: &str) -> core::fmt::Result {
        const CUT: &str = "a straight cut of a round wall, a seam or an edge between two of its \
                           faces,";
        const NOT_YET: &str = geom_core::predicate::NOT_YET_ENDING;
        let turned =
            format!("Recourse: turn that wall so that its cut stands elsewhere, or use a {other}");
        // A wall that does not go all the way round is not turned in its place.
        let drawn = format!("Recourse: draw the wall with that cut elsewhere, or use a {other}");
        match self {
            Self::Touches => write!(
                f,
                "{CUT} touches another edge of the moved wall, or all but touches it. {turned}"
            ),
            Self::TooNear => write!(
                f,
                "{CUT} would end so near another corner of the moved wall that the edge between \
                 them is too short to certify. {turned}"
            ),
            Self::ArcsUnjoined => write!(
                f,
                "{CUT} no longer meets its edge where it did, and that edge is two curves the \
                 kernel does not join. {turned}"
            ),
            Self::Loose => write!(
                f,
                "{CUT} has to be laid again on the moved wall, and it has a loose end, or runs \
                 between two holes. {NOT_YET}"
            ),
            Self::Disagree => write!(
                f,
                "{CUT} has to be laid again on the moved wall, whose edges do not agree where \
                 the cut is on it. {NOT_YET}"
            ),
            Self::HoleSide => write!(
                f,
                "{CUT} has to be laid again on the moved wall, and which side of it a hole is on \
                 is not read. {NOT_YET}"
            ),
            Self::WhichHole => write!(
                f,
                "{CUT} has to be laid again on the moved wall, and which of the wall's loops is \
                 a hole in the other is not read. {NOT_YET}"
            ),
            Self::NoImage => write!(
                f,
                "{CUT} has to be laid again on the moved wall, which has an edge that the kernel \
                 does not draw in the wall's own coordinates. {NOT_YET}"
            ),
            Self::WhichFace => write!(
                f,
                "{CUT} is used up on the moved wall, and which of the faces beside it is left \
                 there is not read. {drawn}"
            ),
        }
    }
}

fn refused<T: geom_core::Real>(face: FaceKey, why: CutTrouble) -> ReplaceFaceError<T> {
    ReplaceFaceError::CutNotLaid { face, why }
}

fn esc<T: geom_core::Real, N: geom_core::decision::Decision>(
    source: geom_core::Escalation<N>,
) -> ReplaceFaceError<T> {
    ReplaceFaceError::Escalated {
        source: source.erased(),
    }
}

/// One cut of a line, as it was.
#[derive(Clone, Copy, Debug)]
struct Piece<T: geom_core::Real> {
    edge: EdgeKey,
    /// Its extent along the line, and the corners there.
    span: (T, T),
    ends: [VertexKey; 2],
    /// The face on the left of the line, looking from outside, and the
    /// one on its right.
    sides: [FaceKey; 2],
    /// Whether the edge runs the line's way.
    forward: bool,
    wrap: bool,
    declared: Option<MappedCurve<T>>,
}

/// The cuts of one line on one chart, in the line's order.
#[derive(Clone, Debug)]
pub(crate) struct CutLine<T: geom_core::Real> {
    chart: SurfaceKey,
    line: Line<T>,
    /// The translation the move gives it.
    delta: Vec3<T>,
    pieces: Vec<Piece<T>>,
}

/// Whether `edge` is a straight cut of a round wall: a line with one
/// cylinder or cone on both its sides.
fn is_cut<T: Decide>(body: &Body<T>, edge: EdgeKey) -> bool {
    piece(body, edge).is_some()
}

/// `edge` as the one cut of a line of its own, where it is a cut.
fn piece<T: Decide>(body: &Body<T>, edge: EdgeKey) -> Option<(SurfaceKey, Line<T>, Piece<T>)> {
    let view = body.edge(edge)?;
    let curve = view.certified()?;
    let line = curve.carrier().as_line()?;
    let EdgeDescription::Chart(c) = curve.description() else {
        return None;
    };
    let sides = edge_faces(body, edge);
    let [chart, other] = sides.map(|f| body.proven_face(f).record().surface);
    if chart != other
        || !matches!(
            body.get_surface(chart),
            Ok(geom::Surface::Cylinder { .. } | geom::Surface::Cone { .. })
        )
    {
        return None;
    }
    let declared = match curve.restated_spec().description {
        EdgeDescriptionSpec::Chart { declared, .. } => declared,
        _ => None,
    };
    let (a, b) = body.edge_vertices(edge)?;
    let piece = Piece {
        edge,
        span: curve.params(),
        ends: [a, b],
        sides,
        forward: true,
        wrap: c.wrap,
        declared,
    };
    Some((chart, line, piece))
}

impl<T: Decide> CutLine<T> {
    /// **The line of cuts that `edge` is one of**, `None` where `edge` is no
    /// cut. `carried` is the translation the move gives a line of a chart
    /// through a point of it, and there is no line where it gives none.
    ///
    /// # Errors
    ///
    /// [`ReplaceFaceError::Escalated`] where the band does not tell whether
    /// two cuts are on one line, or which comes first, and what `carried`
    /// refused.
    pub(crate) fn through(
        body: &Body<T>,
        edge: EdgeKey,
        carried: impl Fn(
            SurfaceKey,
            &Line<T>,
            Point3<T>,
        ) -> Result<Option<Vec3<T>>, ReplaceFaceError<T>>,
        band: Band,
    ) -> Result<Option<Self>, ReplaceFaceError<T>> {
        let Some((chart, line, first)) = piece(body, edge) else {
            return Ok(None);
        };
        let Some(delta) = carried(chart, &line, on(&line, first.span.0))? else {
            return Ok(None);
        };
        let mut pieces = vec![first];
        for (other, _) in body.edges().filter(|&(e, _)| e != edge) {
            let Some((_, its, piece)) = piece(body, other).filter(|p| p.0 == chart) else {
                continue;
            };
            if along(&line, &its, piece.span, band)? {
                pieces.push(piece.read_along(&its, &line, band)?);
            }
        }
        order(&mut pieces, |p| p.span.0, band)?;
        Ok(Some(Self {
            chart,
            line,
            delta,
            pieces,
        }))
    }

    /// Whether `edge` is one of its cuts.
    pub(crate) fn holds(&self, edge: EdgeKey) -> bool {
        self.pieces.iter().any(|p| p.edge == edge)
    }

    /// Whether one of its cuts ends at `corner`.
    pub(crate) fn ends_at(&self, corner: VertexKey) -> bool {
        self.pieces.iter().any(|p| p.ends.contains(&corner))
    }

    /// The line as moved.
    fn moved(&self) -> Line<T> {
        Line {
            origin: self.line.origin + self.delta,
            ..self.line
        }
    }
}

impl<T: Decide> Piece<T> {
    /// The piece read along `to`, where it was read along `from`, a line
    /// running the same way or the other.
    fn read_along(
        self,
        from: &Line<T>,
        to: &Line<T>,
        band: Band,
    ) -> Result<Self, ReplaceFaceError<T>> {
        let at = |t: T| (on(from, t) - to.origin).dot(to.dir.get());
        let (a, b) = (at(self.span.0), at(self.span.1));
        let run = decide(CutRead::Order, Margin::of(b - a), band).map_err(esc)?;
        Ok(if run == Sign::Negative {
            let ([l, r], [s, e]) = (self.sides, self.ends);
            Self {
                span: (b, a),
                ends: [e, s],
                sides: [r, l],
                forward: !self.forward,
                ..self
            }
        } else {
            Self {
                span: (a, b),
                ..self
            }
        })
    }
}

/// Whether the cut that `its` carries over `span` is on `line` too.
fn along<T: Decide>(
    line: &Line<T>,
    its: &Line<T>,
    span: (T, T),
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    for t in [span.0, span.1] {
        let off = Margin::of(line.distance(on(its, t)));
        // question-mark: not-a-search — both ends have to be on the line.
        if decide(CutRead::OneLine, off, band).map_err(esc)? != Sign::Zero {
            return Ok(false);
        }
    }
    Ok(true)
}

/// **The cut that a move's refusal is about**, on the `body` it refused:
/// one that runs into another edge of its face; one that is off its wall; one
/// that ends at a corner with no one place on the moved walls; or one that ends
/// at a corner of an edge that is not found between its corners there, as where
/// they pass each other. `None` for a refusal that turning a wall would not
/// change, and for one about corners that no cut ends at.
pub(crate) fn refused_on<T: Decide>(
    body: &Body<T>,
    refusal: &ReplaceFaceError<T>,
) -> Option<EdgeKey> {
    if let MayTurnOn::Edges(edges) = refusal.may_turn_on() {
        return edges.into_iter().find(|&e| is_cut(body, e));
    }
    corners_named(body, refusal).into_iter().find_map(|v| {
        let around = body.vertex_orbit_linked(v).into_iter();
        around
            .map(|he| edge_of(body, he))
            .find(|&e| is_cut(body, e))
    })
}

/// The corners of `body` that `refusal` says have no one place on the moved
/// walls, or an edge between them that is not found there.
fn corners_named<T: Decide>(body: &Body<T>, refusal: &ReplaceFaceError<T>) -> Vec<VertexKey> {
    match refusal.may_turn_on() {
        MayTurnOn::Corner(vertex) => vec![vertex],
        MayTurnOn::EndsOf(edge) => {
            let (a, b) = crate::query::edge_ends(body, edge);
            vec![a, b]
        }
        MayTurnOn::Edges(_) | MayTurnOn::NoCut => Vec::new(),
    }
}

/// One wall's part of a rim: the first edge of the run ([`rims`]), and the
/// wall across it. A hole through a step has a rim on each of the step's
/// walls.
type Rim = (EdgeKey, SurfaceKey);

/// Where a line of cuts met an edge of its wall, or meets one.
#[derive(Clone, Copy, Debug)]
struct Corner<T> {
    vertex: VertexKey,
    t: T,
    /// The rim it is on ([`rims`]).
    rim: Option<Rim>,
    /// Whether there is a cut before it along the line, and after it.
    cut: (bool, bool),
}

/// The lines of cuts that were taken off, with what laying them again needs
/// (module docs).
pub(crate) struct TakenOff<T: geom_core::Real> {
    lines: Vec<CutLine<T>>,
    /// The corners each line had, in its order.
    corners: Vec<Vec<Corner<T>>>,
    /// Each face beside a cut, and the face it is part of while the cuts are
    /// off.
    stands: BTreeMap<FaceKey, FaceKey>,
    /// Each chart's rims, on the body with the cuts off.
    rims: BTreeMap<SurfaceKey, BTreeMap<EdgeKey, Rim>>,
    /// The corners the cuts ended at.
    freed: BTreeSet<VertexKey>,
    /// Those of them that are inside an edge now that the cuts are off, and
    /// the corner that each such edge starts and ends at, where it is closed.
    places: Vec<Place<T>>,
    /// What taking them off joined.
    trace: Trace,
}

/// A corner on an edge of a wall.
#[derive(Clone, Copy, Debug)]
struct Place<T> {
    vertex: VertexKey,
    /// The edge, as it is while the cuts are off, and how far along it the
    /// corner is, as a part of the edge.
    edge: EdgeKey,
    at: T,
    /// Whether that edge is closed.
    closed: bool,
}

/// The parts that each wall is in while the lines are laid, by the face
/// that stood for all of it.
struct Walls(BTreeMap<FaceKey, BTreeSet<FaceKey>>);

impl Walls {
    /// Every part of the walls that `faces` stand for.
    fn parts(&self, faces: impl IntoIterator<Item = FaceKey>) -> BTreeSet<FaceKey> {
        let own = |f| self.0.get(&f).into_iter().flatten().copied();
        faces.into_iter().flat_map(own).collect()
    }

    /// `new` was parted from `face`.
    fn part(&mut self, face: FaceKey, new: FaceKey) {
        for parts in self.0.values_mut().filter(|p| p.contains(&face)) {
            parts.insert(new);
        }
    }
}

/// An edge that was laid.
struct Laid {
    edge: EdgeKey,
    /// Whether it runs the line's way.
    forward: bool,
    line: usize,
    /// The cuts that ran along it, by their place on the line.
    pieces: Vec<usize>,
}

/// Where the moved line meets an edge of its wall.
struct Landing<T: geom_core::Real> {
    t: T,
    at: At<T>,
    /// Whether the line is on the wall just before it, and just after.
    inside: (bool, bool),
}

enum At<T> {
    Vertex(VertexKey),
    Edge(EdgeKey, T),
}

/// What a moved line has on its wall.
struct Stretches {
    /// The stretches that are laid.
    laid: Vec<Stretch>,
    /// Each cut that is along none of them, with the rim that the moved wall
    /// has over it.
    covered: BTreeMap<EdgeKey, Option<Rim>>,
    /// Whether every cut has a stretch where it ran.
    whole: bool,
}

/// A stretch of the moved line that is laid: from one landing to the next.
struct Stretch {
    from: usize,
    /// The cuts that ran along it, by their place on the line; at least one.
    pieces: Vec<usize>,
}

impl<T: Decide + crate::props::AtRestPolicy> TakenOff<T> {
    /// Takes `lines`, read off `before`, off `body`, a clone of it.
    pub(crate) fn of(
        before: &Body<T>,
        body: &mut Body<T>,
        lines: Vec<CutLine<T>>,
        band: Band,
        tol: Tol,
    ) -> Result<Self, ReplaceFaceError<T>> {
        let pieces = || lines.iter().flat_map(|l| &l.pieces);
        let mut stands: BTreeMap<FaceKey, FaceKey> =
            pieces().flat_map(|p| p.sides).map(|f| (f, f)).collect();
        // The kills that merge two faces go first: what is left is then on
        // one face.
        let mut left: Vec<EdgeKey> = pieces().map(|p| p.edge).collect();
        while !left.is_empty() {
            let across = left.iter().position(|&e| {
                let [a, b] = edge_faces(body, e);
                a != b
            });
            let edge = left.remove(across.unwrap_or(0));
            let record = proven(&body.edges, edge, EntityId::Edge).clone();
            let op = |error: EulerOpError| ReplaceFaceError::Op {
                edge: Some(edge),
                error: error.from_driver(),
            };
            let [fp, fm] = edge_faces(body, edge);
            if fp != fm {
                // The dying side must be its face's outer loop.
                let outer = |he: HalfEdgeKey, f: FaceKey| {
                    loop_of(body, he) == body.proven_face(f).record().outer
                };
                let (he, dies, keeps) = if outer(record.he_minus, fm) {
                    (record.he_minus, fm, fp)
                } else if outer(record.he_plus, fp) {
                    (record.he_plus, fp, fm)
                } else {
                    return Err(refused(fp, CutTrouble::Loose));
                };
                for ring in body.proven_face(dies).record().rings.clone() {
                    body.ring_move_minting(ring, keeps, tol).map_err(op)?;
                }
                body.kef_minting(he, tol).map_err(op)?;
                for into in stands.values_mut().filter(|f| **f == dies) {
                    *into = keeps;
                }
                continue;
            }
            let tip = |he: HalfEdgeKey| {
                proven(&body.half_edges, he, EntityId::HalfEdge).next == body.mate(he).unwrap_or(he)
            };
            if tip(record.he_plus) || tip(record.he_minus) {
                return Err(refused(fp, CutTrouble::Loose));
            }
            let killed = body
                .kemr_minting(record.he_plus, record.he_minus, tol)
                .map_err(op)?;
            designate(body, fp, killed.ring, (band, tol))?;
        }
        // A corner that only the cuts made is on no wall of its own, and the
        // move would have nothing to place it by.
        let freed: BTreeSet<VertexKey> = pieces().flat_map(|p| p.ends).collect();
        let mut trace = Trace::default();
        for join in join_freed(body, &freed, tol)? {
            trace.joined(join);
        }
        let walls: BTreeSet<FaceKey> = stands.values().copied().collect();
        let rims: BTreeMap<_, _> = lines
            .iter()
            .map(|l| (l.chart, rims(body, &walls, l.chart)))
            .collect();
        let corners = lines
            .iter()
            .map(|line| corners_of(before, line, &rims[&line.chart], &trace))
            .collect();
        let places = places(before, body, &freed, &trace, band);
        Ok(Self {
            places,
            lines,
            corners,
            stands,
            rims,
            freed,
            trace,
        })
    }

    /// **The refusal of a move that refused at a corner that the cuts alone
    /// made**, and that corner; `None` for any other. Such a corner is no
    /// corner of the solid and is joined away with the cuts; one between two
    /// arcs stated on curves of their own, as a file states them, is left, and
    /// where the move puts it says nothing of the walls.
    pub(crate) fn unjoined(
        &self,
        body: &Body<T>,
        refusal: &ReplaceFaceError<T>,
    ) -> Option<(ReplaceFaceError<T>, VertexKey)> {
        let corners = match refusal.may_turn_on() {
            // The arcs at such a corner may be the two edges that meet.
            MayTurnOn::Edges(edges) => {
                let ends = edges.map(|e| crate::query::edge_ends(body, e));
                ends.into_iter().flat_map(|(a, b)| [a, b]).collect()
            }
            _ => corners_named(body, refusal),
        };
        let left = corners.into_iter().find(|&v| self.is_left(body, v))?;
        let refusal = refused(self.beside(left), CutTrouble::ArcsUnjoined);
        Some((refusal, left))
    }

    /// Whether `v` is a corner that the cuts alone made between two arcs,
    /// still there.
    fn is_left(&self, body: &Body<T>, v: VertexKey) -> bool {
        self.freed.contains(&v)
            && body.get_vertex(v).is_some()
            && matches!(body.vertex_orbit_linked(v)[..], [a, b] if edge_of(body, a) != edge_of(body, b))
    }

    /// A face beside the cut that ended at `v`.
    fn beside(&self, v: VertexKey) -> FaceKey {
        let mut pieces = self.lines.iter().flat_map(|l| &l.pieces);
        let first = self.lines[0].pieces[0].sides[0];
        pieces
            .find(|p| p.ends.contains(&v))
            .map_or(first, |p| p.sides[0])
    }

    /// The faces of `faces` that still stand.
    pub(crate) fn standing(&self, faces: &[FaceKey]) -> Vec<FaceKey> {
        let died = |f: &FaceKey| self.stands.get(f).is_some_and(|into| into != f);
        faces.iter().copied().filter(|f| !died(f)).collect()
    }

    /// Lays every line again on `body`, which has moved, and joins the
    /// corners that taking them off left. The edges it laid come back, with
    /// what became of each cell.
    pub(crate) fn lay(
        self,
        before: &Body<T>,
        body: &mut Body<T>,
        band: Band,
        tol: Tol,
    ) -> Result<(Vec<EdgeKey>, Trace), ReplaceFaceError<T>> {
        let mut trace = self.trace.clone();
        let mut walls = Walls(self.stands.values().map(|&f| (f, [f].into())).collect());
        let mut laid = Vec::new();
        let mut covered = BTreeMap::new();
        let whole = self.edges_of_places(body);
        for line in 0..self.lines.len() {
            let done = self
                .lay_line(body, (&mut trace, &mut walls, &mut laid), line, (band, tol))
                .map_err(|error| self.as_it_was(&walls, error, &trace));
            covered.extend(done?);
        }
        trace.faces = self
            .parts_are((before, body), &walls, (&laid, &covered), band)
            .map_err(|error| self.as_it_was(&walls, error, &trace))?;
        trace.walls = self.stands.clone();
        trace.passed = self.passed(body, &trace, &whole, band)?;
        for join in join_freed(body, &self.freed, tol)? {
            trace.joined(join);
        }
        if let Some(&v) = self.freed.iter().find(|&&v| self.is_left(body, v)) {
            return Err(refused(self.beside(v), CutTrouble::ArcsUnjoined));
        }
        for l in &laid {
            let pieces = &self.lines[l.line].pieces;
            trace.lay(l.edge, l.pieces.iter().map(|&k| pieces[k].edge).collect());
        }
        Ok((laid.into_iter().map(|l| l.edge).collect(), trace))
    }

    /// The curves of the edges that [`Self::places`] are on, as `body` has
    /// them now.
    fn edges_of_places(&self, body: &Body<T>) -> BTreeMap<EdgeKey, (Curve3<T>, (T, T))> {
        let edges: BTreeSet<EdgeKey> = self.places.iter().map(|p| p.edge).collect();
        edges
            .into_iter()
            .filter_map(|e| {
                let curve = body.proven_edge(e).certified()?;
                Some((e, (curve.carrier().clone(), curve.params())))
            })
            .collect()
    }

    /// **The pairs of old corners that passed each other along an edge of
    /// their wall**, so that what lay between them does no more: `whole` has
    /// the moved edges before any was split. Round a closed edge a corner is
    /// read on the turn that it was on, since a move carries none half way
    /// round.
    fn passed(
        &self,
        body: &Body<T>,
        trace: &Trace,
        whole: &BTreeMap<EdgeKey, (Curve3<T>, (T, T))>,
        band: Band,
    ) -> Result<BTreeSet<[VertexKey; 2]>, ReplaceFaceError<T>> {
        let stands = |p: &&Place<T>| !self.freed.contains(&p.vertex);
        let stands = self.places.iter().filter(stands);
        let mut now: Vec<(Place<T>, T)> = stands.map(|p| (*p, p.at)).collect();
        for (&v, corner) in &trace.corners {
            let place = self.places.iter().find(|p| Some(p.vertex) == corner.was);
            let Some((place, (curve, (t0, t1)))) =
                place.and_then(|p| Some((p, whole.get(&p.edge)?)))
            else {
                continue;
            };
            let point = body.linked_vertex_point(v, EntityId::Vertex(v), "point");
            let foot = crate::offset_derive::passes_nearest(curve, (*t0, *t1), point, band).0;
            // A closed edge repeats over itself, whether its carrier says so
            // or not.
            let turn = if place.closed {
                Some(Period::of_domain(*t0, *t1))
            } else {
                curve.period()
            };
            let foot = match turn {
                Some(turn) => turn.near(foot, *t0 + (*t1 - *t0) * place.at),
                None => foot,
            };
            now.push((*place, (foot - *t0) / (*t1 - *t0)));
        }
        let mut out = BTreeSet::new();
        for (k, (a, a_now)) in now.iter().enumerate() {
            for (b, b_now) in now[..k].iter().filter(|(b, _)| b.edge == a.edge) {
                let (curve, (t0, t1)) = &whole[&a.edge];
                let metres = (*t1 - *t0) * curve.deriv(*t0).norm();
                let ahead = |by: T| {
                    decide(CutRead::Order, Margin::of(by * metres), band)
                        .map(|sign| sign == Sign::Positive)
                        .map_err(esc)
                };
                // Which of the two is ahead, and by less than a turn.
                let (far, near) = if ahead(a.at - b.at)? {
                    (*a_now, *b_now)
                } else {
                    (*b_now, *a_now)
                };
                if !ahead(far - near)? || !ahead(T::one() - (far - near))? {
                    let mut pair = [a.vertex, b.vertex];
                    pair.sort();
                    out.insert(pair);
                }
            }
        }
        Ok(out)
    }

    /// `error` with its face and edges as the caller's body has them.
    fn as_it_was(
        &self,
        walls: &Walls,
        error: ReplaceFaceError<T>,
        trace: &Trace,
    ) -> ReplaceFaceError<T> {
        let was = |face: FaceKey| {
            let whole = walls.0.iter().find(|(_, parts)| parts.contains(&face));
            whole.map_or(face, |(&whole, _)| whole)
        };
        match error {
            ReplaceFaceError::CutNotLaid { face, why } => refused(was(face), why),
            ReplaceFaceError::MovedEdgesUnread {
                face,
                edge,
                other,
                why,
            } => ReplaceFaceError::MovedEdgesUnread {
                face: was(face),
                edge: trace.edge(edge),
                other: trace.edge(other),
                why,
            },
            ReplaceFaceError::Op { edge, error } => ReplaceFaceError::Op {
                edge: edge.map(|e| trace.edge(e)),
                error,
            },
            error => error,
        }
    }

    /// Lays one line. The cuts of it that are laid nowhere come back, each with
    /// the rim over it.
    fn lay_line(
        &self,
        body: &mut Body<T>,
        (trace, walls, laid): (&mut Trace, &mut Walls, &mut Vec<Laid>),
        k: usize,
        (band, tol): (Band, Tol),
    ) -> Result<BTreeMap<EdgeKey, Option<Rim>>, ReplaceFaceError<T>> {
        let cuts = &self.lines[k];
        let line = cuts.moved();
        // Every edge laid is a piece of one line, stated once.
        let carrier = geom_brep::StatedCurve::new(Curve3::Line(line));
        let own: Vec<FaceKey> = cuts
            .pieces
            .iter()
            .flat_map(|p| p.sides)
            .map(|f| self.stands[&f])
            .collect();
        let on_wall = walls.parts(own.iter().copied());
        let landings = landings(body, &on_wall, (cuts.pieces[0].edge, &line), band)?;
        let on_rim: Vec<Option<Rim>> = (landings.iter())
            .map(|l| self.rim_of(body, k, l, trace))
            .collect();
        let was = self.matched(k, &landings, &on_rim);
        let Stretches {
            laid: stretches,
            covered,
            whole,
        } = self.stretches(own[0], k, (&landings, &on_rim), &was, band)?;
        trace.lost |= !whole;
        let vertices = split_at(body, trace, &landings, &stretches, (band, tol))?;
        for stretch in &stretches {
            let ends = [stretch.from, stretch.from + 1].map(|l| (landings[l].t, vertices[&l]));
            for (l, first) in [(stretch.from, true), (stretch.from + 1, false)] {
                // A corner that stood is itself, whatever ends there now.
                let nearest = if first {
                    stretch.pieces.first()
                } else {
                    stretch.pieces.last()
                };
                let cut = nearest.map(|&p| &cuts.pieces[p]);
                if let (At::Edge(..), Some(cut)) = (&landings[l].at, cut) {
                    let corner = NewCorner {
                        was: was[l].map(|old| self.corners[k][old].vertex),
                        edge: cut.edge,
                        chart: cuts.chart,
                        starts: first == cut.forward,
                    };
                    trace.corners.entry(vertices[&l]).or_insert(corner);
                }
            }
            let (edge, forward) = self.join(
                body,
                (walls, laid),
                (k, &stretch.pieces),
                (&line, &carrier),
                ends,
                (band, tol),
            )?;
            laid.push(Laid {
                edge,
                forward,
                line: k,
                pieces: stretch.pieces.clone(),
            });
        }
        Ok(covered)
    }

    /// The rim that line `k` meets at `landing`.
    fn rim_of(&self, body: &Body<T>, k: usize, landing: &Landing<T>, trace: &Trace) -> Option<Rim> {
        let rims = &self.rims[&self.lines[k].chart];
        match landing.at {
            At::Vertex(v) => rim_at(body, v, rims, trace),
            At::Edge(edge, _) => rims.get(&trace.stem(edge)).copied(),
        }
    }

    /// **Which of the corners that line `k` had each landing is**, by its
    /// place in [`Self::corners`].
    ///
    /// A corner is known by the rim it is on and by its place along the line:
    /// where the line meets a rim as many times as it did, coming onto the
    /// wall and leaving it at the same ones, each is the one that stood there
    /// in the line's order. Where it meets the rim another number of times,
    /// none is told to be any.
    fn matched(
        &self,
        k: usize,
        landings: &[Landing<T>],
        on_rim: &[Option<Rim>],
    ) -> Vec<Option<usize>> {
        let stood = &self.corners[k];
        let mut out = vec![None; landings.len()];
        for rim in on_rim.iter().flatten().collect::<BTreeSet<_>>() {
            let now: Vec<usize> = (0..landings.len())
                .filter(|&l| on_rim[l].as_ref() == Some(rim))
                .collect();
            let then: Vec<usize> = (0..stood.len())
                .filter(|&c| stood[c].rim.as_ref() == Some(rim))
                .collect();
            let alike = now.len() == then.len()
                && now
                    .iter()
                    .zip(&then)
                    .all(|(&l, &c)| landings[l].inside == stood[c].cut);
            if alike {
                for (l, c) in now.into_iter().zip(then) {
                    out[l] = Some(c);
                }
            }
        }
        out
    }

    /// The stretches of the moved line `k` on the wall that are of its cuts,
    /// each from one landing to the next, with the cuts that it is of.
    ///
    /// **A stretch is of the cuts that it lies over, and of the cut that ended
    /// where it ends.** A landing that is a corner the line had stands where
    /// that corner stood, so a stretch between two such has the cuts that were
    /// between them however far the move slid them along the line. Any other
    /// landing stands at its own place, held between the nearest two that are.
    /// The cut that ended at such a corner still runs up to it, though a hole
    /// has grown over every place that the cut ran along: what is left of it
    /// is where the wall drew back from what it ended on.
    ///
    /// **Any other stretch is not laid.** Where the old wall was there, the line
    /// ran over it uncut, and does so still. Where something covered it, as where
    /// two branches draw back from the valley between them, the ground is no old
    /// face's, and goes with the face that it is open to.
    fn stretches(
        &self,
        face: FaceKey,
        k: usize,
        (landings, on_rim): (&[Landing<T>], &[Option<Rim>]),
        was: &[Option<usize>],
        band: Band,
    ) -> Result<Stretches, ReplaceFaceError<T>> {
        let line = &self.lines[k];
        let stood = |l: usize| was[l].map(|c| self.corners[k][c].t);
        let place = |l: usize| {
            stood(l).unwrap_or_else(|| {
                let after = (0..l).rev().find_map(stood);
                let before = (l..landings.len()).find_map(stood);
                let t = after.map_or(landings[l].t, |a| landings[l].t.max(a));
                before.map_or(t, |b| t.min(b))
            })
        };
        let ahead = |by: T| {
            decide(CutRead::Order, Margin::of(by), band)
                .map(|sign| sign == Sign::Positive)
                .map_err(esc)
        };
        let over = |(from, to): (T, T), piece: &Piece<T>| {
            ahead(to.min(piece.span.1) - from.max(piece.span.0))
        };
        let mut out: Vec<Stretch> = Vec::new();
        let mut ran_on = BTreeSet::new();
        for from in 1..landings.len() {
            let from = from - 1;
            if landings[from].inside.1 != landings[from + 1].inside.0 {
                return Err(refused(face, CutTrouble::Disagree));
            }
            if !landings[from].inside.1 {
                continue;
            }
            let run = (place(from), place(from + 1));
            let corner = |l: usize| was[l].map(|c| self.corners[k][c].vertex);
            let (starts, ends) = (corner(from), corner(from + 1));
            let mut pieces = Vec::new();
            for (p, piece) in line.pieces.iter().enumerate() {
                let ended = starts == Some(piece.ends[0]) || ends == Some(piece.ends[1]);
                // question-mark: not-a-search — every cut along the stretch is wanted.
                let over = over(run, piece)?;
                if over {
                    ran_on.insert(p);
                }
                if ended || over {
                    pieces.push(p);
                }
            }
            if !pieces.is_empty() {
                out.push(Stretch { from, pieces });
            }
        }
        let mut covered = BTreeMap::new();
        for (p, piece) in line.pieces.iter().enumerate() {
            if out.iter().any(|s| s.pieces.contains(&p)) {
                continue;
            }
            let mut rim = None;
            for l in 1..landings.len() {
                // question-mark: not-a-search — one place off the wall is over the cut.
                if !landings[l - 1].inside.1 && over((place(l - 1), place(l)), piece)? {
                    rim = on_rim[l - 1];
                }
            }
            covered.insert(piece.edge, rim);
        }
        Ok(Stretches {
            laid: out,
            covered,
            whole: ran_on.len() == line.pieces.len(),
        })
    }

    /// Lays one stretch: it opens a ring into another loop of its face, or
    /// parts the face in two. The edge comes back, and whether it runs the
    /// line's way.
    fn join(
        &self,
        body: &mut Body<T>,
        (walls, laid): (&mut Walls, &[Laid]),
        (k, pieces): (usize, &[usize]),
        (line, carrier): (&Line<T>, &geom_brep::StatedCurve<T>),
        [(t0, from), (t1, to)]: [(T, VertexKey); 2],
        (band, tol): (Band, Tol),
    ) -> Result<(EdgeKey, bool), ReplaceFaceError<T>> {
        let cuts = &self.lines[k];
        let piece = &cuts.pieces[pieces[0]];
        let on_wall = walls.parts(piece.sides.map(|f| self.stands[&f]));
        let ray = |backward: bool| ray_along(line, (t0, t1), backward);
        let wedge = |v, backward| match corners_at(body, &on_wall, v)[..] {
            // The only corner of the wall there is the one the cut leaves by.
            [only] => Ok(only),
            _ => corner_holding(body, &on_wall, v, ray(backward), band)?
                .ok_or_else(|| refused(self.stands[&piece.sides[0]], CutTrouble::Disagree)),
        };
        let (out, back) = (wedge(from, false)?, wedge(to, true)?);
        let face_of = |he| proven(&body.loops, loop_of(body, he), EntityId::Loop).face;
        let face = face_of(out);
        if face != face_of(back) {
            return Err(refused(face, CutTrouble::Disagree));
        }
        let chart = body.proven_face(face).record().surface;
        // An authored record goes with the cut, drawn again from where the
        // new edge starts to where it ends.
        let spec = |forward: bool| -> Result<EdgeCurveSpec<T>, ReplaceFaceError<T>> {
            let (carrier, span, ends) = if forward {
                (carrier.clone(), (t0, t1), (on(line, t0), on(line, t1)))
            } else {
                let ends = (on(line, t1), on(line, t0));
                (carrier.reversed(), (-t1, -t0), ends)
            };
            let moved =
                |record| crate::offset_restate::reauthor(record, &carrier, ends, piece.edge, band);
            let declared = piece.declared.map(moved).transpose()?;
            Ok(EdgeCurveSpec {
                description: EdgeDescriptionSpec::Chart {
                    surface: chart,
                    image: None,
                    wrap: piece.wrap,
                    declared,
                },
                carrier,
                param_start: span.0,
                param_end: span.1,
            })
        };
        let op = |error| written(face, piece.edge, error);
        if loop_of(body, out) != loop_of(body, back) {
            // The outer loop is the one that stands.
            let outer = body.proven_face(face).record().outer;
            let (target, ring, forward) = if loop_of(body, back) == outer {
                (back, out, false)
            } else {
                (out, back, true)
            };
            let made = body
                .mekr(MekrSite::Cycles { target, ring }, spec(forward)?, tol)
                .map_err(op)?;
            return Ok((made.edge, forward));
        }
        // The run from `out` to `back` is on the line's right, and the run
        // the new face takes starts at the first half named. The part that
        // the wall's own key is on keeps it.
        let done = laid
            .iter()
            .flat_map(|l| l.pieces.iter().map(|&p| self.lines[l.line].pieces[p].edge));
        let own = pieces.iter().map(|&p| cuts.pieces[p].edge);
        let forward = !self.reaches(piece.sides[1], face, &done.chain(own).collect());
        let (he1, he2) = if forward { (out, back) } else { (back, out) };
        let rings = body.proven_face(face).record().rings.clone();
        let made = body
            .mef(
                MefSite::Chords { he1, he2 },
                spec(forward)?,
                FaceSurface::Inherit,
                tol,
            )
            .map_err(op)?;
        walls.part(face, made.face);
        for ring in rings {
            if ring_moves(body, (face, made.face), ring, band)? {
                body.ring_move_minting(ring, made.face, tol).map_err(op)?;
            }
        }
        Ok((made.edge, forward))
    }

    /// Whether old face `to` is reached from old face `from` across cuts
    /// other than `laid`: the two are on one part of the wall still.
    fn reaches(&self, from: FaceKey, to: FaceKey, laid: &BTreeSet<EdgeKey>) -> bool {
        let pieces = self.lines.iter().flat_map(|l| &l.pieces);
        let open: Vec<[FaceKey; 2]> = pieces
            .filter(|p| !laid.contains(&p.edge))
            .map(|p| p.sides)
            .collect();
        let mut seen: BTreeSet<FaceKey> = [from].into();
        let mut ahead = vec![from];
        while let Some(face) = ahead.pop() {
            for sides in open.iter().filter(|s| s.contains(&face)) {
                ahead.extend(sides.iter().filter(|&&f| seen.insert(f)));
            }
        }
        seen.contains(&to)
    }

    /// **Which old faces each part of the walls is of**: every one that lay on
    /// its side of a cut that is laid on its boundary, or that ended where that
    /// cut ends, and every other one that it is found to lie over
    /// ([`Self::lies_over`]). A part that no cut bounds is told by
    /// [`Self::alone`].
    ///
    /// # Errors
    ///
    /// [`CutTrouble::WhichFace`] for an old face that is found nowhere and is
    /// not used up. What the moved wall has over it is off the wall, and the
    /// rims that bound that do not meet, while the face was in one piece: so
    /// one rim is over all of it, or some of it is left. Two of its cuts under
    /// two rims say that some is.
    fn parts_are(
        &self,
        (before, body): (&Body<T>, &Body<T>),
        walls: &Walls,
        (laid, covered): (&[Laid], &BTreeMap<EdgeKey, Option<Rim>>),
        band: Band,
    ) -> Result<BTreeMap<FaceKey, BTreeSet<FaceKey>>, ReplaceFaceError<T>> {
        let mut are: BTreeMap<FaceKey, BTreeSet<FaceKey>> = BTreeMap::new();
        for l in laid {
            let [plus, minus] = edge_faces(body, l.edge);
            let [left, right] = if l.forward {
                [plus, minus]
            } else {
                [minus, plus]
            };
            for &p in &l.pieces {
                let was = self.lines[l.line].pieces[p].sides;
                for (part, old) in [left, right].into_iter().zip(was) {
                    are.entry(part).or_default().insert(old);
                }
            }
        }
        for (&whole, parts) in &walls.0 {
            for &part in parts {
                match are.entry(part) {
                    Entry::Vacant(entry) => {
                        entry.insert([self.alone((whole, part))?].into());
                    }
                    Entry::Occupied(mut entry) => {
                        let more = self.lies_over(
                            (before, body),
                            (whole, part),
                            (laid, entry.get()),
                            band,
                        );
                        entry.get_mut().extend(more);
                    }
                }
            }
        }
        for (&old, &whole) in &self.stands {
            if are.values().any(|of| of.contains(&old)) {
                continue;
            }
            let own = (self.lines.iter().flat_map(|l| &l.pieces))
                .filter(|p| p.sides.contains(&old))
                .filter_map(|p| covered.get(&p.edge));
            if own.collect::<BTreeSet<_>>().len() > 1 {
                return Err(refused(whole, CutTrouble::WhichFace));
            }
        }
        Ok(are)
    }

    /// **The old faces that `part` is found to lie over, past those it is
    /// `told` to be of**, read at points along the rims beside it.
    ///
    /// A wall moves square to itself, so each point of it has one place on the
    /// old wall, and an old face that holds the place strictly is one that the
    /// part is of. A face that outlives its cuts, and is not all of its part,
    /// has a rim run through it. The points are a sample of the rims: what is
    /// found is so, and a face that none of them is over is not shown to be
    /// gone.
    fn lies_over(
        &self,
        (before, body): (&Body<T>, &Body<T>),
        (whole, part): (FaceKey, FaceKey),
        (laid, told): (&[Laid], &BTreeSet<FaceKey>),
        band: Band,
    ) -> BTreeSet<FaceKey> {
        /// How many points of each edge are read.
        const PLACES: u32 = 15;
        let mut others: BTreeSet<FaceKey> = (self.stands.iter())
            .filter(|&(old, &into)| into == whole && !told.contains(old))
            .map(|(&old, _)| old)
            .collect();
        // The move gives the wall a surface of a new key, so the wall is known by
        // the faces it had.
        let of_wall = |l: &&CutLine<T>| {
            let sides = l.pieces.iter().flat_map(|p| p.sides);
            sides.into_iter().any(|f| self.stands[&f] == whole)
        };
        let line = self.lines.iter().find(of_wall);
        let frame = line
            .and_then(|l| before.get_surface(l.chart).ok())
            .and_then(crate::chart::Chart::of)
            .map(|c| c.frame().clone());
        let (Some(line), Some(frame)) = (line, frame) else {
            return BTreeSet::new();
        };
        let (origin, axis) = (frame.origin(), frame.axis());
        let out = |p: Point3<T>| (p - origin).reject_from(axis).normalize();
        // How far every point of the wall went away from its axis, and along
        // it, as this line did.
        let away = line.delta.dot(out(on(&line.line, line.pieces[0].span.0)));
        let up = line.delta.dot(axis);
        let mut found = BTreeSet::new();
        for he in body.proven_face(part).half_edges() {
            let edge = edge_of(body, he);
            if others.is_empty() || laid.iter().any(|l| l.edge == edge) {
                continue;
            }
            let Some(curve) = body.proven_edge(edge).certified() else {
                continue;
            };
            let (t0, t1) = curve.params();
            for i in 1..=PLACES {
                let along = T::from_place(f64::from(i) / f64::from(PLACES + 1));
                let p = curve.carrier().eval(t0 + (t1 - t0) * along);
                let was = p - out(p) * away - axis * up;
                let holds = |old: &FaceKey| over_face(before, *old, was, band);
                if let Some(old) = others.iter().copied().find(holds) {
                    others.remove(&old);
                    found.insert(old);
                }
            }
        }
        found
    }

    /// **The old face that `part`, a part of the wall `whole` that no cut
    /// bounds, is of**: the wall's own, where it had one. The wall is one face
    /// while its cuts are off, so each of its parts has one laid beside it, but
    /// where every one of them is used up. What is left is then of one of the
    /// faces they parted, which no cut tells, and that refuses.
    fn alone(&self, (whole, part): (FaceKey, FaceKey)) -> Result<FaceKey, ReplaceFaceError<T>> {
        let mut old = self.stands.iter().filter(|&(_, &into)| into == whole);
        match (old.next(), old.next()) {
            (Some((&only, _)), None) => Ok(only),
            _ => Err(refused(part, CutTrouble::WhichFace)),
        }
    }
}

/// How a move with some lines of cuts off did not go through.
enum NotMoved<T: geom_core::Real> {
    /// The move refused.
    Move(Box<Refused<T>>),
    /// The cuts did not come off or go back.
    Cuts(ReplaceFaceError<T>),
}

/// What a move refused, and where its cuts stand to that.
struct Refused<T: geom_core::Real> {
    refusal: ReplaceFaceError<T>,
    /// The cut it refused on, where it names one.
    cut: Option<EdgeKey>,
    /// The corner it refused at, where a line of cuts left that corner when it
    /// came off ([`TakenOff::unjoined`]).
    left: Option<VertexKey>,
}

impl<T: geom_core::Real> From<ReplaceFaceError<T>> for NotMoved<T> {
    fn from(error: ReplaceFaceError<T>) -> Self {
        Self::Cuts(error)
    }
}

/// **A door's move of `body`, with the cuts that it refuses on taken off for
/// it** and laid again on the moved walls: the joins it ended with, where
/// `join` asks for them, and what each cell is of the body before.
///
/// `door` names the door, and the faces it moves. `carried` is the
/// translation the move of a body gives a line of a chart through a point of it
/// ([`CutLine::through`]). `try_move` is the move itself, of the body it is
/// handed and with the lines off that it is handed ([`TakenOff::standing`]
/// says which faces are left); it writes that body only where it goes through,
/// keeps every key, and ends with the join where it is asked to.
///
/// # Errors
///
/// What the move refused, or the cuts did; `body` is then as it was.
pub(crate) fn move_past_cuts<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    door: (&'static str, &[FaceKey]),
    carried: impl Fn(
        &Body<T>,
        SurfaceKey,
        &Line<T>,
        Point3<T>,
    ) -> Result<Option<Vec3<T>>, ReplaceFaceError<T>>,
    mut try_move: impl FnMut(
        &mut Body<T>,
        Option<&TakenOff<T>>,
        bool,
    ) -> Result<Vec<EdgeJoin>, ReplaceFaceError<T>>,
    (band, tol): (Band, Tol),
    join: bool,
) -> Result<(Vec<EdgeJoin>, MovedCells), ReplaceFaceError<T>> {
    let first = match try_move(body, None, join) {
        Ok(joins) => return Ok((joins, MovedCells::default())),
        Err(refusal) => refusal,
    };
    let mut cut = refused_on(body, &first);
    let used_up = matches!(
        first,
        ReplaceFaceError::MovedCornersPass {
            cause: PassCause::UsedUp(_),
            ..
        }
    );
    // What the move refused with the most cuts off.
    let mut last = first.clone();
    let mut lines: Vec<CutLine<T>> = Vec::new();
    // The lines that left a corner behind, laid as they were for another.
    let mut spent: Vec<CutLine<T>> = Vec::new();
    // The refusal that stands, whatever another turn refuses: a loop followed
    // in part, which is so with its cuts off too; or what the first of the
    // spent lines refused, which a turn of the wall helps, as it need not help
    // what is refused with another in its place.
    let in_part = matches!(
        first,
        ReplaceFaceError::MovedEdgeOffRegion {
            cause: MovedEdgeCause::CutOpen,
            ..
        }
    );
    let mut stands = in_part.then(|| first.clone());
    // Each time round takes a line off that was not off before, and a body
    // has finitely many.
    loop {
        let new = |cut: &EdgeKey| !lines.iter().chain(&spent).any(|line| line.holds(*cut));
        let line = match cut.filter(new) {
            Some(cut) => {
                let carried = |chart, line: &Line<T>, at| carried(body, chart, line, at);
                // question-mark: not-a-search — the one line that this refusal is about.
                CutLine::through(body, cut, carried, band)?
            }
            None => None,
        };
        let Some(line) = line else {
            // The first refusal blames a cut, and the solid refuses with that
            // cut off, so turning the wall would not help: the last one says
            // what of the solid stands in the way. A face with no width left
            // is named all the same: whether the drawing made it narrow or a
            // cut did, its refusal says what helps
            // ([`UsedUp::at_a_seam`](crate::replace_face::UsedUp::at_a_seam)).
            let named = if used_up { first } else { last };
            return Err(stands.unwrap_or(named));
        };
        lines.push(line);
        match move_without(body, door, lines.clone(), &mut try_move, (band, tol), join) {
            Ok(moved) => return Ok(moved),
            Err(NotMoved::Move(refused)) => {
                let Refused {
                    refusal,
                    cut: on,
                    left,
                } = *refused;
                if let Some(corner) = left {
                    spent.extend(lines.extract_if(.., |line| line.ends_at(corner)));
                    stands.get_or_insert(refusal.clone());
                }
                (last, cut) = (refusal, on);
            }
            Err(NotMoved::Cuts(refusal)) => {
                return Err(stands.unwrap_or(refusal));
            }
        }
    }
}

/// **The move with the cuts of `lines` taken off for it**, and laid again on
/// the moved walls. `body` is written where it goes through, and no other
/// time.
fn move_without<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    (door, faces): (&'static str, &[FaceKey]),
    lines: Vec<CutLine<T>>,
    try_move: &mut impl FnMut(
        &mut Body<T>,
        Option<&TakenOff<T>>,
        bool,
    ) -> Result<Vec<EdgeJoin>, ReplaceFaceError<T>>,
    (band, tol): (Band, Tol),
    join: bool,
) -> Result<(Vec<EdgeJoin>, MovedCells), NotMoved<T>> {
    let mut staged = body.clone();
    let mut work = staged.begin_surgery();
    let taken = TakenOff::of(body, &mut work, lines, band, tol)?;
    if let Err(refusal) = try_move(&mut work, Some(&taken), false) {
        let cut = refused_on(&work, &refusal);
        let (refusal, left) = match taken.unjoined(&work, &refusal) {
            Some((unjoined, corner)) => (unjoined, Some(corner)),
            None => (refusal, None),
        };
        return Err(NotMoved::Move(Box::new(Refused { refusal, cut, left })));
    }
    let (laid, trace) = taken
        .lay(body, &mut work, band, tol)
        .map_err(NotMoved::Cuts)?;
    work.close_gated(door)
        .map_err(|errors| ReplaceFaceError::ResultNotClosed { errors })?;
    let unread = |cut| refused(edge_faces(body, cut)[0], CutTrouble::Disagree);
    let moved = trace.cells(body, &staged).map_err(unread)?;
    // A refusal names a face of the body before, one of several where they are
    // one.
    let old = |face| moved.face(face).faces()[0];
    crate::replace_face::moved_boundary_holds(&staged, laid.iter().copied(), band).map_err(
        |error| match error {
            ReplaceFaceError::ApexInsideFace { face } => {
                ReplaceFaceError::ApexInsideFace { face: old(face) }
            }
            ReplaceFaceError::MovedEdgesMeet { face, edge, other } => {
                ReplaceFaceError::MovedEdgesMeet {
                    face: old(face),
                    edge: moved.edge(edge).edges()[0],
                    other: moved.edge(other).edges()[0],
                }
            }
            ReplaceFaceError::MovedEdgesUnread {
                face,
                edge,
                other,
                why,
            } => ReplaceFaceError::MovedEdgesUnread {
                face: old(face),
                edge: moved.edge(edge).edges()[0],
                other: moved.edge(other).edges()[0],
                why,
            },
            error => error,
        },
    )?;
    // The corners of the walls that moved, and those that the cuts' own ends
    // left: the door writes no other.
    let ends: BTreeSet<VertexKey> = faces
        .iter()
        .flat_map(|&f| moved.became(f))
        .flat_map(|f| staged.proven_face(f).half_edges())
        .chain(
            laid.iter()
                .filter_map(|&e| staged.get_edge(e))
                .flat_map(|e| [e.he_plus, e.he_minus]),
        )
        .filter_map(|h| staged.get_half_edge(h).map(|h| h.start))
        .collect();
    let joins = crate::replace_face::staged_join(&mut staged, join, tol, &|v| ends.contains(&v))?;
    body.adopt(staged);
    Ok((joins, moved))
}

/// Where on the edges of `body` the corners `freed` of `before` are, that
/// were joined away or stand on a closed edge.
fn places<T: Decide + crate::props::AtRestPolicy>(
    before: &Body<T>,
    body: &Body<T>,
    freed: &BTreeSet<VertexKey>,
    trace: &Trace,
    band: Band,
) -> Vec<Place<T>> {
    let mut out = Vec::new();
    for &vertex in freed {
        let point = before.linked_vertex_point(vertex, EntityId::Vertex(vertex), "point");
        let around = before.vertex_orbit_linked(vertex).into_iter();
        let edges = around.map(|he| trace.stem(edge_of(before, he)));
        let edges: BTreeSet<EdgeKey> = edges.filter(|&e| body.get_edge(e).is_some()).collect();
        for edge in edges {
            let (a, b) = crate::query::edge_ends(body, edge);
            let ends = a == vertex || b == vertex;
            let Some(curve) = body.proven_edge(edge).certified() else {
                continue;
            };
            let (t0, t1) = curve.params();
            let at = if ends && a == b {
                T::zero()
            } else if ends {
                continue;
            } else {
                let foot =
                    crate::offset_derive::passes_nearest(curve.carrier(), (t0, t1), point, band).0;
                let foot = match curve.carrier().period() {
                    Some(turn) => turn.near(foot, geom::mid_param(t0, t1)),
                    None => foot,
                };
                (foot - t0) / (t1 - t0)
            };
            let place = |vertex, at| Place {
                vertex,
                edge,
                at,
                closed: a == b,
            };
            out.push(place(vertex, at));
            if a == b && !freed.contains(&a) {
                out.push(place(a, T::zero()));
            }
        }
    }
    out
}

/// Joins the edges that meet at the corners `freed` alone: each edge kept,
/// and the one gone into it.
fn join_freed<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    freed: &BTreeSet<VertexKey>,
    tol: Tol,
) -> Result<Vec<(EdgeKey, EdgeKey)>, ReplaceFaceError<T>> {
    let joins = crate::replace_face::staged_join(body, true, tol, &|v| freed.contains(&v))?;
    Ok(joins.iter().map(|join| (join.kept, join.gone)).collect())
}

/// **The rims of a round wall**: each edge of `walls` on `chart` that is no
/// straight cut, with the first edge of the run of them it shares corners with
/// and the wall across it. A hole's edges are one run, and so are the edges of
/// an end.
fn rims<T: Decide>(
    body: &Body<T>,
    walls: &BTreeSet<FaceKey>,
    chart: SurfaceKey,
) -> BTreeMap<EdgeKey, Rim> {
    let across = |edge| {
        let sides = edge_faces(body, edge).map(|f| body.proven_face(f).record().surface);
        if sides[0] == chart {
            sides[1]
        } else {
            sides[0]
        }
    };
    let mut runs: Vec<(BTreeSet<EdgeKey>, BTreeSet<VertexKey>)> = Vec::new();
    let on_chart = |f: &&FaceKey| body.proven_face(**f).record().surface == chart;
    for &face in walls.iter().filter(on_chart) {
        for he in body.proven_face(face).half_edges() {
            let edge = edge_of(body, he);
            if is_cut(body, edge) {
                continue;
            }
            let (a, b) = crate::query::edge_ends(body, edge);
            let (mut edges, mut ends) = (BTreeSet::from([edge]), BTreeSet::from([a, b]));
            runs.retain(|(e, v)| {
                let apart = v.is_disjoint(&ends);
                if !apart {
                    edges.extend(e);
                    ends.extend(v);
                }
                apart
            });
            runs.push((edges, ends));
        }
    }
    let mut out = BTreeMap::new();
    for (edges, _) in runs {
        if let Some(&first) = edges.first() {
            out.extend(edges.into_iter().map(|e| (e, (first, across(e)))));
        }
    }
    out
}

/// The rim that `v` is on.
fn rim_at<T: Decide>(
    body: &Body<T>,
    v: VertexKey,
    rims: &BTreeMap<EdgeKey, Rim>,
    trace: &Trace,
) -> Option<Rim> {
    let around = body.vertex_orbit_linked(v).into_iter();
    around
        .filter_map(|he| rims.get(&trace.stem(edge_of(body, he))).copied())
        .next()
}

/// The corners `line` has on `body`, the body before it comes off, in its
/// order.
fn corners_of<T: Decide>(
    body: &Body<T>,
    line: &CutLine<T>,
    rims: &BTreeMap<EdgeKey, Rim>,
    trace: &Trace,
) -> Vec<Corner<T>> {
    let mut out: Vec<Corner<T>> = Vec::new();
    for piece in &line.pieces {
        for (vertex, t, starts) in [
            (piece.ends[0], piece.span.0, true),
            (piece.ends[1], piece.span.1, false),
        ] {
            match out.iter_mut().find(|c| c.vertex == vertex) {
                Some(corner) if starts => corner.cut.1 = true,
                Some(corner) => corner.cut.0 = true,
                None => out.push(Corner {
                    vertex,
                    t,
                    rim: rim_at(body, vertex, rims, trace),
                    cut: (!starts, starts),
                }),
            }
        }
    }
    out
}

/// An operator's refusal while a cut of old edge `edge` is laid on `face`: a
/// curve that does not certify is an edge too short to.
fn written<T: geom_core::Real>(
    face: FaceKey,
    edge: EdgeKey,
    error: EulerOpError,
) -> ReplaceFaceError<T> {
    match error {
        EulerOpError::DescriptionUncertified { .. } => refused(face, CutTrouble::TooNear),
        error => ReplaceFaceError::Op {
            edge: Some(edge),
            error: error.from_driver(),
        },
    }
}

/// Whether `ring`, on the first of two faces a cut parted, lies on the
/// second.
fn ring_moves<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    (old, new): (FaceKey, FaceKey),
    ring: LoopKey,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let unread = || refused(old, CutTrouble::HoleSide);
    match crate::chord_join::ring_on_the_new_side(body, (old, new), ring, band) {
        Ok(side) => side.ok_or_else(unread),
        Err(crate::chord_join::JoinError::Escalated { diag, .. }) => {
            Err(ReplaceFaceError::Escalated { source: diag })
        }
        Err(_) => Err(unread()),
    }
}

/// Sorts `items` by where `at` puts each along the line.
fn order<T: Decide, X>(
    items: &mut [X],
    at: impl Fn(&X) -> T,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    for end in 1..items.len() {
        for k in (1..=end).rev() {
            let past = Margin::of(at(&items[k - 1]) - at(&items[k]));
            // question-mark: not-a-search — the order takes every one it compares.
            if decide(CutRead::Order, past, band).map_err(esc)? != Sign::Positive {
                break;
            }
            items.swap(k - 1, k);
        }
    }
    Ok(())
}

/// Makes `ring`, which a cut's kill parted from `face`'s outer loop, the
/// outer loop where it is the one that holds the other.
///
/// A wall that goes all the way round is bounded by loops that go round it,
/// and no hole does: the loop that runs along one of those is the outer one,
/// also where another cut joins it to a second and it comes back. On a wall
/// that does not go round, the two are read as islands.
fn designate<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    ring: LoopKey,
    (band, tol): (Band, Tol),
) -> Result<(), ReplaceFaceError<T>> {
    let outer = body.proven_face(face).record().outer;
    if goes_round(body, face, outer, band)? {
        return Ok(());
    }
    if !goes_round(body, face, ring, band)? && !holds(body, face, (ring, outer), (band, tol))? {
        return Ok(());
    }
    let Some(data) = body.get_face_mut(face) else {
        unreachable!("{face:?} was read above")
    };
    data.outer = ring;
    for r in &mut data.rings {
        if *r == ring {
            *r = outer;
        }
    }
    Ok(())
}

/// Whether `ring`'s inside holds `outer`, two loops of `face` that do not go
/// round its wall.
fn holds<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    (ring, outer): (LoopKey, LoopKey),
    (band, tol): (Band, Tol),
) -> Result<bool, ReplaceFaceError<T>> {
    let unread = || refused(face, CutTrouble::WhichHole);
    let mut apart = body.clone();
    let mut work = apart.begin_surgery();
    let made = work.mfkrh_piece_minting(ring, tol).map_err(|_| unread())?;
    let first = work
        .cycle_loop(ring)
        .ok()
        .and_then(|c| c.cycle().first().copied())
        .ok_or_else(unread)?;
    let walled = crate::chord_join::WalledOff {
        face: made.face,
        chord: edge_of(&work, first),
    };
    match crate::chord_join::loop_holds_outer(&*work, face, outer, walled, band) {
        Ok(holds) => Ok(holds),
        Err(crate::chord_join::JoinError::Escalated { diag, .. }) => {
            Err(ReplaceFaceError::Escalated { source: diag })
        }
        Err(_) => Err(unread()),
    }
}

/// Whether `lk` runs along an edge of the wall that goes round it: its
/// half-edges but the cuts it runs both sides of, chained across those, make
/// a cycle that turns once about the axis ([`crate::shell::turn_of`]).
fn goes_round<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    lk: LoopKey,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    use crate::shell::{Turn, TurnUnread, chained, turn_of};
    let surface = body.proven_face(face).expect_described();
    let (Some(halves), Some(chart)) = (body.loop_halves(lk), crate::chart::Chart::of(surface))
    else {
        return Ok(false);
    };
    let mine: BTreeSet<HalfEdgeKey> = halves.iter().copied().collect();
    let once = |he: &HalfEdgeKey| !body.mate(*he).is_some_and(|m| mine.contains(&m));
    for cycle in chained(body, halves.into_iter().filter(once).collect()) {
        let turn =
            turn_of(body, (surface, &chart), &cycle, band).map_err(|unread| match unread {
                TurnUnread::Undecided(source) => ReplaceFaceError::Escalated { source },
                TurnUnread::NoImage(_) => refused(face, CutTrouble::NoImage),
            })?;
        if turn == Turn::Once {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The corners of `faces` at `v`, each by the half-edge that leaves it.
fn corners_at<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &BTreeSet<FaceKey>,
    v: VertexKey,
) -> Vec<HalfEdgeKey> {
    let on_faces = |he: &HalfEdgeKey| {
        faces.contains(&proven(&body.loops, loop_of(body, *he), EntityId::Loop).face)
    };
    body.vertex_orbit_linked(v)
        .into_iter()
        .filter(on_faces)
        .collect()
}

/// The way `line` runs over the stretch `(t0, t1)` out of its start, or back
/// out of its end.
fn ray_along<T: Decide>(line: &Line<T>, (t0, t1): (T, T), backward: bool) -> WedgeSide<T> {
    let (from, dir) = if backward {
        (t1, line.dir.reversed())
    } else {
        (t0, line.dir)
    };
    let ends = (on(line, t0), on(line, t1));
    let reach = crate::cover::piece_reach(&Curve3::Line(*line), (t0, t1), ends, on(line, from));
    WedgeSide::along_side(dir, reach.into())
}

/// **The corner of `faces` at `v` whose wedge holds `ray`**
/// ([`crate::validate::wedge_holds_named`]), `None` where none does.
fn corner_holding<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &BTreeSet<FaceKey>,
    v: VertexKey,
    ray: WedgeSide<T>,
    band: Band,
) -> Result<Option<HalfEdgeKey>, ReplaceFaceError<T>> {
    for he in corners_at(body, faces, v) {
        let lk = loop_of(body, he);
        let face = proven(&body.loops, lk, EntityId::Loop).face;
        let unread = || refused(face, CutTrouble::Disagree);
        let before = proven(&body.half_edges, he, EntityId::HalfEdge).prev;
        let side = |he| crate::validate::side(body, he)?.2;
        let bounds = side(he).zip(body.mate(before).and_then(side));
        let (out, back) = bounds.ok_or_else(unread)?;
        // question-mark: which — the one corner that holds the cut.
        let normal = crate::validate::corner_normal(body, face, v, band)
            .map_err(|source| ReplaceFaceError::Escalated { source })?
            .ok_or_else(unread)?;
        if crate::validate::wedge_holds_named(
            &crate::rows::CUT_CORNER,
            normal,
            WedgeSide::of(&out),
            WedgeSide::of(&back),
            ray,
            band,
        )
        .map_err(esc)?
        {
            return Ok(Some(he));
        }
    }
    Ok(None)
}

/// Where `line`, the moved line of the cut `cut`, meets the edges of the
/// wall that `faces` make up, along it.
///
/// Every edge of the wall is met here, the cuts laid before this one among
/// them, and a touch refuses. So a cut laid from one landing to the next runs
/// into nothing between them, and no reading asks it again of the wall once it
/// is down.
fn landings<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &BTreeSet<FaceKey>,
    (cut, line): (EdgeKey, &Line<T>),
    band: Band,
) -> Result<Vec<Landing<T>>, ReplaceFaceError<T>> {
    let run = extent(body, faces, line);
    let carrier = Curve3::Line(*line);
    let own = Span::new(&carrier, run);
    let mut out: Vec<Landing<T>> = Vec::new();
    let mut held = BTreeSet::new();
    let mut asked = BTreeSet::new();
    for &face in faces {
        for he in body.proven_face(face).half_edges() {
            let edge = edge_of(body, he);
            if !asked.insert(edge) {
                continue;
            }
            let Some(curve) = body.proven_edge(edge).certified() else {
                continue;
            };
            let its = Span::new(curve.carrier(), curve.params());
            let met = geom_brep::curve_pair::meet(&own, &its, band).map_err(|refusal| {
                match crate::census::meeting_unread(
                    refusal.fault,
                    format_args!("a cut and {edge:?}"),
                ) {
                    Ok(why) => ReplaceFaceError::MovedEdgesUnread {
                        face,
                        edge: cut,
                        other: edge,
                        why,
                    },
                    Err(source) => ReplaceFaceError::Escalated { source },
                }
            })?;
            if met.shares_a_run() {
                return Err(refused(face, CutTrouble::Touches));
            }
            for m in met.points {
                let Hit::On { t, .. } = m.on_a else {
                    continue;
                };
                match m.on_b {
                    Hit::End(end) => {
                        let (a, b) = crate::query::edge_ends(body, edge);
                        let v = if end == SpanEnd::Start { a } else { b };
                        if !held.insert(v) {
                            continue;
                        }
                        let holds = |backward| {
                            let on = if backward { (run.0, t) } else { (t, run.1) };
                            let ray = ray_along(line, on, backward);
                            corner_holding(body, faces, v, ray, band).map(|c| c.is_some())
                        };
                        out.push(Landing {
                            t,
                            at: At::Vertex(v),
                            inside: (holds(true)?, holds(false)?),
                        });
                    }
                    Hit::On { t: s, .. } => {
                        if !matches!(m.kind, MeetingKind::Crossing) {
                            return Err(refused(face, CutTrouble::Touches));
                        }
                        let within = edge_faces(body, edge).iter().all(|f| faces.contains(f));
                        let inside = if within {
                            (true, true)
                        } else {
                            let enters = comes_onto(body, (face, he), (line, m.point, s), band)?;
                            (!enters, enters)
                        };
                        out.push(Landing {
                            t,
                            at: At::Edge(edge, s),
                            inside,
                        });
                    }
                }
            }
        }
    }
    order(&mut out, |l| l.t, band)?;
    Ok(out)
}

/// Whether `line` comes onto `face` where it crosses half-edge `he` at `p`,
/// at the parameter `s` of its edge: the face is on the left of `he`, looking
/// from outside.
fn comes_onto<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    (face, he): (FaceKey, HalfEdgeKey),
    (line, p, s): (&Line<T>, Point3<T>, T),
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let unread = || refused(face, CutTrouble::Disagree);
    let normal = match crate::face_normal::face_outward_normal_at(body, face, p, band) {
        Ok(normal) => normal.ok_or_else(unread)?.vec(),
        Err(crate::face_normal::NormalAtError::Escalated { diag, .. }) => {
            return Err(ReplaceFaceError::Escalated { source: diag });
        }
        Err(_) => return Err(unread()),
    };
    let surface = body.proven_face(face).expect_described();
    let arm = crate::chart::Chart::of(surface)
        .ok_or_else(unread)?
        .radial(p);
    let edge = edge_of(body, he);
    let along = (body.proven_edge(edge).certified())
        .ok_or_else(unread)?
        .carrier()
        .deriv(s)
        .normalize();
    let left = normal.dot(along.cross(line.dir.get())) * arm;
    let sign = decide(CutRead::Enters, Margin::of(left), band).map_err(esc)?;
    let runs = proven(&body.edges, edge, EntityId::Edge).he_plus == he;
    Ok((sign == Sign::Positive) == runs)
}

/// The stretch of `line` that the corners of `faces` lie beside, run on at
/// both ends by its own length.
fn extent<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &BTreeSet<FaceKey>,
    line: &Line<T>,
) -> (T, T) {
    let halves = faces
        .iter()
        .flat_map(|&f| body.proven_face(f).half_edges())
        .map(|he| {
            let start = proven(&body.half_edges, he, EntityId::HalfEdge).start;
            let p = body.linked_vertex_point(start, EntityId::HalfEdge(he), "start");
            (p - line.origin).dot(line.dir.get())
        });
    let run = halves.fold(None, |run: Option<(T, T)>, t| {
        Some(run.map_or((t, t), |(a, b)| (a.min(t), b.max(t))))
    });
    let (a, b) = run.unwrap_or((T::zero(), T::one()));
    let more = b - a;
    (a - more, b + more)
}

/// The vertex at each landing that `stretches` end at, split into the edge
/// it is on where it is on one.
fn split_at<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    trace: &mut Trace,
    landings: &[Landing<T>],
    stretches: &[Stretch],
    (band, tol): (Band, Tol),
) -> Result<BTreeMap<usize, VertexKey>, ReplaceFaceError<T>> {
    let mut out = BTreeMap::new();
    let used: BTreeSet<usize> = stretches
        .iter()
        .flat_map(|s| [s.from, s.from + 1])
        .collect();
    let mut splits: BTreeMap<EdgeKey, Vec<(usize, T)>> = BTreeMap::new();
    for l in used {
        match landings[l].at {
            At::Vertex(v) => {
                out.insert(l, v);
            }
            At::Edge(edge, s) => splits.entry(edge).or_default().push((l, s)),
        }
    }
    for (edge, mut splits) in splits {
        // The first child of a split keeps its edge's key, so the splits of
        // one edge go from its end to its start. A parameter is in metres at
        // the speed the edge starts with.
        let speed = (body.proven_edge(edge).certified())
            .map_or(T::one(), |c| c.carrier().deriv(c.params().0).norm());
        order(&mut splits, |&(_, s)| -s * speed, band)?;
        let face = edge_faces(body, edge)[0];
        for (l, s) in splits {
            let made = body
                .split_edge(edge, s, tol)
                .map_err(|error| written(face, edge, error))?;
            trace.split(edge, made.new_edge);
            out.insert(l, made.vertex);
        }
    }
    Ok(out)
}

/// Whether `face` is shown to hold `p`, a point of its surface, strictly.
fn over_face<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    band: Band,
) -> bool {
    crate::cover::placement_in_face(body, face, p, band)
        == Some(crate::contain::FaceContainment::In)
}

/// The point of `line` at `t`.
fn on<T: geom_core::Real>(line: &Line<T>, t: T) -> Point3<T> {
    line.origin + line.dir.get() * t
}

fn edge_of<T: geom_core::Real>(body: &Body<T>, he: HalfEdgeKey) -> EdgeKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).edge
}

fn loop_of<T: geom_core::Real>(body: &Body<T>, he: HalfEdgeKey) -> LoopKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).parent_loop
}
