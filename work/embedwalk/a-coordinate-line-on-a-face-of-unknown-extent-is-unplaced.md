---
id: a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced
kind: issue
title: A coordinate line on the periodic axis of a face whose outer loop has a curved row has no sheet, so departure across it refuses at depth 0
status: closed
closed: 2026-12-23
opened: 2026-10-29
priority: P2
cost: M
---

## Finding

From CURVEDEP's sweep (`departure-presents-no-curved-shared-edge`).

`present_chart` places a coordinate line held on a periodic axis on the face's sheet (`placed`), and the sheet comes from the face's extent (`sheets`).
- `Boundary::extent` is `None` whenever a row of the outer loop is not a monotone coordinate line (`clearance.rs`, `extent_of`). Every face whose outer loop holds a curved edge is one.
- On such a face `placed` answers `None` for a line of constant azimuth, and `present_chart` returns `Unpresented::Structural` (`crates/topo/src/injective.rs`, `present_chart`'s "A line on a periodic axis whose sheet is unknown has no place").

So departure across a ruling of such a face refuses at depth 0. One example is a cylinder band cut off by an oblique plane between two rulings, the shape `fillet_h7_transverse_cap` builds by its own description (read from the code, not run here): its ellipse row leaves the extent unknown.

## What a fix needs

The curved presentation reads its curve on the chart's cover, every lift by whole turns, and asks that exactly one lift reach the cell. The same reading places a coordinate line with no sheet: take every lift of the line that meets the cell and require one.

- 2026-11-02 — moved from CLEARTAIL to CLEAR when CLEARTAIL merged back into CLEAR (the budget rule now counts P0/P1 only); id and body unchanged.

## 2026-12-05: twelve torus × torus asks on the fat corner bar

Measured by `embedchart/torus-wedge` (census door on
`embedchart/torus-wedge-measure`, dev opt-level 1, main with that
branch merged):
`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`
refuses 12 asks `Uncertified { Departure }` at depth 10 on a pair of
torus faces sharing an edge, both faces `Structural` on that edge at
`present_chart_in`'s `Unplaced::NoSheet` return (8 across one edge, 4
across another). This row's shape on a torus, at depth 10 rather than 0;
why it is reached that deep is not traced. The wedge fix (PR 8302)
does not move them.


## 2026-12-15: a gate-landing blocker (from `embedchart/spiric-exit`, PR 9422)

This row's shape is now an **EMBEDGATE gate-landing blocker**. The
witness is
`sweep::all a_coaxial_kiss_along_a_circle::a_notch_above_the_ball_on_a_torus_answers_typed_or_at_its_closed_form`.
It shows only once PR 9422's `Form::Cap` lands. Before that, the same
fixture refuses earlier, on its plane cap against the torus
(`work/embedchart/the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric.md`, closed).

Measured on main + `embedgate/gate` + PR 9422 (dev, local). The
fixture's cut (`less`, the torus `(2, ½)` less the notch box) refuses
`EmbeddingUncertified { Budget { Pairs { max_cell_pairs: 65536 } }, a: 3v1, b: 4v1 }`
in about 200 s, against 15 s for the earlier refusal.

- **The pair.** `3v1 × 4v1` is torus against torus, the torus's two
  faces across the two closed parallels they share (edges `3v1`, `4v1`).
- **Where the budget goes.** Of the run's 36.9k `first_order` calls,
  36.6k are this pair, every one `Split`.
- **Why it never resolves.** `3v1` is `Structural(Edge)` on those
  parallels at `present_chart_in`'s `Unplaced::NoSheet`. The notch's
  spiric rows leave the face's extent unknown, so its parallels have no
  sheet. With the partner presented, nothing types the pair stuck, so it
  splits until the query's budget runs out rather than refusing at once.

**Reproducer.** Main `c220d095d1` merged with `embedgate/gate`
`0d02075ee8` and `embedchart/spiric-exit` `fe55bce926` (whose
`Form::Cap` code is PR 9422's as merged), then run
`cargo nextest run -p sweep --test all -E 'test(a_notch_above_the_ball_on_a_torus_answers_typed_or_at_its_closed_form)'`.

## Closed (2026-12-23, `embedgate/torus-extent`)

What was left after PR 9555 was a row that spans a whole turn by its own
hull (an oval round a torus's tube, a section that goes once round an axis).
That guard is deleted, so a curved row costs a face its extent nowhere: it is
unknown only where the loop has no lift, or a row's box or end does not
certify. Two witnesses: `one-face-torus-cut-refuses-across-its-meridian`
(the oval winds `v`), and the donut cut 3 degrees off square to its axis (the
section winds `u`), whose two torus faces across the parallel at the bottom of
the tube read `Refused { Departure }` before and `Embedded` after, asked alone.
