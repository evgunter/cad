---
id: after-two-arcs-are-left-unread-over-a-box-a-search-spends-seconds-and-settles-nothing
kind: issue
title: Over a wide box, a circle's two halves left unread start a search that takes 8 seconds and settles nothing
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-27
pr: 11702
---

**What.** Where the walk of two edges of one loop refuses, `topo::census::curved::stands_open` asks
`geom_brep::curve_pair::beside::apart_past_ends` whether the two are at least apart past their shared ends. It halves both
spans until each piece is clear or its allowance is spent. Over a box wide enough that the walk refused, it can spend all of
that and still answer nothing, and the check refuses as it would have at once.

**Measured** on the leaf switch's deletion with main `073347959b` merged, at ε = 1e-9: a plate with one hole of radius
`0.25 ± 0.24` m and its extrude, driven with one leaf allowed. The leaf refuses after 8.5 s and 109,422 numeric decisions;
with the box at `± 0.235`, which certifies, it takes 0.6 s. Stopped in a debugger, the stack inside the finish was each time

    loop_self_meetings → meet_or_apart_unlogged → stands_open → apart_past_ends → past_ends → bisect
      → clear_of / point_clear → bisect → read_in_turn → the symbolic read

What the walk refused there was which way the hole's two arcs run, over a quotient of the radius by itself, and that is
gone (`which-way-two-arcs-of-one-circle-run-divides-a-boxed-radius-by-itself`). So this document no longer reaches the
search; any other pair that a wide box leaves unread still does.

**The question.** Whether, over a box, this search can clear a pair at a width where the walk refused it. If it can not, the
leaf should refuse at once and split, which is what settles it: the halves of the box above took 1 s between them.

## A second document reaches it, and runs out of memory (2026-12-25)

An L with its inner corner rounded, cut in half by a block, on main `764aeb671d5` with PR 11227, ε 1e-9: the sketch goes
(0, 0), (2, 0), (2, 1), then a fillet of radius 0.2 into the wall `x = 1 + s` up to `y = 2`, and back by (0, 2). It is
extruded by 1, and a block 0.5 high under it is subtracted. `s` is boxed at ±1e-3 m and the drive may take 12 leaves. Every
`f64` build at five points of the box succeeds. The extrude alone certifies in one leaf, in 0.9 s.

In release, the subtract dies after 82 s at a peak of 8.5 GB, under a limit of 10.5 GB on the address space. The allocation
that fails is 2,717,909,008 bytes: **the drive's table of expression nodes growing** (`DriveMemo::record_node`). The stack:

    subtract → finish → tier3_local_checks → Arm::pair → apart_past_ends → past_ends
      → bisect → bisect → Piece::clear_of → read_in_turn → a new node of the expression

So what is held is not a form of the symbolic tier's but the search's own arithmetic: each piece writes its points as new
expressions, and the table keeps every one for the drive. A limit on time alone would not cure that. Which pair of edges it
is, and what their walk left unread, has not been looked for.

The harness is `probe/cut-sketches` at `990777450902bba50347b40bb042bb42bfa0d23c` (never merge):
`1e-3 then=cut "only=L, inner corner round, wall"`.

## The second document, traced (2026-12-26)

The pair is a line of the cut face and the fillet's arc that touches it at their shared vertex. Two defects, a row each:
- the walk refuses it for want of a number for a quarter turn:
  `an-angle-a-quarter-turn-from-its-seam-is-no-number-to-the-symbolic-tier-so-a-tangent-arcs-start-stays-as-wide-as-the-box`;
- the search then cuts one piece over and over:
  `a-search-past-a-shared-end-cuts-one-piece-thousands-of-times-over-a-box`.

**The question above has its answer**: the search does clear pairs at widths where the walk refused them.

## Read 2026-12-26 (nothing run)

**What bounds the search.** `past_ends` (`crates/geom-brep/src/curve_pair/beside.rs`) runs on
`geom_core::bisect::bisect`, a budget of 4096 pieces (`PIECE_BUDGET`) for each walk. `apart_past_ends` runs
`past_ends` twice, `a` against `b` and then `b` against `a`, the second only where the first answers. Each visit
calls `clear_of`, and then `point_clear` at the `SPLITS` until one is clear; the stacks above show a `bisect`
under those too. That inner walk calls `bisect` as well, so it has a fresh budget for each call: nothing caps the
readings of one pair but the outer count times the inner.

**What is already refused at once.** An end that is not shared and does not read clear ends the search before
any halving (`bare`). A piece with one shared end that neither cuts nor keeps a side, or with two, stops it. So the
pieces that spend the budget are those that are cut: at a clear point, or, with no shared end, at the middle
until their reach is down to a quarter of `SPARE` escalations.

**Next step:** one `Budget` passed through both levels (`bisect_within` takes one) would bound time and
expression nodes together. Whether a wide box can be cleared at all stays unanswered.

**Against the measurements** (2026-12-26, main `f53f2eb43b`). It was the outer walk that ran on: more than 2,700 pieces, all but some
forty the same piece cut again, with inner walks of about 17 and 34 pieces. Plain shares and the floor on every cut end it at 111 outer
pieces at most, so no budget is reached, and one budget for both levels is no part of the cure. A search that shows a pair apart
reads 2,400 to 2,700 pieces over both levels. A wide box can be cleared: a moving radius at ±1e-4 and ±3e-4, a moving wall on `[-1e-3, -5e-4]`.

## A document that reaches it, and a draft that does not hold (2026-12-25)

**The document.** The L `(0,0) (2,0) (2,1) (1,1) (1,2) (0,2)`, its inner corner
filleted with radius `0.2 + s`, extruded 1 m, its lower half cut off by a slab,
over `s = 0 ± 1e-3`. The walk refuses `geom_brep::EdgePairPose::LevelArc`, the
search starts, and the leaf refuses by the same name when it ends.

| one box, whole | time | memory |
|---|---|---|
| main at b523ed19dc, with PR 11263's stack | 55 s | 6.0 GB at its peak |
| the draft on it, 430f54d90c on `boxfinish/a-search-over-a-wide-box-stops`, on an older main | 37 s | 3.6 GB or more, sampled every 10 s |

**Why the draft does not hold.**

- It puts one budget of 65,536 pieces on the whole search. That bounds the
  count of the readings and not their price: each interns symbolic nodes, which
  stay for the session. By division that is some 50 KB a piece, not measured.
- Its early stop does not reach the walk that spends. Four stacks of five stood
  in `clear_of`. The walk there can say that only the box is wide, and the outer
  walk asks it only whether the piece is clear, and halves on.

**The better cure**: do not start the search where the walk refused on something
that the box's width does not decide, as `LevelArc` here. Not tried.

## Closed (PR 11702)

The outer walk ends at its floor. The pair of the second document, on the walk alone, takes 0.3 to 0.5 s and at most 111 MB where it ran
out of 3 GB, and is left not shown apart. What can still take seconds is the inner walk, a point's clearance read in balls, which has its
own row: `a-points-clearance-past-a-shared-end-is-walked-in-balls-as-short-as-the-gap-along-the-whole-box`.
