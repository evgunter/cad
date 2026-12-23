//! Reviewer probe of PR 10095: the author's rows, and bodies built valid at
//! the run's tolerance and asked at a band swept across a distance known in
//! closed form (`Band::linear_at`, the instrument for a row about a scale).
//! `q` is that distance in bands, `D / (K·ε')`: under 1 the pair is in the
//! band and `Embedded` is a wrong verdict.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(dead_code, unused_imports, unused_macros)]

#[path = "../a_thin_slabs_end_face_is_read_whole.rs"]
mod author;

mod probe;
