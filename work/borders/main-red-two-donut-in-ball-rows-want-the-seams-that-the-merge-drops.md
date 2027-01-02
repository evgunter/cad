---
id: main-red-two-donut-in-ball-rows-want-the-seams-that-the-merge-drops
kind: issue
title: Main red (slow set): The donut in the moved ball has 4 faces since PR 10527, and two slow rows ask for 7
status: closed
opened: 2026-12-25
closed: 2026-12-29
priority: P1
cost: E
branch: borders/donut-in-the-moved-ball
---


## Finding

Two rows of `crates/sweep/tests/germ_sphere_torus_placements.rs`, both in the
slow set, are red on main at the default ε since PR 10527 (`91b1e93a097`).
Both build the same body, a donut cut by a ball that stands across its seam
(`donut_in_the_moved_ball`).

| Tree | Faces | The two rows |
|---|---|---|
| `7d4c63bd2a3`, PR 10527's first parent | 7 | both pass, 401 s |
| `91b1e93a097`, PR 10527 merged | 4 | both red |
| `f4cb5aeb96d`, main at 12:29Z | 4 | both red |

- `the_donut_in_the_moved_ball_is_embedded_whole` stops at
  `assert_eq!(faces.len(), 7)`, before it asks whether the body is embedded.
- `a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded`
  stops at `assert!(lines.contains(&line))`. One torus face now runs across
  `u = 0`, and its `v` extent, stored as `[-1.5707963267963947, 1.5707963267972733]`,
  is read as `[-1.5707963267952705, 1.5707963267949738]`. Neither end is as
  stored, and neither is `±π/2`.

Four faces is what PR 10527 means to leave: a cut opened the donut's bands, so
their old seam is dropped. So the count is probably the row's to follow. **Two
things are not shown:**

- **Whether the body of four faces is still read as embedded.** Neither row
  comes to the question.
- **Why an extent is read at a number that is no line.** Several splines may
  now end at `v = ±π/2` on one face, each a little past it, with only the
  outermost read at the line. If so, the reader keeps the next one's
  overshoot, and that is a defect of the reader and not a stale count.

The second row was written for a spline that ends past the seam `u = 0`, and
no face ends there any more. Its case needs another body, or the row has
nothing to say of `u`.

## Reproduce

`cargo nextest run -p sweep --test all --profile ci --ignore-default-filter -E
'test(/the_donut_in_the_moved_ball|a_spline_ending_past_the_seam/)'`. The runs
above had the second derivation of held values in
`geom_core::k_stats::replay_or_derive` switched off in a scratch tree
(`the-check-behind-a-held-reading-makes-slow-boolean-rows-many-times-slower`);
the times without that are much longer.

## Done when

Both rows ask of the body as it is built today, the embedding included, and the
extent's two readings are explained or mended.

Found by SCALAR in PR 11080's slow runs. At ε 1e-6 the second row was red
before this for a reason of its own
(`main-red-the-spline-past-the-seam-row-holds-a-flat-slack-at-1e-6`).

## 2026-12-25: what the fewer spans change (SECT, `sect/fitted-spans`)

- **The number that is no line** is another spline of the face. The row that
  ends past the line is read up to it, and the next one, which stands a little
  past it too, is then the face's bound: 3.7e-13 off `π/2` on main.
- With a fitted section on fewer spans the first check fails by 4.8e-11 on one
  face's `v` at 1e-9. At 1e-6 no bound is read at a line on either axis, so the
  row stops at `past == [2, 2]` with `[0, 0]`, and not at its pinned text. Main
  does not stop at its pinned text at 1e-6 either.

So the row needs a body where a spline certainly ends past the line, whatever
the fit does (a planted carrier, as the unit row beside `past_line` has).

## Read 2026-12-26 (nothing run)

Question: why an extent is read at a number that is no line. `hulls_of`
(`crates/topo/src/clearance.rs`) asks `past_line` about a spline's end only at a
corner where exactly one of the two rows is `held` on that axis, that is, where
the neighbour is a coordinate line (`iso_of`). Where two rows meet and neither
is held on `v`, the loop goes on, and an overshoot past `±π/2` stays in the hull.

- Both `v` ends read are still past the line (about 8e-14 and 4e-13), so
  something other than the trimmed row is outermost there. That is likely a
  second spline whose corner was not asked, or whose piece left out was not
  decided to be at the vertex. Which of the two needs a print of the
  face's rows with `held`.
- With the seam `u = 0` gone, `assert_eq!(past, [2, 2])` in the second row is
  likely stale too: its two `u` bounds were the spline ends on that seam.
  The assert on `lines` stops the row before it gets there.
- The pin at 1e-6 in the same row matches on the printed extents, so it moves
  with any mend of the reader.

## 2026-12-28: the second row stops later, at ε 1e-9 too (EMBEDGATE)

At ε 1e-9 `a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded`
now stops at `crates/sweep/tests/germ_sphere_torus_placements.rs:583`,
`assert_eq!(past, [2, 2])`, with `[0, 0]`: no bound of a torus face is read at a
line, on `u` or on `v`. It is what SECT read at 1e-6 above. Two heads were run
and stop alike: main `82e48cc9ed`, and `2dd297381a`, PR 12037's head. The nightly
of 2026-12-28 at `2d867c8eb8` stopped before it, at :575, on `FaceKey(2v3)`'s `v`.

Between the two, PR 11224 (`2db5e2c2fe`, a fitted section on fewer spans) is the
likely cause, by what SECT says of it above. Not bisected.

**The torus faces' pairs go unasked meanwhile**: the row asks whether each is
embedded only after this assertion, so no change to the embedding question is
read against them.

## Closed (2026-12-29)

- **The body of four faces is embedded**, two faces of the donut and two of the
  ball: `Embedded` whole at 1e-9 on main's reader of 2026-12-25 (`96c18da9ffd`),
  and at 1e-9 and 1e-6 on main's of today (`1d9d98c7692`). Nothing wrong was
  shipped.
- **The number that is no line was one row's own end, and not a second
  spline's.** `clearance::past_line` was asked about every end, and read what is
  left of a projected row by the row's box, which is loose by the curve's bend.
  So it left out about 2e-5 m before the box cleared the line, which is not at
  the vertex, and the row kept its own end. It now reads the rest as the extent
  itself is read (`box_of`), and the bounds are the lines to the bit.
- **A second fault of the same reader**: a row past one line at both its ends
  was read up to it at neither. Each end is now asked of its own half of the row.
- The rows ask for four faces. The second asks that a face bounded by a line has
  the line itself as its bound, which does not follow whether the fit ends past
  the line or short of it, and takes a half donut for the line `u = 0`. The rows
  that certainly end past a line are the quick ones beside `past_line`.
- The pin at 1e-6 is gone, with
  `the-spline-past-the-seam-rows-flat-slack-is-red-at-1e-6`.
