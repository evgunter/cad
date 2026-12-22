---
id: the-finished-wedge-reader-takes-no-evidence-the-body-is-finished
kind: issue
title: topo: WedgeReach::new reads covers on any &Body, so only a source check keeps the three unfinished doors off it
status: open
opened: 2026-12-01
priority: P3
cost: M
---


## What

A wedge reach's finished reader (`crate::wedge_reach::WedgeReach::new`,
`wedge_reach`, `edge_wedge_reach`) reads the faces' covers. The unfinished
reader (`WedgeReach::unfinished`, `wedge_reach_unfinished`) reads none.
Three doors must take the unfinished reader:
- `euler::certify_rebased_run`;
- `attach::set_face_surfaces_certifying`;
- the boolean graft.

Their faces' surface or boundary is stale. Today only
`wedge_reach::wedge_reach_rows::the_unfinished_doors_read_their_reaches_unfinished`
keeps them on it, and that test reads their code.

The finished reader takes a bare `&Body`. About forty call sites build one:
- the boolean's join, reduce and slit on working and operand bodies;
- replace-face and the split;
- `chord_join`, `seqgen` and `offset_axial`;
- tier 3 and `validate` (on PR 7262).

Only the last two hold the at-rest wrapper (`AtRestBody`). The others hold
bodies mid-construction that are not stale.

## Fix shape

The finished reader takes evidence that the body's faces are on their own
surfaces and boundaries, which the three doors cannot produce. That needs a
type that marks it, and most of the forty sites would have to mint one.

## Done when

A door with a stale face cannot construct a finished reader, and the source
check is gone.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
