# EMBEDCHART — design problem: a clip's edge end read a rounding past the cover at Interval

**You are a designer.** Read `docs/prompts/designer.md` in full first.
It binds you, including its report format (`## For Ev`, `## For the
orchestrator`, ≤150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md` (certification, intervals, the pcurve/chart model);
- `work/embedchart/program.md`;
- `crates/topo/src/injective.rs`'s module docs, "The ε concessions",
  and `Clip` / `Clip::open` / `present_chart_in` /
  `sides_are_the_faces`;
- `crates/topo/src/clearance.rs`'s `boundary_of` (the `images`
  read by `pcurve.eval` at each half-edge's `(t0, t1)`),
  `extent_of` and `Meet::Enclosed` (PR 8306, just landed), and the
  cover's `few_ulps`;
- the row below, whole, including its 2026-12-05 note.

Read the tree at main `6b41c429360b4b6c9d82bf8d674be2210db10c68`.

## Row

`work/embedchart/a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it.md`
(P1). At `Interval` in a turned frame, a clip's edge end is read by
`pcurve.eval` at its stored parameter. Its enclosure lies a rounding
past the cover's `few_ulps`, so the clip reads as reaching the cell
beyond that end, and the wall cell there refuses `Local` at every depth.

## Candidates to weigh

None of these has been weighed yet. Find others if they are better.

- **(P) Per-copy slack.** Widen the cover's touch by the end's own
  enclosure width per copy, instead of a fixed `few_ulps`. Does this
  add an ε concession, and what interior does it give up?
- **(K) An end read by vertex key.** A half-edge's end is its vertex.
  Read the clip's reach from the vertex's held chart point (the meet of
  the joint's rows, as `Lift::joint_point` does), not from each
  pcurve's own end, so every edge at a vertex ends at one value.
- **(M) The joint meet on the images.** Extent-sliver's note suggests
  that `extent_of`'s joint meet, applied to `images`, closes this row.
  After PR 8306, a disjoint pair is not met. Say whether that leaves
  this row's case open.

## What needs deciding

- The trace: confirm the mechanism on main at the pin, in the turned
  `Interval` pose. Say whose enclosure is wide, by how much, and why
  (frame turn, pcurve eval, edge certificate pin).
- Pick a reading. State what it certifies and what it costs, and
  whether it adds a concession. Give a soundness argument for every
  cell shape it reads, or say what it refuses and why.
- Its interaction with `embedchart/grid-on-line` (K/W: cut at a
  corner's stored line; a whole-turn window with no slack), which is in
  flight and edits `clearance.rs`'s split and window.

## Witnesses

- `a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`'s
  turned `Interval` pose (`assert_refuses_at_the_wall_beside_the_seam`);
- the crossing rods `A ∪ B` and `A ∖ B` mirrored
  (`the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`).

Measure on main first. Push probes to
`embedchart/design-clip-end-<A|B>`. Report via send_message to
"@parent".
