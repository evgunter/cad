---
id: an-edges-inside-read-against-the-box-is-written-twice
kind: issue
title: An edge's inside read against the session box is written twice (geom-brep's edge_points_reach, topo's edge_walls), a third reading sits in points_reach_in_session_box, and the scalar is the walls' fold without saying so
status: open
opened: 2026-12-12
priority: P2
cost: M
---


**Found by** the delta read of PR 7272's merge of main (2026-12-11:
S1, S4, S5, S6, n6, with S2 and S7 as notes below), where OFFER's
per-wall box finding met this unit's certification ask.

**The duplication.** An edge's inside read against the session box (the
points known to lie on it, read toward the box's faces) has two homes:

- `geom_brep::session_box::edge_points_reach`
  (`crates/geom-brep/src/session_box.rs`): six closures (`p.x`, `-p.x`,
  …) over `edge_coordinate_along_below`, folded to one largest
  `|coordinate|`, the two ends folded in, each non-finite point dropped
  before the fold (`geom_core::is_finite_length`). Its one caller is
  certification's ask (`edge_in_box`).
- `topo::session_box`'s `edge_walls` (`crates/topo/src/session_box.rs`):
  `BoxWall::ALL.map(along)` over the same reader, kept per wall, no ends
  (the vertices are read as the body's), no non-finite filter.

A third reading sits in `topo::session_box::points_reach_in_session_box`
(a NaN coordinate read as `+∞`, past both faces of its axis). "A finite
reading" has two spellings: `BoxReach::reads_finite` (`is_bounded`) and
`geom_core::is_finite_length`. `region_in_box`'s doc spends eight lines
reconciling the two sites' non-finite rules.

**Where they already differ (n6, main's behaviour, unchanged by PR 7272):**
a non-finite point beside a far end leaves by different arms: the ask
drops the point and refuses past the box by the end, while the
finished-body fold's walls read the non-finite value, `reads_finite`
fails, and the cover's refusal stands.

**What a fix reads.** The scalar is the fold of the walls (the largest
of the six), and the code does not say so. One reading of an edge's
points toward each wall, in geom-brep beside `region_in_box`, with the
scalar ask its fold, and one rule for a non-finite point, would leave
one home.

**Notes (S2, S7).**
- `BoxRefusal<U, P>`'s field `margin: P` is documented "metres
  (negative)", while topo's `P` is `PastWalls` (the faces with a margin
  each).
- `crates/sweep/tests/common/mod.rs` `refused_by_the_session_box`
  accepts any margin in `[want − 1e-9·reach, 0)` for an edge's
  certification, so a refusal of the wrong edge 1 µm past the box passes
  it (the first review's S9 kept this: which edge the box refuses first
  depends on the op's build order).
