---
id: two-tangent-faces-that-no-direction-parts-are-glued-though-the-touch-lies-on-neither
kind: issue
title: Two faces on tangent carriers that no direction parts are glued though the carriers touch off one of them
status: dispatched
opened: 2026-12-27
priority: P1
cost: M
---

The glue door asks of two faces whose carriers touch along a curve whether they meet
(`crates/topo/src/census/one_carrier.rs`, `stand_along`): five points of the curve, each placed in both, show that they
do, and a direction that parts them that they do not. **A pair that neither answers is unread, and is glued.** "No
direction" means none that `census::faces_parted` proposes. Two kinds of pair are left so: one whose touch lies off a
face, and one that meets only between two of the points.

**It refuses at `f64`, in an ordinary pose** (the review of PR 11907). A rod of radius 0.25 about (0.75, 0.75) in one of
radius 0.75 about (0.75, 1.25), each of two to four walls with their seams turned at random, z from 1 to 1.5, the thin
one from 1 to 1.25 so that its end is flush: 9 of 200 unions refuse `CurvedPierceUnsupported`. In the two that were
traced one pair of walls is unread, and the others meet or are apart. With that pair read apart all 200 build, at the
right volume. Scene: `probe/review-11907/hunt.rs` on `review/a-tangent-glue-where-faces-meet`, `RINR=1 FLUSH=1`, seed 34.

**Over a box:** the pair leaves its name on the record (`CandidateRead::Unread`), so a leaf that holds it where the
nominal has the pair clear is split and not refused as a turn (`editor_core::drive`,
`a_candidate_the_leaf_leaves_unread_is_split_and_one_it_answers_turns`). A rod that comes down into the slot of a
U-shaped face, in a box that holds the place where their bounding boxes meet, was left open in 42 of 42 boxes.

**An unread pair has to stay glued as long as it may meet.** Read as apart, 5 of 4,200 drawn operations that build are
refused, and one builds a body that fails at rest: a tab that holds the line between two of the points.

**The cure to weigh.** The door has just answered most of it. `verify_distinct` cuts the stretch at both faces'
boundaries and places each run between two cuts in both (`touch_reach_of`, `crate::line_runs::line_runs_through_faces`),
and the answer is dropped; `record_touch` asks it again. A run that both hold is a meeting, wherever it lies. Two things
that answer lacks: it reads lines only, and "no run in both" also holds of two faces that meet at one point, or along an
edge of both, which have to stay glued.
