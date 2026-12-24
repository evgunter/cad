---
id: a-body-stands-whose-edge-check-4-ran-out-of-work-on
kind: issue
title: A body stands whose edge check 4 ran out of work on, and the check says nothing
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## What

The contact reader's cover of an edge halves a piece it cannot decide `DEPTH`
(10) times, within `READS` (512) pieces (`crates/geom-brep/src/contact.rs`). A
piece still undecided there leaves the edge at `WedgeRung::Span`, and check 4
(`crates/topo/src/validate.rs`, `wedge_reading`) leaves such an edge unmarked and
raises nothing. So the body stands, and a larger bound can turn that answer into
a refusal, which `docs/DESIGN.md` `[failure]` ("A cap decides whether there is an
answer, never which") rules out.

**Seen by scaling the bound.** The loft of
`a_tilted_d_with_a_crease_hidden_between_stations_refuses_that_edge_mixed`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`) refuses
`MixedDihedral` with `DEPTH` at 10 and at 5, and builds at 2.

The mark is stored too: unmarked, where more work may read a crease.
`SPAN_HALVINGS` and `SPAN_STATIONS` (`crates/geom-brep/src/edge_wedge.rs`) reach
the same arm, by reading alone.

## Why P2

Nobody is known to need it: no input is known that parts so past `DEPTH` 10.

## What `Span` holds

At least three causes, and only the last is a cap's:

- a tangency that no bound can carry;
- a kind with no turn
  (`work/embedsmooth/a-cone-or-spindle-beside-a-spline-face-earns-no-span-bound.md`);
- a cover, or the walk's halving, that spent its work.

## Where it goes

`work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md` holds
Ev's answer for all of them: an edge that is not read is refused at rest, typed
as a kernel limit. It is parked on the creases that the reader does not read yet.
Landing it closes this row, if the spent cause then says that a cap was reached,
and which. Refusing the spent cause alone could come sooner.

Check 6 had the same shape for a turn it could not read, which PR 10693 makes a
refusal.
