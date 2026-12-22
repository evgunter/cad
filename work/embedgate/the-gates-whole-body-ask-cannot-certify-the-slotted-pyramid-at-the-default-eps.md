---
id: the-gates-whole-body-ask-cannot-certify-the-slotted-pyramid-at-the-default-eps
kind: issue
title: The gate's whole-body ask cannot certify main's slotted pyramid at the default ε: first_order's 'stuck together, no lens' arm refuses its slot walls
status: dispatched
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
