//! **The strips a blend takes from its supports**, kept for the carry of the
//! operand's contact records (`docs/DESIGN.md`, `[topology.records]`).
//!
//! Each carve first cuts a support along its trimline and then merges the
//! strip between the trimline and the blended edge away. So for a moment the
//! strip is a face of its own, in a body the blend cut it in: the part of the
//! support that a convex band takes off and a concave one covers. That body is
//! kept here, and the blend's lineage names the strip as a removed member of
//! the support's division ([`super::naming::BlendNaming::cut_parts`]). A record
//! whose touch the carry reads on the strip is consumed there; under a band
//! that adds material, what touched the strip is then in that material.

use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, StatedCurve};
use geom_core::{Decide, Real, Tol};
use topo::construction::Construct as _;
use topo::{Body, Cell, CurveGeom, EdgeKey, FaceKey, VertexKey};

use super::naming::BlendNaming;

/// **A part cut off a support**, its strip: what one cut of a carve parted from a face of the source, for
/// the band to take off it or to cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CutPart {
    /// The strip, a face of the body that the carve cut it in, and of no
    /// result.
    pub face: FaceKey,
    /// The source face that it is a part of.
    pub of: FaceKey,
    /// The edge that parts the two: a trimline, or the curve that ends a band.
    pub by: EdgeKey,
    /// The blended edge whose band goes there.
    pub crease: EdgeKey,
    /// Whether the blended edge is one that its band fills, and does not take
    /// off. Whether the strip is then under material, the other bands at its
    /// ends have a say in ([`super::naming::BlendNaming::covered_parts`]).
    pub filled: bool,
}

/// **Where a carve split an edge of the source**, for one piece to go with its
/// band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Split {
    /// The source edge.
    pub of: EdgeKey,
    /// The vertex that split it.
    pub at: VertexKey,
    /// The piece cut off, an edge of the body that the carve cut it in, and of
    /// no result: where its key goes to a band's slit or section, that is
    /// another edge.
    pub off: EdgeKey,
}

/// The bodies a request's carves cut their strips in, one for each carve.
pub(super) struct CutParts<T: Real> {
    /// Each with what the carve cut off there, where a record is to be read
    /// against that.
    cut: Vec<(Body<T>, Vec<Cell>)>,
    /// What a carve cut off along a trim whose own curve its body refused. It is
    /// read in no body, so a touch that lay there refuses as unread.
    unshaped: Vec<Cell>,
    /// Whether the operand has a record to read against what is cut off.
    recorded: bool,
}

impl<T: Decide> CutParts<T> {
    /// None yet. The bodies are kept where the operand is `recorded` to touch
    /// itself. What is cut off is named in either case ([`BlendNaming::cut_parts`]),
    /// since what a blend made of a face does not hang on what touches it.
    pub(super) fn of(recorded: bool) -> Self {
        Self {
            cut: Vec::new(),
            unshaped: Vec::new(),
            recorded,
        }
    }

    /// **The carve under way has cut its strips and merged none**: `body` is
    /// kept, with the strips and the edge pieces that `rec` names since the
    /// last carve.
    pub(super) fn hold(&mut self, body: &Body<T>, rec: &BlendNaming) {
        if !self.recorded {
            return;
        }
        let parts = rec.cut_parts.iter().map(|s| Cell::Face(s.face));
        let cut_off = parts.chain(rec.splits.iter().map(|s| Cell::Edge(s.off)));
        let before = |cell: &Cell| {
            let mut held = self.cut.iter().flat_map(|(_, members)| members);
            held.any(|m| m == cell) || self.unshaped.contains(cell)
        };
        let members = cut_off.filter(|cell| !before(cell)).collect();
        self.cut.push((body.clone(), members));
    }

    /// **The kept bodies get the trims' own curves**: `trims` are edges that a
    /// carve cut with a straight stand-in, and `body` has the curve of each
    /// now. In a kept body a trim lies in one support, so it is described
    /// there. Where that is refused, what it bounds is read in no body
    /// ([`Self::unshaped`]).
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
                    let lost = |m: &Cell| sides.iter().any(|s| Cell::Face(*s) == *m);
                    self.unshaped
                        .extend(members.iter().copied().filter(|m| lost(m)));
                    members.retain(|m| !lost(m));
                }
            }
            cut.sweep_and_close();
        }
    }

    /// The bodies the carves cut in, each with what is read there of what they
    /// cut off.
    pub(super) fn bodies(&self) -> impl Iterator<Item = (&Body<T>, Vec<Cell>)> {
        let cut = self.cut.iter();
        cut.map(|(body, members)| (body, members.clone()))
    }
}
