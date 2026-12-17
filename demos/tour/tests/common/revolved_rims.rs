//! **A full revolve's rims, by the meridian vertex that made each** —
//! the record the revolve door returns (`Revolved::rims`, per canonical
//! loop and vertex), read through the `CanonicalStructure` validation
//! recorded for the meridian, so a suite names a rim by the loop and
//! vertex it authored and never by where the rim lies. Shared by every
//! suite in this cargo root through `crate::common`.
//!
//! The tour reaches the kernel through the `pncad` façade only, so this
//! is the record spelled from a consumer's seat: the same doors
//! (`ConstructedProfile::validate_recording`, `revolve`,
//! `query::rim_of`) a user holding a meridian has.

use pncad::authoring::p2;
use pncad::geom_core::{Tol, Vec2};
use pncad::prelude::query;
use pncad::profile::{CanonicalStructure, ConstructedLoop, ConstructedProfile, SketchPlane};
use pncad::sweep::{Revolution, RevolveAxis, revolve};
use pncad::topo::{Body, EdgeKey};

/// What a full revolve recorded of its rims, and how validation
/// canonicalized the meridian it revolved.
#[derive(Debug)]
pub struct Rims {
    rims: Vec<Vec<Option<EdgeKey>>>,
    structure: CanonicalStructure,
}

/// `meridians`, on the `xy` sketch plane, revolved fully about the
/// sketch `y` axis: the body and its [`Rims`].
///
/// # Panics
///
/// Where the meridians do not validate or do not revolve — fixture
/// bugs.
pub fn revolved_about_y(meridians: Vec<ConstructedLoop<f64>>, tol: Tol) -> (Body<f64>, Rims) {
    let (profile, structure) = ConstructedProfile::new(SketchPlane::xy(), meridians)
        .validate_recording(tol)
        .expect("the fixture's meridian validates");
    let made = revolve(
        &profile,
        RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Full,
        tol,
    )
    .expect("the fixture's meridian fully revolves");
    let rims = made.rims;
    (made.body.into_body(), Rims { rims, structure })
}

impl Rims {
    /// The rim at authored vertex `vertex` of meridian `loop_`, whole,
    /// in `body`: the revolved body or one made from it by an operation
    /// that keeps the recorded key (a fillet of another rim).
    ///
    /// # Panics
    ///
    /// Where the vertex was not authored, revolves to no rim, or
    /// `body` refuses the recorded edge — a statement about the fixture.
    #[must_use]
    pub fn rim_in(&self, body: &Body<f64>, loop_: usize, vertex: usize) -> Vec<EdgeKey> {
        let (l, v) = self
            .structure
            .canonical_vertex(loop_, vertex)
            .unwrap_or_else(|| panic!("the fixture authored no vertex {vertex} of loop {loop_}"));
        let seed = self.rims[l][v].unwrap_or_else(|| {
            panic!("authored vertex {vertex} of loop {loop_} revolves to no rim")
        });
        query::rim_of(body, seed).unwrap_or_else(|e| {
            panic!("the rim at vertex {vertex} of loop {loop_} is one rim: {e}")
        })
    }
}
