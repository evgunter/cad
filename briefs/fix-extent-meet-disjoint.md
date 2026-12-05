# EMBEDCHART — main red: the extent's loud meet panics on a real body at Interval (implementer brief)

**This is a main red caused by PR 8266** (`embedchart/extent-sliver`,
merged `86ffe8fa9f`). Fix it fast and narrowly.

- **Branch**: `embedchart/extent-meet-disjoint`, from main `ddcc86f33bc1b7b539856826d81cf233e3bef6d1`.
- **Review tier: single.**

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

## The red (reported by the grid-on-line lane)

On main (dev profile, opt-level 1, debug assertions on), two slow-set
rows panic:
- `sweep::all a_reflex_corner_on_a_cells_side::the_coaxial_seam_refuses_at_interval`;
- the `Interval` arm of `…::the_coaxial_seam_off_the_grid_refuses_at_its_reflex_vertex`.

The panic is
`meet_readings: two readings of one real are disjoint,
[-0.5235987755983028, -0.523598775598293] and
[-0.5235987755983187, -0.5235987755983146]`, raised at
`geom-core` `interval.rs` `meet_readings` ← `clearance::extent_of` ←
`boundary_of` ← `window_of` (`Interval`). The body is the coaxial
seam's `B − A`; the tube A alone also panics through a census door.

PR 8266 made the joint meet **loud** at `Interval` off any singular
set (`Meet::Loud`). It took the lift's convention that two consecutive
rows' end enclosures enclose one chart point. Here they miss each other
by about 1.5e-14, so that convention does not hold for these rows'
enclosures.

## What to do

1. **Trace** the joint: which face, which two rows (kinds: iso
   line/arc, harmonic), which vertex, and why the two end enclosures
   are disjoint. Is it the pcurve's end enclosure being narrower than
   its certified distance from the vertex? A turn-shifted copy? An `f64`
    stored end wrapped as a point interval? Say which.
2. **Fix, fail-closed, without a panic.** A disjoint pair at `Interval`
   must neither panic nor narrow anything. Either:
   - (a) leave the mover's end unchanged and record the corner, as
     `Meet::Recorded` does, so the extent is the unmet hull there; or
   - (b) give no extent (`None`), as release does today.

   Pick the one that keeps every currently certified verdict sound and
   loses the least, and argue it. If the trace shows the lift's
   enclosures are genuinely unsound (they do not enclose the vertex),
   that is a defect outside this unit: file a row with the trace and
   keep the fail-closed reading.
3. **Rows.** Pin this joint, at unit level if you can, with a row that
   panicked on main and reads as designed after. Update
   `a_disjoint_joint_on_a_chart_with_no_singular_set_is_loud` to the
   new contract, and say how its mutant still goes red.
4. **Docs.** Update `Meet`'s doc and the `extent_of` soundness note in
   `clearance.rs`, and the closed unit row
   (`a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero`)
   with a dated note.
5. **Run** the two rows above, the whole `a_reflex_corner_on_a_cells_side`
   module, topo's `clearance` units, and the slow set of
   `self_intersection_proves_injectivity` with debug assertions on.
   Check whether hosted CI runs this slow set with debug assertions, and
   why PR 8266's slow set (112/112) did not catch the panic.

## Fence

- `clearance.rs` is EMBEDWALK's; add a line to `work/embedwalk/log.md`.
- The live `embedchart/grid-on-line` lane edits the same test file (it
  re-pins rows) and the walk's split and window in `clearance.rs`. Keep
  your diff to `extent_of` and `Meet`.

## Done

The common brief's "Report", plus the trace, the choice with its
argument, and the CI note.
