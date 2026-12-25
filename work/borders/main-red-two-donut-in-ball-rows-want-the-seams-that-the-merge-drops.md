---
id: main-red-two-donut-in-ball-rows-want-the-seams-that-the-merge-drops
kind: issue
title: Main red (slow set): The donut in the moved ball has 4 faces since PR 10527, and two slow rows ask for 7
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: E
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

## Closed (2026-12-25)

- **The body of four faces is embedded**, on main's reader as well as on the
  mended one: two faces of the donut and two of the ball, `Embedded` whole at
  1e-9 (and, on the mended one, at 1e-6). Nothing wrong was shipped.
- **The odd number was the reader's**, and was not a second spline's overshoot.
  `clearance::past_line` read what is left of a projected row by the row's box,
  which is loose by the curve's bend. So it had to leave out about 2e-5 m before
  the box cleared the line, which is not at the vertex, and the row kept its own
  end. It now reads the rest as the extent itself is read (`box_of`), and the
  bounds are exactly `±π/2`.
- **A second fault of the same reader**: a row past one line at both its ends
  was read up to it at neither. Each end is now asked of its own half of the row.
- The rows ask for four faces, and the second takes a half donut for a spline
  that ends past `u = 0`, asking its extent alone: that body's embedding is
  refused for another reason
  (`a-half-donut-cut-by-a-ball-is-refused-on-departure-at-its-section`).
