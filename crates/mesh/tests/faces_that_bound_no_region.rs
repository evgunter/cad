//! **A face whose boundary bounds no region of its chart** refuses
//! typed, on each lane that can be handed one.
//!
//! * **planar** — a lamina: two faces on one plane, each bounded by the
//!   same two coincident edges. Their chord points coincide, so every
//!   side the triangulation realises is traversed twice, and the
//!   even-odd reading marks nothing inside. Without the refusal both
//!   faces emit no triangle and the cross-face census panics
//!   (`tessellate::joined`'s fewer-than-two-uses arm); with assertions off the
//!   answer is `Ok` with two empty patches.
//! * **trimmed** — the spline twin of the rim-only sphere cap: a NURBS
//!   hemisphere closed in `u`, its top row collapsed to the pole, bounded
//!   by its rim alone. Its chart image is a segment, which the lane never
//!   triangulates: the rim winds the chart's period, and the face's
//!   domain door refuses the loop first. The lamina on a flat NURBS
//!   patch refuses as the planar one does, on the same parities.
//!
//! Every body comes through the Euler doors, and tier 3 refuses each
//! (asserted): `tessellate` does not re-validate, so the lanes answer
//! for themselves.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
