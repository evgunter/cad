---
id: a-box-joins-two-span-ends-that-a-member-keeps-apart
kind: issue
title: A box joins two edges' ends into one meeting where one of its members keeps them apart, and certifies
status: closed
opened: 2026-12-25
closed: 2026-12-29
priority: P1
cost: M
---

Found by a review of PR 11050 (2026-12-25). On main at `da1eed6f35` too, and on
PR 10980 at `395fa2a2ee`. No document is known to reach it.

## What is so

A line starts on an ellipse, and the ellipse's arc stops on the line 34 zeros
further along. The first semi-axis is boxed to ± 5.475e-11, at ε 1e-9.

- The middle answers one meeting, with nothing left open.
- The box answers one meeting, with nothing left open, as a plain interval and
  as a leaf's symbolic box.
- The member at `-h` refuses, with a second meeting 3.4e-8 from the first.

`joined_to_ends` (`crates/geom-brep/src/curve_pair.rs`) drops a meeting that the
run of an end's meeting joins to it, and `run_joins` proves the run
(`curve_face::carrier_distance::run_on_curve`). The box proves it and the member
does not, so the box's answer is not every member's. The two logs part at the
`EndRunRead` questions, but a leaf is compared with its middle, which proves the
run as the box does.

**The pose** (`meet` of the line with the ellipse, in that order):

| | |
|---|---|
| line, origin | (0.13722935237827294, -0.7466493705819419, 0) |
| line, direction | (0.9327545603702863, -0.3605120387843297, 0) |
| line, span | 0.5941194125947665 to 1.4941194465016734 |
| ellipse, centre | (1.3053820411775414, -0.08483346446799833, 0), axis z |
| ellipse, semi-axes | 1.1348690802528434 (boxed), 0.8853017398236487 |
| ellipse, first axis at | -2.6395291570021473 rad from x |
| ellipse, span | -0.3371104934702892 to 0.5628895065297108 |

As a row: `found_meeting_rows::a_box_joins_no_ends_that_a_member_keeps_apart` on
the branch `attempts/review-strayed-a` (83c720f18d), red.

## Why, and the cure

The foot of the line's start on the ellipse is a search's, held at one parameter
for the whole box (0.5628894713), and the member's own is 3e-11 before it. So the
box proved a run a little shorter than that member's, whose far end is past the
width that a run is shown to join at.

A run is joined, and two stretches are parted, between places that enclose every
member's (`every_members_place`, `crates/geom-brep/src/curve_pair.rs`). Every place on
a curve says where a member's own lies (`Members`, `curve_pair/span.rs`): in its
parameter, as a root solved over the box, or as far along as what found it has proved: a
foot's search by its bracket, a polished pair by its window, a touch by its spread. At a
point nothing moves.

One place it does not hold: beside an ellipse's end that bends within half a zero, where
a member's search can end on the other flank
(`work/leafrecord/a-search-over-a-box-starts-at-one-place-and-a-members-can-lead-to-another-branch.md`).

Rows: `member_join_rows::a_box_joins_no_ends_that_a_member_keeps_apart` is the
pose, and `...::a_box_about_two_ends_answers_as_its_members` draws ends some tens
of zeros apart along a shallow run, the box ending just past a turn of the answer.
