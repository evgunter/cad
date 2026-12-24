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
/// ([`crate::clearance::EngineRefusal::BracketBudget`]), never a silent stop.
///
/// Two earlier stops fall back to a sound reading rather than refuse:
/// the part's bracket to the other face's boundary and to its trim, each
/// stepped to `RUN_CUTS / 4` cuts, keep the bracket they reached; and
/// the run of its feet, past its pieces or where those left will
/// not be enough, hands the part to the
/// cell reading. So a part costs at most `1.5 · RUN_CUTS` cuts (a half
/// on the boundary and the trim, a whole on the cells) and its feet.
/// `part_distance`'s `StopsBy` caps the pieces of those: 2,048 at a
/// comparison each, and `FEET_PIECES` that read at most two sets, and two of
/// their middles', a
/// set each of the face's `V + E` stops at `cell_region`'s `NEAR_CUTS` cuts at
/// most. So the feet cost at most
/// `4 · FEET_PIECES · (V + E) · NEAR_CUTS` cuts more, and besides them
/// the few dozen pieces read to look ahead. That is a bound and no
/// estimate: a set that does not clear ends at its first stop, and most
/// stops that clear take no cut.
///
/// The wholeness search reads a point as
/// a part: first each of its face's boundary candidates (a vertex, and
/// an edge's middle), then a station per cell read. A point is one piece, so
/// a face of `V`
/// vertices and `E` edges against one of `V'` and `E'` costs at most
/// `(V + E + WITNESS_CELLS) · (1.5 · RUN_CUTS + 2 · (V' + E') · NEAR_CUTS)`,
/// and
/// a region ask per cell for its bound by its foot besides.
pub(crate) const RUN_CUTS: u32 = 4096;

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

/// **An unshared edge that meets what two faces share**
/// ([`Keyed::rests_beside`]): its key, its curve over its span, and
/// whether its start and its end lie on what they share.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "read by the rest ask, wired beside the part ask in a follow-up"
    )
)]
#[derive(Clone, Debug)]
pub(crate) struct Rest<'k, T: geom_core::Real> {
    pub(crate) key: EdgeKey,
    pub(crate) carrier: &'k Curve3<T>,
    pub(crate) span: (T, T),
    pub(crate) on: [bool; 2],
}

impl<T: SpanLocate> Keyed<T> {
    /// **The parts of this face's boundary that do not meet what it
    /// shares with `other`**: what the two share is every edge and every
    /// vertex on both; a part meets it where it is one of them or (an
    /// edge) has a vertex among them. Edges by key, then vertices by key.
    /// An edge with no geometry (null scaffolding) is read at its first
    /// end's point; `Err` naming an edge with neither, which no part
    /// reading can read and the ask refuses.
    pub(crate) fn parts_beside(
        &self,
        other: &Self,
    ) -> Result<Vec<(StrangerPart, PartAt<'_, T>)>, EdgeKey> {
        let met = self.met(other);
        let mut parts = Vec::new();
        for (&key, part) in &self.edges {
            if other.edges.contains_key(&key) || part.ends.iter().any(|e| met.contains(e)) {
                continue;
            }
            let at = match &part.arc {
                Some((carrier, span)) => PartAt::Edge(carrier, *span),
                None => match self.vertices.get(&part.ends[0]) {
                    Some(&p) => PartAt::Point(p),
                    None => return Err(key),
                },
            };
            parts.push((StrangerPart::Edge(key), at));
        }
        for (&vertex, &point) in &self.vertices {
            if !met.contains(&vertex) {
                parts.push((StrangerPart::Vertex(vertex), PartAt::Point(point)));
            }
        }
        Ok(parts)
    }

    /// **The edges of this face's boundary that meet what it shares with
    /// `other` and are not shared** (`docs/DESIGN.md` `[topology.tiers]`,
    /// "the rest of an edge that meets what they share"): every edge
    /// [`Self::parts_beside`] leaves out as meeting, less the shared ones,
    /// by key, each over its span with which of its ends (the curve's
    /// start, then its end) lies on what they share. An edge with no
    /// geometry is left out: its locus is its vertex, which is shared.
    ///
    /// **To ask before this is wired: a tie.** A face's boundary names its
    /// cells by the class of a tie (`crate::clearance::PointTies`), so an
    /// end here may be one of several vertices of the body, up to the band
    /// apart, and an edge here may be a tied one. No reader of the rests
    /// has asked whether a head may start at such an end, or a rest be
    /// taken off such an edge.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "read by the rest ask, wired beside the part ask in a follow-up"
        )
    )]
    pub(crate) fn rests_beside(&self, other: &Self) -> Vec<Rest<'_, T>> {
        let met = self.met(other);
        self.edges
            .iter()
            .filter(|(key, _)| !other.edges.contains_key(key))
            .filter_map(|(&key, part)| {
                let on = part.ends.map(|v| met.contains(&v));
                let (carrier, span) = part.arc.as_ref()?;
                (on[0] || on[1]).then_some(Rest {
                    key,
                    carrier,
                    span: *span,
                    on,
                })
            })
            .collect()
    }

    /// The vertices on both boundaries.
    fn met(&self, other: &Self) -> BTreeSet<VertexKey> {
        self.vertices
            .keys()
            .filter(|v| other.vertices.contains_key(v))
            .copied()
            .collect()
    }

    /// **Every part of this face's boundary**, each a set of points of the
    /// face: what a distance to the face is bounded from above by. An edge
    /// with no geometry is [`RunPart::Unread`], whose reading is zero from
    /// below, so the boundary's low end never passes it.
    pub(crate) fn all_parts(&self) -> Vec<RunPart<'_, T>> {
        self.edges
            .values()
            .map(Self::run_part)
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
            .map(Self::run_part)
            .chain(self.vertices.values().map(|&p| RunPart::Vertex(p)))
            .collect();
        (parts, seams)
    }

    /// An edge as a target ([`Self::all_parts`]).
    fn run_part(part: &Part<T>) -> RunPart<'_, T> {
        part.arc
            .as_ref()
            .map_or(RunPart::Unread, |(carrier, span)| {
                RunPart::Edge(carrier, *span)
            })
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
            cap.parts_beside(&face(&[0, 1, 2, 3])).unwrap().is_empty(),
            "a whole wall"
        );
        assert_eq!(
            keys(&cap.parts_beside(&face(&[0])).unwrap()),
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
            keys(&cap.parts_beside(&corner).unwrap()),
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

    fn rests(rests: &[Rest<'_, f64>]) -> Vec<(EdgeKey, [bool; 2])> {
        rests.iter().map(|r| (r.key, r.on)).collect()
    }

    /// **The rests are the edges that meet what two faces share and are
    /// not shared, each with the ends that lie on it.** The cap of
    /// [`what_two_faces_share_is_every_cell_on_both`]: against a wall
    /// that holds the whole rim, none; against the first arc alone, the
    /// arcs either side of it, each at the end it shares; against the
    /// first vertex alone, the two arcs ending there; against two
    /// opposite vertices, every arc at one end. Both ends on what they
    /// share: an arc whose two vertices are shared and it not, a second
    /// edge between a shared arc's ends, and a closed edge through a
    /// shared vertex. A seam from a shared vertex is a rest as any edge
    /// is, and an edge with no geometry is none. Red if a shared edge is
    /// read as a rest, if an edge that meets nothing is, or if an end is
    /// placed at the other end of its curve or missed.
    #[test]
    fn the_rests_are_the_unshared_edges_that_meet_what_two_faces_share() {
        let cap = face(&[0, 1, 2, 3]);
        assert!(
            cap.rests_beside(&face(&[0, 1, 2, 3])).is_empty(),
            "a whole wall"
        );
        assert_eq!(
            rests(&cap.rests_beside(&face(&[0]))),
            vec![(edge(2), [true, false]), (edge(4), [false, true])],
            "a quarter wall"
        );
        let corner = Keyed {
            edges: BTreeMap::new(),
            vertices: BTreeMap::from([(vertex(1), at(0))]),
        };
        assert_eq!(
            rests(&cap.rests_beside(&corner)),
            vec![(edge(1), [true, false]), (edge(4), [false, true])],
            "a vertex shared alone"
        );
        // Two opposite vertices shared alone: each arc has one end on
        // them.
        let opposite = Keyed {
            edges: BTreeMap::new(),
            vertices: BTreeMap::from([(vertex(1), at(0)), (vertex(3), at(2))]),
        };
        assert_eq!(
            rests(&cap.rests_beside(&opposite)),
            vec![
                (edge(1), [true, false]),
                (edge(2), [false, true]),
                (edge(3), [true, false]),
                (edge(4), [false, true]),
            ],
            "two opposite vertices shared alone"
        );
        // Both ends of an edge on what they share, the edge not: the
        // first arc's two vertices shared alone.
        let ends = Keyed {
            edges: BTreeMap::new(),
            vertices: BTreeMap::from([(vertex(1), at(0)), (vertex(2), at(1))]),
        };
        assert_eq!(
            rests(&cap.rests_beside(&ends)),
            vec![
                (edge(1), [true, true]),
                (edge(2), [true, false]),
                (edge(4), [false, true]),
            ],
            "both ends of the first arc shared, the arc not"
        );
        // A second edge between a shared edge's two ends: both its ends
        // on what they share.
        let mut lens = cap.clone();
        let (_, second) = quarter(0);
        lens.edges.insert(edge(9), second);
        assert_eq!(
            rests(&lens.rests_beside(&face(&[0]))),
            vec![
                (edge(2), [true, false]),
                (edge(4), [false, true]),
                (edge(9), [true, true]),
            ],
            "a second edge between the shared arc's ends"
        );
        // A closed edge through a shared vertex: both its ends there.
        let circle = quarter(0).1.arc.map(|(c, _)| c).unwrap();
        let ring = Keyed {
            edges: BTreeMap::from([(
                edge(7),
                Part {
                    ends: [vertex(1), vertex(1)],
                    arc: Some((circle.clone(), (0.0, core::f64::consts::TAU))),
                    seam: false,
                },
            )]),
            vertices: BTreeMap::from([(vertex(1), at(0))]),
        };
        assert_eq!(
            rests(&ring.rests_beside(&corner)),
            vec![(edge(7), [true, true])],
            "a closed edge through the shared vertex"
        );
        // A seam from a shared vertex: its points are the face's, so it
        // is a rest as any edge is.
        let mut seamed = cap.clone();
        seamed.edges.insert(
            edge(8),
            Part {
                ends: [vertex(1), vertex(9)],
                arc: Some((circle, (0.0, 0.1))),
                seam: true,
            },
        );
        seamed.vertices.insert(vertex(9), at(3));
        assert_eq!(
            rests(&seamed.rests_beside(&corner)),
            vec![
                (edge(1), [true, false]),
                (edge(4), [false, true]),
                (edge(8), [true, false]),
            ],
            "a seam from the shared vertex"
        );
        // A null edge (no geometry) at a shared vertex is its vertex.
        let mut pole = face(&[0]);
        pole.edges.insert(
            edge(9),
            Part {
                ends: [vertex(1), vertex(1)],
                arc: None,
                seam: false,
            },
        );
        assert!(
            rests(&pole.rests_beside(&corner)) == vec![(edge(1), [true, false])],
            "a null edge at the shared vertex is no rest"
        );
    }
}
