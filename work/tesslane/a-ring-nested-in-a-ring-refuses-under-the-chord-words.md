---
id: a-ring-nested-in-a-ring-refuses-under-the-chord-words
kind: issue
title: Invalid loops answer differently on the two lanes: a ring nested in a ring refuses under the chord words, and a ring of no area meshes on one lane and refuses on the other
status: open
opened: 2026-12-14
priority: P4
cost: E
---


Recorded at PR 8777's review. None of these inputs is a valid face, and the gate refuses such bodies (this track, then TESSLIE), so no finished body should reach either lane with them. What is recorded is that the two lanes answer them differently and one of them under the wrong words.

## What each lane does

- **A ring inside a ring** (a clockwise island inside a clockwise ring, on the planar lane): no ring winds with the outer loop, so the ring rule passes; the fill then marks the island's inside as face and the lane refuses `ChordedLoopsDoNotBoundFace`. The words are a chord's, and no δ cures it. Pinned as it stands by `planar_fill_rows::a_clockwise_island_inside_a_clockwise_ring_refuses_as_chords` (`crates/mesh/src/planar_fill_rows.rs:99`).
- **A ring of no area** (out and back through the same points):
  - the planar lane skips it in the ring rule and meshes the face as if the ring were absent (`crates/mesh/src/planar.rs:473-479`; `planar_fill_rows::a_retraced_ring_meshes_as_its_square`);
  - the chart lane refuses the face `TrimLoopOrientation` (`crates/mesh/src/trimmed.rs:2995-3008`; `trimmed::tests::a_retraced_ring_inside_a_square_refuses_for_its_orientation`). Before PR 8777 the chart lane's float sum rounded such a ring to a sign, so about half of them meshed (the confirm review's NOTE 4, by inspection).
- **An outer loop of no area holding a real ring**: the planar lane meshes the ring's inside, unflipped, and the chart lane refuses (the delta review's N2, run at the chart level; unchanged by PR 8777).

## Why the lanes differ

The rule has one home for one ring against its outer loop (`region::require_ring_against_outer`, `crates/mesh/src/region.rs:44`). The walk over a face's rings, and what a loop with no orientation means, is written once in each lane and the two disagree; `region.rs`'s doc says so in prose ("a loop with none is each lane's own").

## What would close it

One walk over a face's loops, in `region.rs`, that both lanes call, deciding once what a loop of no area and a ring inside a ring are (refused, and under which words). Then the three rows above pin one answer.
