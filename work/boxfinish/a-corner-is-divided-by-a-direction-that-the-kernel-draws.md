---
id: a-corner-is-divided-by-a-direction-that-the-kernel-draws
kind: issue
title: A corner of half a turn or more is cut by a direction that the kernel draws, and the cut decides whether a pose refuses
status: open
opened: 2026-12-27
priority: P0
cost: H
---

`topo::star` cuts every corner of half a turn or more, so that each piece is
convex: at its bisector on the walk (`star/walk.rs`), and again by `place()`
(`star/place.rs`) in the widest gap that its neighbours leave. The cut is no
edge of either solid. The readings that it is asked for stand on the record,
and a pose refuses, or a box parts from its members, by where it was put.

Three rules for the place were tried (PR 11794). Each parts some box from its
members with nothing open: where the gaps tie, a rule that chooses by value
turns over, and nobody asks the tie again. "Always cut anew in the widest gap"
parts 34 of the 171 drawn poses that should certify there.

The design is decided: `probe/briefs/design/what-a-point-holds-decision.md` on
`boxfinish/briefs` at 606c565d19e, with the two designers' reports beside it.

**What to do** (its step 3): no corner is cut. Two real edges and, where they
lie on one side of the partner's plane, whether the corner is over half a turn,
say how often the plane crosses it. The split first, then the pierce, then
vertex against vertex. `place()` and the walk's bisectors go.

It holds the cause of the P0 row
[a corner's divider along the partner's edge](../splice/a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner.md),
whose ball at the least ε is to be run on it.

**Done when** no reader of `star` is handed a direction that is no edge, the
tie poses and the hunts of PR 11794 find no box that parts, whole records
compared, and the P0 row's poses answer.
