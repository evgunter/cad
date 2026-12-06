//! **Which parts of a face's boundary do not meet what it shares with
//! another, and a bracket of their distance** (`docs/DESIGN.md`
//! `[topology.tiers]`): beside what two faces share, each part of either
//! face's boundary that does not meet it (an edge with no vertex on a
//! shared cell, a vertex off it) is asked its distance to the other face.

use std::collections::{BTreeMap, BTreeSet};

use geom::Curve3;
use geom_brep::{NearRun, RunFrom, RunPart};
use geom_core::spline::SpanLocate;
use geom_core::{Interval, Point3};

use super::Boundary;
use crate::clearance::StrangerPart;
use crate::entity::{EdgeKey, VertexKey};

/// **The cuts one part's reading may make**: counted per part and face.
/// Reaching it is a typed refusal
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
