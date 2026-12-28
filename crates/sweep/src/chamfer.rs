//! **Chamfers** — the fillet's ruled sibling: replace each requested
//! edge's neighbourhood with a band at equal setback along both
//! supports — a flat strip over two planes, a cone over a circle two
//! surfaces of revolution about its axis meet in (or the plane or the
//! cylinder it flattens to) — and truncate each corner with a flat patch.
//!
//! # What is new here, and what is not
//!
//! Almost nothing is new here, and that is the point. The chamfer is
//! the same request over the same bodies, judged by the same
//! predicates, carved by the same in-place composition surgery; what
//! changes is the BAND grafted into the carve. So this module is a
//! front door and a scope statement, and the three places the two
//! verbs actually differ are marked on the arms that take them:
//!
//! 1. **The arm table** ([`crate::blend::battery::run_battery_for`]):
//!    plane–plane resolves to [`crate::blend::arms::chamfer_strip`]
//!    instead of the rolling-ball cylinder, two supports meeting in a
//!    circle about their common axis to
//!    [`crate::blend::arms::coaxial_chamfer`] instead of the rolling-ball
//!    torus, and every other support pair refuses: [`crate::blend::BlendError::Ungrown`] where
//!    its edge grows into no flat of that setback, and
//!    [`crate::blend::BlendError::ChamferArmUnsupported`] otherwise.
//! 2. **Which predicates are questions.** C8's six are the fillet's;
//!    two of them (radius-vs-curvature headroom, spine regularity) are
//!    facts about a rolling BALL, and a ruled strip has neither
//!    quantity, so a chamfer run does not meter them. The other four
//!    — face clearance with the chamfer's own setbacks, chain G1,
//!    convexity-sign constancy, corner configuration — transfer
//!    unchanged and keep their [`crate::blend::BlendDecision`]s, because they measure
//!    the same margins over the same inputs.
//! 3. **The corner and band geometry** (the blank phase's corner plan,
//!    `blend::open::planar`):
//!    the feet are where the two incident trimlines cross on each
//!    support rather than the ball's rest contacts, and the corner
//!    patch is the plane through those three feet.
//!
//! # Scope, and what refuses
//!
//! **Plane–plane support pairs**, in open chains terminating at
//! trivalent corners whose three edges are all requested (the corner
//! patch), two of whose edges are, the bands' feet on the third meeting
//! at equal or supplementary face angles beside it (the mitre), or that the chain's edge alone reaches (the cut-off, at
//! any plane end face) — the same door the fillet's blank phase
//! carves, since it is the same carve. **A whole rim where two surfaces
//! of revolution about one axis meet** — a bore's mouth, a boss's top or
//! foot, a counterbore's step, an O-ring groove's edge — carved by the
//! fillet's closed-rim walks (the ladder, the seam-split and the one-edge
//! annulus), the cone in the torus's place. **An arc of such a rim** ending
//! at flat faces that hold its axis — a partial revolve's, a half-round
//! boss's — cut off in the band's generator at each. **A rounded outline** — lines and arcs meeting
//! tangentially, closed or run between cut-offs, turns and corners — a
//! strip over each line and a frustum over each arc, the two meeting at
//! each junction along the generator between their feet, carved by the
//! fillet's mixed-rim and open-band walks.
//!
//! **Either side of the material.** A chain of concave edges ending at
//! all-concave trihedra carves exactly as a convex one does, because
//! nothing below picks a side (next section); the two admission doors
//! take that clause per verb, and the fillet's rolling ball folds the
//! same stored verdict on its own arms (it rests in the void on a
//! concave chain — BLEND-4 for open chains, FILLET-H4 for closed rims).
//! What stays outside is a mixed corner whose odd edge is requested
//! with one other of its edges, or with both where a link is curved or
//! the face the other two share leans off square to it: the mixed
//! corner's own rule, not the convexity one.
//!
//! Everything else refuses typed and names itself: another curved
//! pair ([`crate::blend::BlendError::ChamferArmUnsupported`], or
//! [`crate::blend::BlendError::Ungrown`]), a band
//! end the blend does not build ([`crate::blend::BlendError::UnbuiltEnd`],
//! one tag per reason), a mixed corner whose shared face leans
//! ([`crate::blend::BlendError::ObliqueMixedCorner`]), and a chain on
//! several support pairs that is no rounded outline's
//! ([`crate::blend::BlendError::UnsupportedChain`]).
//!
//! The symmetric setback is the whole parameter surface at v1. A
//! distance–distance or distance–angle chamfer is a widening of this
//! door — more parameters over the same construction — not a second
//! one, and nothing here forecloses it.
//!
//! # Convexity, deliberately absent from the geometry
//!
//! The chamfer's feet, strip and corner patch carry **no convexity
//! parameter at all**. A trimline's in-plane direction is read off the
//! half-edge traversal (the interior-left convention), and the strip's
//! and the patch's chart normals are minted as explicit positive combinations of the
//! supports' stored OUTWARD normals — so both are outward on a concave
//! edge exactly as on a convex one, and both faces mint with sense
//! `true` as a derivation rather than an assumption. A band of
//! revolution keeps its surface's own chart, whose normal may point
//! either way, and its sense bit is read off the side of it the rim lies
//! on ([`crate::blend::arms::chamfer_rim_side`]). Convexity enters the
//! chamfer where it is a question about the REQUEST (the battery's
//! sign-constancy predicate, which asks that a chain not change sides
//! partway), in that bit, and in the side of a curved support its band
//! has to stay on ([`crate::blend::arms::setback_room`]).
//!
//! That is what #644 asks of new corner code, and it is what let the
//! concave widening be a change to two admission doors with no line of
//! this geometry touched: the doors' convexity clause became the
//! BAND's, and every derivation below them was already both-sided.

// The verb's one public path, mirroring `sweep::fillet`'s: the door is
// named by its module, not re-exported at the crate root as well.
pub use crate::blend::build::{Chamfered, chamfer_edges};
