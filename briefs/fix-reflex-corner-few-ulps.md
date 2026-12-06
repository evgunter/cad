# Re-measure, trace, then fix: two reflex-corner rows where a line sits a few ulps off the cell's side (P1 ×2)

Rows (on main):
- A: `work/embedchart/a-cell-a-few-ulps-short-of-a-shared-edges-line-reads-its-end-with-no-zero.md`
- B: `work/embedchart/a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner.md`
- The P2 sibling `a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner.md` is for reference; do not take it on unless the fix covers it.

Discipline: `briefs/trace-then-fix-common.md` on `embedchart/briefs` binds.
Branch: `embedchart/reflex-corner-few-ulps`.
Measure harness: `embedchart/reflex-present-measure` (TMP_GATE, TMP_TR).

## Step 0: re-measure on current main

Both rows were filed on 2026-12-05. Since then main has gained:
- PR 8309: the corner cut;
- PR 8336: opposite quadrant;
- PR 8424: the cylinder window strip;
- PR 8554: `vacuous` runs a touching edge on past its corner;
- PR 8539: certified asks;
- PR 8450: square-to-both t.

Re-measure each row's witnesses through the census door:
- A: `germ_plane_torus_chord::a_box_edge_piercing_a_one_face_torus_builds_its_true_body`, 6 of 60.
- B: `a_reflex_corner_on_a_cells_side.rs`, the 30 Interval rows.

If either is already fixed, close it with the evidence. Report the re-measure before going further.

## Step 1: trace what remains

- **A:** the zero is None because the shared edge's end lies at the rectangle's corner two ulps off, not in `near_vertices`.
- **B:** at Interval the meridian's enclosure is ~100 ulps wide, past the touch's few_ulps, so the line clips a sliver.

Both read a line a few ulps (A) or a lane-width (B) off a cell side at a reflex corner. Look for a shared root.

**B is likely a design question:** reading the line as touching across its whole enclosure would be a concession wider than few_ulps. Before implementing B, report the options and how each one's soundness rests:
- read touch against the enclosure's far bound;
- present the sliver with its edges run on;
- make the line exact at a stored coordinate;
- …

I will run designers if they fork.

A may be a plain fix: name the end as a zero when it lies within the touch of the rectangle's corner. Proceed on A if the argument needs no new concession.

## Step 2: fix

- Sound, and no new ε.
- Pin the witnesses, with a unit row per mechanism.
- Measure through the census door and the tour walk, before and after.

`injective.rs` is shared. `clearance.rs` belongs to EMBEDWALK; log any change in `work/embedwalk/log.md`.

Open a PR, but do not merge it. Report via send_message to "@parent".
