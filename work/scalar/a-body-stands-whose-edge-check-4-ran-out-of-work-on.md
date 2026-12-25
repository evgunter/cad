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
the same arm, by reading alone. So does `PAIRINGS`
(`crates/geom-brep/src/contact.rs`): past it the cut escalates as
`ContactRead::RowPairings`, which `contact_class` puts at `WedgeRung::Span`.

## Why P2

Its effect was measured and is small: the bodies that the shipped depth passes
and a deeper one refuses lie in a window about 7e-7 m high, 700ε at ε 1e-9.

The loft family of the test above, the tilted D with its arc side down and its
second section 1.2 m along, at angle 0.7 and height 0.64421715: **it builds at
`DEPTH` 10 and refuses `MixedDihedral` at 11**. The height at which it starts to
build, in metres:

| Angle | `DEPTH` 10 | `DEPTH` 11 | `DEPTH` 20, `READS` 200000 | sin(angle) |
|---|---|---|---|---|
| 0.3 | 0.2955195338 | 0.2955197458 | 0.2955202060 | 0.2955202067 |
| 0.5 | 0.4794249256 | 0.4794252689 | 0.4794255380 | 0.4794255386 |
| 0.7 | 0.6442169823 | 0.6442174435 | 0.6442176867 | 0.6442176872 |
| 0.9 | 0.7833261028 | 0.7833266635 | 0.7833269092 | 0.7833269096 |

Below sin(angle) the rulings at the arc's crown turn down, so a body between the
first column and the last is truly mixed, and stands. To run it, on the branch
`scalar/review-a-spent-bound-picks-nothing-r`: `DEPTH_PROBE=11 cargo test -p sweep
--test all probe_depth -- --nocapture`.

## What `Span` holds

At least three causes, and only the last is a cap's:

- a tangency that no bound can carry;
- a kind with no turn
  (`work/embedsmooth/a-cone-or-spindle-beside-a-spline-face-earns-no-span-bound.md`);
- a cover, or the walk's halving, that spent its work.

**Counted** at main `101e25b51` over the fast sets of `geom-brep`, `topo`, `mesh`
and `sweep` (13115 tests), each reading of check 4's once a test: 40 ended at
`Span`, against some 62000 that read a class or were refused otherwise.

- 25, in 6 tests, after a cover that stopped at `DEPTH` or `READS`: 21 on the
  crossing's margin and 4 on the touch's.
- 15, in 4 tests, for another reason: 10 with no turn bound to carry the crease, 5
  with a row not read as on its plane.

Among the 6 are lofts whose tests hold that they build
(`a_corner_pinned_through_three_sections_builds`,
`a_sweep_turning_about_a_profile_edge_builds_its_wedge`), so a refusal of the
spent cause refuses bodies that stand today. A piece whose arm is not read is
halved to the end as well, so not every one of the 25 is a question that more
work would answer: that is not told apart here. The slow tests were not counted.

## Where it goes

`work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md` holds
Ev's answer for all of them: an edge that is not read is refused at rest, typed
as a kernel limit. It is parked on the creases that the reader does not read yet.
Landing it closes this row, if the spent cause then says that a cap was reached,
and which. Refusing the spent cause alone could come sooner.

Check 6 had the same shape for a turn it could not read, which PR 10693 makes a
refusal.
