---
id: sphere-and-spindle-faces-read-the-one-chart-window
kind: unit
title: A sphere's and a spindle's face cover read the one periodic chart window, as the torus arm does
status: closed
opened: 2026-12-23
priority: P1
cost: H
branch: boxes/one-chart-window
pr: 10081
closed: 2026-12-23
---


## The question

`cover.rs` `bounded_chart_window` is documented as the one door for every
carrier with a periodic chart window, and its channels
(`ChartChannels::of`) name the ring torus, the spindle, the cylinder and
the sphere. The embedding walk reads all four through it. `face_cover_in`
reads it for the ring torus alone:

- its **spindle** arm reads no window and covers the whole tube;
- its **sphere** arm reads a second window of its own, `sphere_window`,
  through the boolean's `sphere_chart_trim` and the material sign. That
  reading gives up on every loop that is no rectangle of rims and
  meridians.

## Final state

- Every periodic arm of the face cover starts from the one window.
- `sphere_window` goes if the one window covers what it reads. Where it
  does not (a cap or a zone whose loop winds, a ring, a rim near a pole, a
  wedge through both poles, whose `u` the one window takes as a whole
  turn), extend the one window by an argument, or keep the narrowest second
  reading and say why at the site. No face that reads a window today may
  read a looser cover without that being named in the PR.
- The one window's sphere reading carries a pole flag and a cap outset.
  Its docs make them part of what "holds the face" means, so a cover that
  drops either is unsound.
- Faces whose boundary holds a chart image that is not harmonic (a circle
  tilted to a sphere's poles, a spiric section) read no window because
  `bounded_side_loops` cannot enclose the loop's area over it. Bounding
  such an image is in scope if it falls out; otherwise leave the rows that
  hold it.

## Soundness

Some 25 readers take this cover, and pruning readers grant on it: a cover
that misses a point of its face is a silent wrong answer. Rows sample
faces of every shape above, in turned poses and in both senses, and hold
every sample in the cover.

## Carries

`sphere-operand-box-is-the-whole-ball` (its reflex loop, near-pole rim and
short strut), `a-spindle-faces-cover-is-its-whole-tube`,
`sphere-window-borrows-the-material-sign-for-a-chart-walk-question`. Bears
on `the-face-covers-sphere-arm-reads-the-booleans-chart-trim-and-face-placement`
(the trim half of its pin),
`sphere-window-falls-back-to-the-ball-leaving-its-escalations-on-the-log`,
`sphere-window-re-reads-the-loop-on-every-reach`, and EMBED's
`a-carrier-over-a-chart-window-has-two-homes`.
