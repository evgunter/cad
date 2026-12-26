---
id: a-drafted-rim-cannot-cross-a-seam
kind: issue
title: A drafted wall whose rim would cross a ball's or a cylinder's seam refuses
status: open
opened: 2026-12-26
priority: P2
cost: M
---


`topo::draft_faces` changes no topology, so an edge or a corner cannot move
over an edge that is already there, and a seam is one. Two poses meet that
in a sound solid, both found by the fuzz of PR 11527's review:

- **a ball's seam.** The section of a ball by a turned wall runs across the
  meridian that closes the ball's chart, or a corner goes past its pole. It
  refuses as `DraftError::NeighbourUnserved` with
  `NeighbourLimit::AcrossSeam` (`crates/topo/src/draft.rs`), which offers
  drafting first. The row is
  `draft_rims_that_slide::a_rim_across_a_balls_seam_is_told_as_the_seam`
  (`crates/sweep/tests/`).
- **a round hole in an upright edge.** The two walls' corner edge meets the
  cylinder on the far side of a seam line. An arc between the seam and the
  corner loses its length, so it refuses as `DraftError::SweptPast` or
  `DraftError::Corner`. That is true of the edges, and the sentence does not
  say that the edge is a seam's.

About one hole in an upright edge in four was refused so in 840 drafts drawn
at random. Done when the draft moves the seam, or splits and joins the edges
at it.
