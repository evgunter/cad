---
id: a-finish-carries-the-embedding-facts-of-unchanged-face-pairs
kind: issue
title: A finish reuses the embedding answers of face pairs it finds unchanged in a finished operand and asks only the rest; the budget stays a backstop on one ask and a carried answer keeps no count (Ev, PR 7101)
status: dispatched
opened: 2026-11-18
priority: P0
cost: H
refs: [the-at-rest-gate-certifies-embedding, a-refusing-ask-runs-on-to-its-whole-budget-looking-for-a-verified-crossing]
branch: embedgate/carry
pr: 8519
---


## Ruling

Ev on PR 7101 (2026-11-18): "ah. yes, finish can trust other finished
bodies' caches"; and on the budget, "i think 'not stored' makes sense,
since this is, like, a 'don't make the program hang forever' backstop
rather than a sharp bound". The text is `docs/DESIGN.md`
`[topology.tiers]` (after the isometry sentence) and the at-rest row of
`[one-way.places]`. The PR body has the plate example and both
designers' reports.

## Why

The at-rest gate as built on `embed/gate` asks the injectivity
certificate of a whole body at every finish: 247,480 asks and 27,344 s
over the workspace's suites, about 90% of `sweep`'s test time. A chain
of ops makes a chain of bodies that are mostly the same faces, so a
pair of faces no op has touched is asked again at every step. At that
price the gate (`the-at-rest-gate-certifies-embedding`, P0) cannot land
under the CI bar.

## The unit

1. **The certificate is one fact per pair of faces**, of the two faces
   and the cells they share, kept on the finished body.
2. **`finish` is handed the finished operands the body was built
   from** and compares faces itself: surface, sense, loops, edge
   geometry, and which cells the two faces share. A pair bit-identical
   to a pair of one operand keeps that operand's fact. The door
   declares nothing.
3. **Asked, always:** a pair with a new face; a pair from two
   operands; a pair sharing a cell the door made or changed; every
   pair with a face the door trimmed. Trimmed pieces of operand faces
   are not carried.
4. **Doors that change no face ask nothing:** the `⊔` graft, a
   product's aggregate, `distribute`, `carved` (`boolean/nary.rs`),
   the graft in `boolean/material.rs`, and a moved leaf
   (`LeafBody::moved_by` finishes the image again at `f64` today,
   though an isometry keeps a verdict). A leaf door asks its whole
   body.
5. **The budget is unchanged:** the gate's one constant
   (`GATE_MAX_CELL_PAIRS` on `embed/gate`) counts only what that
   finish asks. A carried fact costs nothing and keeps no count. A
   budget refusal therefore follows the route, which Ev accepts.

**The order.** The doors of point 4 first: they are pure repeats and
need no comparison beyond "no face changed". Then the deciding doors
(Boolean, split, shell, blend).

## Measured (the gate lane, 2026-11-18)

On 250 holding asks of the tour's release walk (2 to 111 faces: the
Klein loop, the die chain, lofts, the teapot vessel, revolves,
impellers), every face pair asked alone: the lone candidates are the
whole ask's, the lone leaves, splits and discharges sum to the whole's,
and every lone verdict holds, 250 of 250. The shared memos
(`RegionMemo`, `LocalMemo`, `across`, `cornered`, `widths`) change time
only. Refusing asks were not decomposed: the walk refuses a whole level
that does not fit, so a pair's spend there is not defined.

Still being measured: the carried share of the gate's seconds by
finish site and by test binary, with the misses split by cause (a new
face; two operands; an old shared edge with a face trimmed elsewhere).

## Measured (the carry lane, 2026-12-06)

`embedgate/carry` at `66ca8ae4f7`, with the gate lane's harness
(`CAD_GATE_LOG`, from `embedgate/gate-measure`) and a switch that
turns the carry off, so both runs use one binary. Each run was the `topo` and
`sweep` suites' fast sets (`--profile ci`, 7,815 tests), built as CI builds them (opt-level 1),
four test threads on one 4-core box, run one after the other. Seconds
are each ask's own wall time, the walk alone: the carry's comparison
(`carry::Carry`) is outside them. It is inside the suites' test time,
which fell by about as much as the gate's seconds did (`sweep::all`:
8,089 s uncarried, 7,856 s carried), so the comparison costs no time
these runs can see.

| | uncarried | carried |
|---|---:|---:|
| solid asks | 24,415 | 22,561 |
| solids carried whole (graft, moved leaf, every pair matched) | 0 | 1,856 |
| face pairs asked | 750,137 | 659,651 |
| holding asks' seconds | 5,121 | 4,795 |
| refusing asks' seconds (131 asks) | 2,679 | 2,769 |
| gate seconds, `sweep::all` | 7,770 | 7,536 |
| share of `sweep::all`'s test time | 96% | 96% |
| gate seconds, `topo::all` | 24 | 22 |
| failing tests | 177 | 173 |

No test fails with the carry that passes without it; the four that
fail only without it are this unit's count pins.

**The carry buys 3% of `sweep`'s gate seconds and 12% of the pairs.**
Of the carried run's 22,561 asks, 4,686 had something carried (1,564
s; 50,000 of their 242,000 pairs carried). The other 17,875 (6,004 s)
asked every pair: no finished operand was handed, or no face matched.
On the 60 tests with the most seconds in such asks (2,102 of their
3,456 s), by finish site:

| site | asks | seconds |
|---|---:|---:|
| a test's own finish of a fixture (`topo::test_support::Finishing`) | 296 | 819 |
| split, every face touched (a cylinder cut at its rim vertex) | 4 | 451 |
| extrude (a leaf) | 77 | 211 |
| Boolean, every face touched | 41 | 175 |
| revolve (a leaf) | 42 | 52 |
| blend, every face touched | 8 | 23 |

and on those tests the Boolean's partial asks took 179 s and the
blend's 99 s. The price is the first finish of each body, which nothing
carries, and the refusing asks (37% of the carried run's gate seconds,
2,129 s of them in one test,
`sweep` `a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume`).

## Not verified

Nothing left from the first list. A shelled solid's outer faces carry
(the carry lane, 2026-12-06): a brick opened at its top and shelled
keeps its five outer faces, and every pair of them is carried
(`topo` `a_finish_carries_unchanged_face_pairs::a_shells_outer_faces_carry`).

Verified since (the gate lane, 2026-11-18, interim over the first
1,300 tests): a Boolean's untouched faces match their operand's bit
for bit (carrier, sense, every rim's curve and start point), and at
the Boolean's gate 69% of the holding seconds are such pairs; 14% have
a face the door trimmed, 14% a new face, 4% come from two operands. A
blend is 82% new faces and a split 69% trimmed, so the carry buys
little there.

## Waits on

- `embed/records` (HELDRECORDS's first unit): `finish` takes a `Built`
  value, and the operands are one more builder method on it.
- The certificate itself, which is on `embed/gate` (lane C), unmerged.
  This unit stacks on that branch.

## Pins

- The measurement above as a test: over a set of holding bodies that
  spans the shapes, each face pair asked alone agrees with the whole
  ask in verdict and in count. Before anything reads a carried fact.
- A chain (a plate with slots cut one at a time): step k asks only its
  new faces and the pairs of the faces it trimmed. Mutant: the gate
  asks every pair (the count moves); mutant: the gate carries a pair
  whose face the door trimmed (a crossing built there passes).
- A door that changes no face asks nothing, pinned for each door of
  point 4.
- A body carrying a crossing in a pair the door touched still refuses
  at that door.

## What it does not do

Leaves pay in full, and refusals (45% of the measured price) are
`a-refusing-ask-runs-on-to-its-whole-budget-looking-for-a-verified-crossing`.
