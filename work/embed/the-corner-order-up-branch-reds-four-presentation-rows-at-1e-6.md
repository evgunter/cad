---
id: the-corner-order-up-branch-reds-four-presentation-rows-at-1e-6
kind: issue
title: embed/corner-order-up reds four injective presentation rows at eps 1e-6 (three acute-corner rows at θ 1e-7; the short next conic's circle is not read alone)
status: closed
priority: P1
cost: M
opened: 2026-12-12
closed: 2026-12-14
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/horn-one-end` (2026-12-12) on
PR 9069's gate. That PR is stacked on `embed/corner-order-up`, and its
`test (kernel)` job runs `crates/topo/src/injective.rs`'s slow rows at
the 1e-6 row because the diff edits that file. Four rows fail. They fail
the same way, run alone locally with `CAD_TOLERANCE_EPS=1e-6`, on the
base's own `injective.rs` (`42d8d1c18d`). At the default ε all four pass.

- `injective::presentation_rows::an_acute_corner_on_a_shared_rim_reads_apart_down_to_the_band`:
  "θ 1e-7, shared rim 0, mirrored false, sense true: a corner in band
  refuses at its vertex", left `Local`, right `Structural`.
- `injective::presentation_rows::an_acute_corners_ray_off_a_shared_vertex_is_read_off_its_edges`:
  "θ 1e-7, mirrored false, sense true".
- `injective::presentation_rows::an_acute_sectors_pieces_are_bounded_by_the_cells_projections`:
  "θ 1e-7".

  These three acute-corner rows are on main too. Whether main reds them
  at 1e-6 was not checked.
- `injective::presentation_rows::a_short_next_conic_is_read_leaving_by_its_rises_sign`:
  "the circle is read alone beside the short ellipse". The row is the
  branch's own (`e17d80e69a`).

CI runs a file's slow rows at the eps rows only on a PR that edits the
file. So the branch shows no red until a PR edits `injective.rs` or it
lands. Then the nightly reds it.

## What a fix needs

Read each row at 1e-6 against the base's change. Does the order-two
reading's depth (`order_two::depth_within`), or the band it is read at,
move the verdict? Or is the row's expectation ε-bound, so that it needs
its own pin?

## Closed

EMBED's unit landed on main as PR 9110 (`d1d65ecfa3`). On
`embedcorner/horn-one-end` with main merged in, `injective::`, `tied_vertex` and
`tier3` pass 746/746 at `CAD_TOLERANCE_EPS=1e-6`, these four rows among
them.
