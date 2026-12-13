---
id: the-splits-curved-slit-records-are-pinned-nowhere-while-tier-3-refuses-the-tie
kind: issue
title: The split's edge–edge records of a curved slit or ring are pinned nowhere: the split refuses at tier 3's tie and returns no records; re-pin them once the tie question is answered
status: closed
opened: 2026-12-06
priority: P1
cost: M
refs: [a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs]
closed: 2026-12-12
---


Filed by HELDRECORDS' `stack-land` lane on PR 7481's review (m3, S8),
2026-12-06.

## What

The split mints an edge–edge record of a curved slit's or ring's two
coincident arcs, citing the `SplitOn` row of the keel
(`splitting/finish.rs`, `Sides::minted_contacts`). On main the side that
holds them refuses at tier 3: the arcs tie at their shared ends and curve
alike (`TiedVertexUnread { CurveAlike }`, EMBEDCORNER's PR 8189
sequencing ruling, the tier question with Ev). The door then refuses
whole (`SplitFinishError::ResultNotAtRest`) and returns no records. No
test reads the curved records: skipping the non-line coincident pairs in
`minted_contacts` turned nothing red over 670 split, keel and slit tests
(the review's mutant).

## Why no pin here

`split` builds the records, hands them to `AtRestPolicy::finish` inside
`Built::recording`, and returns only the finish's findings on refusal.
`topo::test_support::split_reduce_unfinished` stops before the finish's
records are minted. Reading them before the refusal needs a seam the door
does not have: a test-only capture of `minted`, or a finish that reports
the records it was handed. That is new API.

## Owed

Once the tie question is answered, re-pin the curved records where the
split builds again:
- `a_curved_keel_in_the_plane` (the ring and the slit, both normals,
  tip at 0 and ±0.6ε): one edge–edge record on the walls' side, citing
  one `SplitOn` edge row;
- the Boolean's twin `a_curved_keel_on_the_floor_builds_its_slit_form`
  (`ArcOnFace`).

Until then, the seam above would pin them now, if it is wanted.

## Closed (2026-12-12, EMBEDCORNER `embedcorner/coincident-tie-to-gate`)

Ev answered the tie question on PR 8208: a pair along one carrier is a
coincidence, which tier 3 hands to the gate. Both pins this row owes now
read the records:
- `a_curved_keel_in_the_plane` (`lips_recorded`, the slit and the ring,
  both normals, the tip at 0 and ±0.6ε, and the body turned over). The
  keel's side holds one edge–edge record citing one `SplitOn` row and
  finishes at `Tier3Prime`. With the record withheld it refuses
  `UnrecordedContact`.
- The Boolean's twin, renamed
  `a_curved_keel_on_the_floor_builds_its_slit_form`. The difference
  holds one edge–edge record citing `ArcOnFace`, and its volume closes
  against the meet's.
