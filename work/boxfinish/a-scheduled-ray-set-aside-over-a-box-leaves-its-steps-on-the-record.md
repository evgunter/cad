---
id: a-scheduled-ray-set-aside-over-a-box-leaves-its-steps-on-the-record
kind: issue
title: A scheduled point-in-solid ray set aside over a box leaves its decided steps on the record, so the lanes compare out of step
status: closed
opened: 2026-12-22
priority: P1
cost: M
branch: boxfinish/solid-rays-record-alike
refs: [the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door, delete-the-box-scalar-sweep-leaf-switch]
pr: 9850
closed: 2026-12-23
---

Blocks `delete-the-box-scalar-sweep-leaf-switch`: with the switch gone,
every union's census runs in both lanes of a drive, and `heat_sink`
with its variable #24 (0.125) over ±ε/16 goes from one certified leaf
to `FlipCrossing`.

## Traced (2026-12-23)

`topo::ray_walk::walk` tries a point's scheduled rays in turn, a
`climb(Answering::Any, …)`. A ray that ends undecided is kept, the next
one answers, and the kept ray's run is spliced superseded: its
escalation leaves the node and its decided steps stay.

- **No extra face.** Both lanes read one solid, one point and the same
  six planes in one order. `f64` answers on the first ray, `(1, 0, 0)`.
  The box reads that ray's `bool_point_in_solid_denom` on the third
  plane undecided, sets the ray aside and answers on `(0, 1, 0)`.
- The margin is `d · n̂` levered by the selection's reach. The variable
  is one corner's `y`, so the wall it ends tilts by up to
  `(ε/16)/0.1875 = ε/3`, and over a reach of about 3 m that is
  ±1.018 ε, past the ε zero band.
- **The flip compares two questions.** At the parting `f64` reads the
  fourth plane on the first ray (Positive) and the box the second plane
  on the second ray (Zero). The answers agree, `Out`.
- **A tighter enclosure is no cure.** The fin alone, at `f64`: from
  ε/14 the members at the box's two ends set the ray aside too, and
  their records part from the nominal's, with the same answer.

Reader-level, on main's tree without the deletion: the fin placed
against `(3, 1, 0.25)` over ±ε/16 at `Interval` records 51 steps where
`f64` records 49, first differing at 12.

## The same driver under another reader

`heat_sink_fins` with all 11 variables over ±ε/16, on the deletion's
tree, refuses `FlipCrossing` at the union's census on
`point_in_loop_arm`: `point_in_loop`'s rays go through the same `walk`,
and the box leaves the second ray's arm undecided where `f64` reads it
Zero. Main refuses it as well (measured by the deletion's lane).

## The fix

`ray_walk::walk` reads its rays through the reader door
(`geom_core::k_stats::read_in_turn`), under a question each of its
readers names, so the record holds the point's side once (PR 9850).
Cured with it: the two documents above, the round gap's bore (±1e-8,
±1e-6) and `blocks_on_one_floor`'s first eight variables at 1e-4, each
measured on a scratch merge with the deletion.

Left: the boundary pre-passes (`ray_walk::on_boundary`,
`solid_contain::point_in_faces`) are ladders of the same form, held by
`a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node`;
no parting of theirs is measured.

## Closed

PR 9850. A point's rays are attempts of the reader door, so the record
holds the point's side and nothing of a ray. What is left of the ladders
around them is on ATTEMPTS' rows, `profile`'s own ray walk among them.
