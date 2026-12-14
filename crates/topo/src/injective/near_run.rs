//! **Which parts of a face's boundary do not meet what it shares with
//! another, and a bracket of their distance** (`docs/DESIGN.md`
//! `[topology.tiers]`): beside what two faces share, each part of either
//! face's boundary that does not meet it (an edge with no vertex on a
//! shared cell, a vertex off it) is asked its distance to the other face.

use std::collections::{BTreeMap, BTreeSet};

use geom::Curve3;
use geom_brep::RunPart;
use geom_core::spline::SpanLocate;
use geom_core::{Interval, Point3};

use super::Boundary;
use crate::clearance::StrangerPart;
use crate::entity::{EdgeKey, VertexKey};

/// **The cuts one part's reading may make**: counted per part and face.
/// Reaching it is a typed refusal
/// ([`crate::clearance::CellBudget::RunCuts`]), never a silent stop.
pub(crate) const RUN_CUTS: u32 = 4096;

/// REVIEW PROBE: an env-switched mutant.
pub(crate) fn nr_mut(name: &str) -> bool {
    static M: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("NR_MUT").ok()).as_deref() == Some(name)
}
/// REVIEW PROBE: a trace line where NR_TRACE is set.
pub(crate) fn nr_trace(line: impl FnOnce() -> String) {
    static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *T.get_or_init(|| std::env::var("NR_TRACE").is_ok()) {
        eprintln!("[nr] {}", line());
    }
}

/// One edge of a face's boundary, by key: its end vertices and its
/// geometry (`None` for an edge with none: null scaffolding, whose locus
/// is its vertex).
#[derive(Clone, Debug)]
pub(crate) struct Part<T: geom_core::Real> {
    pub(crate) ends: [VertexKey; 2],
    pub(crate) arc: Option<(Curve3<T>, (T, T))>,
    /// A seam of the face (the face holds it twice, once each side): it
    /// bounds nothing on the surface, so it is no part of the trim.
    pub(crate) seam: bool,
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
                        arc: e.arc.clone(),
                        seam: e.uses.len() > 1,
                    };
                    (e.key, part)
                })
                .collect(),
            vertices: b.vertices.clone(),
        }
    }
}

/// **A part of a face's boundary, as it is asked its distance**: an edge
/// over its span, or a point (a vertex, or a null edge, whose locus is
/// its vertex).
#[derive(Clone, Debug)]
pub(crate) enum PartAt<'k, T: geom_core::Real> {
    Edge(&'k Curve3<T>, (T, T)),
    Point(Point3<T>),
}

impl<T: SpanLocate> Keyed<T> {
    /// **The parts of this face's boundary that do not meet what it
    /// shares with `other`**: what the two share is every edge and every
    /// vertex on both; a part meets it where it is one of them or (an
    /// edge) has a vertex among them. Edges by key, then vertices by key.
    /// An edge with no geometry (null scaffolding) is read at its first
    /// end's point.
    pub(crate) fn parts_beside(&self, other: &Self) -> Vec<(StrangerPart, PartAt<'_, T>)> {
        let met: BTreeSet<VertexKey> = self
            .vertices
            .keys()
            .filter(|v| other.vertices.contains_key(v))
            .copied()
            .collect();
        let mut parts = Vec::new();
        for (&key, part) in &self.edges {
            if other.edges.contains_key(&key)
                || (!nr_mut("ownends") && part.ends.iter().any(|e| met.contains(e)))
                || (nr_mut("ownends") && part.ends.iter().all(|e| met.contains(e)))
            {
                continue;
            }
            let at = match &part.arc {
                Some((carrier, span)) => PartAt::Edge(carrier, *span),
                None => match self.vertices.get(&part.ends[0]) {
                    Some(&p) => PartAt::Point(p),
                    None => continue,
                },
            };
            parts.push((StrangerPart::Edge(key), at));
        }
        for (&vertex, &point) in &self.vertices {
            if !met.contains(&vertex) {
                parts.push((StrangerPart::Vertex(vertex), PartAt::Point(point)));
            }
        }
        parts
    }

    /// **Every part of this face's boundary**, each a set of points of the
    /// face: what a distance to the face is bounded from above by.
    pub(crate) fn all_parts(&self) -> Vec<RunPart<'_, T>> {
        self.edges
            .values()
            .filter_map(|part| {
                let (carrier, span) = part.arc.as_ref()?;
                Some(RunPart::Edge(carrier, *span))
            })
            .chain(self.vertices.values().map(|&p| RunPart::Vertex(p)))
            .collect()
    }

    /// **The face's trim**: every edge of its boundary that is no seam,
    /// and every vertex (a vertex where only seams meet is read too, which
    /// can only lower a distance to the trim from below). Whether the face
    /// has any seam: where it has none, the trim is [`Self::all_parts`].
    pub(crate) fn trim_parts(&self) -> (Vec<RunPart<'_, T>>, bool) {
        let seams = self.edges.values().any(|part| part.seam);
        let parts = self
            .edges
            .values()
            .filter(|part| !part.seam)
            .filter_map(|part| {
                let (carrier, span) = part.arc.as_ref()?;
                Some(RunPart::Edge(carrier, *span))
            })
            .chain(self.vertices.values().map(|&p| RunPart::Vertex(p)))
            .collect();
        (parts, seams)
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
    fn quarter(k: u64) -> (EdgeKey, Part<f64>) {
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
            arc: Some((circle, span)),
            seam: false,
        };
        (edge(k + 1), part)
    }

    /// A face bounded by the quarter arcs `arcs` of the unit circle.
    fn face(arcs: &[u64]) -> Keyed<f64> {
        Keyed {
            edges: arcs.iter().map(|&k| quarter(k)).collect(),
            vertices: arcs
                .iter()
                .flat_map(|&k| [(vertex(k + 1), at(k)), (vertex((k + 1) % 4 + 1), at(k + 1))])
                .collect(),
        }
    }

    fn keys(parts: &[(StrangerPart, PartAt<'_, f64>)]) -> Vec<StrangerPart> {
        parts.iter().map(|(k, _)| *k).collect()
    }

    /// **What two faces share is every cell on both, not one edge's own
    /// ends.** A cap on a rim cut into four arcs: against a wall that
    /// holds the whole rim, every part of the cap meets what they share;
    /// against a wall that holds the first arc alone, the parts that do
    /// not are the arc across the rim and the two vertices off the first
    /// arc; against a face that holds the first vertex alone, the two
    /// arcs that do not end there and the three other vertices. Red if
    /// what meets is read off one edge's own ends (the arcs beside the
    /// first would then be asked, though they meet it).
    #[test]
    fn what_two_faces_share_is_every_cell_on_both() {
        let cap = face(&[0, 1, 2, 3]);
        assert!(
            cap.parts_beside(&face(&[0, 1, 2, 3])).is_empty(),
            "a whole wall"
        );
        assert_eq!(
            keys(&cap.parts_beside(&face(&[0]))),
            vec![
                StrangerPart::Edge(edge(3)),
                StrangerPart::Vertex(vertex(3)),
                StrangerPart::Vertex(vertex(4)),
            ],
            "a quarter wall"
        );
        let corner = Keyed {
            edges: BTreeMap::new(),
            vertices: BTreeMap::from([(vertex(1), at(0))]),
        };
        assert_eq!(
            keys(&cap.parts_beside(&corner)),
            vec![
                StrangerPart::Edge(edge(2)),
                StrangerPart::Edge(edge(3)),
                StrangerPart::Vertex(vertex(2)),
                StrangerPart::Vertex(vertex(3)),
                StrangerPart::Vertex(vertex(4)),
            ],
            "a vertex shared alone"
        );
        assert_eq!(
            cap.all_parts().len(),
            8,
            "every part bounds the face's distance"
        );
    }

    /// REVIEW PROBE (claim 1): a seam, null edges, a lone vertex.
    #[test]
    fn review_probe_seam_null_and_lone() {
        let (shared_key, shared_part) = quarter(0); // edge 1: vertices 1, 2
        let (_, arc) = quarter(2);
        let seam = Part { ends: [vertex(3), vertex(4)], arc: arc.arc.clone(), seam: true };
        let null_off = Part { ends: [vertex(5), vertex(5)], arc: None, seam: false };
        let null_meets = Part { ends: [vertex(6), vertex(1)], arc: None, seam: false };
        let null_lost = Part { ends: [vertex(9), vertex(9)], arc: None, seam: false };
        let mine = Keyed {
            edges: BTreeMap::from([
                (shared_key, shared_part.clone()),
                (edge(5), seam),
                (edge(6), null_off),
                (edge(7), null_meets),
                (edge(8), null_lost),
            ]),
            vertices: BTreeMap::from([
                (vertex(1), at(0)),
                (vertex(2), at(1)),
                (vertex(3), at(2)),
                (vertex(4), at(3)),
                (vertex(5), Point3::new(0.5, 0.5, 0.0)),
                (vertex(6), Point3::new(0.2, 0.2, 0.0)),
                (vertex(7), Point3::new(0.1, 0.0, 0.0)),
            ]),
        };
        let other = face(&[0]);
        let got = keys(&mine.parts_beside(&other));
        eprintln!("[probe] parts: {got:?}");
        assert_eq!(
            got,
            vec![
                StrangerPart::Edge(edge(5)),
                StrangerPart::Edge(edge(6)),
                StrangerPart::Vertex(vertex(3)),
                StrangerPart::Vertex(vertex(4)),
                StrangerPart::Vertex(vertex(5)),
                StrangerPart::Vertex(vertex(6)),
                StrangerPart::Vertex(vertex(7)),
            ]
        );
        let (trim, seams) = mine.trim_parts();
        eprintln!("[probe] trim parts {} seams {seams} all {}", trim.len(), mine.all_parts().len());
    }
}
