---
id: a-crossing-links-verdict-turns-on-the-order-of-its-faces
kind: issue
title: A link that crosses reads as a crossing or as undecided by the order of its faces, where a ring in it does not read
status: open
opened: 2026-12-26
priority: P3
cost: S
---

Found by CENSUSREAD's `thorn-in-the-gap` lane, 2026-12-26. Priority P3: both
answers refuse the body, and it does cross.

## What

A probe read random links of a pair, planes and rings of horns, and each again
with its faces in the reverse order. In three links one order gave
`TouchVerdict::Crossing` and the other `Unread(Unreadable)`. In all three a
plane was added that crosses the pair, so the link crosses without any ring,
and that part alone reads as a crossing in both orders. The probe is
`old_and_new` in `crates/topo/src/link/lens_rows/gap/probe.rs` on the branch
`censusread/thorn-review-probe`, seed 0xed15732d1a1abb24 at effort 5, draws
8294, 8781 and 19915. Whether main does the same was not looked at.

## The likely cause, not confirmed

- `rest::one_material_tangent` (`crates/topo/src/link.rs:5934`) returns the
  reason that `second_order::thorns` did not read, without asking whether the
  sectors cross. For a link with pairs it does ask (`or_crossing`, above it).
- Where the sectors cross there is no one region round a ring, and
  `Cone::material_round` (`crates/topo/src/link.rs:2810`) may take it from the
  first sheet that reads. Then whether some ring "overlaps" turns on the order.

Were that so, `or_crossing` at that return would settle it.
