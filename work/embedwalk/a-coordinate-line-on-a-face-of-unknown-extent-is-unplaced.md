---
id: a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced
kind: issue
title: A coordinate line on the periodic axis of a face whose outer loop has a curved row has no sheet, so departure across it refuses at depth 0
status: open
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
(`work/embedchart/the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric.md`).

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

## 2026-12-17: the twelve fat-bar asks traced to `extent_of`'s whole-turn guard (from `embedchart/torus-seam`)

Main `ea522803a2`, census door on `embedchart/torus-seam-measure`
(dev opt-level 1). The 12 asks of the 2026-12-05 section are the seamed
fat torus's two faces across its inner equator `v = π` (`2v5`/`5v3`
across `3v1`, `8v5`/`17v3` across `30v3`): both faces `Structural(Edge)`
at `Unplaced::NoSheet`, `Boundary::extent` `None` with `closes = true`.

- **Why `None`.** The outer loop closes in the chart through the
  meridian seam, so its hull spans a turn of `u` on the seam's two iso
  rows (`u = 0`, `u = 2π`). It also holds the bar's cut curves,
  box-read rows each under `0.11` wide in `u` (`0.32` on B5′).
  `extent_of` drops a hull that wraps whenever any row is wide
  (`wide && injective::wraps(periodic, unmet)`), so `v`'s bound
  (`[0, π]`, `[π, 2π]`) is lost with `u`'s. The curve is not what loses
  the extent here; the guard's reach is.
- **Probe** (`TMP_EXT`, `extent_of` only): `wide` narrowed to a wide
  row whose own hull spans a turn of a periodic axis (`wraps` of that
  row alone; a row whose own hull does not certify counts as spanning).
  A helix a turn long still gives no extent. The fat bar goes from 253
  `Embedded` / 12 refused to 265 / 0.
- **Why the narrowing reads sound** (BY-INSPECTION, not proved here). A
  row's box is a hull of its continuous lift, and an end-read row moves
  monotonically between its ends. A row narrower than a turn on an axis
  cannot wind it, and a hull that wraps then wraps on rows read exactly.
  `face_extent` leaves a whole-turn periodic axis free (a superset),
  and `injective.rs` is the one reader of `Boundary::extent`.
- **Not checked.** Several rows, each under a turn, that wind together
  in a loop that does not close: the hull is then taken, and
  `face_extent` leaves both periodic axes free (`closes = false`).
  Today such a face reads `Unknown` instead.
- **The probe elsewhere** (same build, both measured locally, dev
  opt-level 1). `topo` lib, `--profile ci`, probe on: 4155 passed, 0
  failed. The 2026-12-15 section's gate-landing witness
  (`a_notch_above_the_ball_on_a_torus_answers_typed_or_at_its_closed_form`).
  Probe off: 5 solids `Refused(Budget { Pairs })` on `3v1 × 4v1` before
  a 280 s cap. Probe on: it passes in 75 s, every census ask
  `Embedded` (228, none refused). Not run: the tour walk, the rest of
  the census, other eps rows.

EMBEDCHART's
`two-torus-faces-across-a-seam-in-the-seamed-fat-torus-are-both-unpresented-at-the-seam`
is parked on this row.
