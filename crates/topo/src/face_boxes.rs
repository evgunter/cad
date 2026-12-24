//! **Every face's certified box over one body, with one C10 tree** — a
//! candidate-pruning driver for a caller that meters a region against
//! the faces of a body and wants to touch only the faces that can reach
//! it.
//!
//! Each box is the face's cover's ([`crate::face_cover`]) at the sweep
//! pad: a genuine superset of the face's locus on every surface kind, so a face
//! whose box misses a query box cannot meet anything the query box
//! encloses. That is the only claim, and it runs in the conservative
//! direction (a box-level miss is a disjointness certificate; a box-level
//! meet says nothing): a caller prunes with it and decides with its own
//! exact predicates. A POISON box (a face with no cover) meets every
//! query, so an unboxable face is never pruned away.
//!
//! Every face of the body is boxed, in any shell of any solid: the faces
//! a region can reach are not confined to the shell its own faces lie in.

use bvh::{Aabb, Bvh};
use geom_core::{Band, Bounds};

use crate::body::Body;
use crate::boxes::{face_box, sweep_pad};
use crate::entity::FaceKey;

/// A face's certified box as two corners, `lo ≤ hi` per axis — NaN at
/// every coordinate for a poison box.
pub type FaceBox = ([f64; 3], [f64; 3]);

/// Every face of one body with its certified box, and the tree over
/// them (module docs).
#[derive(Debug, Clone)]
pub struct FaceBoxes {
    /// The faces, in the body's face-arena order (D9).
    faces: Vec<FaceKey>,
    /// `faces[i]`'s padded certified box.
    boxes: Vec<Aabb>,
    /// The tree over `boxes`.
    tree: Bvh,
}

impl FaceBoxes {
    /// Boxes every face of `body` under `band`, and builds the tree once.
    ///
    /// # Panics
    ///
    /// As [`crate::face_cover`], on a torn body.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment
    #[must_use]
    pub fn of<T: geom_brep::ScalarLanes + Bounds>(body: &Body<T>, band: Band) -> Self {
        let pad = sweep_pad(band);
        let mut faces = Vec::new();
        let mut boxes = Vec::new();
        for (face, _) in body.faces() {
            faces.push(face);
            // cover-reader: prunes — every face's box in one tree for the blend's reach meter: loose only adds candidates and cells until the per-face cell budget refuses as uncertified
            boxes.push(face_box(body, face, pad, band));
        }
        let tree = Bvh::build(&boxes);
        Self { faces, boxes, tree }
    }

    /// How far every box reaches past its face's locus: a box's cells
    /// that lie outside the face lie within this of it.
    #[must_use]
    pub fn pad(band: Band) -> f64 {
        sweep_pad(band)
    }

    /// [`FaceBoxes::pad`] as the width a scalar enters it by.
    #[must_use]
    pub fn pad_width(band: Band) -> geom_core::BandWidth {
        crate::boxes::sweep_pad_width(band)
    }

    /// The faces whose box meets the closed box `[lo, hi]`, each with its
    /// place among the body's and its own box, in arena order: the
    /// candidates of the caller's search `site`, each to be read through
    /// [`geom_core::k_stats::read_candidate`]. A poison query box meets
    /// every face.
    #[must_use]
    pub fn meeting(
        &self,
        site: geom_core::k_stats::SearchSite,
        lo: [f64; 3],
        hi: [f64; 3],
    ) -> Vec<(usize, FaceKey, FaceBox)> {
        let query = Aabb {
            min_x: lo[0],
            min_y: lo[1],
            min_z: lo[2],
            max_x: hi[0],
            max_y: hi[1],
            max_z: hi[2],
        };
        let hits = self.tree.searched(site, &query);
        hits.into_iter()
            .map(|i| {
                let b = &self.boxes[i];
                (
                    i,
                    self.faces[i],
                    ([b.min_x, b.min_y, b.min_z], [b.max_x, b.max_y, b.max_z]),
                )
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    const SITE: geom_core::k_stats::SearchSite =
        geom_core::k_stats::SearchSite::new("face_boxes_test", "the test's query");
    use geom_core::Tol;

    /// A query near one face of a brick meets that face and the four
    /// that share its edges, never the face opposite; a poison query
    /// prunes nothing.
    #[test]
    fn a_query_meets_the_faces_whose_boxes_it_meets_and_poison_meets_all() {
        let tol = Tol::witness();
        let body: Body<f64> = crate::test_support::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let band = Band::linear(tol).expect("the witness band");
        let boxes = FaceBoxes::of(&body, band);
        let near_top = boxes.meeting(SITE, [0.4, 0.4, 0.9], [0.6, 0.6, 1.1]);
        assert_eq!(
            near_top.len(),
            1,
            "only the top face reaches the top's middle"
        );
        let top_edge = boxes.meeting(SITE, [0.4, -0.1, 0.9], [0.6, 0.1, 1.1]);
        assert_eq!(
            top_edge.len(),
            2,
            "the top and the front meet along their edge"
        );
        let all = boxes.meeting(SITE, [f64::NAN; 3], [f64::NAN; 3]);
        assert_eq!(all.len(), 6, "a poison query prunes nothing");
    }
}
