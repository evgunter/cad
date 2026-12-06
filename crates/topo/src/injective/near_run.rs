//! **The run the question levers at beside a shared cell, measured by
//! the question** (`docs/DESIGN.md` `[topology.tiers]`): how far the
//! narrower of two faces runs out from what they share to where it first
//! ends, at the nearest part of its boundary that does not meet what they
//! share (a stranger) or at its own far side.
//!
//! The near side is a bracket ([`geom_brep::NearRun`]) of one face's
//! distance from one shared cell to its strangers, held per face and cell
//! ([`FaceRuns`]) and refined against each decision the run enters
//! ([`settle`]), never to a resolution chosen ahead of it
//! (`[tolerance.measure]`). The far side is tier 3's, kept with its
//! verdict ([`super::Facts`]).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use geom::Curve3;
use geom_brep::{NearRun, RunFrom, RunPart};
use geom_core::spline::SpanLocate;
use geom_core::{Band, Bounds as _, Interval, Lever, Margin, Point3, Real as _, Sign};

use super::{
    Boundary, Near, Piece, SELF_INTERSECTION_DEPARTURE, SELF_INTERSECTION_SECOND_ORDER, at, decide,
    definite_as,
};
use crate::clearance::{NearPart, SharedCell, StrangerPart, Which};
use crate::entity::{EdgeKey, VertexKey};

/// **The cuts one near run's bracket may make** ([`settle`]): counted
/// per face and shared cell, so a pair of faces holds at most two
/// brackets at one cell. Reaching it is a typed refusal
/// ([`crate::clearance::CellBudget::RunCuts`]), never a silent stop.
pub(crate) const RUN_CUTS: u32 = 4096;

/// One edge of a face's boundary, by key: its end vertices, how many
/// times the face uses it, and its geometry (`None` for an edge with
/// none, which reads as no distance from anything).
#[derive(Clone, Debug)]
pub(crate) struct Part<T: geom_core::Real> {
    pub(crate) ends: [VertexKey; 2],
    pub(crate) uses: usize,
    pub(crate) arc: Option<(Curve3<T>, (T, T))>,
}

/// **A face's whole boundary by key**: every edge of every loop, and
/// every vertex, a lone one too. The one place it is decided which parts
/// of the boundary do not meet what two faces share ("an edge with no
/// vertex on it, a vertex off it").
#[derive(Clone, Debug)]
pub(crate) struct Keyed<T: geom_core::Real> {
    pub(crate) edges: BTreeMap<EdgeKey, Part<T>>,
    pub(crate) vertices: BTreeMap<VertexKey, Point3<T>>,
}

/// The face a shared edge's other side is ([`Keyed::near_from_edge`]).
pub(crate) enum Beside<'a, T: geom_core::Real> {
    /// Another face, with its boundary.
    Face(&'a Keyed<T>),
    /// The face itself, across a seam.
    Itself,
}

/// A near run's bracket and its strangers by key, in the order the
/// bracket was handed them.
#[derive(Debug)]
pub(crate) struct Held<T: geom_core::Real> {
    pub(crate) run: NearRun<T>,
    pub(crate) parts: Vec<StrangerPart>,
}

impl Keyed<Interval> {
    /// A lifted boundary by key.
    pub(crate) fn of(b: &Boundary) -> Self {
        Self {
            edges: b
                .edges
                .iter()
                .map(|e| {
                    let part = Part {
                        ends: e.ends,
                        uses: e.uses.len(),
                        arc: e.arc.clone(),
                    };
                    (e.key, part)
                })
                .collect(),
            vertices: b.vertices.clone(),
        }
    }
}

impl<T: SpanLocate> Keyed<T> {
    /// The bracket from `from` to the parts with no vertex among `met`,
    /// less the edges `on_both` faces: edges by key, then vertices by
    /// key. `None` where there is no such part.
    fn strangers(
        &self,
        from: RunFrom<'_, T>,
        on_both: impl Fn(EdgeKey, &Part<T>) -> bool,
        met: &BTreeSet<VertexKey>,
    ) -> Option<Held<T>> {
        let mut parts = Vec::new();
        let mut keys = Vec::new();
        for (&key, part) in &self.edges {
            if on_both(key, part) || part.ends.iter().any(|end| met.contains(end)) {
                continue;
            }
            parts.push(match &part.arc {
                Some((carrier, span)) => RunPart::Edge(carrier, *span),
                None => RunPart::Unread,
            });
            keys.push(StrangerPart::Edge(key));
        }
        for (&vertex, &point) in &self.vertices {
            if !met.contains(&vertex) {
                parts.push(RunPart::Vertex(point));
                keys.push(StrangerPart::Vertex(vertex));
            }
        }
        Some(Held {
            run: NearRun::of(from, &parts)?,
            parts: keys,
        })
    }

    /// **The near run from `edge`, whose other side is `beside`**: the
    /// outer `None` where the edge is off the face or has no geometry,
    /// the inner where no part of the face's boundary fails to meet what
    /// the two share.
    ///
    /// **What the two faces share is every cell on both**: `edge`
    /// itself, each edge on both (one the face uses twice, across a seam)
    /// and each vertex on both. Not the edge's own two ends: a rim cut into four arcs is
    /// shared whole by a cap and a wall, and read from one arc by its own
    /// ends the arc across from it would be a part that "does not meet",
    /// a quarter turn's chord away, where the cap runs its radius.
    /// Distances are from `edge`'s own span ([`RunFrom::Span`]).
    pub(crate) fn near_from_edge(
        &self,
        edge: EdgeKey,
        beside: &Beside<'_, T>,
    ) -> Option<Option<Held<T>>> {
        let (carrier, span) = self.edges.get(&edge)?.arc.as_ref()?;
        let on_both = |key: EdgeKey, part: &Part<T>| {
            key == edge
                || match beside {
                    Beside::Face(other) => other.edges.contains_key(&key),
                    Beside::Itself => part.uses > 1,
                }
        };
        let mut met: BTreeSet<VertexKey> = self
            .edges
            .iter()
            .filter(|&(&key, part)| on_both(key, part))
            .flat_map(|(_, part)| part.ends)
            .collect();
        if let Beside::Face(other) = beside {
            met.extend(
                self.vertices
                    .keys()
                    .filter(|vertex| other.vertices.contains_key(vertex)),
            );
        }
        Some(self.strangers(RunFrom::Span(carrier, *span), on_both, &met))
    }

    /// **The near run from `vertex`**: from the parts of the boundary
    /// that do not hold it. A vertex is shared alone by several faces at
    /// once, so the parts are the face's own and not a pair's: never
    /// fewer than a pair's would be, so never a longer run. The outer
    /// `None` where the vertex is off the face.
    pub(crate) fn near_from_vertex(&self, vertex: VertexKey) -> Option<Option<Held<T>>> {
        let at = *self.vertices.get(&vertex)?;
        Some(self.strangers(RunFrom::Point(at), |_, _| false, &BTreeSet::from([vertex])))
    }
}

/// A cell a near run is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum RunCell {
    Edge(EdgeKey),
    Vertex(VertexKey),
}

/// What a face's store holds for one cell.
#[derive(Clone, Debug)]
enum Entry {
    /// The cell is off the face, or has no geometry: no run is read.
    Off,
    /// No part of the face's boundary fails to meet what is shared.
    NoStranger,
    /// The bracket.
    Run(Rc<RefCell<Held<Interval>>>),
}

/// **A face's near runs, each built on first ask** and refined by every
/// decision that reads it after: one bracket per shared cell, a fact of
/// the face and the cell, so every cell pair of the walk near that cell
/// reads the one bracket. A copy of the face's facts shares the store.
#[derive(Debug, Default)]
pub(crate) struct FaceRuns {
    of: RefCell<BTreeMap<RunCell, Entry>>,
}

/// **What the near runs this thread has dropped were cut to**: how many
/// brackets were built, their cuts in all, the most on one, and how many
/// reached [`RUN_CUTS`]. A cost reading; it decides nothing.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunTally {
    /// Brackets built.
    pub brackets: u64,
    /// Cuts made over all of them.
    pub cuts: u64,
    /// The most cuts one bracket made.
    pub most: u32,
    /// Brackets that reached [`RUN_CUTS`].
    pub capped: u64,
}

#[cfg(any(test, feature = "test-support"))]
std::thread_local! {
    static TALLY: core::cell::Cell<RunTally> = const {
        core::cell::Cell::new(RunTally { brackets: 0, cuts: 0, most: 0, capped: 0 })
    };
}

/// The tally of the near runs dropped on this thread since the last
/// read ([`RunTally`]), and a fresh one started.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn take_run_tally() -> RunTally {
    TALLY.with(|t| t.replace(RunTally::default()))
}

#[cfg(any(test, feature = "test-support"))]
impl Drop for FaceRuns {
    fn drop(&mut self) {
        let mut tally = TALLY.with(core::cell::Cell::get);
        for entry in self.of.get_mut().values() {
            if let Entry::Run(held) = entry {
                let cuts = held.borrow().run.cuts();
                tally.brackets += 1;
                tally.cuts += u64::from(cuts);
                tally.most = tally.most.max(cuts);
                tally.capped += u64::from(cuts >= RUN_CUTS);
            }
        }
        TALLY.with(|t| t.set(tally));
    }
}

impl FaceRuns {
    fn get(&self, cell: RunCell, build: impl FnOnce() -> Option<Option<Held<Interval>>>) -> Entry {
        if let Some(entry) = self.of.borrow().get(&cell) {
            return entry.clone();
        }
        let entry = match build() {
            None => Entry::Off,
            Some(None) => Entry::NoStranger,
            Some(Some(held)) => Entry::Run(Rc::new(RefCell::new(held))),
        };
        self.of.borrow_mut().insert(cell, entry.clone());
        entry
    }
}

/// One face's run from one shared cell: the far side tier 3 kept, and
/// the near side's bracket where the face has a stranger.
#[derive(Clone, Debug)]
struct Side {
    shared: SharedCell,
    of: Which,
    far: Lever<Interval>,
    near: Option<Rc<RefCell<Held<Interval>>>>,
}

impl Side {
    /// The side's low end: the near run's, never past the far run.
    fn low(&self) -> Lever<Interval> {
        self.near
            .as_ref()
            .map_or(self.far, |held| held.borrow().run.low().min(self.far))
    }

    /// Whether the near run binds the low end: the far run alone cannot
    /// be refined.
    fn refinable(&self) -> bool {
        self.near
            .as_ref()
            .is_some_and(|held| held.borrow().run.low().length().lo() < self.far.length().lo())
    }

    /// The near run's high end, and the stranger holding it.
    fn high(&self) -> Option<(Interval, StrangerPart)> {
        let held = self.near.as_ref()?.borrow();
        let (high, k) = held.run.high()?;
        Some((high, held.parts[k]))
    }
}

/// **A cell pair's run**: for each face of the pair and each shared cell
/// the pair is near, the face's run from it. The pair's run is the least
/// of them: a shorter run levers a smaller margin.
///
/// The cells are those the pair is near: its shared edges, or where it
/// is near none, its shared vertices.
#[derive(Debug)]
pub(crate) struct PairRun {
    sides: Vec<Side>,
}

impl PairRun {
    /// The run of `x` and `y`, near `near`; `None` where a face holds no
    /// facts, no far run from a cell, or a cell off it: a reading with no
    /// run decides nothing.
    pub(crate) fn of(x: &Piece<'_>, y: &Piece<'_>, near: &Near) -> Option<Self> {
        let same = x.face == y.face;
        let mut sides = Vec::new();
        for (p, other, of) in [(x, y, Which::First), (y, x, Which::Second)] {
            let facts = p.boundary.facts.as_ref()?;
            let cells: Vec<(RunCell, Lever<Interval>)> = if near.edges.is_empty() {
                near.vertices
                    .iter()
                    .map(|&v| Some((RunCell::Vertex(v), *facts.vertex_runs.get(&v)?)))
                    .collect::<Option<_>>()?
            } else {
                near.edges
                    .iter()
                    .map(|&(i, _)| {
                        let key = x.boundary.edges.get(i)?.key;
                        Some((RunCell::Edge(key), *facts.edge_runs.get(&key)?))
                    })
                    .collect::<Option<_>>()?
            };
            for (cell, far) in cells {
                let entry = facts.runs.get(cell, || {
                    let mine = Keyed::of(p.boundary);
                    match cell {
                        RunCell::Edge(edge) if same => mine.near_from_edge(edge, &Beside::Itself),
                        RunCell::Edge(edge) => {
                            mine.near_from_edge(edge, &Beside::Face(&Keyed::of(other.boundary)))
                        }
                        RunCell::Vertex(vertex) => mine.near_from_vertex(vertex),
                    }
                });
                let near = match entry {
                    Entry::Off => return None,
                    Entry::NoStranger => None,
                    Entry::Run(held) => Some(held),
                };
                let shared = match cell {
                    RunCell::Edge(e) => SharedCell::Edge(e),
                    RunCell::Vertex(v) => SharedCell::Vertex(v),
                };
                sides.push(Side {
                    shared,
                    of,
                    far,
                    near,
                });
            }
        }
        (!sides.is_empty()).then_some(Self { sides })
    }

    /// The low end and the side holding it (the first where several do).
    fn low(&self) -> (Lever<Interval>, usize) {
        let mut best: Option<(Lever<Interval>, usize)> = None;
        for (k, side) in self.sides.iter().enumerate() {
            let low = side.low();
            if best.is_none_or(|(b, _)| low.length().lo() < b.length().lo()) {
                best = Some((low, k));
            }
        }
        best.unwrap_or_else(|| unreachable!("a pair's run has a side"))
    }

    /// The high end: the least near run's high end, as a length read at
    /// its enclosure's top. `None` where no side has one.
    fn high(&self) -> Option<Lever<Interval>> {
        self.sides
            .iter()
            .filter_map(|side| side.high().map(|(h, _)| h.hi()))
            .reduce(f64::min)
            .map(|h| Lever::of_consumed_extent(at(h)))
    }

    /// **A stranger found within the band of a shared cell**: the first
    /// side whose high end, a distance between a point of the cell and a
    /// point of the stranger, is not decided past the band. The cell is
    /// on both faces, so a part of one face stands within the band of the
    /// other.
    pub(crate) fn in_band(&self, band: Band) -> Option<NearPart> {
        self.sides.iter().find_map(|side| {
            let (high, stranger) = side.high()?;
            let past = matches!(
                decide(SELF_INTERSECTION_DEPARTURE, Margin::of(at(high.hi())), band),
                Ok(Sign::Positive)
            );
            (!past).then_some(NearPart {
                shared: side.shared,
                of: side.of,
                stranger,
                length: (high.lo(), high.hi()),
            })
        })
    }

    /// Whether some side's bracket has made its [`RUN_CUTS`].
    pub(crate) fn capped(&self) -> bool {
        self.sides.iter().any(|side| {
            side.near
                .as_ref()
                .is_some_and(|held| held.borrow().run.cuts() >= RUN_CUTS)
        })
    }
}

/// **A margin the run enters**, as closed data: what the run is levered
/// into, never the run itself.
#[derive(Clone, Copy, Debug)]
pub(crate) enum RunMargin {
    /// `rate × run` past the band: the sine of the angle between the two
    /// faces times what the separator is worth in metres.
    Levered(Interval),
    /// `½ κ run²` past the band: a relative curvature's sagitta, either
    /// sign.
    Sagitta(Interval),
}

impl RunMargin {
    /// Whether this margin passes at `run`, decided at its own site.
    pub(crate) fn passes(self, run: Lever<Interval>, band: Band) -> bool {
        let margin = match self {
            Self::Levered(rate) => (SELF_INTERSECTION_DEPARTURE, Margin::levered(rate, run)),
            Self::Sagitta(kappa) => (
                SELF_INTERSECTION_SECOND_ORDER,
                Margin::sagitta(kappa.abs(), run),
            ),
        };
        definite_as(margin.0, margin.1, band) == Some(Sign::Positive)
    }
}

/// **Whether every margin of one decision passes at the pair's run**,
/// the run refined until it is decided: all pass at the low end, a pass;
/// one fails at the high end, or the side holding the low end cannot be
/// refined (its far run binds, nothing is left to cut, or its bracket is
/// at [`RUN_CUTS`]), no pass. Otherwise the side holding the low end is
/// cut once and the margins are asked again.
///
/// A stranger found within the band stops the refinement too: that is
/// the same decision's in-band arm, and the question reads it off the
/// run ([`PairRun::in_band`]) whatever the margins read.
///
/// The low end never falls and the high end never rises as the bracket
/// is cut, so a pass stays a pass however much more a later decision
/// refines it.
pub(crate) fn settle(run: Option<&PairRun>, margins: &[RunMargin], band: Band) -> bool {
    let Some(run) = run else {
        return false;
    };
    loop {
        let (low, k) = run.low();
        // A low end that does not certify decides nothing.
        if low.length().is_certified() && margins.iter().all(|m| m.passes(low, band)) {
            return true;
        }
        if run
            .high()
            .is_some_and(|high| margins.iter().any(|m| !m.passes(high, band)))
        {
            return false;
        }
        if run.in_band(band).is_some() {
            return false;
        }
        let side = &run.sides[k];
        if !side.refinable() {
            return false;
        }
        let Some(held) = &side.near else {
            return false;
        };
        let mut held = held.borrow_mut();
        if held.run.cuts() >= RUN_CUTS || !held.run.step() {
            return false;
        }
    }
}

#[cfg(test)]
impl PairRun {
    /// Each side's low end's bracket, its far run, its high end and its
    /// cuts: a row's reading.
    pub(crate) fn ends(&self) -> Vec<((f64, f64), f64, Option<f64>, u32)> {
        self.sides
            .iter()
            .map(|side| {
                let low = side.low().length();
                let (high, cuts) = side.near.as_ref().map_or((None, 0), |held| {
                    let held = held.borrow();
                    (held.run.high().map(|(h, _)| h.hi()), held.run.cuts())
                });
                ((low.lo(), low.hi()), side.far.length().lo(), high, cuts)
            })
            .collect()
    }

    /// **The run read to its end**: refined until its low end is within
    /// a billionth of its high end, or its low end cannot be refined;
    /// the low end. A row's reading of how far the pair runs.
    pub(crate) fn settled(&self) -> Lever<Interval> {
        loop {
            let (low, k) = self.low();
            let met = self
                .high()
                .is_some_and(|h| low.length().lo() >= h.length().hi() * (1.0 - 1e-9));
            let side = &self.sides[k];
            if met || !side.refinable() {
                return low;
            }
            let Some(held) = &side.near else {
                return low;
            };
            let mut held = held.borrow_mut();
            if held.run.cuts() >= RUN_CUTS || !held.run.step() {
                return low;
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use geom_core::Vec3;

    use super::*;

    fn edge(n: u64) -> EdgeKey {
        EdgeKey::from(slotmap::KeyData::from_ffi(n | (1 << 32)))
    }

    fn vertex(n: u64) -> VertexKey {
        VertexKey::from(slotmap::KeyData::from_ffi(n | (1 << 32)))
    }

    /// The unit circle's point at `k` quarter turns.
    fn at(k: u64) -> Point3<f64> {
        let t = core::f64::consts::FRAC_PI_2 * k as f64;
        Point3::new(t.cos(), t.sin(), 0.0)
    }

    /// The unit circle's quarter arc from `k` quarter turns on, as the
    /// edge `k + 1` between the vertices `k + 1` and `k + 2` (mod 4).
    fn quarter(k: u64, uses: usize) -> (EdgeKey, Part<f64>) {
        let circle = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let h = core::f64::consts::FRAC_PI_2;
        let span = (h * k as f64, h * (k + 1) as f64);
        let part = Part {
            ends: [vertex(k + 1), vertex((k + 1) % 4 + 1)],
            uses,
            arc: Some((circle, span)),
        };
        (edge(k + 1), part)
    }

    /// A face bounded by the quarter arcs `arcs` of the unit circle.
    fn face(arcs: &[u64]) -> Keyed<f64> {
        Keyed {
            edges: arcs.iter().map(|&k| quarter(k, 1)).collect(),
            vertices: arcs
                .iter()
                .flat_map(|&k| [(vertex(k + 1), at(k)), (vertex((k + 1) % 4 + 1), at(k + 1))])
                .collect(),
        }
    }

    /// `held`'s run refined until its two ends meet to a millionth, or
    /// nothing is left to cut: its low end.
    fn settled(held: Option<Held<f64>>) -> Option<f64> {
        let mut held = held?;
        loop {
            let low = held.run.low().length();
            let high = held.run.high().map_or(f64::INFINITY, |(h, _)| h);
            if low >= high * (1.0 - 1e-6) || held.run.cuts() >= RUN_CUTS || !held.run.step() {
                return Some(held.run.low().length());
            }
        }
    }

    /// **What two faces share is every cell on both, not one edge's own
    /// ends.** A cap on a rim cut into four arcs:
    /// - against a wall that holds the whole rim, no part of the cap's
    ///   boundary fails to meet what they share, and the cap has no near
    ///   run from any arc: it runs to its own far side;
    /// - against a wall that holds the first arc alone (the wall cut in
    ///   four too), the arc across the rim is a part that does not meet
    ///   it, `√2` off: the chord from the first arc's end;
    /// - across a seam, an edge the face uses twice is shared and one it
    ///   uses once is not; the shared edge itself always is.
    ///
    /// Red if the second reads less than `√2` by more than its settling
    /// (what meets is then one edge's ends, and a rim in many arcs would
    /// read one arc's length).
    #[test]
    fn what_two_faces_share_is_every_cell_on_both() {
        let cap = face(&[0, 1, 2, 3]);
        let near = |beside: &Beside<'_, f64>| {
            settled(
                cap.near_from_edge(edge(1), beside)
                    .expect("the arc is on the cap"),
            )
        };
        assert_eq!(
            near(&Beside::Face(&face(&[0, 1, 2, 3]))),
            None,
            "a whole wall"
        );
        let chord = 2.0_f64.sqrt();
        let got = near(&Beside::Face(&face(&[0]))).expect("a quarter wall: a near run");
        assert!(
            got <= chord + 1e-12 && got > chord * (1.0 - 1e-5),
            "a quarter wall: {got}"
        );
        let mut seamed = face(&[0, 1, 2, 3]);
        for k in [0, 2] {
            let (key, part) = quarter(k, 2);
            seamed.edges.insert(key, part);
        }
        assert_eq!(
            settled(
                seamed
                    .near_from_edge(edge(1), &Beside::Itself)
                    .expect("the arc is on the face")
            ),
            None,
            "across a seam: the two edges used twice hold every vertex"
        );
        let lone = face(&[0]);
        assert_eq!(
            settled(
                lone.near_from_edge(edge(1), &Beside::Itself)
                    .expect("on the face")
            ),
            None,
            "the shared edge meets itself"
        );
        assert!(
            cap.near_from_edge(edge(9), &Beside::Itself).is_none(),
            "off the face"
        );
    }

    /// **From a vertex the parts are those that do not hold it**: the
    /// cap's first vertex stands `√2` from the two arcs that end
    /// elsewhere and from its two neighbours, and 2 from the vertex
    /// across; the near run is the least, the neighbours'.
    #[test]
    fn a_vertexs_strangers_are_the_parts_that_do_not_hold_it() {
        let cap = face(&[0, 1, 2, 3]);
        let got = settled(cap.near_from_vertex(vertex(1)).expect("on the face")).expect("a run");
        let chord = 2.0_f64.sqrt();
        assert!(got <= chord + 1e-12 && got > chord * (1.0 - 1e-5), "{got}");
    }
}
