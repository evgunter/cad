---
id: a-pieces-midpoint-can-fall-inside-a-touchs-arc
kind: issue
title: The overlap witness reads a boundary piece's midpoint by its tangents where it falls inside a touch's arc
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: M
---

Found by OVOID's `ovoid/meeting-kind` lane (2026-12-24), in its audit of
the readers of `curve_pair::meet`. Read in the code at this site. The
census had the same reading, where its reviewers showed it wrong at
ordinary sizes: a kiss read as shared material.

`edge_witness` (`crates/topo/src/boolean/overlap.rs`) cuts a boundary edge
at its meetings with the other face's edges, and asks `piece_witness`
about each piece at its **midpoint**. A touch gives one cut, at the one
point that the meeting reports. The two edges stay in the band over the
whole arc about it, about `√(2z/κ)` either way. Where another cut stands
within about twice that of the touch, the piece between them has its
midpoint inside the arc. There the midpoint places on the other face's
boundary and `corners_meet` takes the edges' tangents at it, which part by
about `√(2zκ)`. Two faces that kiss then read as sharing material: a false
witness. Which point of the arc the meeting reports moves the midpoint, so
it can move the verdict.

**What a fix can use.** The census's reading of the same question is
`touch_answers` (`crates/topo/src/census.rs`): a midpoint within a touch's
arc (`curve_pair::Parting::inside_first_by`) answers as the touch does, by
the side of each edge that the other runs on, and not by its tangents. The
row that holds it is `a_midpoint_within_a_touchs_arc_answers_as_the_touch`.
This site reads its meetings through `face_boundary::located`, which hands
on cuts and not kinds, so the kind has to come through there first.
Cutting at the arc's ends as well is **not** a fix by itself: two cuts
closer than the band can order then refuse, where today they read.

**Done when** a row stands another cut inside twice a touch's arc and
`edge_witness` answers as it does with the cut far away, for a kiss and
for two faces on one side.

**Closed.** Confirmed by a run: `overlap` gave `Ok(true)` for a kiss. The
other cut is the end of a window that the boundary pass left unread, and not
a vertex, since a vertex so near takes the touch's own cut away. The rule has
one home, `crates/topo/src/touch_arc.rs`, which the census and
`piece_witness` both call. Two faces on one side already read as sharing, and
still do. The row that holds it is
`a_touch_beside_another_cut_answers_as_it_does_far_from_it`.
