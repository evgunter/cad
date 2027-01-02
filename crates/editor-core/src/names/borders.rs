//! **N2's `Borders`: a split face's pieces are told apart by the divider
//! walls they border**, read off the kernel's record of what each
//! boolean discarded (`topo::BooleanNaming::discards`).
//!
//! A face the result holds as several pieces lost the rest of its
//! region to the boolean. An OBSTACLE is a connected part of that lost
//! region, connected through its closure. One that borders two or more
//! pieces DIVIDES the face; a piece's qualifier is the set of walls (the
//! faces across its edges) along which it meets a divider, each cited by
//! its parent's name. Nothing beyond a piece's own boundary is read, so a
//! boss standing on one piece, or a notch in it, is an obstacle that
//! borders one piece and is never cited; one whose corner touches a
//! divider is part of that divider.
//!
//! **What borders what** is proposed by identity: each piece edge is
//! chased to the stretches the discards recorded along it, up the edge's
//! split lineage (kept across the steps that killed its ancestors) and
//! through the edges a later step's join made it of
//! ([`Obstacles::made_of`]). Where a coincident kept face holds part of a
//! dropped face's region, the boolean cut the dropped face where the held
//! part ends, so its removed fragment borders the kept face there, and the
//! held fragment is no discard (`topo::BooleanNaming::substituted`).
//!
//! **On a plane** ([`Obstacles::plane_walls`]) the lost regions themselves
//! are read (`topo::LostRegion`): two that touch are one obstacle,
//! whichever steps lost them. A region borders a piece where an edge of
//! each runs along one line and the two overlap over a length. That they
//! share a line is read by identity too: off the seam where the region was
//! lost, a member's edge that both came of, or two members' edges that the
//! kernel read along one line ([`Obstacles::lines_of`]). So it does not
//! matter whether any one step held the piece and the region side by side.
//!
//! **On any other carrier, and at a corner** ([`Obstacles::walls`]) the
//! links are read off the cells the discards had in common, and the
//! lineage's word is taken. Discards are one obstacle where
//!
//! - they border one edge of the result;
//! - both sides of an edge that died with them were discarded region of
//!   the parent: two fragments of one face across a chord that cut it,
//!   or two of a corner's faces across an edge between them
//!   (`Discard::bounds`);
//! - a later step discarded the region across an earlier step's seam,
//!   its boundary descending from that seam (`Discard::touches`);
//! - they meet at a point the result holds as a vertex: one ends a
//!   bordered stretch there, and an edge at it is, or descends
//!   from, an edge the other borders end to end, of its own step or an
//!   earlier one (`Discard::meets`);
//! - they meet at a point the output stage joined away: a piece edge
//!   that descends from the joined edge reaches the discards along every
//!   edge the join made it of (`Obstacles::joined_from`).
//!
//! That misses regions that meet where no step holds a cell, and links
//! some that a join only put on one edge (`names/README.md`, N2, *Not
//! yet*).
//!
//! An operand corner the result holds as several vertices is read the
//! same way ([`Obstacles::split_corner`]): its parent is the corner's
//! faces, which lie on several carriers, and each copy's boundary is those
//! faces' pieces' edges at it. A copy, among several, that meets no divider
//! refuses, and a face's piece that meets none has no walls.
//!
//! One record serves the pair boolean, which records one step, and the
//! n-ary fold, which records each step and asks after the finished body
//! ([`Obstacles::held_walls`]).
//!
//! Each discard is keyed by the member faces whose area the region it
//! lost held, as the boolean's holdings read it (`topo::Holdings::lost`),
//! so an obstacle of a face is part of that face's own lost region.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Band, Decide, Real};
use topo::{
    Body, Cell, EdgeKey, FaceKey, HeldPart, LostRegion, LostRegions, OverlapRefusal, Provenance,
    RegionCell, VertexKey,
};

use super::discriminate::NameRead;
use super::emit::{NamingError, edge_ends, face_half_edges, lost_held};
use super::emit_topo::{CarrierArc, EdgeCarrier, carrier_arc};
use super::least_root::LeastRoot;

/// The part of one lost region that each member face holds, in its pieces, or
/// why it could not be read (`topo::NaryStep::parts`).
pub(crate) type LostParts<K, T> = BTreeMap<K, Result<Vec<HeldPart<T>>, OverlapRefusal>>;

/// One connected region that a face lost ([`Obstacles::losses_of`]). Those that
/// touch make up an obstacle.
struct Loss<'d, T: Real> {
    /// The discard whose region it is of.
    region: usize,
    /// The piece of a face's part of the region that it is, or why that part
    /// could not be read; `None` for all of the region.
    part: Option<Result<&'d HeldPart<T>, &'d OverlapRefusal>>,
}

/// One discarded face, resolved into the result of its step.
struct Discard<K, T: Real> {
    /// The region it lost.
    region: LostRegion<T>,
    /// The region's own boundary, by the lines it runs along.
    sides: Vec<RegionSide>,
    /// The part of the region that each member face holds, where several hold
    /// it between them; empty where one holds it whole
    /// (`topo::NaryStep::parts`).
    parts: LostParts<K, T>,
    /// The result edges it bordered a kept face along, but for those in
    /// [`Self::partly`]. Some it borders only in part: an edge the output stage
    /// joined holds the stretch and the edge it was joined to.
    seams: Vec<EdgeKey>,
    /// Those it borders along a part alone, whose other parts another region can
    /// border apart from it.
    partly: Vec<Partly>,
    /// The seams it borders end to end, each still the edge it bordered:
    /// none a later step's join made longer or killed. Every point of
    /// one is in its closure.
    whole: Vec<EdgeKey>,
    /// Earlier steps' seam edges its boundary descends from, the region
    /// across which was discarded before: it is one obstacle with their
    /// discards.
    touches: Vec<EdgeKey>,
    /// Edges others border end to end, of its own step or an earlier
    /// one, that an edge at a live vertex where one of its stretches
    /// ends is, or descends from: it is one obstacle with the discards
    /// whole along them, which hold the point in their closure.
    meets: Vec<EdgeKey>,
    /// Its other boundary edges, which it died with: another discard of
    /// the parent across one of them — a fragment of the same face
    /// across a chord, or of another of a corner's faces across the edge
    /// between them — is region of the parent joined to this one there.
    /// Each is the edge in its operand's clone keys, with the boolean
    /// that recorded it and the operand: B's died before the graft, so
    /// the result has no key for them, and only two discards of one
    /// operand in one boolean can share one.
    bounds: Vec<(usize, topo::Operand, EdgeKey)>,
    /// The discards, by place, that a fold of a cut's tool found it to be
    /// one obstacle with ([`Obstacles::record_tool`]).
    with: Vec<usize>,
}

/// **A seam that a region bordered along a part alone.** Two regions that did are
/// one obstacle there only where their parts meet. The parts stand in one body, the
/// clone that one step lost them of, and meet at a vertex of it.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Partly {
    /// The seam.
    seam: EdgeKey,
    /// The clone.
    clone: PartOf,
    /// The ends of the region's own edge there, in the clone's keys.
    ends: (VertexKey, VertexKey),
}

/// The clone that a part of a seam stands in: the boolean's that recorded it, and
/// the operand. Those of a cut's tool are told from the cut's by their fold.
#[derive(Clone, Copy, PartialEq, Eq)]
struct PartOf {
    /// The fold of the cut's tool, by place; `None` for a step recorded as the
    /// cut's own or a union's.
    fold: Option<usize>,
    record: usize,
    operand: topo::Operand,
}

/// Discards by the seams that they border ([`Obstacles::linked`]).
struct AlongSeams {
    /// Those that border the seam, but for a part of it alone.
    all: BTreeMap<EdgeKey, Vec<usize>>,
    /// Those that border a part of it alone.
    parts: BTreeMap<EdgeKey, Vec<(usize, Partly)>>,
}

impl AlongSeams {
    /// The discards along `seams`, and those along a part of one alone.
    fn met_by(&self, seams: &BTreeSet<EdgeKey>) -> (BTreeSet<usize>, BTreeSet<usize>) {
        let (mut all, mut some) = (BTreeSet::new(), BTreeSet::new());
        for seam in seams {
            all.extend(self.all.get(seam).into_iter().flatten().copied());
            some.extend(self.parts.get(seam).into_iter().flatten().map(|&(i, _)| i));
        }
        (all, some)
    }
}

impl Partly {
    /// Whether this part and `other` are of one seam and meet.
    fn meets(&self, other: &Self) -> bool {
        let (u, w) = other.ends;
        (self.seam, self.clone) == (other.seam, other.clone)
            && [self.ends.0, self.ends.1]
                .iter()
                .any(|v| [u, w].contains(v))
    }
}

/// A line that an edge runs along, named by an edge that does. Which edge
/// names it says what is known of the line, and [`runs_beside`] asks: on a
/// curved edge only a seam says that two edges run along one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Line {
    /// A member's edge: the member's place, and the edge in its own keys.
    Member(usize, EdgeKey),
    /// The result edge that a lost region bordered a kept face along at its
    /// step, in the accumulation's keys.
    Seam(EdgeKey),
}

/// One edge of a lost region's boundary.
struct RegionSide {
    /// The edge, in the keys of the body the region stands in.
    own: EdgeKey,
    /// The lines it runs along.
    lines: BTreeSet<Line>,
}

/// One discard row of a step, read before any row's meets.
struct Read<'a> {
    row: &'a topo::DiscardRow,
    chains: Vec<Vec<EdgeKey>>,
    /// Each stretch along which it bordered a kept face: the result edge
    /// that ran along it, and the region's own edge there.
    along: Vec<(EdgeKey, EdgeKey)>,
    whole: Vec<EdgeKey>,
    /// Those of `along` whose region's edge is a part of the stretch.
    partly: Vec<(EdgeKey, EdgeKey)>,
    /// The live vertices its stretches end at.
    ends: BTreeSet<VertexKey>,
}

/// The discards of one boolean, or of each step of a union's fold.
pub(crate) struct Obstacles<K, T: Real> {
    discards: Vec<Discard<K, T>>,
    /// Member face → the discards whose lost region held its area
    /// (what the caller's `parents_of` read off the holdings).
    by_parent: BTreeMap<K, Vec<usize>>,
    /// Edge → the edge it was split from, as each recorded result's
    /// provenance, each step's joined lineage and each discard's chains
    /// state it, so an edge a step killed — with a discarded face, or by
    /// joining it into another — still leads to its parent.
    split_from: BTreeMap<EdgeKey, EdgeKey>,
    /// Edge → the edges an output stage's join made it out of, besides
    /// itself. Discards along two of them meet at the vertex the join
    /// deleted, which no stretch end names live, so a piece edge's chase
    /// through them is what makes them one obstacle.
    joined_from: BTreeMap<EdgeKey, Vec<EdgeKey>>,
    /// The booleans recorded so far.
    records: usize,
    /// The member whose own keys the accumulation's arena holds: the first,
    /// until a result is a later member alone, whose keys mean other edges.
    /// Only [`Obstacles::record`] moves it, where it forgets every record in
    /// the keys that went.
    arena: usize,
    /// Accumulation edge → the accumulation edges it lies along with: the one
    /// a section edge was minted along, and those the zip fused into it.
    alongside: BTreeMap<EdgeKey, Vec<EdgeKey>>,
    /// Accumulation edge → the edges of the members grafted in that it is, or
    /// was minted along.
    grafted_lines: BTreeMap<EdgeKey, BTreeSet<Line>>,
    /// Each two lines that the kernel read as one, both ways round: two
    /// members' edges, or a member's and an accumulation edge.
    shared: BTreeMap<Line, BTreeSet<Line>>,
}

/// Records that `edge` was split from `from`. Every source copies the
/// one record a body held for `edge`, so a second write agrees.
///
/// # Errors
///
/// Where one does not: which edge `edge` came of is then unknown.
fn note_split(
    split_from: &mut BTreeMap<EdgeKey, EdgeKey>,
    edge: EdgeKey,
    from: EdgeKey,
) -> Result<(), NamingError> {
    if *split_from.entry(edge).or_insert(from) == from {
        return Ok(());
    }
    Err(bug("an edge of a boolean is on record as split from two"))
}

/// The emission error this module refuses with.
fn bug(what: &'static str) -> NamingError {
    NamingError::Emission { what }
}

impl<K: Ord + Clone, T: Decide> Obstacles<K, T> {
    pub(crate) fn new() -> Self {
        Self {
            discards: Vec::new(),
            by_parent: BTreeMap::new(),
            split_from: BTreeMap::new(),
            joined_from: BTreeMap::new(),
            records: 0,
            arena: 0,
            alongside: BTreeMap::new(),
            grafted_lines: BTreeMap::new(),
            shared: BTreeMap::new(),
        }
    }

    /// Records one boolean's discards, each with the region it `lost`
    /// (`topo::BooleanBody::lost`), against its result `body`.
    /// `parents_of(row)` names the member faces whose area the region
    /// discard row `row` (its place in `naming.discards`) lost held:
    /// the boolean's holdings (`topo::Holdings::lost`).
    pub(crate) fn record(
        &mut self,
        naming: &topo::BooleanNaming,
        lost: &LostRegions<T>,
        body: &Body<T>,
        mut parents_of: impl FnMut(usize) -> Result<(BTreeSet<K>, LostParts<K, T>), NamingError>,
    ) -> Result<(), NamingError> {
        // What was recorded before is operand A's, in A's keys, and every
        // record reads it as the result's: A held directly. A result
        // that is B alone holds none of A's region, so none of it
        // borders anything after, and its keys name another arena.
        // What this step itself lost of A is read in A's keys, so by the record
        // that went, kept in `gone`. No row holds that: no shape is known whose
        // names tell it from reading A's keys as B's.
        let of_members = |line: &Line| matches!(line, Line::Member(..));
        let mut gone = None;
        match (naming.a_keys, naming.b_keys) {
            (topo::OperandKeys::Direct, _) => {}
            (topo::OperandKeys::Absent, topo::OperandKeys::Direct) => {
                let mut shared = std::mem::take(&mut self.shared);
                shared.retain(|line, _| of_members(line));
                shared.values_mut().for_each(|with| with.retain(of_members));
                let alone = Self {
                    records: self.records,
                    arena: self.records + 1,
                    shared,
                    ..Self::new()
                };
                gone = Some(std::mem::replace(self, alone));
            }
            layout => unreachable!(
                "a boolean recorded operand key layout {layout:?}: every boolean result is A's \
                 clone with B grafted or absent, or B's clone with A absent (`BooleanNaming`'s \
                 constructors)"
            ),
        }
        let settler = naming.settler(body);
        // A bordered stretch settles on a seam edge: the zip made the
        // kept face's section edge one edge with the wall's. A stretch
        // read through a substituted fragment settles on the kept face's
        // own edge, whichever it is.
        let seam_edges: BTreeSet<EdgeKey> = naming
            .seam_edges
            .iter()
            .map(|&e| naming.joined_edge(e))
            .collect();
        let mut by_ends: BTreeMap<(VertexKey, VertexKey), Vec<EdgeKey>> = BTreeMap::new();
        let mut any_by_ends: BTreeMap<(VertexKey, VertexKey), Vec<EdgeKey>> = BTreeMap::new();
        for (k, _) in body.edges() {
            let (s, t) = edge_ends(body, k);
            if seam_edges.contains(&k) {
                by_ends.entry((s.min(t), s.max(t))).or_default().push(k);
            }
            any_by_ends.entry((s.min(t), s.max(t))).or_default().push(k);
        }
        // An earlier step's seam this step's output stage joined into
        // another edge lies along the joined edge, whichever of the two
        // the join kept, and neither is one it borders end to end.
        let joined: BTreeSet<EdgeKey> = naming
            .edge_joins
            .iter()
            .flat_map(|j| [j.gone, j.kept])
            .collect();
        for d in &mut self.discards {
            let extended: Vec<EdgeKey> = d
                .seams
                .iter()
                .map(|&e| naming.joined_edge(e))
                .filter(|j| !d.seams.contains(j))
                .collect();
            d.seams.extend(extended);
            let extended: Vec<Partly> = d
                .partly
                .iter()
                .map(|&p| Partly {
                    seam: naming.joined_edge(p.seam),
                    ..p
                })
                .filter(|j| !d.partly.contains(j))
                .collect();
            d.partly.extend(extended);
            d.whole.retain(|e| !joined.contains(e));
        }
        for j in &naming.edge_joins {
            self.joined_from.entry(j.kept).or_default().push(j.gone);
        }
        for (k, _) in body.edges() {
            if let Some(edge) = body.split_parent(k) {
                note_split(&mut self.split_from, k, edge)?;
            }
        }
        // An edge this step split and its output stage (merge or join)
        // killed lost its record with the kill; the boolean copied it
        // out first.
        for (&g, &f) in &naming.killed_lineage {
            note_split(&mut self.split_from, g, f)?;
        }
        let earlier: BTreeSet<EdgeKey> = self
            .discards
            .iter()
            .flat_map(|d| {
                d.seams
                    .iter()
                    .copied()
                    .chain(d.partly.iter().map(|p| p.seam))
            })
            .collect();
        // A row's chains are in its operand's clone keys: a direct
        // operand's are the result's, a grafted one's are read through
        // the graft's edge rows, where an ancestor the graft does not
        // carry ends the chain, and an absent one's name no edge of the
        // result.
        let grafted: BTreeMap<EdgeKey, EdgeKey> = naming
            .graft_edges
            .iter()
            .chain(&naming.graft_dead_edges)
            .copied()
            .collect();
        // An edge that an operand's carve killed lost its record the same
        // way, and a kept piece may have been split off it.
        for (keys, carved) in [naming.a_keys, naming.b_keys]
            .into_iter()
            .zip(&naming.carved_lineage)
        {
            let in_result = |e: &EdgeKey| match keys {
                topo::OperandKeys::Direct => Some(*e),
                topo::OperandKeys::Grafted => grafted.get(e).copied(),
                topo::OperandKeys::Absent => None,
            };
            // A dead edge has a key in the result only where a live one's
            // record names it. An ancestor without one is no seam, each of
            // which was a live edge of a result, and the lines that lead
            // through it are read in the member's keys (`of_joined`, below).
            for (g, f) in carved {
                if let Some((g, f)) = in_result(g).zip(in_result(f)) {
                    note_split(&mut self.split_from, g, f)?;
                }
            }
        }
        if let Some(gone) = &mut gone {
            for (&g, &f) in &naming.carved_lineage[0] {
                note_split(&mut gone.split_from, g, f)?;
            }
        }
        // Each row read before any row's meets, which reach this step's
        // whole seams too.
        let mut read = Vec::with_capacity(naming.discards.len());
        for row in &naming.discards {
            let chains: Vec<Vec<EdgeKey>> = row
                .boundary_chains
                .iter()
                .map(|chain| {
                    let keys = match row.operand {
                        topo::Operand::A => naming.a_keys,
                        topo::Operand::B => naming.b_keys,
                    };
                    match keys {
                        topo::OperandKeys::Direct => chain.clone(),
                        topo::OperandKeys::Grafted => chain
                            .iter()
                            .map_while(|k| grafted.get(k).copied())
                            .collect(),
                        topo::OperandKeys::Absent => Vec::new(),
                    }
                })
                .collect();
            let mut along = Vec::new();
            let mut whole = Vec::new();
            let mut partly = Vec::new();
            let mut ends = BTreeSet::new();
            // A stretch no live edge joins merged away with the faces
            // beside it: nothing of a piece lies along it.
            // A stretch an end of which the output stage joined away lies
            // along the edge the join made.
            for (stretches, edges, seam_only) in [
                (&row.bordered, &by_ends, true),
                (&row.bordered_through, &any_by_ends, false),
            ] {
                // An end the zip split per cone lies at each of its
                // copies, so the stretch is read between every pair of
                // copies, and every edge found is kept, not the first:
                // each lies along the stretch's locus, where the discard's
                // region meets it, so each is where its obstacle borders
                // a piece (N2). `stl`'s test `boolean_discards::bordered_edges`
                // reads it alike.
                for stretch in stretches {
                    let &topo::LostStretch {
                        edge,
                        ends: (u, w),
                        reaches,
                    } = stretch;
                    let (us, ws) = (settler.settle_cones(u)?, settler.settle_cones(w)?);
                    // A part ends at the end that it runs to alone.
                    for (cells, reached) in [(&us, reaches.0), (&ws, reaches.1)] {
                        ends.extend(cells.iter().filter(|_| reached).filter_map(|c| match c {
                            Cell::Vertex(v) => Some(*v),
                            Cell::Edge(_) | Cell::Face(_) => None,
                        }));
                    }
                    let first = along.len();
                    for (&u, &w) in us.iter().flat_map(|u| ws.iter().map(move |w| (u, w))) {
                        let between = match (u, w) {
                            (Cell::Vertex(u), Cell::Vertex(w)) => edges.get(&(u.min(w), u.max(w))),
                            // An end the join deleted lies inside the
                            // joined edge, and one the merge pruned inside
                            // the merged face: neither ends an edge, so the
                            // stretch is read through the joins or lies
                            // along none.
                            (Cell::Edge(_) | Cell::Face(_), _)
                            | (_, Cell::Edge(_) | Cell::Face(_)) => None,
                        };
                        if let Some(es) = between {
                            whole.extend(es.iter().copied().filter(|_| stretch.whole()));
                            along.extend(es.iter().map(|&e| (e, edge)));
                        } else if let Some(e) = naming.stretch_through_joins(body, (u, w))
                            && (!seam_only || seam_edges.contains(&e))
                        {
                            along.push((e, edge));
                        }
                    }
                    if !stretch.whole() {
                        partly.extend_from_slice(&along[first..]);
                    }
                }
            }
            for chain in &chains {
                for w in chain.windows(2) {
                    note_split(&mut self.split_from, w[0], w[1])?;
                }
            }
            read.push(Read {
                row,
                chains,
                along,
                whole,
                partly,
                ends,
            });
        }
        let whole_so_far: BTreeSet<EdgeKey> = self
            .discards
            .iter()
            .flat_map(|d| &d.whole)
            .chain(read.iter().flat_map(|r| &r.whole))
            .copied()
            .collect();
        // Where this step's section edges run, in each clone's keys.
        let chords = [topo::Operand::A, topo::Operand::B].map(|operand| {
            let rows = naming.rim_chords.iter().filter(|c| c.operand == operand);
            rows.map(|c| (c.chord, c.edge)).collect::<BTreeMap<_, _>>()
        });
        let [on_a, on_b] = chords;
        let holds_a = gone.as_mut().unwrap_or(self);
        for (chord, edge) in on_a {
            holds_a.alongside.entry(chord).or_default().push(edge);
        }
        // The joining member's edges that one of its clone's lies along: the
        // clone's split lineage, through what a section edge was minted along.
        // The carve's record is read first, since a killed edge has no other.
        let joined = self.records + 1;
        let of_joined = |own: EdgeKey, clone: Option<&Body<T>>| -> BTreeSet<Line> {
            let up = |e: &EdgeKey| {
                let along = on_b.get(e).or_else(|| naming.carved_lineage[1].get(e));
                along.copied().or_else(|| clone?.split_parent(*e))
            };
            let came_of = std::iter::successors(Some(own), up);
            came_of.map(|e| Line::Member(joined, e)).collect()
        };
        let lines_of_a = |region: &Body<T>, own| match &gone {
            None => self.lines_of(region, own),
            Some(gone) => {
                let mut lines = gone.lines_of(region, own);
                lines.retain(of_members);
                lines
            }
        };
        let sides: Vec<Vec<RegionSide>> = read
            .iter()
            .map(|r| {
                let region = lost.of(r.row);
                sides_of(&region, r, |own| match r.row.operand {
                    topo::Operand::A => lines_of_a(region.body(), own),
                    topo::Operand::B => of_joined(own, Some(region.body())),
                })
            })
            .collect();
        for &(dead, kept) in &naming.zipped_edges {
            self.alongside.entry(kept).or_default().push(dead);
        }
        for (&own, &e) in &grafted {
            let lines = of_joined(own, None);
            self.grafted_lines.entry(e).or_default().extend(lines);
        }
        // The accumulation's edge can be one that a step minted, which no
        // member has: no boolean of two members reads its line.
        if naming.a_keys == topo::OperandKeys::Direct {
            for r in &naming.shared_rims {
                self.share_line(Line::Seam(r.a), Line::Member(joined, r.b));
            }
        }
        for ((place, r), sides) in read.into_iter().enumerate().zip(sides) {
            // A chain edge an earlier seam was split into since that
            // seam's step still touches it: its lineage reaches the seam.
            let touches = self.lineage_hits(body, r.chains.concat(), &earlier);
            // An edge at a stretch's end, a piece of an edge another
            // discard borders end to end, has the point in that edge's
            // closure.
            let mut at_ends = Vec::new();
            for v in r.ends {
                at_ends.extend(body.edges_of_vertex(v).unwrap_or_else(|| {
                    unreachable!(
                        "stretch end {v:?}'s star does not resolve in the result: a stretch end \
                         is read off the result's own live edges"
                    )
                }));
            }
            let meets = self.lineage_hits(body, at_ends, &whole_so_far);
            let row = r.row;
            let (parents, parts) = parents_of(place)?;
            for k in &parents {
                self.by_parent
                    .entry(k.clone())
                    .or_default()
                    .push(self.discards.len());
            }
            let bounds = row
                .boundary_chains
                .iter()
                .filter_map(|c| c.first().copied())
                .map(|k| (self.records, row.operand, k))
                .collect();
            let region = lost.of(row);
            let partly = r
                .partly
                .iter()
                .map(|&(seam, own)| {
                    let ends = region.body().edge_vertices(own).ok_or_else(|| {
                        bug("a lost region's stretch has no ends in the body it stands in")
                    })?;
                    Ok(Partly {
                        seam,
                        clone: PartOf {
                            fold: None,
                            record: self.records,
                            operand: row.operand,
                        },
                        ends,
                    })
                })
                .collect::<Result<_, NamingError>>()?;
            self.discards.push(Discard {
                region,
                sides,
                seams: r
                    .along
                    .iter()
                    .filter(|a| !r.partly.contains(a))
                    .map(|&(seam, _)| seam)
                    .collect(),
                partly,
                parts,
                whole: r.whole,
                touches,
                meets,
                bounds,
                with: Vec::new(),
            });
        }
        self.records += 1;
        Ok(())
    }

    /// **Records what was lost in fusing a cut's tool**
    /// (`topo::LostRegions::fused`), before the cut `naming` is recorded: a
    /// face of the tool lost what the fusing took of it as much as what the
    /// cut did. `side` is a face of the tool as this record keys it.
    ///
    /// Each fold is read as a union's is, by a record of its own. What that
    /// says of an edge the fold ended with is then said of the same edge as
    /// the cut has it: in operand B's keys, and where the result has a key for
    /// it, in the result's. An edge that the fold ended without is on no
    /// piece's boundary, so what it told is said already: of the edges that
    /// came of it, and of the discards that it linked ([`Discard::with`]).
    ///
    /// # Errors
    ///
    /// [`NamingError::HoldingsUnread`] where the kernel could not read what a
    /// lost region held.
    pub(crate) fn record_tool(
        &mut self,
        folds: &[topo::ToolFold<T>],
        naming: &topo::BooleanNaming,
        side: impl Fn(topo::MemberFace) -> K,
    ) -> Result<(), NamingError> {
        let grafted: BTreeMap<EdgeKey, EdgeKey> = naming
            .graft_edges
            .iter()
            .chain(&naming.graft_dead_edges)
            .copied()
            .collect();
        if self.records != 0 {
            unreachable!("a cut's tool is recorded after a boolean: its place is read off that")
        }
        // The cut's own place for operand B (`Obstacles::record`).
        let tool = self.records + 1;
        for (nth, fold) in folds.iter().enumerate() {
            let mut steps = Obstacles::<K, T>::new();
            for step in &fold.steps {
                steps.record(&step.naming, &step.lost, &step.body, |row| {
                    let faces = lost_held(&step.holdings, row)?;
                    let parts = step.parts[row].iter();
                    Ok((
                        faces.iter().map(|&f| side(f)).collect(),
                        parts.map(|(&f, p)| (side(f), p.clone())).collect(),
                    ))
                })?;
            }
            let body = &fold
                .steps
                .last()
                .unwrap_or_else(|| unreachable!("a tool that was fused was fused in a step"))
                .body;
            // Each edge the fold ended with: as operand B's, in the result,
            // and the lines the fold read it to run along.
            let edges: Vec<_> = fold
                .edges
                .iter()
                .map(|&(e, b)| {
                    let mut lines = steps.lines_of(body, e);
                    let shared = lines.iter().filter_map(|l| steps.shared.get(l)).flatten();
                    let shared: Vec<Line> = shared.copied().collect();
                    lines.extend(shared);
                    (e, b, grafted.get(&b).copied(), lines)
                })
                .collect();
            let along = |side: &RegionSide| {
                let mut lines = BTreeSet::new();
                for (_, b, in_result, runs) in &edges {
                    let mut met = runs.intersection(&side.lines).peekable();
                    if met.peek().is_some() {
                        lines.insert(Line::Member(tool, *b));
                    }
                    if met.any(|l| matches!(l, Line::Seam(_))) {
                        lines.extend(in_result.map(Line::Seam));
                    }
                }
                RegionSide {
                    own: side.own,
                    lines,
                }
            };
            let base = self.discards.len();
            let linked = |i: usize, j: usize| {
                let (link, _) = steps.linked(&BTreeSet::from([i, j]));
                link.root(i) == link.root(j)
            };
            let read: Vec<_> = steps
                .discards
                .iter()
                .enumerate()
                .map(|(i, d)| {
                    let parents = steps.by_parent.iter().filter(|(_, ds)| ds.contains(&i));
                    let parents: BTreeSet<K> = parents.map(|(k, _)| k.clone()).collect();
                    let (_, beside) = steps.linked(&steps.lost_by(&parents));
                    // The seams that each edge in the result runs along.
                    let runs: Vec<(EdgeKey, BTreeSet<EdgeKey>)> = edges
                        .iter()
                        .filter_map(|&(e, _, r, _)| Some((r?, steps.seams_up(body, e, &beside))))
                        .collect();
                    let seams = runs
                        .iter()
                        .filter(|(_, up)| beside.met_by(up).0.contains(&i));
                    // A part of a seam is that part of each edge that runs along the
                    // seam, and stands in the step's clone still.
                    let parts = runs.iter().flat_map(|(r, up)| {
                        let of = d.partly.iter().filter(|p| up.contains(&p.seam));
                        of.map(|p| Partly {
                            seam: *r,
                            clone: PartOf {
                                fold: Some(nth),
                                ..p.clone
                            },
                            ends: p.ends,
                        })
                    });
                    let whole = edges.iter().filter(|(e, ..)| d.whole.contains(e));
                    (
                        d.sides.iter().map(along).collect(),
                        seams.map(|&(r, _)| r).collect(),
                        parts.collect(),
                        whole.filter_map(|&(_, _, r, _)| r).collect(),
                        (0..i).filter(|&j| linked(i, j)).map(|j| base + j).collect(),
                    )
                })
                .collect();
            for (k, ds) in steps.by_parent {
                let ds = ds.into_iter().map(|i| base + i);
                self.by_parent.entry(k).or_default().extend(ds);
            }
            for (d, (sides, seams, partly, whole, with)) in steps.discards.into_iter().zip(read) {
                self.discards.push(Discard {
                    region: d.region,
                    sides,
                    parts: d.parts,
                    seams,
                    partly,
                    whole,
                    touches: Vec::new(),
                    meets: Vec::new(),
                    bounds: Vec::new(),
                    with,
                });
            }
        }
        Ok(())
    }

    /// Records that an edge of member `a` and one of member `b` share a line,
    /// for each of `rims`, a boolean's of the two
    /// (`topo::BooleanNaming::shared_rims`).
    pub(crate) fn share(&mut self, (a, b): (usize, usize), rims: &[topo::SharedRim]) {
        for r in rims {
            self.share_line(Line::Member(a, r.a), Line::Member(b, r.b));
        }
    }

    fn share_line(&mut self, a: Line, b: Line) {
        self.shared.entry(a).or_default().insert(b);
        self.shared.entry(b).or_default().insert(a);
    }

    /// The lines that `e`, an edge of `body` in the accumulation's keys, runs
    /// along: those of every edge it was made of ([`Obstacles::made_of`]) or
    /// lies along with ([`Obstacles::alongside`]).
    ///
    /// Every edge passed is given as the arena's member's, and as a seam. One
    /// that is neither names no other's line, since the arena gives each key
    /// once.
    fn lines_of(&self, body: &Body<T>, e: EdgeKey) -> BTreeSet<Line> {
        let mut lines = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut todo = vec![e];
        while let Some(e) = todo.pop() {
            self.made_of(body, e, |up| {
                if !seen.insert(up) {
                    return true;
                }
                lines.extend([Line::Member(self.arena, up), Line::Seam(up)]);
                lines.extend(self.grafted_lines.get(&up).into_iter().flatten());
                todo.extend(self.alongside.get(&up).into_iter().flatten());
                false
            });
        }
        lines
    }

    /// The edges of `targets` that some edge of `edges` is, or descends
    /// from ([`Obstacles::up_lineage`]), each walk ending at its first.
    fn lineage_hits(
        &self,
        body: &Body<T>,
        edges: Vec<EdgeKey>,
        targets: &BTreeSet<EdgeKey>,
    ) -> Vec<EdgeKey> {
        let mut hits = BTreeSet::new();
        for k in edges {
            self.up_lineage(body, k, |up| {
                let hit = targets.contains(&up);
                if hit {
                    hits.insert(up);
                }
                hit
            });
        }
        hits.into_iter().collect()
    }

    /// Walks edge `e`'s split lineage upward, `e` first: the edge `body`'s
    /// provenance says it was split from, else the one the records say
    /// (`split_from`). `stop` sees each edge and ends the walk by
    /// answering true; it also ends where the lineage does, or at a
    /// provenance other than a split.
    ///
    /// # Panics
    ///
    /// Where the lineage comes back to a key, before `stop` is asked of
    /// it again: `stop` sees each edge once. `split_from` holds copies of
    /// the recorded booleans' `SplitEdge` records, and a copy cycles only
    /// where the records do, which they never do
    /// (`topo::Provenance::SplitEdge`).
    fn up_lineage(&self, body: &Body<T>, e: EdgeKey, mut stop: impl FnMut(EdgeKey) -> bool) {
        let cycled = || -> ! {
            unreachable!(
                "{}: see `borders::Obstacles::up_lineage`'s Panics",
                topo::SplitLineageCycle { edge: e }
            )
        };
        let mut chain = BTreeSet::new();
        topo::split_lineage_root(
            e,
            |k| match body.edge_provenance_of(k) {
                Some(Provenance::SplitEdge { edge }) => Some(*edge),
                Some(_) => None,
                None => self.split_from.get(&k).copied(),
            },
            |k| {
                if !chain.insert(k) {
                    cycled();
                }
                stop(k)
            },
        )
        .unwrap_or_else(|_| cycled());
    }

    /// **The rule on held faces**: each of `holders`, the faces of
    /// `body` that hold area of the member faces `held`, with its divider
    /// walls ([`Obstacles::walls`]), each wall named by `wall`. A holder
    /// that meets no divider has none: it meets the others along edges
    /// inside the held region, not across region it lost.
    ///
    /// On a plane the obstacles are read as regions
    /// ([`Obstacles::plane_walls`]), and on any other carrier through the
    /// edges and vertices they share ([`Obstacles::walls`]).
    pub(crate) fn held_walls<W: Ord + Clone>(
        &self,
        body: &Body<T>,
        held: &BTreeSet<K>,
        holders: &[FaceKey],
        band: Band,
        wall: impl FnMut(FaceKey) -> Result<W, NamingError>,
    ) -> Result<Vec<BTreeSet<W>>, NamingError>
    where
        T: geom_brep::ScalarLanes,
    {
        let boundaries = holders
            .iter()
            .map(|&f| face_half_edges(body, f))
            .collect::<Vec<_>>();
        let on_plane = holders
            .first()
            .is_some_and(|&f| matches!(body.face_surface(f), Ok(topo::Surface::Plane { .. })));
        if on_plane {
            self.plane_walls(body, held, &boundaries, band, wall)
        } else {
            let mine = self.lost_by(held);
            self.walls(body, mine, &boundaries, holders.len(), None, wall)
        }
    }

    /// **The rule on a plane**: each of `boundaries`' divider walls, as
    /// [`Obstacles::walls`] states it, the obstacles read as regions.
    ///
    /// - Two lost regions are one obstacle where they have a point in
    ///   common ([`Obstacles::touch`]).
    /// - A lost region borders a boundary edge where an edge of its own
    ///   boundary runs along the same line and the two overlap over a length
    ///   ([`runs_beside`]). They are known to
    ///   run along one line by an edge that both descend from or were laid
    ///   along: the seam where the region was lost, a member's edge, or two
    ///   members' edges that the kernel read along one line
    ///   ([`Obstacles::lines_of`], [`Obstacles::shared`]). That alone does
    ///   not say that they meet: a join makes an edge longer than the
    ///   stretch, a split leaves the old key to one of its pieces, and two
    ///   members' edges each end where they end.
    /// - Of a region that faces of other parents hold with this one's, the part
    ///   that each of this one's holds is a region of its own, and each piece of
    ///   it where it lies apart from itself, of a border and of a touch alike
    ///   ([`Obstacles::losses_of`]).
    ///
    /// An answer in band, or one the kernel cannot read, is left open, and
    /// matters only where the walls read with every open answer taken for no
    /// and with every one taken for yes differ. Those two readings are enough
    /// because a yes of either kind adds walls and takes none away:
    ///
    /// - A link joins two obstacles into one that borders every boundary that
    ///   either did. So one that divided still divides, each boundary still
    ///   meets it along the same edges, and one that did not may now.
    /// - A border adds one boundary edge to what an obstacle meets. So the
    ///   obstacle divides if it did before, and the walls that it gave stand
    ///   beside the new one.
    ///
    /// So the walls under any mix of answers hold the first reading's and lie
    /// within the second's, and where those two are equal every mix gives them.
    ///
    /// # Errors
    ///
    /// The first open answer's, where they do.
    fn plane_walls<W: Ord + Clone>(
        &self,
        body: &Body<T>,
        parent: &BTreeSet<K>,
        boundaries: &[Vec<topo::HalfEdgeKey>],
        band: Band,
        mut wall: impl FnMut(FaceKey) -> Result<W, NamingError>,
    ) -> Result<Vec<BTreeSet<W>>, NamingError>
    where
        T: geom_brep::ScalarLanes,
    {
        let mine = self.lost_by(parent);
        let mut sides: BTreeMap<Line, Vec<(usize, &RegionSide)>> = BTreeMap::new();
        for &i in &mine {
            for side in &self.discards[i].sides {
                for &line in &side.lines {
                    sides.entry(line).or_default().push((i, side));
                }
            }
        }
        // What was lost, by its places.
        let losses: Vec<Loss<'_, T>> = mine
            .iter()
            .flat_map(|&i| self.losses_of(i, parent))
            .collect();
        let mut of_region: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (n, loss) in losses.iter().enumerate() {
            of_region.entry(loss.region).or_default().push(n);
        }
        let mut answers = Answers::new();
        for (p, hes) in boundaries.iter().enumerate() {
            for &he in hes {
                let (edge, across) = edge_and_across(body, he);
                let mut lines = self.lines_of(body, edge);
                let shared = lines.iter().filter_map(|l| self.shared.get(l)).flatten();
                let shared: Vec<Line> = shared.copied().collect();
                lines.extend(shared);
                let mut beside: BTreeMap<usize, bool> = BTreeMap::new();
                for (line, along) in lines.iter().filter_map(|l| Some((l, sides.get(l)?))) {
                    for &(i, side) in along {
                        let region = self.discards[i].region.body();
                        let own = [carrier_arc(region, side.own)];
                        let runs = |arcs: &[_]| runs_beside(body, (edge, *line), arcs, band);
                        let mut whole = None;
                        for &n in &of_region[&i] {
                            if beside.get(&n) == Some(&true) {
                                continue;
                            }
                            let whole = whole.get_or_insert_with(|| runs(&own)).clone();
                            let runs = match (whole, losses[n].part) {
                                (Ok(true), Some(Ok(part))) => runs(&held_arcs(part, side.own)),
                                (Ok(true), Some(Err(refusal))) => {
                                    Err(NamingError::LostRegionsUnread(refusal.clone()))
                                }
                                (whole, _) => whole,
                            };
                            answers.beside(&mut beside, n, runs)?;
                        }
                    }
                }
                let borders = beside.into_iter().map(|(i, sure)| (i, p, across, sure));
                answers.borders.extend(borders);
            }
        }
        for (n, a) in losses.iter().enumerate() {
            answers.link.insert(n);
            for (m, b) in losses[..n].iter().enumerate() {
                if answers.link.root(n) != answers.link.root(m) {
                    answers.touch(n, m, self.touch([a, b], band));
                }
            }
        }
        answers.walls(boundaries.len(), &mut wall)
    }

    /// Whether two of a face's losses have a point in common.
    fn touch(&self, of: [&Loss<'_, T>; 2], band: Band) -> Result<bool, OverlapRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        let regions = of.map(|loss| &self.discards[loss.region].region);
        if of[0].region != of[1].region {
            let [a, b] = regions.map(LostRegion::region);
            let meet = topo::region_meeting(a, b, band)?.at_least(topo::RegionMeets::Points);
            if of.iter().all(|loss| loss.part.is_none()) || matches!(meet, Ok(false)) {
                return meet;
            }
        }
        let part = |i: usize| match of[i].part {
            Some(part) => part.cloned().map_err(Clone::clone),
            None => HeldPart::whole(regions[i]),
        };
        part(0)?.touches(&part(1)?, band)
    }

    /// What `parent` lost in discard `i`: its region, where `parent`'s faces
    /// hold all of it, and otherwise each piece of the part that each of them
    /// holds. A region is connected, and parts of it that stand apart are not
    /// one obstacle, whether one face holds them or two.
    fn losses_of(&self, i: usize, parent: &BTreeSet<K>) -> Vec<Loss<'_, T>> {
        let parts = &self.discards[i].parts;
        let loss = |part| Loss { region: i, part };
        if parts.keys().all(|k| parent.contains(k)) {
            return vec![loss(None)];
        }
        let ours = parts.iter().filter(|(k, _)| parent.contains(k));
        let pieces = ours.flat_map(|(_, part)| match part {
            Ok(pieces) => pieces.iter().map(Ok).collect(),
            Err(refusal) => vec![Err(refusal)],
        });
        pieces.map(|piece| loss(Some(piece))).collect()
    }

    /// The discards whose lost region held area of `parent`.
    fn lost_by(&self, parent: &BTreeSet<K>) -> BTreeSet<usize> {
        parent
            .iter()
            .filter_map(|k| self.by_parent.get(k))
            .flatten()
            .copied()
            .collect()
    }

    /// The discards that are a line a face was parted along, where one of
    /// `boundary`, half-edges of `body`, runs along it: an edge that is a seam
    /// of the line's, or was made of one ([`Self::made_of`]). A line borders its own
    /// edge from end to end, and nothing along a part ([`Discard::partly`]).
    fn lines_along(
        &self,
        body: &Body<T>,
        boundary: impl Iterator<Item = topo::HalfEdgeKey>,
    ) -> BTreeSet<usize> {
        let line = |d: &Discard<K, T>| matches!(d.region.region().cell(), RegionCell::Line(_));
        let lines = || self.discards.iter().enumerate().filter(|(_, d)| line(d));
        debug_assert!(lines().all(|(_, d)| d.partly.is_empty()));
        let mut out = BTreeSet::new();
        if lines().next().is_none() {
            return out;
        }
        for he in boundary {
            self.made_of(body, edge_and_across(body, he).0, |up| {
                out.extend(
                    lines()
                        .filter(|(_, d)| d.seams.contains(&up))
                        .map(|(i, _)| i),
                );
                false
            });
        }
        out
    }

    /// Every edge `e` was made of, `e` first: up its split lineage
    /// ([`Obstacles::up_lineage`]), and through every edge a join made one
    /// of those out of. `stop` sees each once, and ends the walk up the
    /// lineage it is on by answering true.
    fn made_of(&self, body: &Body<T>, e: EdgeKey, mut stop: impl FnMut(EdgeKey) -> bool) {
        let mut seen = BTreeSet::new();
        let mut todo = vec![e];
        while let Some(e) = todo.pop() {
            self.up_lineage(body, e, |up| {
                if !seen.insert(up) {
                    return true;
                }
                todo.extend(self.joined_from.get(&up).into_iter().flatten());
                stop(up)
            });
        }
    }

    /// The rule at a corner: `copies`, the vertices of `body` that one
    /// operand corner is held as, grouped by the divider walls each
    /// meets. `parent` is the corner's faces and `pieces` the faces of
    /// `body` that hold part of them; a copy's boundary is those
    /// faces' half-edges at the copy, read as a face piece's boundary is
    /// ([`Obstacles::held_walls`]), so a wall is a face across an edge at the
    /// copy along which a piece of the corner meets an obstacle that
    /// borders two or more copies. A line that a face was parted along
    /// divides the corner that it ends at, whichever face it runs in: the
    /// parting holds its end as several vertices, though a face of the corner
    /// that meets the line there alone lost nothing of it. So a line that runs
    /// along an edge of a piece at a copy is an obstacle of the corner too
    /// ([`Obstacles::lines_along`]). Several copies under one set are
    /// N2's tie. Refuses as [`Obstacles::walls`] does, and where a copy
    /// has no edge at all.
    pub(crate) fn split_corner<W: Ord + Clone>(
        &self,
        body: &Body<T>,
        parent: &BTreeSet<K>,
        copies: &[VertexKey],
        pieces: &BTreeSet<FaceKey>,
        wall: impl FnMut(FaceKey) -> Result<W, NamingError>,
    ) -> Result<BTreeMap<Vec<W>, Vec<VertexKey>>, NamingError> {
        let mut boundaries = Vec::with_capacity(copies.len());
        for &v in copies {
            let mut at = Vec::new();
            let star = body.edges_of_vertex(v).unwrap_or_else(|| {
                unreachable!(
                    "corner copy {v:?}'s star does not resolve: its caller read the copy off \
                     this body's live vertices"
                )
            });
            if star.is_empty() {
                unreachable!(
                    "corner copy {v:?} has no edge: a copy is a vertex of a boolean's result, \
                     a solid's boundary, where every vertex bounds an edge"
                );
            }
            for e in star {
                let edge = body.get_edge(e).unwrap_or_else(|| {
                    unreachable!(
                        "corner copy {v:?}'s edge {e:?} is dangling: a vertex's star lists \
                         live edges of a body every door keeps tier-1-valid"
                    )
                });
                for he in [edge.he_plus, edge.he_minus] {
                    let f = body.face_of_half_edge(he).unwrap_or_else(|| {
                        unreachable!(
                            "corner copy {v:?}'s half-edge {he:?} has no face: every half-edge \
                             of a tier-1-valid body lies in a loop of a face"
                        )
                    });
                    if pieces.contains(&f) {
                        at.push(he);
                    }
                }
            }
            boundaries.push(at);
        }
        let mut mine = self.lost_by(parent);
        mine.extend(self.lines_along(body, boundaries.iter().flatten().copied()));
        let walls = self.walls(
            body,
            mine,
            &boundaries,
            copies.len(),
            Some("a copy of a corner held as several meets no recorded discard between them"),
            wall,
        )?;
        Ok(group(walls, copies))
    }

    /// `mine` grouped by each key `keys` lists for a discard, each
    /// group joined in `link`, and each discard joined to the group of
    /// every key `reaches` lists for it.
    fn join_by<Q: Ord + Copy>(
        &self,
        link: &mut LeastRoot<usize>,
        mine: &BTreeSet<usize>,
        keys: impl Fn(&Discard<K, T>) -> &[Q],
        reaches: impl Fn(&Discard<K, T>) -> &[Q],
    ) -> BTreeMap<Q, Vec<usize>> {
        let mut of: BTreeMap<Q, Vec<usize>> = BTreeMap::new();
        for &i in mine {
            for &k in keys(&self.discards[i]) {
                of.entry(k).or_default().push(i);
            }
        }
        for ds in of.values() {
            for w in ds.windows(2) {
                link.join(w[0], w[1]);
            }
        }
        for &i in mine {
            for k in reaches(&self.discards[i]) {
                for &j in of.get(k).into_iter().flatten() {
                    link.join(i, j);
                }
            }
        }
        of
    }

    /// `mine` joined into obstacles through shared cells, and the discards of
    /// it along each seam. Two that border one edge, and two that both
    /// bounded an edge which died with them, are one connected part of the
    /// parent's lost region (N2's obstacle).
    fn linked(&self, mine: &BTreeSet<usize>) -> (LeastRoot<usize>, AlongSeams) {
        let mut link = LeastRoot::new();
        for &i in mine {
            link.insert(i);
        }
        let all = self.join_by(&mut link, mine, |d| &d.seams, |d| &d.touches);
        self.join_by(&mut link, mine, |d| &d.whole, |d| &d.meets);
        self.join_by(&mut link, mine, |d| &d.bounds, |_| &[]);
        // Two that border one seam along parts of it are one where the parts meet;
        // one that borders it all meets every part.
        let mut parts: BTreeMap<EdgeKey, Vec<(usize, Partly)>> = BTreeMap::new();
        for &i in mine {
            for &p in &self.discards[i].partly {
                let there = parts.entry(p.seam).or_default();
                for &(j, q) in there.iter() {
                    if p.meets(&q) {
                        link.join(i, j);
                    }
                }
                if let Some(&whole) = all.get(&p.seam).and_then(|ds| ds.first()) {
                    link.join(i, whole);
                }
                there.push((i, p));
            }
        }
        for &i in mine {
            // A region lost across such a seam later is joined to every part, as to
            // those that border it all.
            for seam in &self.discards[i].touches {
                for &(j, _) in parts.get(seam).into_iter().flatten() {
                    link.join(i, j);
                }
            }
            for &j in self.discards[i].with.iter().filter(|j| mine.contains(j)) {
                link.join(i, j);
            }
        }
        (link, AlongSeams { all, parts })
    }

    /// The seams of `along` that edge `e` of `body` runs along: the first on
    /// each of its split lineages, through every edge a join made it of.
    fn seams_up(&self, body: &Body<T>, e: EdgeKey, along: &AlongSeams) -> BTreeSet<EdgeKey> {
        let mut out = BTreeSet::new();
        self.made_of(body, e, |up| {
            let seam = along.all.contains_key(&up) || along.parts.contains_key(&up);
            if seam {
                out.insert(up);
            }
            seam
        });
        out
    }

    /// **The rule through shared cells**: each of the first `counted` `boundaries`'
    /// divider walls, the faces across its half-edges along which it
    /// meets an obstacle of `parent` that two or more boundaries meet.
    ///
    /// With a `refusal`, refuses with it when, of two or more
    /// boundaries, a counted one meets no divider: the parent is
    /// connected, so what lies between the things it is held as is
    /// discarded region, and one that borders none of it is a region the
    /// kernel discarded without recording it.
    fn walls<W: Ord + Clone>(
        &self,
        body: &Body<T>,
        mine: BTreeSet<usize>,
        boundaries: &[Vec<topo::HalfEdgeKey>],
        counted: usize,
        refusal: Option<&'static str>,
        mut wall: impl FnMut(FaceKey) -> Result<W, NamingError>,
    ) -> Result<Vec<BTreeSet<W>>, NamingError> {
        // This parent's discards, joined into obstacles.
        let (mut link, along) = self.linked(&mine);
        // Each boundary edge's discards, and the wall across it. An edge
        // the join made of two seams meets the discards of both, and they
        // are one obstacle: they meet where the join deleted a vertex.
        // Those that border a part of one alone are each its own there.
        let mut sides: Vec<(usize, usize, FaceKey)> = Vec::new();
        for (p, hes) in boundaries.iter().enumerate() {
            for &he in hes {
                let (edge, across) = edge_and_across(body, he);
                let (all, some) = along.met_by(&self.seams_up(body, edge, &along));
                if let Some(&first) = all.first() {
                    for &d in &all {
                        link.join(first, d);
                    }
                    sides.push((first, p, across));
                }
                sides.extend(some.into_iter().map(|d| (d, p, across)));
            }
        }
        let met: Vec<(usize, usize, FaceKey)> = sides
            .into_iter()
            .map(|(d, p, across)| (link.root(d), p, across))
            .collect();
        let walls = dividing(met, counted, &mut wall)?;
        if let Some(refusal) = refusal
            && boundaries.len() >= 2
            && walls.iter().any(BTreeSet::is_empty)
        {
            return Err(bug(refusal));
        }
        Ok(walls)
    }
}

/// **What was answered of a parent's lost regions**, and what was left open
/// ([`Obstacles::plane_walls`]).
struct Answers {
    /// Each region that borders a boundary edge: its place, the boundary,
    /// the wall across, and whether that is decided.
    borders: Vec<(usize, usize, FaceKey, bool)>,
    /// The first answer left open on a border.
    open: Option<NamingError>,
    /// The regions, joined where two are known to touch.
    link: LeastRoot<usize>,
    /// Each two of which it is open whether they touch.
    maybe: Vec<(usize, usize, topo::OverlapRefusal)>,
}

impl Answers {
    fn new() -> Self {
        Self {
            borders: Vec::new(),
            open: None,
            link: LeastRoot::new(),
            maybe: Vec::new(),
        }
    }

    /// Takes whether a stretch of region `i` runs beside one boundary edge
    /// into `beside`, that edge's regions so far with whether each is
    /// decided.
    ///
    /// # Errors
    ///
    /// An answer that failed for another reason than its band.
    fn beside(
        &mut self,
        beside: &mut BTreeMap<usize, bool>,
        i: usize,
        runs: Result<bool, NamingError>,
    ) -> Result<(), NamingError> {
        match runs {
            Ok(true) => {
                beside.insert(i, true);
            }
            Ok(false) => {}
            Err(e @ (NamingError::Escalated { .. } | NamingError::LostRegionsUnread(_))) => {
                beside.entry(i).or_insert(false);
                self.open.get_or_insert(e);
            }
            Err(e) => return Err(e),
        }
        Ok(())
    }

    /// Takes whether regions `i` and `j` touch.
    fn touch(&mut self, i: usize, j: usize, touch: Result<bool, topo::OverlapRefusal>) {
        match touch {
            Ok(true) => self.link.join(i, j),
            Ok(false) => {}
            Err(refusal) => self.maybe.push((i, j, refusal)),
        }
    }

    /// The walls of each of `boundaries` boundaries, read with every open
    /// answer taken for no and with every one taken for yes.
    ///
    /// # Errors
    ///
    /// The first open answer's, where the two differ.
    fn walls<W: Ord + Clone>(
        mut self,
        boundaries: usize,
        wall: &mut impl FnMut(FaceKey) -> Result<W, NamingError>,
    ) -> Result<Vec<BTreeSet<W>>, NamingError> {
        let mut read = |link: &LeastRoot<usize>, all: bool| {
            let met = self
                .borders
                .iter()
                .filter(|&&(.., sure)| sure || all)
                .map(|&(i, p, across, _)| (link.root(i), p, across))
                .collect();
            dividing(met, boundaries, wall)
        };
        let least = read(&self.link, false)?;
        for &(i, j, _) in &self.maybe {
            self.link.join(i, j);
        }
        if read(&self.link, true)? == least {
            return Ok(least);
        }
        let unread = |(_, _, refusal)| NamingError::LostRegionsUnread(refusal);
        Err(self
            .open
            .or_else(|| self.maybe.into_iter().next().map(unread))
            .unwrap_or_else(|| {
                unreachable!("the walls differ by an answer left open, and none was")
            }))
    }
}

/// The walls of each of the first `counted` boundaries, out of `met`: each
/// obstacle, the boundary it borders and the face across there. An
/// obstacle divides where it borders two or more.
fn dividing<W: Ord + Clone>(
    met: Vec<(usize, usize, FaceKey)>,
    counted: usize,
    wall: &mut impl FnMut(FaceKey) -> Result<W, NamingError>,
) -> Result<Vec<BTreeSet<W>>, NamingError> {
    let mut touched: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for &(o, p, _) in &met {
        touched.entry(o).or_default().insert(p);
    }
    let mut walls = vec![BTreeSet::new(); counted];
    for (o, p, across) in met {
        if touched[&o].len() >= 2 && p < counted {
            walls[p].insert(wall(across)?);
        }
    }
    Ok(walls)
}

/// The boundary of `region`, which discard row `r` of this step lost, each
/// edge with the seams it bordered a kept face along and the lines that
/// `lines` gives it. A line that a face lost has the seams alone.
fn sides_of<T: Real>(
    region: &LostRegion<T>,
    r: &Read<'_>,
    lines: impl Fn(EdgeKey) -> BTreeSet<Line>,
) -> Vec<RegionSide> {
    let body = region.body();
    let seams = |own| {
        let along = r.along.iter().filter(move |&&(_, e)| e == own);
        along.map(|&(seam, _)| Line::Seam(seam))
    };
    let topo::RegionCell::Face(face) = region.region().cell() else {
        let owns: BTreeSet<EdgeKey> = r.along.iter().map(|&(_, own)| own).collect();
        let line = |own| RegionSide {
            own,
            lines: seams(own).collect(),
        };
        return owns.into_iter().map(line).collect();
    };
    let side = |he| {
        let (own, _) = edge_and_across(body, he);
        let mut lines = lines(own);
        lines.extend(seams(own));
        RegionSide { own, lines }
    };
    face_half_edges(body, face).into_iter().map(side).collect()
}

/// The outline of `part` along edge `own` of its region, as arcs of its
/// carrier.
fn held_arcs<T: geom_brep::ScalarLanes>(part: &HeldPart<T>, own: EdgeKey) -> Vec<CarrierArc<T>> {
    let arc = |s: &topo::HeldStretch<T>| {
        let [p0, mid, p1] = s.points();
        CarrierArc {
            p0,
            mid,
            p1,
            closed: false,
        }
    };
    part.along(own).map(arc).collect()
}

/// Half-edge `he`'s edge, and the face across it.
fn edge_and_across<T: Real>(body: &Body<T>, he: topo::HalfEdgeKey) -> (EdgeKey, FaceKey) {
    let edge = body
        .get_half_edge(he)
        .unwrap_or_else(|| {
            unreachable!(
                "piece half-edge {he:?} is dangling: a boundary is read off this body's live \
                 faces' loops"
            )
        })
        .edge;
    let across = body
        .mate(he)
        .and_then(|m| body.face_of_half_edge(m))
        .unwrap_or_else(|| {
            unreachable!(
                "piece half-edge {he:?} has no face across it: every half-edge of a tier-1-valid \
                 body has a mate, and every half-edge lies in a face's loop"
            )
        });
    (edge, across)
}

/// Whether edge `edge` of `body` overlaps, over a length, one of `stretches`
/// of a lost region's boundary, read along `edge`'s carrier. `line` is what
/// says that the two run along one.
///
/// Which side of the line the region lies on is not asked. A region that a
/// face lost and a piece of the same face have no area in common: a fold only
/// adds material or only takes it, so where one step took a face off the
/// boundary no later one puts it back. So where both lie along one length of a
/// line they lie on either side of it.
///
/// How far off the carrier a stretch stands is not asked: the lineage says
/// they are one boundary, and a shallow wall can carry a height inside the
/// band to many bands along the face. A carrier that places no point (a
/// spline) reads no extent, and the lineage's word stands.
///
/// *Not yet:* on a curved edge the two are read only where a seam says that
/// they run along one line
/// (`work/borders/a-wall-along-a-curved-rim-is-missed-from-the-other-operands-side.md`).
fn runs_beside<T: Decide>(
    body: &Body<T>,
    (edge, line): (EdgeKey, Line),
    stretches: &[CarrierArc<T>],
    band: Band,
) -> Result<bool, NamingError> {
    let seam = matches!(line, Line::Seam(_));
    let read = NameRead::BesideLost;
    let carrier = EdgeCarrier::of_edge(body, edge)?;
    let mut open = None;
    for own in stretches {
        let runs = match &carrier {
            EdgeCarrier::Straight(edge) => edge.runs_beside_as(own, read, band),
            EdgeCarrier::Curved(edge) if seam => edge.runs_beside_as(own, read, band),
            EdgeCarrier::Unread if seam => Ok(true),
            EdgeCarrier::Curved(_) | EdgeCarrier::Unread => Ok(false),
        };
        match runs {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(e) => open = open.or(Some(e)),
        }
    }
    open.map_or(Ok(false), Err)
}

/// `items` grouped by their wall sets, the sets sorted.
fn group<W: Ord, I: Copy>(walls: Vec<BTreeSet<W>>, items: &[I]) -> BTreeMap<Vec<W>, Vec<I>> {
    let mut out: BTreeMap<Vec<W>, Vec<I>> = BTreeMap::new();
    for (set, &i) in walls.into_iter().zip(items) {
        out.entry(set.into_iter().collect()).or_default().push(i);
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::{Answers, Line, Obstacles};
    use crate::names::NamingError;
    use crate::names::emit::face_half_edges;
    use geom_core::{Band, Tol};
    use std::collections::{BTreeMap, BTreeSet};
    use topo::test_support::{brick, finished, prism_z};
    use topo::{Body, EdgeKey, FaceKey};

    /// A stop that ends the walk at a key an earlier walk saw does not
    /// end a walk that comes back to its own key: the cycle panics.
    #[test]
    #[should_panic(expected = "its SplitEdge records never reach a root")]
    fn a_lineage_cycle_panics_under_a_stop_at_seen_keys() {
        let [e1, e2]: [EdgeKey; 2] =
            [1, 2].map(|i| slotmap::KeyData::from_ffi((1 << 32) | i).into());
        let mut obstacles = Obstacles::<FaceKey, f64>::new();
        obstacles.split_from.extend([(e1, e2), (e2, e1)]);
        let mut seen = BTreeSet::new();
        obstacles.up_lineage(&topo::Body::<f64>::new(), e1, |up| !seen.insert(up));
    }

    /// Two records of one split that differ refuse, and two that agree do not.
    #[test]
    fn an_edge_on_record_as_split_from_two_refuses() {
        let [e, x, y] = [1, 2, 3].map(|i| slotmap::KeyData::from_ffi((1 << 32) | i).into());
        let mut from = BTreeMap::new();
        super::note_split(&mut from, e, x).unwrap();
        super::note_split(&mut from, e, x).unwrap();
        let refused = super::note_split(&mut from, e, y);
        assert!(
            matches!(refused, Err(NamingError::Emission { .. })),
            "{refused:?}"
        );
    }

    fn face(i: u64) -> FaceKey {
        slotmap::KeyData::from_ffi((1 << 32) | i).into()
    }

    /// An answer in band.
    fn in_band() -> NamingError {
        NamingError::Escalated {
            source: geom_core::Indeterminate {
                margin: geom_core::MarginDiag::INVALID,
                band: Band::new(1e-9, 1e-6).unwrap(),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
                terminal_sliver: false,
            },
        }
    }

    /// The walls of two boundaries: region 0 borders both, across faces 1 and
    /// 2, and region 1 borders the second, across face `last`. `runs` is what
    /// was read of region 1's border, and `touch` of whether the two regions
    /// touch.
    fn walls_of(
        last: u64,
        runs: Result<bool, NamingError>,
        touch: Result<bool, topo::OverlapRefusal>,
    ) -> Result<Vec<Vec<FaceKey>>, NamingError> {
        let mut answers = Answers::new();
        for (i, p, across, runs) in [(0, 0, 1, Ok(true)), (0, 1, 2, Ok(true)), (1, 1, last, runs)] {
            let mut beside = std::collections::BTreeMap::new();
            answers.beside(&mut beside, i, runs)?;
            let borders = beside
                .into_iter()
                .map(|(i, sure)| (i, p, face(across), sure));
            answers.borders.extend(borders);
        }
        answers.link.insert(0);
        answers.link.insert(1);
        answers.touch(0, 1, touch);
        let walls = answers.walls(2, &mut |f| Ok::<_, NamingError>(f))?;
        Ok(walls.into_iter().map(|w| w.into_iter().collect()).collect())
    }

    /// **An open answer refuses exactly where it decides a wall.** No body is
    /// known that leaves one open where it does: a kernel step reads the two
    /// solids closer than that first, and refuses. So the answers are given.
    #[test]
    fn an_open_answer_refuses_where_it_decides_a_wall_and_nowhere_else() {
        let open = || Err(topo::OverlapRefusal::OppositeSenses);
        let [one, two, three] = [1, 2, 3].map(face);
        let apart = vec![vec![one], vec![two]];
        let joined = vec![vec![one], vec![two, three]];
        assert_eq!(walls_of(3, Ok(true), Ok(false)).unwrap(), apart);
        assert_eq!(walls_of(3, Ok(true), Ok(true)).unwrap(), joined);
        // Whether the two touch decides wall 3, and so does whether region 1
        // borders the boundary there, once they do.
        assert!(matches!(
            walls_of(3, Ok(true), open()),
            Err(NamingError::LostRegionsUnread(_))
        ));
        assert!(matches!(
            walls_of(3, Err(in_band()), Ok(true)),
            Err(NamingError::Escalated { .. })
        ));
        // Either is open beside another answer that settles it: the regions
        // are apart, or the border is not there, or its wall is cited anyway.
        assert_eq!(walls_of(3, Err(in_band()), Ok(false)).unwrap(), apart);
        assert_eq!(walls_of(3, Ok(false), open()).unwrap(), apart);
        assert_eq!(walls_of(2, Ok(true), open()).unwrap(), apart);
        assert_eq!(walls_of(2, Err(in_band()), Ok(true)).unwrap(), apart);
    }

    /// **Two regions that border far parts of one kept edge are two obstacles.** A
    /// wedge stands under a block's top and another through it, on one line of the
    /// top from end to end of the block, the first over its middle half. The block's
    /// top loses a piece at either end of that one, and both border the edge that the
    /// other drew. Were they one obstacle, it would part the two ends of the wedge.
    /// A region lost across the whole of that edge a step later joins them.
    ///
    /// *Breaks if* a part of a seam is dropped where a fused tool's steps are restated
    /// for its cut, or is taken for all of the seam.
    #[test]
    fn two_regions_on_far_parts_of_one_kept_edge_are_two_obstacles() {
        let tol = Tol::witness();
        let wedge = |profile: &[(f64, f64)], (from, to)| {
            finished("a wedge", prism_z::<f64>(profile, from, to, tol).body, tol)
        };
        let through = wedge(&[(2.0, 1.0), (1.5, 1.5), (1.5, 0.5)], (0.0, 1.0));
        let under = wedge(&[(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)], (0.25, 0.75));
        let block = brick::<f64>((1.0, 2.5), (0.0, 1.0), (0.0, 1.0), tol);
        let block = finished("a block", block, tol);
        let built = |built| match built {
            Ok(topo::BooleanResult::Body(built)) => built,
            other => panic!("{other:?}"),
        };
        let lump = built(topo::union(&through, &under, tol)).body;
        let met = built(topo::intersect(&lump, &block, tol));
        let body: &topo::Body<f64> = &met.body;
        let on = |body: &topo::Body<f64>, v, at: [Option<f64>; 3]| {
            let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let near = |(x, at): (f64, Option<f64>)| at.is_none_or(|at| (x - at).abs() < 1e-9);
            [p.x, p.y, p.z].into_iter().zip(at).all(near)
        };
        let in_top = |body: &topo::Body<f64>, f| {
            let outline = body.loop_vertices(body.get_face(f).unwrap().outer).unwrap();
            outline
                .into_iter()
                .all(|v| on(body, v, [None, Some(1.0), None]))
        };
        // The regions that the block's top lost beside the wedge under it.
        let top = block
            .faces()
            .map(|(f, _)| f)
            .find(|&f| in_top(&block, f))
            .unwrap();
        let of_top = |i: usize| {
            let lost = met.holdings.lost(i).unwrap().faces().unwrap();
            lost.contains(&(1, top))
        };
        let mut obstacles = Obstacles::<FaceKey, f64>::new();
        let parents = |i| {
            Ok((
                BTreeSet::from([if of_top(i) { top } else { face(1) }]),
                BTreeMap::new(),
            ))
        };
        obstacles
            .record(&met.naming, &met.lost, body, parents)
            .unwrap();
        // The top's edge at each end of that wedge, from the wedge's side.
        let ends_of = |body: &topo::Body<f64>| {
            [0.25, 0.75].map(|z| {
                let at = [None, Some(1.0), Some(z)];
                let edge = body.edges().map(|(e, _)| e).find(|&e| {
                    let (u, w) = body.edge_vertices(e).unwrap();
                    on(body, u, at) && on(body, w, at)
                });
                let edge = body.get_edge(edge.unwrap()).unwrap();
                let on_top =
                    |he: &topo::HalfEdgeKey| in_top(body, body.face_of_half_edge(*he).unwrap());
                vec![
                    [edge.he_plus, edge.he_minus]
                        .into_iter()
                        .find(on_top)
                        .unwrap(),
                ]
            })
        };
        let ends = ends_of(body);
        let walls = |body: &topo::Body<f64>,
                     obstacles: &Obstacles<_, _>,
                     ends: &[Vec<topo::HalfEdgeKey>]| {
            let mine = obstacles.lost_by(&BTreeSet::from([top]));
            obstacles
                .walls(body, mine, ends, ends.len(), None, Ok)
                .unwrap()
        };
        assert_eq!(
            walls(body, &obstacles, &ends),
            [BTreeSet::new(), BTreeSet::new()],
            "neither end's region reaches the other"
        );
        let again = [ends[0].clone(), ends[0].clone()];
        assert!(
            walls(body, &obstacles, &again)
                .iter()
                .all(|w| !w.is_empty()),
            "each end has a region that borders it"
        );

        // The same of a tool that a cut fused so, whose cut took nothing of it. A union
        // of finished solids is not known to border a seam in part, so this operation
        // stands in for one.
        let edges: Vec<_> = body.edges().map(|(e, _)| (e, e)).collect();
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Grafted,
            graft_edges: edges.clone(),
            ..topo::BooleanNaming::default()
        };
        let fused = built(topo::intersect(&lump, &block, tol));
        let step = topo::ToolStep {
            parts: (0..fused.naming.discards.len())
                .map(|row| fused.lost.parts(row))
                .collect(),
            body: topo::FinishedBody::into_body(fused.body),
            naming: fused.naming,
            lost: fused.lost,
            holdings: fused.holdings,
        };
        let fold = topo::ToolFold {
            steps: vec![step],
            edges,
        };
        let mut tools = Obstacles::<FaceKey, f64>::new();
        let of_member = |m| if m == (1, top) { top } else { face(1) };
        tools.record_tool(&[fold], &naming, of_member).unwrap();
        let nothing = |row| panic!("no discard {row}");
        let lost = topo::LostRegions::none();
        tools.record(&naming, &lost, body, nothing).unwrap();
        assert_eq!(
            walls(body, &tools, &ends),
            [BTreeSet::new(), BTreeSet::new()],
            "of a fused tool, neither end's region reaches the other"
        );
        assert_eq!(
            walls(body, &tools, &again),
            walls(body, &obstacles, &again),
            "of a fused tool, each end has a region that borders it"
        );
        // The edge that both border a part of, asked of by itself, from the top's side.
        let line = body.edges().map(|(e, _)| e).find(|&e| {
            let (u, w) = body.edge_vertices(e).unwrap();
            let end = |v, z| on(body, v, [Some(2.0), Some(1.0), Some(z)]);
            (end(u, 0.0) && end(w, 1.0)) || (end(u, 1.0) && end(w, 0.0))
        });
        let line = body.get_edge(line.expect("the line is one edge")).unwrap();
        let along = vec![line.he_plus];
        let along = [along.clone(), along];
        for (whose, record) in [("the operation's", &obstacles), ("a fused tool's", &tools)] {
            assert!(
                walls(body, record, &along).iter().all(|w| !w.is_empty()),
                "{whose}: each region borders the line that it runs a part of"
            );
        }

        // What the other wedge kept of the top goes next, and that wedge with it: its
        // region runs along the whole edge, and joins the two.
        let block = brick::<f64>((1.4, 2.0), (0.4, 1.1), (-0.1, 1.1), tol);
        let block = finished("the block taken off", block, tol);
        let left = built(topo::subtract(&met.body, &block, tol));
        let of_top = |i: usize| {
            let mut lost = left.holdings.lost(i).unwrap().faces().unwrap().iter();
            lost.any(|&(member, f)| {
                let held = || met.holdings.of(f).unwrap().faces().unwrap();
                member == 0 && held().contains(&(1, top))
            })
        };
        let parents = |i| {
            Ok((
                BTreeSet::from([if of_top(i) { top } else { face(1) }]),
                BTreeMap::new(),
            ))
        };
        obstacles
            .record(&left.naming, &left.lost, &left.body, parents)
            .unwrap();
        let ends = ends_of(&left.body);
        assert!(
            walls(&left.body, &obstacles, &ends)
                .iter()
                .all(|w| !w.is_empty()),
            "one region now reaches from end to end"
        );
    }

    type Run = topo::NaryRun<f64>;
    type Bodies = [topo::AtRestBody<f64>];
    /// A member's part of a lost region, in its pieces.
    type Pieces = Result<Vec<topo::HeldPart<f64>>, topo::OverlapRefusal>;

    fn union_of(bodies: &Bodies) -> Run {
        let members: Vec<topo::NaryMember<'_, f64>> = (0..)
            .zip(bodies)
            .map(|(rank, body)| topo::NaryMember { body, rank })
            .collect();
        let sweep = topo::SweepStrategy::Realized;
        let run = topo::nary_boolean(topo::NaryOp::Union, &members, sweep, Tol::witness());
        assert!(matches!(run.end, topo::NaryEnd::Built), "{:?}", run.end);
        run
    }

    /// The obstacles that `run` leaves, each part of a lost region as `plant`
    /// gives it.
    fn recorded(run: &Run, plant: impl Fn(Pieces) -> Pieces) -> Obstacles<topo::MemberFace, f64> {
        let mut obstacles = Obstacles::new();
        for step in &run.steps {
            let held = |row| step.holdings.lost(row).unwrap().faces().unwrap().clone();
            let parts = |row: usize| {
                let parts = step.parts[row].clone().into_iter();
                parts.map(|(m, part)| (m, plant(part))).collect()
            };
            let out = &step.body;
            obstacles
                .record(&out.naming, &out.lost, &out.body, |row| {
                    Ok((held(row), parts(row)))
                })
                .unwrap();
        }
        obstacles
    }

    /// The finished faces that hold area of `member`'s top, at z = 1, and all
    /// that they hold.
    fn top_of(
        run: &Run,
        bodies: &Bodies,
        member: usize,
    ) -> (BTreeSet<topo::MemberFace>, Vec<FaceKey>) {
        let top = bodies[member]
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                matches!(bodies[member].face_surface(f), Ok(topo::Surface::Plane { frame, .. })
                if frame.origin().z > 0.5 && frame.axis().z.abs() > 0.5)
            })
            .unwrap();
        let last = run.steps.last().unwrap();
        let held_by = |f| last.holdings.of(f).unwrap().faces().unwrap();
        let faces = last.body.body.faces().map(|(f, _)| f);
        let tops: Vec<FaceKey> = faces
            .filter(|&f| held_by(f).contains(&(member, top)))
            .collect();
        assert_eq!(tops.len(), 2, "the top is in two pieces");
        (
            tops.iter().flat_map(|&f| held_by(f)).copied().collect(),
            tops,
        )
    }

    /// **A part that could not be read refuses the names that it decides.** One
    /// block covers a corner of a top, and all of another's that lies beside it, and
    /// a bar over that corner's end cuts what is left in two. Whether the block is
    /// one obstacle with the bar is for the first top's part to say. No body is
    /// known whose part is not read, so that is planted.
    #[test]
    fn a_part_that_is_not_read_refuses_the_walls_that_it_decides() {
        let tol = Tol::witness();
        let bodies = [
            block((0.0, 6.0), (0.0, 4.0), (0.0, 1.0)),
            block((6.0, 8.0), (0.0, 2.0), (0.0, 1.0)),
            block((2.0, 9.0), (-1.0, 2.0), (0.5, 1.5)),
            block((1.0, 2.5), (-1.0, 5.0), (0.5, 2.5)),
        ];
        let run = union_of(&bodies);
        let body = &run.steps.last().unwrap().body.body;
        let (held, tops) = top_of(&run, &bodies, 0);
        let walls = |obstacles: Obstacles<_, _>| {
            obstacles.held_walls(body, &held, &tops, Band::linear(tol).unwrap(), Ok)
        };
        let read: Vec<BTreeSet<FaceKey>> = walls(recorded(&run, |part| part)).unwrap();
        let mut counts: Vec<usize> = read.iter().map(BTreeSet::len).collect();
        counts.sort_unstable();
        assert_eq!(counts, [1, 2], "the bar's, and the bar's and the block's");
        let unread = recorded(&run, |_| Err(topo::OverlapRefusal::OppositeSenses));
        assert!(matches!(
            walls(unread),
            Err(NamingError::LostRegionsUnread(_))
        ));
    }

    /// **The order the discards are read in shows in no wall.** Two blocks
    /// touch under a third, `m`, which is folded between them, and a U round
    /// them makes their tops one face, cut in two by `m` and a bar. So one
    /// obstacle is made of regions that several steps lost. The walls are
    /// read with the discards rotated every way, and reversed.
    #[test]
    fn the_walls_do_not_depend_on_the_order_the_discards_are_read_in() {
        let (bodies, run) = a_u_across_three_blocks();
        let tol = Tol::witness();
        let mut obstacles = recorded(&run, |part| part);
        let (held, tops) = top_of(&run, &bodies, 3);
        let body = &run.steps.last().unwrap().body.body;
        let band = Band::linear(tol).unwrap();
        let walls = |obstacles: &Obstacles<_, _>| {
            obstacles.held_walls(body, &held, &tops, band, Ok).unwrap()
        };
        let n = obstacles.discards.len();
        assert!(
            obstacles.lost_by(&held).len() >= 3,
            "several steps lost region of the top"
        );
        let want = walls(&obstacles);
        assert!(
            want.iter().all(|w| w.len() == 2),
            "each piece meets `m` and the bar: {want:?}"
        );
        for reversed in [false, true] {
            if reversed {
                obstacles.discards.reverse();
                for at in obstacles.by_parent.values_mut().flatten() {
                    *at = n - 1 - *at;
                }
            }
            for turn in 0..n {
                assert_eq!(
                    walls(&obstacles),
                    want,
                    "reversed {reversed}, turned {turn}"
                );
                obstacles.discards.rotate_left(1);
                for at in obstacles.by_parent.values_mut().flatten() {
                    *at = (*at + n - 1) % n;
                }
            }
        }
    }

    /// Three blocks under a U whose top a bar leaves in two pieces, and their
    /// union: members 0 to 2, 3 and 4.
    fn a_u_across_three_blocks() -> ([topo::AtRestBody<f64>; 5], Run) {
        let tol = Tol::witness();
        let ring = [
            (-1.0, 0.0),
            (0.0, 0.0),
            (0.0, 3.0),
            (2.0, 3.0),
            (2.0, 0.0),
            (3.0, 0.0),
            (3.0, 4.0),
            (-1.0, 4.0),
        ];
        let bodies = [
            block((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
            block((0.5, 1.5), (-0.5, 1.5), (-0.5, 1.5)),
            block((1.0, 2.0), (0.0, 1.0), (0.0, 1.0)),
            finished("the U", prism_z::<f64>(&ring, 0.0, 1.0, tol).body, tol),
            block((0.9, 1.1), (2.5, 4.5), (0.5, 1.5)),
        ];
        let run = union_of(&bodies);
        (bodies, run)
    }

    /// A block by its spans along x, y and z.
    fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> topo::AtRestBody<f64> {
        let tol = Tol::witness();
        finished("a block", brick::<f64>(x, y, z, tol), tol)
    }

    /// The record of a cut that took nothing of a tool that `run` fused, with
    /// the fold's last body: operand B grafted whole, each key its own.
    fn recorded_as_a_tools(run: Run) -> (Body<f64>, Obstacles<topo::MemberFace, f64>) {
        let body: Body<f64> = (*run.steps.last().unwrap().body.body).clone();
        let edges: Vec<_> = body.edges().map(|(e, _)| (e, e)).collect();
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Grafted,
            graft_edges: edges.clone(),
            ..topo::BooleanNaming::default()
        };
        let step = |step: topo::NaryStep<f64>| topo::ToolStep {
            body: topo::FinishedBody::into_body(step.body.body),
            naming: step.body.naming,
            lost: step.body.lost,
            holdings: step.holdings,
            parts: step.parts,
        };
        let fold = topo::ToolFold {
            steps: run.steps.into_iter().map(step).collect(),
            edges,
        };
        let mut tools = Obstacles::new();
        tools.record_tool(&[fold], &naming, |f| f).unwrap();
        let nothing = |row| panic!("no discard {row}");
        let lost = topo::LostRegions::none();
        tools.record(&naming, &lost, &body, nothing).unwrap();
        (body, tools)
    }

    /// The member faces that the last step of `run` holds in several pieces.
    fn in_pieces(run: &Run) -> BTreeMap<topo::MemberFace, Vec<FaceKey>> {
        let last = run.steps.last().unwrap();
        let mut held_by: BTreeMap<topo::MemberFace, Vec<FaceKey>> = BTreeMap::new();
        for (f, _) in last.body.body.faces() {
            for &m in last.holdings.of(f).unwrap().faces().unwrap() {
                held_by.entry(m).or_default().push(f);
            }
        }
        held_by.retain(|_, pieces| pieces.len() > 1);
        held_by
    }

    /// **A fold that fused a cut's tool tells the cut what it tells its own
    /// union.** The fold is recorded as a union's steps are, and as a cut's
    /// tool's by a cut that took nothing of it. Every face held in several
    /// pieces has the same walls either way, read as regions and read through
    /// shared cells alike.
    ///
    /// *Breaks if* a loss or a seam that it bordered is dropped on the way.
    #[test]
    fn a_tools_fold_gives_the_walls_that_its_union_gives() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (_, run) = a_u_across_three_blocks();
        let (own, held_by) = (recorded(&run, |part| part), in_pieces(&run));
        let (body, tools) = recorded_as_a_tools(run);
        let walls = |obstacles: &Obstacles<_, _>, held: &BTreeSet<_>, pieces: &[FaceKey]| {
            let boundaries: Vec<_> = pieces.iter().map(|&f| face_half_edges(&body, f)).collect();
            let cells = obstacles.walls(
                &body,
                obstacles.lost_by(held),
                &boundaries,
                pieces.len(),
                None,
                Ok,
            );
            let regions = obstacles.held_walls(&body, held, pieces, band, Ok);
            (regions.unwrap(), cells.unwrap())
        };
        let (mut regions, mut cells) = (0, 0);
        for (&m, pieces) in &held_by {
            let held = BTreeSet::from([m]);
            let want = walls(&own, &held, pieces);
            assert_eq!(walls(&tools, &held, pieces), want, "{m:?} in {pieces:?}");
            regions += want.0.iter().filter(|w| !w.is_empty()).count();
            cells += want.1.iter().filter(|w| !w.is_empty()).count();
        }
        assert!(
            regions >= 2 && cells >= 2,
            "walls to compare: {regions}, {cells}"
        );
    }

    /// What one record says of each of its discards, against the edges of a
    /// body.
    #[derive(Debug, PartialEq, Default)]
    struct Said {
        /// Each two discards that are one obstacle by themselves.
        links: BTreeSet<(usize, usize)>,
        /// Each side of a discard, by its place, with an edge that runs along
        /// a line of its, and whether a seam says so.
        lines: BTreeSet<(usize, usize, EdgeKey, bool)>,
        /// Each discard with an edge that it borders end to end.
        whole: BTreeSet<(usize, EdgeKey)>,
        /// Each discard with the faces that hold a part of it each.
        parts: Vec<Vec<topo::MemberFace>>,
    }

    fn said(record: &Obstacles<topo::MemberFace, f64>, body: &Body<f64>) -> Said {
        let mut said = Said::default();
        for (i, d) in record.discards.iter().enumerate() {
            said.parts.push(d.parts.keys().copied().collect());
            said.links.extend((0..i).filter_map(|j| {
                let (link, _) = record.linked(&BTreeSet::from([i, j]));
                (link.root(i) == link.root(j)).then_some((j, i))
            }));
        }
        for (e, _) in body.edges() {
            let mut lines = record.lines_of(body, e);
            let shared = lines.iter().filter_map(|l| record.shared.get(l)).flatten();
            let shared: Vec<Line> = shared.copied().collect();
            lines.extend(shared);
            for (i, d) in record.discards.iter().enumerate() {
                if d.whole.contains(&e) {
                    said.whole.insert((i, e));
                }
                for (s, side) in d.sides.iter().enumerate() {
                    let met: Vec<_> = lines.intersection(&side.lines).collect();
                    if !met.is_empty() {
                        let seam = met.iter().any(|l| matches!(l, Line::Seam(_)));
                        said.lines.insert((i, s, e, seam));
                    }
                }
            }
        }
        said
    }

    /// **A cut's record of its tool says of each loss just what the union's
    /// own does**: which others it is one obstacle with, which edges run along
    /// which of its sides, which it borders end to end, and which faces hold it
    /// between them. Each is asked of scenes where some loss has it to say.
    ///
    /// *Breaks if* `record_tool` leaves out any one of them: a link
    /// ([`Discard::with`]), a line that a member's edge says or that two
    /// members share, an edge of [`Discard::whole`], or a part.
    #[test]
    fn a_tools_record_says_of_each_loss_what_its_unions_does() {
        let of = |boxes: &[[(f64, f64); 3]]| {
            let bodies: Vec<_> = boxes.iter().map(|&[x, y, z]| block(x, y, z)).collect();
            union_of(&bodies)
        };
        // A bar across two plates laid flush, its side in the plane of theirs.
        let flush = [
            [(0.0, 2.0), (0.0, 2.0), (0.0, 1.0)],
            [(2.0, 4.0), (0.0, 2.0), (0.0, 1.0)],
            [(1.0, 3.0), (0.0, 1.0), (1.0, 2.0)],
        ];
        let mut all = [0; 4];
        for run in [a_u_across_three_blocks().1, of(&flush)] {
            let own = recorded(&run, |part| part);
            let (body, tools) = recorded_as_a_tools(run);
            let want = said(&own, &body);
            assert_eq!(said(&tools, &body), want);
            let by_member = want.lines.iter().filter(|(.., seam)| !seam).count();
            let held = want.parts.iter().filter(|p| p.len() > 1).count();
            let found = [want.links.len(), by_member, want.whole.len(), held];
            all = [0, 1, 2, 3].map(|k| all[k] + found[k]);
        }
        assert!(all.iter().all(|&n| n > 0), "something to compare: {all:?}");
    }
}
