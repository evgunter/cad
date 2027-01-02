---
id: a-lofts-spacing-reads-its-sections-control-points
kind: issue
title: A loft spaces its sections along v by the chords of their control points, so writing an arc in more pieces moves the body between the sections
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `lathe/loft-exact-wall`, which made a loft's wall interpolate its
sections' points.

## Finding

The places `v_k` of a loft's sections are chord lengths accumulated down each
row of the sections' compatible *control nets* and averaged over the rows
(`strip_parameters` in `crates/sweep/src/skin.rs`, Book Eq. 10.8). An arc
wider than about 95.6° is written in several pieces, and a joint in one
section puts a row in every section's net. So the average has other rows,
with other chords, when an arc is written another way. At v-degree 2 or more
through three sections or more the parameters shape the wall between the
sections, so the body moves.

`crates/sweep/README.md`, "What a loft's wall is", says that a section's
control points, weights and joints change no point of the body. At given
parameters that holds (`skin::one_weight_tests::a_wall_reads_no_sections_writing`).
The parameters themselves break it for the joints and the control points.
Weights are not read by them. The joints break it once more, at two sections
too, since an arc's own parameter is that of its pieces
(`work/lathe/a-lofted-arc-changes-its-parameter-where-it-is-written-in-one-more-piece.md`).

An author cannot write one arc two ways today, so what they can meet is a
jump: a section whose arc passes 95.6° moves the body between the other
sections by more than the change of its own arc.

## What it would take

Read the spacing off points of the sections. The corners alone (the struts'
own chords) is the smallest rule: a loft with no arc keeps its spacing up to
rounding, since a line's rows are its two ends. Every loft of three sections
or more that has arcs and uneven spacing moves, narrow arcs of one angle
included. That is a change to bodies that build today and to
`loft_parameters`' documented answer.
