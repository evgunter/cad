# Problem: the band along an edge whose blend has no closed form

You are a designer. Read `docs/prompts/designer.md` in full first; it binds you.
Then `CLAUDE.md`, `docs/DESIGN.md` (its principles, and `[surfaces]`, `[edges]`,
`[verdicts]`, `[tolerance]`, `[scalars]`), `crates/geom-brep/README.md` (C1–C8 and
O1–O6 at least) and `crates/sweep/README.md` (the blends).

## What needs deciding

Every fillet and chamfer that the kernel builds has a band (the face that
replaces the edge) of an analytic kind: plane, cylinder, cone, torus, sphere.
Where the edge is a space curve on which neither a line nor a circle serves as
the ball's path, the blend refuses. The rows, all P0:

- `work/canal/a-fillet-along-two-crossing-cylinders-refuses.md` (a pipe tee);
- `work/canal/a-chamfer-along-two-crossing-cylinders-refuses.md` (a cross-hole
  in a shaft);
- `work/canal/a-fillets-radius-cannot-vary-along-its-edge.md` (waits on the first).

Decide, for such an edge:

1. **What the blend is.** For the fillet, and for the chamfer, whose setback is
   defined today only for the pairs it serves ("one length on each support, along
   the plane and along the cylinder's axis"): what does the user's one number mean
   on two curved supports meeting along a space curve, and what is the band?
2. **What a finished body stores for it**: the band face's surface, its edges
   against the supports, their images in each face's chart, and its closing seam
   where the edge is a closed curve.
3. **What is certified about it**, against what, at which scalars, and what the
   blend's existing predicates (radius against curvature, spine regularity, the
   ball's existence, reach) become for a general edge. What refuses, and how.
4. **Where the general case stops and the closed forms begin**, given that the
   closed-form arms stay for every pair that has one.

The answer should serve the edges between any two supports that the kernel can
hold, and not only two cylinders, or say why it should not. The third row (a
radius that varies) is not to be designed here, but say what your answer leaves
it to do.

## Where to look

`crates/sweep/src/blend/` (`battery.rs`, `arms.rs`, `surgery.rs`, `reach.rs`),
`crates/geom/src/surfaces/approx.rs`, `crates/geom-brep/src/offset_fit.rs`,
`offset_fit_lane.rs`, `offset_meters.rs`, `ssi.rs`, `description.rs`,
`certify.rs`, `crates/topo/src/offset_together.rs`, and whatever these lead to.
`docs/KERNEL-VERBS.md` frontier (f). A lane is separately measuring which
downstream readers would refuse such a face today; do not duplicate it.

## Rules of the dispatch

- Others are weighing the same statement. Do not look for their work.
- Read only: change no file in the checkout, switch no branch, push nothing. Use
  only your own scratch directory, named in your prompt. A few throwaway numerical
  checks (python, on the geometry) are welcome; do not build the workspace.
- Do not name your model anywhere in the report.
- Deliver the report as your final message, at most 150 lines, by
  `docs/prompts/designer.md` §5.
