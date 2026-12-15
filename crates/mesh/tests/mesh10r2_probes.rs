//! R2 review probes for MESH-10 (issue 1562, the torus meridian fold
//! keyed on split lineage). Each row measures one hypothesis about the
//! fold's KEY — the split lineage as `topo::props::loop_edges` stamps
//! it — outside the unit's own fixtures, and prints what it found:
//!
//! * the lineage after a graft: `Provenance::SplitEdge { edge }` is
//!   forwarded into the destination arena's keys — does a split-seam
//!   donut still fold after `graft_disjoint`, into a destination that
//!   already holds edges?;
//! * `set_edge_curve` on a split child (the PR's disclosed unmeasured
//!   limit): a child re-parametrised on the same carrier — what does
//!   every consumer answer?;
//! * the split-donut mesh measured independently of the unit's row.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::float_cmp
)]
