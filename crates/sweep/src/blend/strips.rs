//! **The strips a blend takes from its supports**, kept for the carry of the
//! operand's contact records (`docs/DESIGN.md`, D1).
//!
//! Each carve first cuts a support along its trimline and then merges the
//! strip between the trimline and the blended edge away. So for a moment the
//! strip is a face of its own, in a body the blend cut it in: the part of the
//! support that a convex band takes off and a concave one covers. That body is
//! kept here, and the blend's lineage names the strip as a removed member of
//! the support's division ([`super::naming::BlendNaming::strips`]). A record
//! whose touch the carry reads on the strip is consumed there; under a band
//! that adds material, what touched the strip is then in that material.

use std::collections::BTreeSet;

use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, StatedCurve};
use geom_core::{Decide, Real, Tol};
use topo::construction::Construct as _;
use topo::{Body, Cell, CurveGeom, EdgeKey, FaceKey};

use super::naming::BlendNaming;

/// The bodies a request's carves cut their strips in, one for each carve.
pub(super) struct Strips<T: Real> {
    /// The blended edges, sorted, each with whether it is convex.
    requested: Vec<(EdgeKey, bool)>,
    /// The faces that stood before the carve under way.
    before: BTreeSet<FaceKey>,
    /// Each strip, by the blended edge that bounds it.
    creases: Vec<(FaceKey, EdgeKey)>,
    /// Each body a carve cut in, with the strips and the edge pieces cut there.
    cut: Vec<(Body<T>, Vec<Cell>)>,
    /// How many edge pieces the record names that an earlier carve cut.
    spans: usize,
    /// Whether the operand has a record to carry.
    wanted: bool,
}

impl<T: Decide> Strips<T> {
    /// None yet, of a request on the edges `requested`. Where the operand has
    /// no record, none is `wanted` and none is kept.
    pub(super) fn of(mut requested: Vec<(EdgeKey, bool)>, wanted: bool) -> Self {
        requested.sort_unstable();
        Self {
            requested,
            before: BTreeSet::new(),
            creases: Vec::new(),
            cut: Vec::new(),
            spans: 0,
            wanted,
        }
    }

    /// A carve of `body` begins: what is a face now is no strip of it.
    pub(super) fn begin(&mut self, body: &Body<T>) {
        if self.wanted {
            self.before = body.faces().map(|(face, _)| face).collect();
        }
    }

    /// **The carve under way has cut its strips and merged none**: each face
    /// it minted is one, of the face across an edge that lies on one surface
    /// with it. They are named in `rec`, and `body` is kept. A face that no
    /// blended edge bounds is what the end of a band cuts off a cap, where
    /// every blended edge that ends there is convex. Where each is concave the
    /// bands give the cap more, and it is named as grown. Where some are either,
    /// nothing is said of it.
    pub(super) fn hold(&mut self, body: &Body<T>, rec: &mut BlendNaming) {
        if !self.wanted {
            return;
        }
        let spans = rec.spans.get(self.spans..).unwrap_or_default();
        let spans = spans.iter().filter(|(s, _)| body.get_edge(*s).is_some());
        let mut members: Vec<Cell> = spans.map(|&(span, _)| Cell::Edge(span)).collect();
        self.spans = rec.spans.len();
        let on = |face: FaceKey| body.get_face(face).map(|f| f.surface);
        for (strip, _) in body.faces().filter(|(f, _)| !self.before.contains(f)) {
            let edges = edges_of(body, strip);
            let across = |&edge: &EdgeKey| {
                let sides = topo::edge_faces(body, edge);
                sides
                    .into_iter()
                    .find(|f| self.before.contains(f) && on(*f) == on(strip))
            };
            let Some(support) = edges.iter().find_map(across) else {
                continue;
            };
            let crease = edges.iter().find(|e| self.convex(**e).is_some());
            if crease.is_none() {
                match self.ending_there(body, &edges) {
                    Some(true) => {}
                    Some(false) => {
                        rec.grown.push(support);
                        continue;
                    }
                    None => continue,
                }
            }
            rec.strips.push((strip, support));
            members.push(Cell::Face(strip));
            if let Some(&crease) = crease {
                self.creases.push((strip, crease));
            }
        }
        self.cut.push((body.clone(), members));
    }

    /// Whether the blended edge `edge` is convex; `None` for any other edge.
    fn convex(&self, edge: EdgeKey) -> Option<bool> {
        let at = self.requested.binary_search_by_key(&edge, |(e, _)| *e);
        at.ok().map(|at| self.requested[at].1)
    }

    /// Whether the blended edges that end on one of `edges` are convex; `None`
    /// where some are and some not, or none ends there.
    fn ending_there(&self, body: &Body<T>, edges: &[EdgeKey]) -> Option<bool> {
        let ends = |e: EdgeKey| body.edge_vertices(e).map(|(u, w)| [u, w]);
        let of_face: BTreeSet<_> = edges.iter().filter_map(|&e| ends(e)).flatten().collect();
        let there = |e: EdgeKey| ends(e).is_some_and(|at| at.iter().any(|v| of_face.contains(v)));
        let mut ending = self.requested.iter().filter(|(e, _)| there(*e));
        let first = ending.next()?.1;
        ending.all(|(_, convex)| *convex == first).then_some(first)
    }

    /// **The kept bodies get the trims' own curves**: `trims` are edges that a
    /// carve cut with a straight stand-in, and `body` has the curve of each
    /// now. In a kept body a trim lies in one support, so it is described
    /// there. Where that is refused, what it bounds is read in no body.
    pub(super) fn shape(&mut self, body: &Body<T>, trims: &[EdgeKey], tol: Tol)
    where
        T: topo::AtRestPolicy,
    {
        for (kept, members) in &mut self.cut {
            let mut cut = kept.begin_surgery();
            for &trim in trims {
                // A slit has the key of the piece it took the place of, which
                // is where it was in the body that cut it off.
                if cut.get_edge(trim).is_none() || members.contains(&Cell::Edge(trim)) {
                    continue;
                }
                let sides = topo::edge_faces(&cut, trim);
                let curve = body
                    .get_edge(trim)
                    .and_then(|e| body.get_curve_geom(e.curve));
                let stated = curve
                    .and_then(CurveGeom::certified)
                    .zip(cut.get_face(sides[0]).map(|face| face.surface));
                let done = stated.is_some_and(|(curve, surface)| {
                    let (param_start, param_end) = curve.params();
                    let spec = EdgeCurveSpec {
                        description: EdgeDescriptionSpec::Chart {
                            surface,
                            image: None,
                            wrap: false,
                            declared: None,
                        },
                        carrier: StatedCurve::new(curve.carrier().clone()),
                        param_start,
                        param_end,
                    };
                    cut.set_edge_curve(trim, spec, tol).is_ok()
                });
                if !done {
                    members.retain(|m| !sides.iter().any(|s| Cell::Face(*s) == *m));
                }
            }
            cut.sweep_and_close();
            // On a curved support a strip is read through its chart.
            let strips = members.iter().filter_map(|m| match m {
                Cell::Face(f) => Some(*f),
                Cell::Edge(_) | Cell::Vertex(_) => None,
            });
            topo::read_ready(kept, &strips.collect::<Vec<_>>(), tol);
        }
    }

    /// The bodies the carves cut in, each with what they cut off there.
    pub(super) fn bodies(&self) -> impl Iterator<Item = (&Body<T>, Vec<Cell>)> {
        self.cut
            .iter()
            .map(|(body, members)| (body, members.clone()))
    }

    /// Whether `cell` is a cell a carve cut off in one of [`Self::bodies`].
    pub(super) fn holds(&self, cell: Cell) -> bool {
        self.cut.iter().any(|(_, members)| members.contains(&cell))
    }

    /// Whether a band that adds material covers a strip.
    pub(super) fn any_covered(&self) -> bool {
        let mut creases = self.creases.iter().map(|&(_, crease)| crease);
        creases.any(|crease| self.convex(crease) == Some(false))
    }

    /// The concave blended edge whose band covers the strip `cell`, where one
    /// does.
    pub(super) fn covered(&self, cell: Cell) -> Option<EdgeKey> {
        let strip = |(face, _): &&(FaceKey, EdgeKey)| Cell::Face(*face) == cell;
        let (_, crease) = self.creases.iter().find(strip)?;
        (self.convex(*crease) == Some(false)).then_some(*crease)
    }
}

/// The edges of `face`'s cycles.
fn edges_of<T: Real>(body: &Body<T>, face: FaceKey) -> Vec<EdgeKey> {
    let Some(face) = body.face(face) else {
        return Vec::new();
    };
    let cycle = |l: &topo::Loop| match l.boundary {
        topo::LoopBoundary::Cycle { first } => body.loop_cycle(first).unwrap_or_default(),
        topo::LoopBoundary::Empty { .. } => Vec::new(),
    };
    face.loops()
        .flat_map(|(_, l, _)| cycle(l))
        .filter_map(|he| body.get_half_edge(he).map(|h| h.edge))
        .collect()
}
