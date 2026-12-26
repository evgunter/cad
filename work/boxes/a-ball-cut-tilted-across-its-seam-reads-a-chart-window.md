---
id: a-ball-cut-tilted-across-its-seam-reads-a-chart-window
kind: unit
title: A sphere face whose loop runs a circle tilted to the chart, across the ball's seam, reads a chart window and not the whole ball
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P1
cost: H
branch: boxes/tilted-circle
pr: 10437
---


## The question

A sphere's face reads its chart window off its stored rows
(`cover::bounded_chart_window`). A ball cut by a plane tilted to its poles,
or standing beside them, still covers its whole ball, and it is the common
cut. Its loop runs the ball's seam as a strut and a tilted arc between, so
it closes in the chart, and which side of it the face is on is read off the
loop's signed area. `cover::step_corners` answers for straight and harmonic
images alone, and a circle tilted to the poles is stored as a projected one
(`Pcurve::Projected`), so `cover::signed_area` gives up.

## The rule

The side of a loop is read for every image kind that a sphere's face
stores. It is one reading: `cover::signed_area`, extended.

- **The slack is owed an argument, and the box alone is not one.** The area
  between a piece of a curve and its chord is at most the piece's box only
  where the piece does not wind or double back inside it. Two leads:
  - a piece on which one channel is shown monotone is a graph over it, as
    its chord is, and the area between two graphs in one box is at most
    the box's;
  - otherwise `curved_piece_slack`'s bound, the box's width times the other
    channel's variation, wants a rate bound of the image over the piece.
- **Near a pole** a tilted circle's azimuth turns fast. A piece whose bound
  is wide costs only the side: the sum then does not decide, and the face
  keeps its ball. Halving such a piece is allowed where the halving ends.
- **An undecided side keeps the ball**, as now. No side is guessed.
- **What follows from the side is already built**: the rectangle with its
  caps, or the latitudes. If the loop's own box does not hold the face
  there (the strut's two passes, a pole on the arc), say so and stop.
- If a better reading of the side turns up (`sphere_region` reads it in
  space, with no chart), weigh it against this one in the PR. Two readings
  of one side are not wanted:
  `which-side-or-pole-a-face-holds-has-several-readers`.

## Out of the unit

The seamless tilted rim, whose zone is loose by some 0.02 of the radius.
Take it if the same bound gives it for nothing.

## Soundness

Some 25 readers take a face's cover, and pruning readers grant on it, so a
cover that misses a point of its face is a silent wrong answer.

- Rows: balls cut by planes over tilts and offsets, both sides of each cut,
  with the pole inside, outside, and within a few ε of the circle; two
  cuts on one ball; at `f64` and `Interval`; in turned poses. Every sample
  that the containment door places on the face lies in its cover.
- Each half of the argument has a row that goes red without it: the slack
  dropped, the sense ignored, the monotone reading taken where it fails.
- Compare booleans on two trees over random poses of balls and bricks:
  nothing that built refuses, and every newly built outcome is checked.
  PR 10081's body has the shape of the table.

## Review

Dual, a concurrent pair, FULL.

## Carries

`sphere-operand-box-is-the-whole-ball`, which this closes.

## Closed (2026-12-24): PR 10437

The side is read off every image kind but a net's, by chords and a bound on
the area between each stretch and its chord (`cover/stretches.rs`). What
still covers its ball is filed:
`a-sphere-face-whose-circle-passes-through-a-pole-covers-its-ball`,
`a-face-bounded-by-a-nets-image-covers-its-whole-carrier` and
`a-face-a-few-ten-thousandths-wide-covers-its-ball`.
