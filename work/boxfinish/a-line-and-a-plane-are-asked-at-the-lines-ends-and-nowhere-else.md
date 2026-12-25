---
id: a-line-and-a-plane-are-asked-at-the-lines-ends-and-nowhere-else
kind: unit
title: A line and a plane are asked at the line's two ends and nowhere else
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: M
refs: [10346]
---

PR 10346 asks whether a line lies on a plane at the line's two ends, first
and for *within* alone (`crates/geom-brep/src/within_band.rs`,
`line_ends_lie`). Where an end does not pass, limb 2 still asks the same
question (`crates/geom-brep/src/edge_nurbs.rs`, `limb2` and
`measured_ends`). That is two implementations of one question.

## The end state

*Within*, *off*, the gap and the stall are all read at the ends. The stall
says what is wrong in its own words, that the end's own enclosure is this
wide. Today it reports the bound, stop and extent of limb 2's halving, which
says nothing about a line.

## First

- **Count every *within* for a line and a plane that comes from a stage
  after the first**, at `f64` and over boxes. Over boxes limb 2's free
  parameter gave none in 229,579 questions (PR 10346). At `f64` it is not
  counted. At `Interval`, 17 lines of 9,812 that stage 1 did not certify were
  certified after it: 4 by `measured_ends` and 13 by the composite (PR
  10346's review). This unit takes both away.
- **Read an end's height by one formula in both arms**: `(q - o).n +
  (d.n)t`, for the line `q + d t` and the plane through `o`, in
  certification arithmetic. `line_ends_lie` reads an enclosure scalar so.
  `line_plane_end`, a point scalar's arm, forms `q + d t` first and rounds at
  the size of the coordinates (DESIGN `[simple.conditioned]`).
  - Of 4,000 lines on their planes a case, inside the session box,
    `Interval` read within and `f64` did not: 80 at eps 1e-12 with 1 km
    lines at 1 km, 776 at 2e-13 with 1 m lines at 1 km, none at 1e-9. Never
    the other way round, so it costs a refusal and never a false answer
    (PR 10346's review).
  - So at 1e-12 and 1 km `f64` can refuse a line that a box certifies. A
    caller that absorbs the refusal and goes on would log an escalation at
    `f64` and one `Within` over the box. No such caller is known.
  - `a_line_across_the_box_between_planes_refuses_as_the_kernel_limit`
    (`crates/geom-brep/tests/closed_form_limb2.rs`) may move.

## Which end speaks first

A terminal end should speak before one that can be divided. Over a box where
a line starts within 1.5 eps and ends 2.5 to 5.5 eps off, the far end is in
the gap at every member. The first end straddles eps and speaks first, so the
drive divides the pieces that hold it down to its depth limit and refuses on
its budget, where the far end's gap is the cause. Bisecting the height's
range, that is 31 replays at depth 8 and 63 at depth 16, where it was 1. No
answer is wrong (PR 10346's re-read).

## What it takes away

- **The height of a line over a plane is spelled three ways in two files**,
  `line_ends_lie`, `line_plane_end` and `implicit_residual` along the line,
  and a fourth in the pose's `plane_line` (`curve_face/pose.rs`).
- **`measured_ends`' arm where both ends pass** cannot be reached at `f64`
  through the reader any more.
- **The certified ends are computed and thrown away** for a line and a plane
  whose enclosure passes in limb 2.
- **No row holds the lever**, the length of the plane's normal that a point
  scalar's end is divided by. It is 1 to rounding, and dropping it passes
  every test.

It changes the words and the payload of a refusal, and rows pin those
(`crates/geom-brep/tests/closed_form_limb2.rs`).

## Closed (2026-12-24)

Built as above, but for the formula. `within_band.rs`, `line_on_plane`, reads
*within*, *off*, the gap and the stall at the ends, and a line and a plane
reach no stage of limb 2.

- **The formula is two, met** (`line_height`). `(q - o).n + (d.n)t` is not
  always the tighter: it stalled on 5 questions at eps 1e-12 where
  `((q - o) + d t).n` answers, and that one stalls where the span's end
  moves, or lies a kilometre off. By subdistributivity each is the tighter
  where the factor it meets once is the one that moves.
- **The count.** Over the four `ci` suites at eps 1e-9 (1.77 million
  questions), and geom-brep's and topo's at 1e-12, the ends lose no *within*
  but on lines standing exactly eps off: 25 at 1e-9, in two rows that expect
  a refusal.
- **The lever** is gone with `line_plane_end`: a frame's axis is unit by
  construction, so the height is the distance to rounding.
- **Left: the pose's `plane_line`**, which asks which class the pair is in and
  not whether the line lies. It still rounds at the size of the coordinates
  (`work/germ/plane-line-reads-its-offset-at-a-point-formed-far-along-the-line.md`).
