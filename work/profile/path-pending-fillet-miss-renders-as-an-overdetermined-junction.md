---
id: path-pending-fillet-miss-renders-as-an-overdetermined-junction
kind: issue
title: profile: take_pending's missing fillet refuses OverdeterminedJunction, and two fillet-bookkeeping desyncs refuse UnderdeterminedLeg
status: closed
opened: 2026-10-13
closed: 2026-12-24
priority: P3
cost: E
refs: [constructed-tangent-joint-refusals-are-typed-kernel-defects]
---


## Finding

`PathError::OverdeterminedJunction` renders "the sketch junction at {site} is overdetermined" (`crates/profile/src/path.rs`); its one raise site, `take_pending`, refuses it when NO fillet is pending ("fillet resolution without an opened fillet") — a missing state, not overdetermination. `PathError::UnderdeterminedLeg` ("the sketch leg at {site} is underdetermined") is also raised for "a recorded fillet arc outside the chain it was recorded on" and "a recorded fillet arc whose segment is not an arc", which are bookkeeping desyncs.

Same shape as band's `BodyNotIntact` (PR 5021): one fixed cause sentence over sites with other causes. Found by that PR's §5 sweep.

## Re-homed at PATHS's close (2026-10-21)

Moved from `work/paths/` to PROFILEPROSE (`work/profileprose/`) when PATHS closed. PATHS's live rows went to four programs opened at this close and cut along the priority seam (PROFILE, PROFILEREST, PROFILETAIL, PROFILEPROSE; `docs/doc-ledger/paths-leaves-the-tracker.md`). The item's id, content and history are unchanged.

## Rides with `profile-refusals-say-what-they-mean` (2026-10-26)

PROFILEPROSE folded into PROFILETAIL; its refusal-text rows travel as one unit. This row is that unit's spec for its part and closes with its own evidence when the unit lands.

Moved from PROFILETAIL to PROFILE on 2026-11-20, by `git mv`, when PROFILETAIL merged into PROFILE: PROFILETAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.

**An unconfirmed lead, read but not reproduced (BOXFINISH's
constructed-loop fix pass, PR 8472, 2026-12-06).** PR 8472's reviewer
suspected (same on its base) that a tangent arc after a resolved fillet
arrival is built from the arrival anchor but stored leaving the
fillet's end. The reviewer's one probe (`toward, fillet, toward, to,
tangent, tangent_arc_to`) did not trigger it: `.to()` emitted the
far-end line and the arc started at the anchor and validated. Read
since: the one route where the tip's point is not the authored anchor
is `.to(anchor)` with an exact fit (`path.rs`, the far-end anchor's
`fit_out != Positive` arm), where the anchor is absorbed into the
fillet's end `t2`; that arm hands on `leg_end_tip(head, ..)`, the
chain's last vertex, and `tangent_arc_geom` builds from the tip's
`pos.at` (`PartialPath::dep`), so the arc is built from the vertex it
is stored leaving. The `Continues` and `Seam` arrivals push their own
vertex before handing on a tip at it. No route that splits the two was
found; not every caller of `resolve_fillet` was read, and no probe
reached the exact-fit arm. Unconfirmed.

## Closed (2026-12-24, tracker clean-up): merged into `profile-refusals-say-what-they-mean`

It was a passenger of that unit, one lane and one PR; its spec is now a section there.
