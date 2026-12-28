//! **A face of the result whose loops touch is joined there, and divided where
//! it falls apart** (`crates/topo/README.md`, tier 3: a face is one region, so
//! its cycles do not meet).
//!
//! A plug that stands in a hole and touches its sides leaves the floor between
//! them with the hole's outline and the plug's as two loops that meet. The join
//! takes no site from the touch, which is between two faces of one operand. The
//! operand's own records name it, and the carry leaves each on the vertex and
//! the edge, or the two vertices, that it is of in the result. Where a parting
//! joined the two vertices already ([`super::slit::part_riders`]), the loops
//! pass one vertex. So a touch is never searched for here by position: a record
//! names it, or the loops share its vertex, or the gate refuses the face.
//!
//! **A face is asked where two of its loops touch**, which is what no body has, and
//! then at each of its touches. A loop that touches itself on a face with no such
//! touch is left with its record, as the operand's own faces are built and as the
//! readers of a face that touches itself take it (`crates/topo/src/link/README.md`).
//! *Not yet*: where such a loop falls apart, the face is one of two regions
//! (`work/selftouch/a-face-that-falls-apart-where-its-loop-touches-itself-passes-the-gate.md`).
//!
//! **Each touch is taken by itself, until none is left.**
//!
//! - A vertex on an edge: the edge is divided there first
//!   ([`super::slit::rest_on_boundary`]). Two edges, as a round part's and a flat
//!   one's: each is divided where the reader of two curves finds that they touch
//!   ([`touch_place`]). So every touch is of two corners of the face at one point.
//! - The two corners are linked across: each then runs from its own leaving
//!   edge to where the loop arrives at the other. Two vertices become one, the
//!   cone of material about them being one, and one vertex becomes two, a cone
//!   each.
//! - Of two loops, that makes one.
//! - Of one loop, it makes two cycles. **The face falls apart exactly where
//!   that gives one more cycle that turns as an outline does**: an outline that
//!   comes apart into two divides the face, as does a ring that closes round a
//!   piece of it. An outline that comes apart into an outline and a ring bounds
//!   one region, as does a ring into two rings. Such a loop only touches
//!   itself, and stands with its record, which the gate reads.
//!
//! **Where more than two corners lie at the point, the order of the edges about
//! it chooses the two**: they overlap, each holding the other's leaving edge.
//! Linking those two takes one full turn off the angles that the corners at the
//! point sum to, and changes no other corner, so in whichever order the touches
//! are taken the corners that are left are the gaps between the edges, and the
//! same pieces are left.
//!
//! **What stands with its record on a face that is asked**: a touch of a loop whose turn has no
//! reader or is in the band, one of two edges with no one place where they touch, one of several
//! corners no two of which are read to overlap, and one of
//! a vertex on an edge where another vertex rests at that point, until the two vertices are linked.
//! The gate refuses two loops that meet, and so a touch on a curved face, which is not asked.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Band, Decide, NonzeroSign, Tol};

use super::slit::{
    CornerUnread, close_strut, corner_at, divide_across, divide_at_touch, loop_leaving,
    on_face_loops, partners, read_on_pieces, rest_on_boundary,
};
use super::{BooleanError, Cell, Cited, Contact, ContactRecords};
use crate::body::Body;
use crate::contact_records::ContactPairError;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, LoopKey, VertexKey};
use crate::euler::MevSite;
use crate::fuse::Joint;
use crate::lineage::{Fusions, LineageRows};
use crate::loop_winding::{LoopWinding, RunClosing, RunMissesEnd};
use crate::star::corner::Holds;

#[cfg(feature = "sweep-testing")]
std::thread_local! {
    /// How far the next readings of the records start along their list
    /// ([`touch_records_from`]).
    static RECORDS_FROM: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Makes every boolean on this thread read the records that name the touches of
/// its result's loops from the `at`-th on, round their list, until called with
/// 0. The list says what touches, and the body may not rest on its order: a row
/// that arms this asks that. `sweep-testing` only.
#[cfg(feature = "sweep-testing")]
pub fn touch_records_from(at: usize) {
    RECORDS_FROM.with(|from| from.set(at));
}

/// The rows of `records`, from where this thread is armed to read them
/// ([`touch_records_from`]).
fn rows(records: &ContactRecords) -> impl Iterator<Item = &Cited<Contact>> {
    #[cfg(feature = "sweep-testing")]
    let from = RECORDS_FROM.with(core::cell::Cell::get);
    #[cfg(not(feature = "sweep-testing"))]
    let from = 0_usize;
    let rows = records.rows();
    let (before, after) = rows.split_at(from.checked_rem(rows.len()).unwrap_or(0));
    after.iter().chain(before)
}

/// What the touches of the result's loops made of it ([`divide_at_touches`]).
#[derive(Clone, Debug)]
pub(super) struct Touches {
    /// Each two vertices at one point that became one, `(dead, kept)`.
    pub(super) fused: Fusions,
    /// Each vertex parted off another at one point, `(copy, of)`, in the order
    /// made.
    pub(super) copies: Vec<(VertexKey, VertexKey)>,
    /// Each face divided off, with the face it was divided off, in the order
    /// made.
    pub(super) divided: Vec<(FaceKey, FaceKey)>,
    /// Each edge divided at a touch, in the order divided.
    pub(super) edges: Vec<EdgeDivided>,
}

/// An edge that a touch divided.
#[derive(Clone, Copy, Debug)]
pub(super) struct EdgeDivided {
    /// The piece minted, and the edge.
    piece: (EdgeKey, EdgeKey),
    /// The edge's two ends as it was.
    ends: (VertexKey, VertexKey),
    /// The vertex put on it.
    at: VertexKey,
}

impl Touches {
    /// Each piece of an edge divided at a touch, with the edge.
    pub(super) fn pieces(&self) -> impl Iterator<Item = (EdgeKey, EdgeKey)> + '_ {
        self.edges.iter().map(|divided| divided.piece)
    }

    /// **`stretches` along the edges divided**: a stretch names a kept edge by its
    /// two ends, so of one that a touch divided each half is a stretch too, which
    /// the lost region's own edge runs along as it did along the whole. The whole
    /// stays, for another edge between its ends. `fused` and `copies` are every
    /// two vertices that the output stage made one or parted from one: such are at
    /// one point, and one stands for the other here.
    pub(super) fn along_the_halves(
        &self,
        stretches: &mut Vec<super::LostStretch>,
        fused: &[(VertexKey, VertexKey)],
        copies: &[(VertexKey, VertexKey)],
    ) {
        if self.edges.is_empty() {
            return;
        }
        let mut place: BTreeMap<VertexKey, VertexKey> = BTreeMap::new();
        for &(a, b) in fused.iter().chain(copies) {
            let [a, b] = [a, b].map(|v| *place.entry(v).or_insert(v));
            for at in place.values_mut().filter(|at| **at == b) {
                *at = a;
            }
        }
        let place = |v| place.get(&v).copied().unwrap_or(v);
        for &EdgeDivided { ends, at, .. } in &self.edges {
            let ends = [ends.0, ends.1].map(place);
            let halves = |s: &super::LostStretch| {
                let whole = [s.ends.0, s.ends.1].map(place);
                let along = whole == ends || whole == [ends[1], ends[0]];
                let half = |ends, reaches| super::LostStretch {
                    ends,
                    reaches,
                    ..*s
                };
                along.then_some([
                    half((s.ends.0, at), (s.reaches.0, true)),
                    half((at, s.ends.1), (true, s.reaches.1)),
                ])
            };
            let more: Vec<_> = stretches.iter().filter_map(halves).flatten().collect();
            stretches.extend(more);
        }
    }
}

/// **A touch of one face's loops**: the face, and what meets on them. A vertex
/// that the loops pass more than once meets itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Touch {
    face: FaceKey,
    cells: [Cell; 2],
}

/// Whether two loops of a touch's face meet there.
fn of_two_loops<T: Decide>(body: &Body<T>, Touch { face, cells }: Touch) -> bool {
    let [one, other] = cells.map(|cell| loops_at(body, face, cell));
    (one.iter()).any(|l| other.iter().any(|k| k != l))
}

/// The loops of `face` that `cell`, a vertex or an edge, is on.
fn loops_at<T: Decide>(body: &Body<T>, face: FaceKey, cell: Cell) -> BTreeSet<LoopKey> {
    let halves = match cell {
        Cell::Vertex(v) => loop_leaving(body, face, v),
        Cell::Edge(e) => (body.proven_face(face).edges().into_iter())
            .filter(|side| side.edge == e)
            .map(|side| side.half)
            .collect(),
        Cell::Face(_) => Vec::new(),
    };
    let loop_of = |he| body.get_half_edge(he).map(|half| half.parent_loop);
    halves.into_iter().filter_map(loop_of).collect()
}

/// What a touch comes to.
#[derive(Clone, Copy, Debug)]
enum Comes {
    /// The face's two corners at this joint's ends are linked across it.
    Linked(Joint),
    /// The loop only touches itself there, or the touch is not read.
    Stands,
}

/// What linking two corners across a joint made.
#[derive(Clone, Copy, Debug)]
struct Made {
    vertex: Vertices,
    /// The face divided off.
    divided: Option<FaceKey>,
}

/// What became of the vertices at a joint's ends.
#[derive(Clone, Copy, Debug)]
enum Vertices {
    /// Two became one.
    Joined { dead: VertexKey, kept: VertexKey },
    /// One became two.
    Parted { copy: VertexKey, of: VertexKey },
}

/// **Joins and divides the planar faces of `body` whose loops touch** (module
/// docs). Returns what it made, and the records that hold after it.
///
/// # Errors
///
/// What [`super::slit::rest_on_boundary`] and [`comes_to`] refuse past what leaves
/// a touch as it stands ([`unless_open`]); past the readings, where the loops are
/// linked, the Euler operators', the rehoming's ([`super::fate::rehome`]) and the
/// carry's.
pub(super) fn divide_at_touches<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    contacts: ContactRecords,
    band: Band,
    tol: Tol,
) -> Result<(Touches, ContactRecords), BooleanError> {
    divide_asked(body, contacts, BTreeSet::new(), band, tol)
}

/// [`divide_at_touches`] with every touch taken of the faces `asked`, and of any
/// other face one between two loops alone. A face that a link is made in is asked
/// from then on, with its pieces.
fn divide_asked<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    contacts: ContactRecords,
    mut asked: BTreeSet<FaceKey>,
    band: Band,
    tol: Tol,
) -> Result<(Touches, ContactRecords), BooleanError> {
    let mut all = Touches {
        fused: Fusions::new(LineageRows::Fusions),
        copies: Vec::new(),
        divided: Vec::new(),
        edges: Vec::new(),
    };
    let mut records = contacts;
    // The touches read since the last link. A link moves the passes that a reading reads,
    // so what stood before it is read again: its answer was of loops that are gone.
    let mut stands: BTreeSet<Touch> = BTreeSet::new();
    while let Some(touch) = next_touch(body, &records, &asked, &stands) {
        let Touch { face, cells } = touch;
        // Divided on a body of its own, which stands for this one where the touch
        // comes to something: a vertex on an edge that nothing uses is no vertex of
        // a body at rest.
        let placed = match cells {
            [Cell::Vertex(v), Cell::Vertex(w)] => Some(Placed::corners([v, w])),
            _ => unless_open(on_corners(body, &records, touch, band, tol))?.flatten(),
        };
        let Some(placed) = placed else {
            stands.insert(touch);
            continue;
        };
        let [v, w] = placed.corners;
        let tried = placed.on.as_ref().map_or(&*body, |(tried, _)| tried);
        let comes = unless_open(comes_to(tried, face, [v, w], band))?;
        let Some(Comes::Linked(joint)) = comes else {
            stands.insert(touch);
            continue;
        };
        if let Some((tried, read)) = placed.on {
            body.adopt(tried);
            records = read;
        }
        all.edges.extend(placed.divided);
        let made = link(body, joint, (v == w, v.min(w)), (face, tol))?;
        asked.insert(face);
        asked.extend(made.divided);
        match made.vertex {
            Vertices::Joined { dead, kept } => all.fused.push((dead, kept))?,
            Vertices::Parted { copy, of } => all.copies.push((copy, of)),
        }
        if let Some(piece) = made.divided {
            // Of a ring that came apart the part left behind is a ring of the
            // face still, and of an outline the outline.
            let remainder = match joint {
                Joint::Chord { he2, .. } => body.get_half_edge(he2).map(|h| h.parent_loop),
                Joint::Loops { .. } => None,
            };
            let remainder = remainder.ok_or_else(desync)?;
            super::fate::rehome(body, (face, remainder), piece, &[], (band, tol))
                .map_err(BooleanError::from)?;
            all.divided.push((piece, face));
        }
        records = over_touch(body, &records, face, made, band)?;
        stands.clear();
    }
    // A vertex parted is where material may come apart.
    if !all.copies.is_empty() {
        let shells: Vec<crate::entity::ShellKey> = body
            .solids()
            .flat_map(|(_, solid)| solid.shells.clone())
            .collect();
        for shell in shells {
            body.movefac(shell)?;
        }
    }
    Ok((all, records))
}

/// **A reading of a touch, `None` where it leaves the touch as it stands**: an
/// edge that is not divided at the vertex ([`BooleanError::EdgeInFace`]: another
/// vertex rests at that point of it, or it has no one place for this one), and a
/// question in the band, whose escalation stays on the node. A body whose loops
/// only touch may be a body, so neither refuses the operation.
///
/// # Errors
///
/// Any other: a defect.
fn unless_open<R>(read: Result<R, BooleanError>) -> Result<Option<R>, BooleanError> {
    match read {
        Ok(read) => Ok(Some(read)),
        Err(BooleanError::EdgeInFace { .. } | BooleanError::Escalated(_)) => Ok(None),
        Err(why) => Err(why),
    }
}

/// **Links the two corners at `joint`'s ends across it**: each then runs from
/// its own leaving edge to where the loop arrives at the other. Two vertices
/// become one, `keep` ([`crate::fuse::fuse`]); one that both corners are at
/// (`one`) becomes two, a corner each, since each corner is then of a cone of
/// its own.
fn link<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    joint: Joint,
    (one, keep): (bool, VertexKey),
    (face, tol): (FaceKey, Tol),
) -> Result<Made, BooleanError> {
    if !one {
        let fused = crate::fuse::fuse(body, joint, keep, |_| desync(), tol)?;
        let (dead, kept) = (fused.dead, fused.kept);
        return Ok(Made {
            vertex: Vertices::Joined { dead, kept },
            divided: fused.divided,
        });
    }
    let (he1, he2) = match joint {
        Joint::Chord { he1, he2 } => (he1, he2),
        Joint::Loops { target, ring } => (target, ring),
    };
    let above = crate::null::NewVertexSide::Above;
    let strut = body.mev_null(MevSite::Fan { he1, he2 }, above)?;
    let divided = match joint {
        // The strut lies on the one loop, which comes apart where it goes: the
        // cycle from `he1` is the piece's, as of a chord.
        Joint::Chord { .. } => Some(divide_across(body, strut, tol)?),
        Joint::Loops { .. } => {
            let outer = body.get_face(face).ok_or_else(desync)?.outer;
            close_strut(body, outer, strut, tol).map_err(|e| e.unwrap_or_else(desync))?
        }
    };
    let (copy, of) = (strut.vertex, keep);
    Ok(Made {
        vertex: Vertices::Parted { copy, of },
        divided,
    })
}

/// **A touch brought to two corners at one point.**
struct Placed<T: geom_core::Real> {
    corners: [VertexKey; 2],
    /// The edges divided for it.
    divided: Vec<EdgeDivided>,
    /// The body with them divided, and its records, where there are any.
    on: Option<(Body<T>, ContactRecords)>,
}

impl<T: geom_core::Real> Placed<T> {
    const fn corners(corners: [VertexKey; 2]) -> Self {
        Self {
            corners,
            divided: Vec::new(),
            on: None,
        }
    }
}

/// **`touch` with a vertex on each edge that it is of**: of a vertex on an edge,
/// one at the vertex ([`rest_on_boundary`]), and of two edges, one on each where
/// they touch ([`touch_place`]). `None` where two edges have no one such place.
///
/// # Errors
///
/// [`rest_on_boundary`]'s for a vertex on an edge; [`touch_place`]'s and
/// [`divide_at_touch`]'s for two edges.
fn on_corners<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    records: &ContactRecords,
    Touch { face, cells }: Touch,
    band: Band,
    tol: Tol,
) -> Result<Option<Placed<T>>, BooleanError> {
    let (mut on, mut read) = (body.clone(), records.clone());
    match cells {
        [Cell::Vertex(v), Cell::Edge(edge)] | [Cell::Edge(edge), Cell::Vertex(v)] => {
            let refused = |gap| BooleanError::EdgeInFace { edge, face, gap };
            let none = BTreeSet::new();
            let ends = crate::query::edge_ends(body, edge);
            let piece = rest_on_boundary(&mut on, &mut read, (v, face), &none, refused, band, tol)?;
            let before: BTreeSet<VertexKey> = partners(records, v).collect();
            let Some(at) = partners(&read, v).find(|w| !before.contains(w)) else {
                return Ok(None);
            };
            Ok(Some(Placed {
                corners: [v, at],
                divided: vec![EdgeDivided { piece, ends, at }],
                on: Some((on, read)),
            }))
        }
        [Cell::Edge(a), Cell::Edge(b)] => {
            let Some(places) = touch_place(body, [a, b], band)? else {
                return Ok(None);
            };
            let mut divided: Vec<EdgeDivided> = Vec::new();
            for ((edge, place), other) in [(a, places[0]), (b, places[1])].into_iter().zip([b, a]) {
                let refused = |gap| BooleanError::EdgeInFace { edge, face, gap };
                let ends = crate::query::edge_ends(body, edge);
                let first = divided.first().map(|first| first.at);
                let other = first.map_or(Cell::Edge(other), Cell::Vertex);
                let site = (edge, place, first);
                let cells = [other, Cell::Edge(edge)];
                let split = divide_at_touch(&mut on, &mut read, site, cells, refused, band, tol)?;
                divided.push(EdgeDivided {
                    piece: (split.new_edge, edge),
                    ends,
                    at: split.vertex,
                });
            }
            Ok(Some(Placed {
                corners: [divided[0].at, divided[1].at],
                divided,
                on: Some((on, read)),
            }))
        }
        _ => Ok(None),
    }
}

/// **Where two edges that a record names touch**, by the parameter on each: the
/// one meeting of the two, inside both, a touch
/// ([`geom_brep::curve_pair::meet`]). `None` where they meet otherwise: along a
/// stretch, as a slit's two do, at two points or at none, or where the reader does
/// not say, which then stands on the node where it was in the band.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for the reader's fault.
fn touch_place<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    edges: [EdgeKey; 2],
    band: Band,
) -> Result<Option<[T; 2]>, BooleanError> {
    use geom_brep::curve_pair::{Hit, MeetKind, MeetingKind, Span, meet};
    let curves = edges.map(|edge| body.edge(edge).and_then(crate::live::EdgeView::certified));
    let [Some(a), Some(b)] = curves else {
        return Ok(None);
    };
    let [a, b] = [a, b].map(|curve| Span::new(curve.carrier(), curve.params()));
    let met = match meet(&a, &b, band) {
        Ok(met) if met.shared.is_none() => met.points,
        Ok(_) => return Ok(None),
        Err(refusal) => {
            return match refusal.fault.kind() {
                MeetKind::Fault { what } => Err(BooleanError::ClassificationInvariant { what }),
                MeetKind::Escalated(_) | MeetKind::Touch(_) | MeetKind::Unread(_) => Ok(None),
            };
        }
    };
    Ok(match met[..] {
        [ref one] => match (one.on_a, one.on_b, &one.kind) {
            (Hit::On { t, .. }, Hit::On { t: u, .. }, MeetingKind::Touch { .. }) => Some([t, u]),
            _ => None,
        },
        _ => None,
    })
}

const fn desync() -> BooleanError {
    BooleanError::JoinDesync {
        what: "a touch of a face's loops does not resolve",
    }
}

/// The first touch of one planar face's loops past those that stand, between two
/// loops, or of a face that is `asked`: one that a record names, then a vertex that
/// the face's loops pass more than once.
fn next_touch<T: Decide>(
    body: &Body<T>,
    records: &ContactRecords,
    asked: &BTreeSet<FaceKey>,
    stands: &BTreeSet<Touch>,
) -> Option<Touch> {
    let planar = |face: FaceKey| {
        matches!(
            body.proven_face(face).expect_described(),
            geom::Surface::Plane { .. }
        )
    };
    let taken = |touch: Touch| asked.contains(&touch.face) || of_two_loops(body, touch);
    let recorded = rows(records).find_map(|row| {
        let cells = row.record.cells();
        let on = |cell: Cell, face| match cell {
            Cell::Vertex(v) => on_face_loops(body, face, v),
            Cell::Edge(e) => body.proven_face(face).edge_set().contains(&e),
            Cell::Face(_) => false,
        };
        faces_of(body, cells[0]).into_iter().find_map(|face| {
            let touch = Touch { face, cells };
            let here = planar(face) && cells.iter().all(|&c| on(c, face));
            (!stands.contains(&touch) && here && taken(touch)).then_some(touch)
        })
    });
    recorded.or_else(|| {
        let mut passed: BTreeSet<(FaceKey, VertexKey)> = BTreeSet::new();
        let mut again: BTreeSet<Touch> = BTreeSet::new();
        for (he, half) in body.half_edges() {
            let Some(face) = body.face_of_half_edge(he) else {
                continue;
            };
            if !passed.insert((face, half.start)) {
                let cells = [Cell::Vertex(half.start); 2];
                again.insert(Touch { face, cells });
            }
        }
        again
            .into_iter()
            .find(|&touch| !stands.contains(&touch) && planar(touch.face) && taken(touch))
    })
}

/// The faces whose loops pass `cell`, a vertex or an edge, in key order.
fn faces_of<T: Decide>(body: &Body<T>, cell: Cell) -> BTreeSet<FaceKey> {
    let halves = |e| {
        body.edge(e)
            .map(|edge| [edge.record().he_plus, edge.record().he_minus])
    };
    let faces = match cell {
        Cell::Vertex(v) => body.faces_of_vertex(v).unwrap_or_default(),
        Cell::Edge(e) => (halves(e).into_iter().flatten())
            .filter_map(|he| body.face_of_half_edge(he))
            .collect(),
        Cell::Face(_) => Vec::new(),
    };
    faces.into_iter().collect()
}

/// **What a touch of `v` and `w` comes to**, two vertices at one point on
/// `face`'s loops, or one that they pass more than once (module docs).
fn comes_to<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    [v, w]: [VertexKey; 2],
    band: Band,
) -> Result<Comes, BooleanError> {
    let [at_v, at_w] = [v, w].map(|x| loop_leaving(body, face, x));
    let pairs: Vec<[HalfEdgeKey; 2]> = if v == w {
        let after = |k: usize| at_v.iter().skip(k + 1);
        at_v.iter()
            .enumerate()
            .flat_map(|(k, &a)| after(k).map(move |&b| [a, b]))
            .collect()
    } else {
        at_v.iter()
            .flat_map(|&a| at_w.iter().map(move |&b| [a, b]))
            .collect()
    };
    let pair = match pairs[..] {
        [one] => Some(one),
        // Of several, two corners that each hold the other's leaving edge: no
        // two that bound the region the loops leave overlap.
        _ => {
            let mut found = None;
            for pair in pairs {
                // question-mark: which — the pair names the two corners that are linked, so one in
                // the band may be the one.
                if overlap(body, face, pair, band)? {
                    found = Some(pair);
                    break;
                }
            }
            found
        }
    };
    let Some([at_v, at_w]) = pair else {
        return Ok(Comes::Stands);
    };
    let joint = Joint::between(body, at_v, at_w).ok_or_else(desync)?;
    let Joint::Chord { he1, he2 } = joint else {
        return Ok(Comes::Linked(joint));
    };
    let Some(normal) = crate::face_normal::face_outward_normal(body, face) else {
        return Ok(Comes::Stands);
    };
    // Whether the cycle from one pass's leaving edge to where the loop comes
    // back at the other turns as an outline does.
    let outline = |from: HalfEdgeKey, to: HalfEdgeKey| -> Result<Option<bool>, BooleanError> {
        let last = body.get_half_edge(to).map(|h| h.prev).ok_or_else(desync)?;
        let read = body.planar_run_winding((from, last), RunClosing::Straight, normal.vec(), band);
        // A chord's two halves are on one cycle, so the run from the one reaches the
        // other: a run that misses its end is a torn loop.
        match read.map_err(|RunMissesEnd| desync())? {
            LoopWinding::Wound(Ok(turn)) => Ok(Some(turn == NonzeroSign::Positive)),
            // Left as it stands. The turn's escalation is on the node, so a box is not
            // certified by it.
            LoopWinding::Wound(Err(_)) => Ok(None),
            LoopWinding::EnclosesNothing | LoopWinding::Unsupported(_) => Ok(None),
        }
    };
    let whole = body.get_half_edge(he1).map(|h| h.parent_loop);
    let of_outline = body.get_face(face).map(|f| f.outer) == whole;
    // The division gives the new face the cycle from the joint's first half.
    Ok(match (outline(he1, he2)?, outline(he2, he1)?) {
        (Some(true), Some(true)) if of_outline => Comes::Linked(joint),
        (Some(true), Some(false)) if !of_outline => Comes::Linked(joint),
        (Some(false), Some(true)) if !of_outline => {
            Comes::Linked(Joint::Chord { he1: he2, he2: he1 })
        }
        _ => Comes::Stands,
    })
}

/// **Whether `face`'s corners at the half-edges `pair` overlap**, both leaving
/// one point: each holds the way the other's leaving edge goes
/// ([`corner_at`]). A corner that is not read, or that holds it along one of
/// its bounds, is taken not to.
fn overlap<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    pair: [HalfEdgeKey; 2],
    band: Band,
) -> Result<bool, BooleanError> {
    let [a, b] = pair;
    let holds = |corner: HalfEdgeKey, other: HalfEdgeKey| {
        let Some(aim) = super::fate::departure(body, other).map(|d| d.ray()) else {
            return Ok(false);
        };
        match corner_at(body, face, corner, aim, band) {
            Ok(holds) => Ok(matches!(holds, Holds::In)),
            Err(CornerUnread::Gap(_)) => Ok(false),
            Err(CornerUnread::Refused(why)) => Err(why),
        }
    };
    Ok(holds(a, b)? && holds(b, a)?)
}

/// **`records` over one touch**: a record of the vertex that went is the kept
/// one's, one of a vertex that parted is its copy's too, one that the link made
/// structure is dropped, and one naming a face that came apart is read again on
/// its two pieces ([`super::slit::read_on_pieces`]).
///
/// A touch's own record goes, as its two cells are one vertex. The decisions that
/// it cites have no reader after it: a parting reads what put a vertex on a loop
/// (`super::slit`'s `Settled`), and every parting is made before this.
fn over_touch<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    records: &ContactRecords,
    face: FaceKey,
    made: Made,
    band: Band,
) -> Result<ContactRecords, BooleanError> {
    // Each cell as it is now, and the vertices that the link left.
    let (was, left): (_, Vec<Cell>) = match made.vertex {
        Vertices::Joined { dead, kept } => (dead, vec![Cell::Vertex(kept)]),
        // Both are at the point, so what touches the one there touches the other.
        Vertices::Parted { copy, of } => (of, vec![Cell::Vertex(of), Cell::Vertex(copy)]),
    };
    let settle = |c: Cell| {
        if c == Cell::Vertex(was) {
            left.clone()
        } else {
            vec![c]
        }
    };
    let mut kept = ContactRecords::default();
    let mut reread: Vec<([Cell; 2], usize)> = Vec::new();
    for (index, row) in records.rows().iter().enumerate() {
        let [x, y] = row.record.cells();
        for x in settle(x) {
            for y in settle(y) {
                let record = match Contact::new(body, x, y) {
                    Ok(record) => record,
                    Err(ContactPairError::OneCell(_) | ContactPairError::Incident(_)) => continue,
                };
                if made.divided.is_some() && record.cells().contains(&Cell::Face(face)) {
                    reread.push((record.cells(), index));
                } else {
                    kept.push(Cited::new(record, row.cites.clone()));
                }
            }
        }
    }
    if let (Some(piece), false) = (made.divided, reread.is_empty()) {
        let pieces = vec![Cell::Face(face), Cell::Face(piece)];
        let divided = (Cell::Face(face), pieces, left);
        for row in read_on_pieces(body, records, divided, &reread, band)? {
            kept.push(row);
        }
    }
    Ok(kept)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rows {
    use geom_core::k_stats::Bracket;
    use geom_core::sym::with_session;
    use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, Tol};

    use super::{divide_asked, on_face_loops};
    use crate::boolean::{Cell, Cited, Contact, ContactRecords};
    use crate::coincidence::Cites;
    use crate::test_support::{FaceGeometry, prism_ops};
    use crate::{Body, LoopTurnRead};

    /// How many faces a prism's top comes apart into where its outline passes a
    /// point twice, once it is asked, and whether a loop's turn is left open. One lobe of it is a
    /// square's half and the other a dart `thick` over its middle either way, which
    /// turns as an outline does where that is positive.
    fn lobes<T: Decide + crate::AtRestPolicy>(thick: T) -> (usize, bool) {
        let tol = Tol::witness();
        let outline = [
            (0.0, 0.0),
            (2.0, -1.0),
            (2.0, 1.0),
            (0.0, 0.0),
            (-2.0, 1.0),
            (-4.0, 2.0),
            (-2.0, 1.0),
        ];
        let mut body = Body::<T>::new();
        let place = core::cell::Cell::new(0);
        let at = |x: f64, y: f64, z: f64| {
            // The dart's two corners over its middle, in the order drawn.
            let nth = place.get();
            place.set(nth + 1);
            let off = match nth % outline.len() {
                4 => thick,
                6 => T::zero() - thick,
                _ => T::zero(),
            };
            Point3::new(T::from_f64(x), T::from_f64(y) + off, T::from_f64(z))
        };
        let made = prism_ops(
            &mut body,
            &outline,
            (0.0, 1.0),
            at,
            FaceGeometry::Certified,
            tol,
        );
        let mut records = ContactRecords::default();
        let [v, w] = [0, 3].map(|corner: usize| Cell::Vertex(made.struts[corner].vertex));
        let touch = Contact::new(&body, v, w).unwrap();
        records.push(Cited::new(touch, Cites::decided(0)));
        let corners = [0, 3].map(|corner: usize| made.struts[corner].vertex);
        let passes = |face: &_| corners.iter().all(|&v| on_face_loops(&body, *face, v));
        let asked = body.faces().map(|(face, _)| face).filter(passes).collect();
        let bracket = Bracket::open();
        let band = Band::linear(tol).unwrap();
        let (touches, left) = divide_asked(&mut body, records, asked, band, tol).unwrap();
        let open = bracket.finish().escalations;
        let turn = LoopTurnRead::Turn.erased();
        let open = open.iter().any(|e| e.predicate() == turn);
        // The record is structure where the two vertices are one.
        assert_eq!(left.rows().len(), 1 - touches.fused.rows().len());
        (1 + touches.divided.len(), open)
    }

    /// **A turn that a box leaves in the band is left open on the record**, so the
    /// box is no certificate: its members come apart there, or do not. Red where
    /// the loop is left as it stands and the turn's escalation is dropped.
    #[test]
    fn a_box_whose_members_turn_either_way_is_left_open() {
        let half = 1e-3;
        assert_eq!(lobes(half), (2, false));
        assert_eq!(lobes(-half), (1, false));
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (over, _) = with_session(budget, || {
            let range = Interval::from_bounds(-half, half);
            lobes(Sym::param_over(ParamSymbol::new(1), range, -half, half))
        });
        assert_eq!(over, (1, true));
    }
}
