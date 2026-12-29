---
id: four-sweep-slow-rows-are-red-at-f80a820d87-with-no-row
kind: issue
title: Two sweep slow rows are red at f80a820d87: the sliver family, and the pinched face's tessellation
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

Found by EMBED's section-run lane while it compared PR 9827's slow set
with its base. All of `sweep`, fast and slow, ran in a cloud session at
opt level 1 and the default ε. These four are red on the base,
`f80a820d87` (2026-12-22), and on the PR's head with the same text, so
they are main's. A search of `work/` found no open row that holds any of
them as a red. They were not run on the hosted runners, so say first
whether each is red there.

- `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`:
  "the rim's vertex beyond B's cap, 30000 zeros off" builds in all six
  cells, where two are pinned `ArcTangent`.
  `tang/a-seam-near-a-node-on-a-rim-refuses-by-sweep-order` describes the
  pinned refusals, not this red.
- `review_4831_probes::p10_the_sliver_family`: at `h = 1e-4`, A ∪ B is
  answered where `Refuses(Escalated)` is pinned.
- `pinch_faces_tessellate::a_face_through_two_vertices_on_one_point_tessellates`:
  "Lbot cyl fib4 psi=0.9 seam cp S" refuses with
  `Triangulation { face: 7v5 }`.
  `platform-dependent-test-pins-from-std-transcendentals-in-fixtures`
  names this case and says it passes.
- `a_plane_through_a_pole_cuts_a_cap::a_plane_through_the_pole_cuts_each_hemisphere_at_its_cap`:
  it refuses still, on `props_sphere_loop_turn` where the row pins
  `props_sphere_loop_cusp`.
  `nearpoint/a-sphere-face-with-a-zero-angle-corner-refuses-its-measure`
  covers the refusal and not the changed name.

## Reproduce

```
cargo nextest run --profile ci -p sweep --ignore-default-filter \
  -E 'test(a_rim_near_a_node_answers_alike_in_either_operand_order) | test(p10_the_sliver_family) | test(a_face_through_two_vertices_on_one_point_tessellates) | test(a_plane_through_the_pole_cuts_each_hemisphere_at_its_cap)'
```

2026-12-24 (tracker clean-up): two rows are left, `p10_the_sliver_family` and `a_face_through_two_vertices_on_one_point_tessellates`. The rim near a node is ONEROUND's `main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446`, and the hemisphere is `main-red-the-hemisphere-cut-through-its-pole-refuses-on-the-turn-where-the-row-pins-the-cusp`.

## 2026-12-24: the sliver family is re-aimed

On main `e9cd8c59b6`, at ε 1e-6, 1e-9, 1e-12 and 1.37e-12, every cell of
`p10_the_sliver_family` that extrudes builds at the right volume and tier 3
clean, `A ∖ B` at tier 3′, but for `h = 1e-5` at ε 1e-6, which is `Kε` and
refuses `Escalated` in all six. The admission floor's branch reads the same
at 1.37e-12, in all 42 cells. So the sagitta window (`h = 1e-4` at 1e-9,
`3e-6` at 1e-12) and the list of `h` with unrecorded seams were stale, and
both pins are out of the row. The rows they cited have the readings:
`work/germ/a-glued-tangencys-bisector-reads-its-curving-at-its-sectors-short-arm.md`
and `work/heldrecords/a-sliver-disc-less-a-tangent-bore-leaves-its-two-seam-lines-unrecorded.md`.
One test is left here, `a_face_through_two_vertices_on_one_point_tessellates`.

## 2026-12-29: the rim near a node is red again, at another pose

`bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order` is
red on main `9d6cc2903a` at ε 1e-9, in a tree whose one change logs a
question at each finish and refuses nothing:

```
RimVertexBeyond, 100000 zeros off: every operation and order answers alike:
[Built, Built, Built, Built, Refused(ResultInvalid), Built]
```

The fifth cell is `A ∖ B`. The note of 2026-12-24 above hands this test to
ONEROUND's
`main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446`,
which is closed. The first red here was at the same `RimVertexBeyond`, 30,000
zeros off, where all six built. What `ResultInvalid` holds was not read, nor
which change brought it. So two tests are left here, this one and
`a_face_through_two_vertices_on_one_point_tessellates`.
