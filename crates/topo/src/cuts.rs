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
//! [`displaced`] and [`passed`] read which lines of cuts that happens to,
//! before anything is written. [`TakenOff::of`] takes the cuts of one line
//! off the body, the offset door moves what is left, and
//! [`TakenOff::lay`] lays the line again at its own angle, between the
//! loops it meets on the moved wall.

use geom::{Curve3, Line};
use geom_brep::curve_pair::{Hit, MeetingKind, Span, SpanEnd};
use geom_brep::{EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, MappedCurve};
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Point3, Sign, Tol, Vec3};

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, VertexKey};
use crate::euler::{FaceSurface, MefSite};
use crate::euler_ring::MekrSite;
use crate::geometry::SurfaceKey;
use crate::live::proven;
use crate::moved_cells::{Laid, LineTrace, Trace};
use crate::replace_face::ReplaceFaceError;

/// Review probe: whether mutant `n` is on (`R11443_MUT`).
#[allow(clippy::disallowed_methods)]
pub(crate) fn mutant(n: u32) -> bool {
    static ON: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();
    ON.get_or_init(|| std::env::var("R11443_MUT").unwrap_or_default().split(',').filter_map(|x| x.parse().ok()).collect()).contains(&n)
}

geom_core::decisions! {
    /// How a straight cut of a round wall stands to what is on the wall.
    pub enum CutRead {
        /// Two cuts are on one line.
        OneLine,
        /// A point is on the cut's side of the axis.
        Facing,
        /// Which side of the cut a point is on.
        Side,
        /// Which way round two directions at a point of the wall turn.
        Turn,
        /// One place on the line is past another.
        Order,
        /// A loop goes round the wall.
        Winds,
    }
}

/// Why a cut could not be laid again on the moved wall
/// ([`ReplaceFaceError::CutNotLaid`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutTrouble {
    /// The cut touches an edge of the moved wall without crossing it.
    Touches,
    /// The cut would part the moved wall into other faces than it had: one
    /// is lost, or one is in two pieces.
    OtherFaces,
    /// The kernel does not read what the cut does there: a case not built.
    Unread(&'static str),
}

impl CutTrouble {
    /// The refusal as a person reads it, `other` the other size to try.
    pub(crate) fn write(self, f: &mut core::fmt::Formatter<'_>, other: &str) -> core::fmt::Result {
        let turned = "turn that wall so that its cut stands elsewhere";
        match self {
            Self::Touches => write!(
                f,
                "a straight cut of a round wall, a seam or an edge between two of its faces, \
                 touches another edge of the moved wall without crossing it. Recourse: {turned}, \
                 or use a {other}"
            ),
            Self::OtherFaces => write!(
                f,
                "a straight cut of a round wall would part the moved wall into other faces than \
                 it had. Recourse: {turned}, or use a {other}"
            ),
            Self::Unread(what) => write!(
                f,
                "a straight cut of a round wall meets other edges once the wall has moved, and \
                 the kernel does not read {what}. {}",
                geom_core::predicate::NOT_YET_ENDING
            ),
        }
    }
}

/// One cut of a line, as it was.
#[derive(Clone, Copy, Debug)]
struct Piece<T: geom_core::Real> {
    edge: EdgeKey,
    /// Its extent along the line.
    span: (T, T),
    /// The face on the left of the line, looking from outside, and the
    /// one on its right.
    sides: [FaceKey; 2],
    /// Whether the edge runs the line's way.
    forward: bool,
    wrap: bool,
    declared: Option<MappedCurve<T>>,
}

/// The cuts of one line on one chart.
#[derive(Clone, Debug)]
pub(crate) struct CutLine<T: geom_core::Real> {
    chart: SurfaceKey,
    line: Line<T>,
    pieces: Vec<Piece<T>>,
}

fn esc<T: geom_core::Real, N: geom_core::decision::Decision>(
    source: geom_core::Escalation<N>,
) -> ReplaceFaceError<T> {
    ReplaceFaceError::Escalated {
        source: source.erased(),
    }
}

impl<T: Decide + crate::props::AtRestPolicy> CutLine<T> {
    /// Every line of straight cuts on the round charts `faces` wear, in
    /// edge order.
    pub(crate) fn all(
        body: &Body<T>,
        faces: impl IntoIterator<Item = FaceKey>,
        band: Band,
    ) -> Vec<Self> {
        choosing(|| {
            let mut lines: Vec<Self> = Vec::new();
            let mut seen = std::collections::BTreeSet::new();
            for face in faces {
                let view = body.proven_face(face);
                let chart = view.record().surface;
                if !matches!(
                    view.surface(),
                    Ok(geom::Surface::Cylinder { .. } | geom::Surface::Cone { .. })
                ) {
                    continue;
                }
                for edge in view.edge_set() {
                    if !seen.insert(edge) {
                        continue;
                    }
                    let Some((line, piece)) = Self::piece(body, edge, chart) else {
                        continue;
                    };
                    // Two cuts that the band does not tell to be on one line are
                    // two lines, each laid on its own.
                    let held = lines.iter_mut().filter(|l| l.chart == chart).find_map(|l| {
                        let one = on_one_line(&l.line, &line, piece.span, band);
                        let along = piece.along(&line, &l.line, band);
                        one.is_ok_and(|one| one).then_some(l).zip(along.ok())
                    });
                    match held {
                        Some((held, piece)) => held.pieces.push(piece),
                        None => lines.push(Self {
                            chart,
                            line,
                            pieces: vec![piece],
                        }),
                    }
                }
            }
            lines
        })
    }

    fn piece(body: &Body<T>, edge: EdgeKey, chart: SurfaceKey) -> Option<(Line<T>, Piece<T>)> {
        let view = body.edge(edge)?;
        let curve = view.certified()?;
        let line = curve.carrier().as_line()?;
        let EdgeDescription::Chart(c) = curve.description() else {
            return None;
        };
        let face = |he| body.face_of_half_edge(he);
        let record = view.record();
        let sides = [face(record.he_plus)?, face(record.he_minus)?];
        if sides
            .iter()
            .any(|&f| body.proven_face(f).record().surface != chart)
        {
            return None;
        }
        let spec = curve.restated_spec();
        let declared = match spec.description {
            EdgeDescriptionSpec::Chart { declared, .. } => declared,
            _ => None,
        };
        Some((
            line,
            Piece {
                edge,
                span: curve.params(),
                sides,
                forward: true,
                wrap: c.wrap,
                declared,
            },
        ))
    }

    /// The line, with the translation that `moved` gives it.
    fn moving(self, moved: &impl Move<T>) -> Option<(Self, Vec3<T>)> {
        let mid = on(&self.line, self.pieces[0].span.0);
        let delta = moved.line(self.chart, &self.line, mid)?;
        Some((self, delta))
    }

    /// The vertices its cuts end at.
    fn ends(&self, body: &Body<T>) -> Vec<VertexKey> {
        let mut out = Vec::new();
        for piece in &self.pieces {
            if let Some((a, b)) = body.edge_vertices(piece.edge) {
                out.extend([a, b]);
            }
        }
        out
    }
}

impl<T: Decide> Piece<T> {
    /// The piece read along `to`, where it was read along `from`, a line
    /// running the same way or the other.
    fn along(
        self,
        from: &Line<T>,
        to: &Line<T>,
        band: Band,
    ) -> Result<Self, geom_core::Escalation<CutRead>> {
        let at = |t: T| (on(from, t) - to.origin).dot(to.dir.get());
        let (a, b) = (at(self.span.0), at(self.span.1));
        Ok(match decide(CutRead::Order, Margin::of(b - a), band)? {
            Sign::Negative => {
                let [l, r] = self.sides;
                let [l, r] = if mutant(21) { [r, l] } else { [l, r] };
                Self {
                    span: (b, a),
                    sides: [r, l],
                    forward: !self.forward,
                    ..self
                }
            }
            Sign::Zero | Sign::Positive => Self {
                span: (a, b),
                ..self
            },
        })
    }
}

/// Whether two lines of one chart are one, over `span` of the second.
fn on_one_line<T: Decide>(
    a: &Line<T>,
    b: &Line<T>,
    span: (T, T),
    band: Band,
) -> Result<bool, geom_core::Escalation<CutRead>> {
    for t in [span.0, span.1] {
        let off = a.distance(on(b, t));
        // question-mark: not-a-search — both ends have to be on the line.
        if decide(CutRead::OneLine, Margin::of(off), band)? != Sign::Zero {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Which side of the cut through `at` the point `p` is on, looking from
/// outside a wall about `axis`: `None` where it is on the far side of the
/// axis.
fn side<T: Decide>(
    axis: &Line<T>,
    at: Point3<T>,
    p: Point3<T>,
    band: Band,
) -> Result<Option<Sign>, geom_core::Escalation<CutRead>> {
    let radial = |q: Point3<T>| (q - axis.origin).reject_from(axis.dir.get());
    let (r, w) = (radial(at).normalize(), radial(p));
    if decide(CutRead::Facing, Margin::of(r.dot(w)), band)? != Sign::Positive {
        return Ok(None);
    }
    decide(
        CutRead::Side,
        Margin::of(axis.dir.get().dot(r.cross(w))),
        band,
    )
    .map(Some)
}

/// The axis of a round wall.
fn axis_of<T: geom_core::Real>(surface: &geom::Surface<T>) -> Option<Line<T>> {
    match surface {
        geom::Surface::Cylinder { frame, .. } | geom::Surface::Cone { frame, .. } => Some(Line {
            origin: frame.origin(),
            dir: frame.axis_unit(),
        }),
        _ => None,
    }
}

/// What a move does to a surface and to a line on it: the surface it
/// becomes, and the line's translation.
pub(crate) trait Move<T: geom_core::Real> {
    fn surface(&self, key: SurfaceKey) -> geom::Surface<T>;
    fn line(&self, key: SurfaceKey, line: &Line<T>, mid: Point3<T>) -> Option<Vec3<T>>;
}

/// **Runs `ask`, which chooses the lines that are laid again, off the
/// record** (`docs/predicate-dimension-audit.md` F98). The choice answers
/// nothing: what is laid is read as it is laid, and what is not laid is read
/// on the moved body, each on the record.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the choice of the cuts to lay again, F98"
)]
fn choosing<R>(ask: impl FnOnce() -> R) -> R {
    geom_core::k_stats::unlogged("F98", ask)
}

/// How many times `line` meets `surface` over `run`, where that reads.
fn meets<T: Decide + crate::props::AtRestPolicy>(
    line: Line<T>,
    run: (T, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Option<usize> {
    let carrier = Curve3::Line(line);
    geom_brep::curve_face::cross(&Span::new(&carrier, run), surface, band)
        .ok()
        .map(|c| c.meetings.len())
}

/// **The first line whose cuts meet the walls beside them another number of
/// times once both have moved.**
pub(crate) fn displaced<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    lines: Vec<CutLine<T>>,
    moved: &impl Move<T>,
    band: Band,
) -> Option<(CutLine<T>, Vec3<T>)> {
    let changed = |line: &CutLine<T>| {
        let mid = on(&line.line, line.pieces[0].span.0);
        let Some(delta) = moved.line(line.chart, &line.line, mid) else {
            return false;
        };
        let after = Line {
            origin: line.line.origin + delta,
            ..line.line
        };
        let faces: std::collections::BTreeSet<FaceKey> =
            line.pieces.iter().flat_map(|p| p.sides).collect();
        let mut beside = std::collections::BTreeSet::new();
        for &face in &faces {
            for he in body.proven_face(face).half_edges() {
                let across = body
                    .mate(he)
                    .and_then(|m| body.face_of_half_edge(m))
                    .map(|f| body.proven_face(f).record().surface);
                if let Some(key) = across.filter(|&k| k != line.chart) {
                    beside.insert(key);
                }
            }
        }
        let run = extent(body, &faces, &line.line);
        beside.into_iter().any(|key| {
            let Some(before) = described(body, key) else {
                return false;
            };
            if matches!(before, geom::Surface::Plane { .. }) {
                return false;
            }
            let (then, now) = (
                meets(line.line, run, before, band),
                meets(after, run, &moved.surface(key), band),
            );
            if mutant(4) { return now > then; }
            if mutant(5) { return now < then; }
            then != now
        }) || mutant(19)
    };
    if mutant(1) || mutant(3) { return None; }
    let line = choosing(|| lines.into_iter().find(changed))?;
    line.moving(moved)
}

/// The stretch of `line` its faces' corners lie beside, run on at both
/// ends by its own length.
fn extent<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &std::collections::BTreeSet<FaceKey>,
    line: &Line<T>,
) -> (T, T) {
    let mut run: Option<(T, T)> = None;
    for &face in faces {
        for he in body.proven_face(face).half_edges() {
            let start = proven(&body.half_edges, he, EntityId::HalfEdge).start;
            let p = body.linked_vertex_point(start, EntityId::HalfEdge(he), "start");
            let t = (p - line.origin).dot(line.dir.get());
            run = Some(run.map_or((t, t), |(a, b)| (a.min(t), b.max(t))));
        }
    }
    let (a, b) = run.unwrap_or((T::zero(), T::one()));
    let more = b - a;
    (a - more, b + more)
}

/// **The first line that a corner of its faces passes**: a corner that ends
/// none of its cuts and stands on one side of them before the move and not
/// after it.
pub(crate) fn passed<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    lines: Vec<CutLine<T>>,
    moved: &impl Move<T>,
    corners: &std::collections::BTreeMap<VertexKey, Point3<T>>,
    band: Band,
) -> Option<(CutLine<T>, Vec3<T>)> {
    let turned = |line: &CutLine<T>| {
        let Some(axis) = described(body, line.chart).and_then(axis_of) else {
            return false;
        };
        let own = line.ends(body);
        let at = on(&line.line, line.pieces[0].span.0);
        let faces: std::collections::BTreeSet<FaceKey> =
            line.pieces.iter().flat_map(|p| p.sides).collect();
        let mut asked = std::collections::BTreeSet::new();
        faces
            .iter()
            .flat_map(|&f| body.proven_face(f).half_edges())
            .any(|he| {
                let v = proven(&body.half_edges, he, EntityId::HalfEdge).start;
                let Some(&to) = corners.get(&v) else {
                    return false;
                };
                if own.contains(&v) || !asked.insert(v) || on_one_pair(body, v) {
                    return false;
                }
                let from = body.linked_vertex_point(v, EntityId::HalfEdge(he), "start");
                let now = side(&axis, at, to, band);
                match (side(&axis, at, from, band), now) {
                    (Ok(Some(a)), Ok(Some(b))) => a != b,
                    (_, Err(_)) => true,
                    _ => false,
                }
            })
    };
    if mutant(2) || mutant(3) { return None; }
    let line = choosing(|| lines.into_iter().find(turned))?;
    line.moving(moved)
}

/// A line of cuts that was taken off, with what laying it again needs.
pub(crate) struct TakenOff<T: geom_core::Real> {
    line: CutLine<T>,
    /// The line's translation.
    delta: Vec3<T>,
    /// Each face that died, and the one it is part of.
    dead: Vec<(FaceKey, FaceKey)>,
    /// The corners the cuts ended at, along the line.
    freed: Vec<VertexKey>,
    /// The joins made where they went: the edge kept, and the one gone.
    joined: Vec<(EdgeKey, EdgeKey)>,
}

/// Joins the edges that meet at the corners `freed` alone: each edge kept,
/// and the one gone into it.
fn join_freed<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    freed: &[VertexKey],
    tol: Tol,
) -> Result<Vec<(EdgeKey, EdgeKey)>, ReplaceFaceError<T>> {
    let joins = crate::replace_face::staged_join(body, true, tol, &|v| freed.contains(&v))?;
    Ok(joins.iter().map(|join| (join.kept, join.gone)).collect())
}

/// Where the moved line meets a loop of its faces.
struct Landing<T: geom_core::Real> {
    t: T,
    at: At<T>,
    /// Whether the line is on the face just before it, and just after.
    inside: (bool, bool),
}

enum At<T> {
    Vertex(VertexKey),
    Edge(EdgeKey, T),
}

fn refused<T: geom_core::Real>(face: FaceKey, why: CutTrouble) -> ReplaceFaceError<T> {
    ReplaceFaceError::CutNotLaid { face, why }
}

impl<T: Decide + crate::props::AtRestPolicy> TakenOff<T> {
    /// Takes `line`'s cuts off `body`.
    pub(crate) fn of(
        body: &mut Body<T>,
        line: CutLine<T>,
        delta: Vec3<T>,
        band: Band,
        tol: Tol,
    ) -> Result<Self, ReplaceFaceError<T>> {
        let op = |edge| {
            move |error: crate::euler::EulerOpError| ReplaceFaceError::Op {
                edge: Some(edge),
                error: error.from_driver(),
            }
        };
        let mut line = line;
        order(&mut line.pieces, |p| p.span.0, band)?;
        let mut freed = Vec::new();
        for piece in &line.pieces {
            let Some((a, b)) = body.edge_vertices(piece.edge) else {
                unreachable!("{:?} was read off this body", piece.edge)
            };
            let ends = if piece.forward { [a, b] } else { [b, a] };
            freed.extend(
                ends.into_iter()
                    .filter(|v| !freed.contains(v))
                    .collect::<Vec<_>>(),
            );
        }
        let mut dead: Vec<(FaceKey, FaceKey)> = Vec::new();
        // The kills that merge two faces go first: what is left is then on
        // one face.
        let mut left: Vec<EdgeKey> = line.pieces.iter().map(|p| p.edge).collect();
        while !left.is_empty() {
            let across = left.iter().position(|&e| {
                let (a, b) = edge_faces(body, e);
                a != b
            });
            let edge = left.remove(across.unwrap_or(0));
            let record = proven(&body.edges, edge, EntityId::Edge).clone();
            let (fp, fm) = edge_faces(body, edge);
            if fp != fm {
                // The dying side must be its face's outer loop.
                let outer = |he: HalfEdgeKey, f: FaceKey| {
                    proven(&body.half_edges, he, EntityId::HalfEdge).parent_loop
                        == body.proven_face(f).record().outer
                };
                let (he, dies, keeps) = if outer(record.he_minus, fm) {
                    (record.he_minus, fm, fp)
                } else if outer(record.he_plus, fp) {
                    (record.he_plus, fp, fm)
                } else {
                    return Err(refused(fp, CutTrouble::Unread("a cut between two rings")));
                };
                for ring in body.proven_face(dies).record().rings.clone() {
                    body.ring_move_minting(ring, keeps, tol).map_err(op(edge))?;
                }
                body.kef_minting(he, tol).map_err(op(edge))?;
                for (_, into) in &mut dead {
                    if *into == dies {
                        *into = keeps;
                    }
                }
                dead.push((dies, keeps));
                continue;
            }
            let tip = |he: HalfEdgeKey| {
                proven(&body.half_edges, he, EntityId::HalfEdge).next == body.mate(he).unwrap_or(he)
            };
            if tip(record.he_plus) || tip(record.he_minus) {
                return Err(refused(fp, CutTrouble::Unread("a cut with a loose end")));
            }
            let (p, m) = (record.he_plus, record.he_minus);
            let killed = body.kemr_minting(p, m, tol).map_err(op(edge))?;
            designate(body, fp, killed.ring, (band, tol))?;
        }
        // A corner that only the cuts made is on no wall of its own, and the
        // move would have nothing to place it by.
        let joined = join_freed(body, &freed, tol)?;
        Ok(Self {
            line,
            delta,
            dead,
            freed,
            joined,
        })
    }

    /// **The refusal of an `edge` that turned over because it ends at a
    /// corner the cuts alone made**, or `None` for any other edge. Such a
    /// corner is no corner of the solid and is joined away with the cuts; one
    /// between two arcs stated on curves of their own, as a file states them,
    /// is left, and where the move puts it says nothing of the walls.
    pub(crate) fn unjoined(&self, body: &Body<T>, edge: EdgeKey) -> Option<ReplaceFaceError<T>> {
        let (a, b) = body.edge_vertices(edge)?;
        let left = |v: &VertexKey| self.freed.contains(v) && on_one_pair(body, *v);
        (left(&a) || left(&b)).then(|| {
            refused(
                self.line.pieces[0].sides[0],
                CutTrouble::Unread("how two arcs that the cut parted run on into each other"),
            )
        })
    }

    /// The faces of `faces` that still stand.
    pub(crate) fn standing(&self, faces: &[FaceKey]) -> Vec<FaceKey> {
        let died = |f: &FaceKey| self.dead.iter().any(|(d, _)| d == f);
        faces.iter().copied().filter(|f| !died(f)).collect()
    }

    /// Lays the line again on `body`, which has moved, and joins the
    /// corners that taking it off left, writing what became of each cell in
    /// `trace`. The edges it laid come back.
    pub(crate) fn lay(
        self,
        body: &mut Body<T>,
        trace: &mut Trace,
        band: Band,
        tol: Tol,
    ) -> Result<Vec<EdgeKey>, ReplaceFaceError<T>> {
        trace.joined_before(&self.joined);
        let line = Line {
            origin: self.line.line.origin + self.delta,
            ..self.line.line
        };
        // Every edge laid is a piece of one line, stated once.
        let carrier = geom_brep::StatedCurve::new(Curve3::Line(line));
        let faces: std::collections::BTreeSet<FaceKey> = self
            .line
            .pieces
            .iter()
            .flat_map(|p| p.sides)
            .map(|f| self.standing_for(f))
            .collect();
        let mut owed: Vec<FaceKey> = self.dead.iter().map(|x| x.0).collect();
        let mut laid = Vec::new();
        let mut faces: Vec<FaceKey> = faces.into_iter().collect();
        if mutant(12) { faces.reverse(); }
        let faces_set: std::collections::BTreeSet<FaceKey> = faces.iter().copied().collect();
        for &face in &faces {
            let found = landings(body, face, &line, extent(body, &faces_set, &line), band)?;
            let stretches = self.stretches(face, &found, band)?;
            let corners = corners(body, trace, &found, &stretches, (band, tol))?;
            for stretch in stretches {
                let ((from, to), along) = (
                    stretch.landings,
                    (found[stretch.landings.0].t, found[stretch.landings.1].t),
                );
                let at = (corners[&from], corners[&to]);
                let edge = self.join(
                    body,
                    trace,
                    face,
                    (&line, &carrier, along),
                    at,
                    &stretch,
                    &mut owed,
                    (band, tol),
                )?;
                laid.push(Laid {
                    edge,
                    pieces: stretch.pieces.iter().map(|p| (p.edge, p.forward)).take(if mutant(16) { 1 } else { 99 }).collect(),
                    ends: [at.0, at.1],
                });
            }
        }
        if mutant(26) {
            // The laid edges in the line's order, which `Trace::vertices` reads them in.
            let at = |body: &Body<T>, l: &Laid| (body.point_of(l.ends[0], proven(&body.vertices, l.ends[0], EntityId::Vertex)) - line.origin).dot(line.dir.get());
            for end in 1..laid.len() { for k in (1..=end).rev() {
                if decide(CutRead::Order, Margin::of(at(body, &laid[k - 1]) - at(body, &laid[k])), band).map_err(esc)? == Sign::Positive { laid.swap(k - 1, k); }
            } }
        }
        if let Some(&face) = owed.first() {
            return Err(refused(face, CutTrouble::OtherFaces));
        }
        let edges = laid.iter().map(|l| l.edge).collect();
        let joins = join_freed(body, &self.freed, tol)?;
        for &join in &joins {
            trace.joined(join);
        }
        trace.lines.push(LineTrace {
            chart: self.line.chart,
            ended: self.freed,
            laid,
        });
        Ok(edges)
    }

    /// The face that `f` is part of while the cuts are off.
    fn standing_for(&self, f: FaceKey) -> FaceKey {
        self.dead.iter().find(|(d, _)| *d == f).map_or(f, |x| x.1)
    }

    /// The stretches of the moved line inside `face` that a cut ran along,
    /// each from one landing to the next, with the cuts that did.
    fn stretches(
        &self,
        face: FaceKey,
        landings: &[Landing<T>],
        band: Band,
    ) -> Result<Vec<Stretch<T>>, ReplaceFaceError<T>> {
        let mut out = Vec::new();
        for (k, pair) in landings.windows(2).enumerate() {
            if pair[0].inside.1 != pair[1].inside.0 {
                return Err(refused(
                    face,
                    CutTrouble::Unread("the wall's edges do not agree where the cut is on it"),
                ));
            }
            if !pair[0].inside.1 {
                continue;
            }
            let mut pieces = Vec::new();
            for piece in &self.line.pieces {
                let over = pair[1].t.min(piece.span.1) - pair[0].t.max(piece.span.0);
                // question-mark: not-a-search — every cut along the stretch is wanted.
                if decide(CutRead::Order, Margin::of(over), band).map_err(esc)? == Sign::Positive {
                    pieces.push(*piece);
                }
            }
            if !pieces.is_empty() {
                out.push(Stretch {
                    landings: (k, k + 1),
                    pieces,
                });
            }
        }
        Ok(out)
    }

    /// Lays one stretch as an edge of `face`: it opens a ring into the
    /// face's outer loop, or parts the face in two, and then the new part
    /// is the dead face that was on its side.
    #[allow(clippy::too_many_arguments)]
    fn join(
        &self,
        body: &mut Body<T>,
        trace: &mut Trace,
        face: FaceKey,
        (line, carrier, (t0, t1)): (&Line<T>, &geom_brep::StatedCurve<T>, (T, T)),
        (from, to): (VertexKey, VertexKey),
        stretch: &Stretch<T>,
        owed: &mut Vec<FaceKey>,
        (band, tol): (Band, Tol),
    ) -> Result<EdgeKey, ReplaceFaceError<T>> {
        let dir = line.dir.get();
        let [out, back] = [(from, dir), (to, -dir)].map(|(v, d)| leaving(body, face, v, d, band));
        let (out, back) = (out?, back?);
        let loop_of =
            |body: &Body<T>, he| proven(&body.half_edges, he, EntityId::HalfEdge).parent_loop;
        let chart = body.proven_face(face).record().surface;
        let piece = &stretch.pieces[0];
        // An authored record goes with the cut, moved as the wall moved it
        // and running from where the new edge starts to where it ends.
        let declared = |carrier: &geom_brep::StatedCurve<T>, [a, b]: [T; 2]| {
            let ends = (on(line, a), on(line, b));
            let moved = |record| {
                let (delta, edge) = (if mutant(9) { self.delta * T::zero() } else { self.delta }, piece.edge);
                crate::offset_restate::record_between(record, delta, carrier, ends, edge, band)
            };
            if mutant(23) { return Ok(None); }
            piece.declared.map(moved).transpose()
        };
        let spec = |backward: bool| -> Result<EdgeCurveSpec<T>, ReplaceFaceError<T>> {
            let (carrier, span, ends) = if backward {
                (carrier.reversed(), (-t1, -t0), [t1, t0])
            } else {
                (carrier.clone(), (t0, t1), [t0, t1])
            };
            Ok(EdgeCurveSpec {
                description: EdgeDescriptionSpec::Chart {
                    surface: chart,
                    image: None,
                    wrap: piece.wrap,
                    declared: declared(&carrier, ends)?,
                },
                carrier,
                param_start: span.0,
                param_end: span.1,
            })
        };
        let op = |error: crate::euler::EulerOpError| ReplaceFaceError::Op {
            edge: Some(piece.edge),
            error: error.from_driver(),
        };
        let (lo, lb) = (loop_of(body, out), loop_of(body, back));
        if lo != lb {
            // The outer loop is the one that stands.
            let (target, ring, backward) = if lb == body.proven_face(face).record().outer {
                (back, out, true)
            } else {
                (out, back, false)
            };
            let made = body
                .mekr(MekrSite::Cycles { target, ring }, spec(backward)?, tol)
                .map_err(op)?;
            return Ok(made.edge);
        }
        // The run from `out` to `back` is on the line's right, and the run
        // the new face takes starts at the first half named.
        let [left, right] = piece.sides;
        let own = trace.face(face);
        let taken = |side: FaceKey, other: FaceKey| {
            owed.iter()
                .position(|&f| f == side)
                .filter(|_| other == own)
        };
        let (k, he1, he2, backward) = if let Some(k) = taken(right, left) {
            if mutant(6) { (k, back, out, true) } else { (k, out, back, false) }
        } else if let Some(k) = taken(left, right) {
            if mutant(6) { (k, out, back, false) } else { (k, back, out, true) }
        } else {
            return Err(refused(piece.sides[0], CutTrouble::OtherFaces));
        };
        let rings = body.proven_face(face).record().rings.clone();
        let made = body
            .mef(
                MefSite::Chords { he1, he2 },
                spec(backward)?,
                FaceSurface::Inherit,
                tol,
            )
            .map_err(op)?;
        { let old = owed.remove(k); if !mutant(17) { trace.faces.insert(made.face, old); } }
        for ring in rings {
            if ring_moves(body, (face, made.face), ring, band)? != mutant(10) {
                body.ring_move_minting(ring, made.face, tol).map_err(op)?;
            }
        }
        Ok(made.edge)
    }
}

/// A stretch of the moved line that is laid.
struct Stretch<T: geom_core::Real> {
    /// The landings it runs between.
    landings: (usize, usize),
    /// The cuts that ran along it, at least one.
    pieces: Vec<Piece<T>>,
}

/// Whether `ring`, on the first of two faces a cut parted, lies on the
/// second.
fn ring_moves<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    (old, new): (FaceKey, FaceKey),
    ring: LoopKey,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let unread = || {
        refused(
            old,
            CutTrouble::Unread("which side of the cut a hole is on"),
        )
    };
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

/// The two faces `edge` lies between, its plus half's first.
fn edge_faces<T: geom_core::Real>(body: &Body<T>, edge: EdgeKey) -> (FaceKey, FaceKey) {
    let record = proven(&body.edges, edge, EntityId::Edge);
    let face = |he| {
        body.face_of_half_edge(he)
            .unwrap_or_else(|| unreachable!("{he:?} is a live edge's half"))
    };
    (face(record.he_plus), face(record.he_minus))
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
    if mutant(22) || goes_round(body, face, outer, band)? {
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
    let unread = || refused(face, CutTrouble::Unread("which of two loops is a hole"));
    let mut apart = body.clone();
    let mut work = apart.begin_surgery();
    let made = work.mfkrh_piece_minting(ring, tol).map_err(|_| unread())?;
    let first = loop_first(&work, ring).ok_or_else(unread)?;
    let chord = proven(&work.half_edges, first, EntityId::HalfEdge).edge;
    let walled = crate::chord_join::WalledOff {
        face: made.face,
        chord,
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
/// a cycle whose edges' turns about the axis add up to a whole one.
fn goes_round<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    lk: LoopKey,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let surface = body.proven_face(face).expect_described();
    let (Ok(cycle), Some(axis)) = (body.cycle_loop(lk), axis_of(surface)) else {
        return Ok(false);
    };
    let halves = cycle.cycle();
    let mine: std::collections::BTreeSet<HalfEdgeKey> = halves.iter().copied().collect();
    let both = |he: HalfEdgeKey| body.mate(he).is_some_and(|m| mine.contains(&m));
    let next = |he: HalfEdgeKey| proven(&body.half_edges, he, EntityId::HalfEdge).next;
    let mut read = std::collections::BTreeSet::new();
    for &start in halves.iter().filter(|&&he| !both(he)) {
        if read.contains(&start) {
            continue;
        }
        let (mut turn, mut lever): (T, Option<T>) = (T::zero(), None);
        let mut he = start;
        while read.insert(he) {
            let half = proven(&body.half_edges, he, EntityId::HalfEdge);
            let p = body.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start");
            let off = axis.distance(p);
            lever = Some(lever.map_or(off, |l| l.min(off)));
            if let Some(curve) = body.proven_edge(half.edge).certified() {
                let (t0, t1) = curve.params();
                // question-mark: not-a-search — every edge's turn is summed.
                let image = geom_brep::chart_pcurve_over(curve.carrier(), t0, t1, surface, band)
                    .map_err(|_| refused(face, CutTrouble::Unread("an edge with no image")))?;
                let along = image.eval(t1).x - image.eval(t0).x;
                let plus = proven(&body.edges, half.edge, EntityId::Edge).he_plus;
                turn = if plus == he {
                    turn + along
                } else {
                    turn - along
                };
            }
            he = half.next;
            while both(he) {
                he = body.mate(he).map_or(start, next);
            }
        }
        let past = (turn.abs() - T::pi()) * lever.unwrap_or_else(T::one);
        // question-mark: not-a-search — a turn is zero or whole, a half turn off the band.
        if decide(CutRead::Winds, Margin::of(past), band).map_err(esc)? == Sign::Positive {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The direction half-edge `he` leaves its start in.
fn departs<T: Decide + crate::props::AtRestPolicy>(body: &Body<T>, he: HalfEdgeKey) -> Vec3<T> {
    let half = proven(&body.half_edges, he, EntityId::HalfEdge);
    let Some(curve) = body.proven_edge(half.edge).certified() else {
        return Vec3::new(T::zero(), T::zero(), T::zero());
    };
    let (t0, t1) = curve.params();
    if proven(&body.edges, half.edge, EntityId::Edge).he_plus == he {
        curve.carrier().deriv(t0)
    } else {
        -curve.carrier().deriv(t1)
    }
}

/// Whether `d` points into the wedge that opens anticlockwise from `out` to
/// `back` about `normal`, whose length is the arm a turn is measured at.
fn in_wedge<T: Decide>(
    normal: Vec3<T>,
    (out, back): (Vec3<T>, Vec3<T>),
    d: Vec3<T>,
    band: Band,
) -> Result<bool, geom_core::Escalation<CutRead>> {
    let turn = |a: Vec3<T>, b: Vec3<T>| {
        let sine = normal.dot(a.normalize().cross(b.normalize()));
        decide(CutRead::Turn, Margin::of(sine), band)
    };
    let (from, to) = (turn(out, d)?, turn(d, back)?);
    // Straight on: the half plane on the left.
    Ok(match turn(out, back)? {
        Sign::Positive => from == Sign::Positive && to == Sign::Positive,
        Sign::Zero => from == Sign::Positive,
        Sign::Negative => from == Sign::Positive || to == Sign::Positive,
    })
}

/// The way `face` faces at `p`, as long as `p` stands off the axis.
fn outward<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
) -> Vec3<T> {
    let view = body.proven_face(face);
    let n = geom_brep::implicit_gradient(view.expect_described(), p).normalize();
    let n = if view.sense().same_sense() { n } else { -n };
    axis_of(view.expect_described()).map_or(n, |axis| n * axis.distance(p))
}

/// The half-edges of `face` that start at `v`.
fn starting<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    v: VertexKey,
) -> Vec<HalfEdgeKey> {
    body.proven_face(face)
        .half_edges()
        .into_iter()
        .filter(|&he| proven(&body.half_edges, he, EntityId::HalfEdge).start == v)
        .collect()
}

/// `face`'s wedge at `he`'s start: the way `he` leaves, and the way back
/// along the half-edge before it.
fn wedge<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    he: HalfEdgeKey,
) -> (Vec3<T>, Vec3<T>) {
    let prev = proven(&body.half_edges, he, EntityId::HalfEdge).prev;
    let mate = body
        .mate(prev)
        .unwrap_or_else(|| unreachable!("{prev:?} is on a live loop"));
    (departs(body, he), departs(body, mate))
}

/// The half-edge of `face` at `v` whose wedge holds `d`.
fn leaving<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    v: VertexKey,
    d: Vec3<T>,
    band: Band,
) -> Result<HalfEdgeKey, ReplaceFaceError<T>> {
    let p = body.point_of(v, proven(&body.vertices, v, EntityId::Vertex));
    let n = outward(body, face, p);
    let halves = starting(body, face, v);
    if let [only] = halves[..] {
        return Ok(only);
    }
    for he in halves {
        // question-mark: which — the one wedge that holds the cut.
        if in_wedge(n, wedge(body, he), d, band).map_err(esc)? {
            return Ok(he);
        }
    }
    Err(refused(face, CutTrouble::Unread("no wedge holds the cut")))
}

/// Where `line` meets `face`'s loops over `run`, along it.
fn landings<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    line: &Line<T>,
    run: (T, T),
    band: Band,
) -> Result<Vec<Landing<T>>, ReplaceFaceError<T>> {
    let carrier = Curve3::Line(*line);
    let own = Span::new(&carrier, run);
    let dir = line.dir.get();
    let mut out: Vec<Landing<T>> = Vec::new();
    let mut held = std::collections::BTreeSet::new();
    let mut asked = std::collections::BTreeSet::new();
    for he in body.proven_face(face).half_edges() {
        let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        if !asked.insert(edge) {
            continue;
        }
        let Some(curve) = body.proven_edge(edge).certified() else {
            continue;
        };
        let met =
            geom_brep::curve_pair::meet(&own, &Span::new(curve.carrier(), curve.params()), band)
                .map_err(|refusal| {
                    match crate::census::meeting_unread(
                        refusal.fault,
                        format_args!("a cut and {edge:?}"),
                    ) {
                        Ok(why) => ReplaceFaceError::MovedEdgesUnread {
                            edge,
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
            let normal = outward(body, face, m.point);
            match m.on_b {
                Hit::End(end) => {
                    let Some((a, b)) = body.edge_vertices(edge) else {
                        continue;
                    };
                    let v = if end == SpanEnd::Start { a } else { b };
                    if !held.insert(v) {
                        continue;
                    }
                    let mut inside = (false, false);
                    for he in starting(body, face, v) {
                        let w = wedge(body, he);
                        inside.0 |= in_wedge(normal, w, -dir, band).map_err(esc)?;
                        inside.1 |= in_wedge(normal, w, dir, band).map_err(esc)?;
                    }
                    out.push(Landing {
                        t,
                        at: At::Vertex(v),
                        inside,
                    });
                }
                Hit::On { t: s, .. } => {
                    if !matches!(m.kind, MeetingKind::Crossing) {
                        return Err(refused(face, CutTrouble::Touches));
                    }
                    let along = curve.carrier().deriv(s);
                    let along = if proven(&body.edges, edge, EntityId::Edge).he_plus == he {
                        along
                    } else {
                        -along
                    };
                    let wedge = (along, -along);
                    out.push(Landing {
                        t,
                        at: At::Edge(edge, s),
                        inside: (
                            in_wedge(normal, wedge, -dir, band).map_err(esc)?,
                            in_wedge(normal, wedge, dir, band).map_err(esc)?,
                        ),
                    });
                }
            }
        }
    }
    order(&mut out, |l| l.t, band)?;
    Ok(out)
}

/// The vertex at each landing the stretches end at, split into the edge it
/// is on where it is on one.
fn corners<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    trace: &mut Trace,
    landings: &[Landing<T>],
    stretches: &[Stretch<T>],
    (band, tol): (Band, Tol),
) -> Result<std::collections::BTreeMap<usize, VertexKey>, ReplaceFaceError<T>> {
    let mut out = std::collections::BTreeMap::new();
    let used: std::collections::BTreeSet<usize> = stretches
        .iter()
        .flat_map(|s| [s.landings.0, s.landings.1])
        .collect();
    let mut splits: Vec<(usize, EdgeKey, T)> = Vec::new();
    for k in used {
        match landings[k].at {
            At::Vertex(v) => {
                out.insert(k, v);
            }
            At::Edge(edge, t) => splits.push((k, edge, t)),
        }
    }
    // The first child of a split keeps its edge's key, so the splits of one
    // edge go from its end to its start. A parameter is in metres at the
    // speed its edge starts with.
    let metres = |&(_, edge, t): &(usize, EdgeKey, T)| {
        let curve = body.proven_edge(edge).certified();
        curve.map_or(t, |c| t * c.carrier().deriv(c.params().0).norm())
    };
    if mutant(25) {
        // Each edge's own splits alone are ordered.
        splits.sort_by_key(|s| s.1);
        for run in splits.chunk_by_mut(|a, b| a.1 == b.1) { order(run, |s| -metres(s), band)?; }
    } else {
        order(&mut splits, |s| if mutant(15) { metres(s) } else { -metres(s) }, band)?;
    }
    for (k, edge, t) in splits {
        let made = body
            .split_edge(edge, t, tol)
            .map_err(|error| ReplaceFaceError::Op {
                edge: Some(edge),
                error: error.from_driver(),
            })?;
        trace.split(edge, made.new_edge);
        out.insert(k, made.vertex);
    }
    Ok(out)
}

fn described<T: geom_core::Real>(body: &Body<T>, key: SurfaceKey) -> Option<&geom::Surface<T>> {
    body.get_surface(key).ok()
}

/// Whether `v` lies along one crossing of two walls: two edges end there,
/// both between the same two charts.
fn on_one_pair<T: Decide>(body: &Body<T>, v: VertexKey) -> bool {
    let mut pairs = std::collections::BTreeSet::new();
    let ends = body.vertex_orbit_linked(v);
    for &he in &ends {
        let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let (f, g) = edge_faces(body, edge);
        let key = |f| body.proven_face(f).record().surface;
        pairs.insert((key(f).min(key(g)), key(f).max(key(g))));
    }
    ends.len() <= 2 && pairs.len() == 1
}

/// The point of `line` at `t`.
fn on<T: geom_core::Real>(line: &Line<T>, t: T) -> Point3<T> {
    line.origin + line.dir.get() * t
}

/// The first half-edge of loop `lk`, where it is a cycle.
fn loop_first<T: Decide>(body: &Body<T>, lk: LoopKey) -> Option<HalfEdgeKey> {
    body.cycle_loop(lk).ok()?.cycle().first().copied()
}
