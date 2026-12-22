//! R1 review probes for MESH-8 (issue 868, PR #1585), which deleted a
//! `closing_column` assertion: the issue-1571 body at δ = 0.5, its
//! outcome PRINTED and the one thing asserted being that no panic there
//! is that assertion's. The chart lane refuses the body at the lift's
//! door (`DomainUnread`) at every δ, so what this row prints is that
//! refusal, and the assertion (no panic) holds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
