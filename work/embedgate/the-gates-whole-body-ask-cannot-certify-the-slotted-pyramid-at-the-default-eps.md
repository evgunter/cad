---
id: the-gates-whole-body-ask-cannot-certify-the-slotted-pyramid-at-the-default-eps
kind: issue
title: The gate's whole-body ask cannot certify main's slotted pyramid at the default ε: first_order's 'stuck together, no lens' arm refuses its slot walls
status: review
opened: 2026-12-21
priority: P1
cost: M
---


## Finding

Main's slotted pyramid
(`topo clearance::vertex_alone_rows::a_pair_beside_a_vertex_two_faces_share_alone_is_never_offered_to_the_verifier`,
the apex `(0, 0, 1)` over `[−1, 3] × [−1, 1]` with a slot of half-width ten
bands cut in from `x = 3`) is a valid body. On the gate its finish is
refused by the at-rest gate's whole-body ask (`clearance::embedded_at_rest`,
asked from `validate::solid_embedding_finding`) at every ε but 1e-6. Main's
finish asks no embedding question, so main never meets this.

At the default ε and at 1e-9 the refusal is
`Uncertified { 3v1, 6v1, Vertex(9v1), Departure }`: the slot's two walls,
which share the apex alone, refused by `injective::first_order`'s "stuck
together, no lens" arm (`crates/topo/src/injective.rs`, the
`let Some(v) = lens(x, y, near, band) else` refusal), in about 1.4 s (local,
CI's build settings). At 1e-12 the walk reaches the depth floor first
(37.6 s); at 1e-6 the body finishes.

The question is why the departure arm cannot part the two walls at the
apex, where they open at about `2s / h` (twenty bands a unit), and whether
a lens or another arm should read them.

The row is pinned refused and never told it crosses, and is red at 1e-6
if the finish refuses there. It is in the slow set
(`.config/nextest.toml`). Found while tracing
`work/embedgate/a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it.md`.
It blocks the gate's landing, held by the landing census in
`work/embedgate/the-at-rest-gate-certifies-embedding.md` (PR 9689's
main-new list).

A second separator for two plane faces meeting at a vertex alone, the
carriers' bisector beside `wedges_apart`'s plane, is shelved on
`embedgate/carriers-bisector-shelved`: no body in hand needs it.

## Cause (2026-12-22)

The first reading above was wrong: the refused pair is not the slot's two
walls but the front lateral face (3v1, over the base edge from `(−1, −1)`
to `(3, −1)`) against the slot's end face (6v1), the needle
`(0.5, ±s, 0)` to the apex, about `1.8e-7` rad at the apex. A probe on
`first_order` and `sign_on` at the default ε (CI's build settings) read:

- Both faces are presented at every apex cell (never stuck); no piece pair
  is parted, so `first_order` splits, the walk reaches the depth floor, and
  the floor reads as `Uncertified { Departure }` at the shared cell.
- The needle's cone pieces are signed decidedly along both axes under every
  plane offered (sines `−0.32`, `−0.39`). What fails is `sign_on`'s corner
  test at the vertex (`Zero::Point`): the plane's value at the corner's
  image, read through the chart and back, spans `±1.35e-9` against
  `ε = 1e-9`, so it is never decided zero, at any depth.
- The width is the chart's in-plane axes'. `test_support_fixtures::plane`
  charts the needle along its first edge, its short base, a vector two
  bands long, so `u` and `v` carry its rounding over its length
  (`±5e-10`); the needle's normal reads its offset off the plane within
  `1e-15`. The round trip places the corner's end through both axes and
  maps it back through them.
- At f64 the same pyramid certifies
  (`vertex_alone_rows::two_faces_parting_shallowly_from_a_vertex_they_share_alone_are_certified`):
  the refusal was the interval lane's alone. The slot is ten bands at every
  leg, so the axes' width over ε goes as `1/ε²`: past ε at the default
  and 1e-9, far under it at 1e-6, far over it at 1e-12.

## Fix (2026-12-22)

`injective::plane_corner_value`: on a plane face, at a two-line corner whose
origin is the plain projection of its edge's end `L` (no pair-level reading
met it), a plane separator `n·(p − q)` is read at the corner's image as
`n·(L − q) − d·(n·n_f)`, `d = n_f·(L − origin)`. That is the round trip's
own value, the frame read once instead of twice, so no reading, arm or
concession changes (ruled local by the orchestrator). The needle's corner
then reads `±1e-15`, decided zero, and the pyramid is certified.

Rows: `a_corner_on_the_separator_is_zero_off_its_end_where_the_round_trip_is_not`
and `a_corner_off_the_separator_by_ten_eps_is_not_zero`
(`injective::presentation_rows`). The pyramid row asserts the finish
certifies at every ε above 1e-12; at 1e-12 the walk ends at the depth floor
and the row keeps it refused, never told it crosses (local, CI's build
settings: 2.8 / 50.1 / 2.4 / 0.4 s at the default, 1e-12, 1e-9, 1e-6).
