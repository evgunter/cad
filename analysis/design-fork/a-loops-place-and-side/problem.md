# The problem: which side of its loops a face lies on, and where the loop runs in the chart, are read in several places

Rows, in `work/quad/` (both P1):
`props-and-tier-3-each-derive-a-loops-chart-position-again` and
`the-walk-window-reads-a-cylinder-faces-side-apart-from-the-rotational-lanes-material-sign`.
Related: `a-loops-signed-chart-area-is-read-in-three-homes`.

DESIGN `[one-way.places]` names one place for a loop's position in its face's
chart: its lift, `topo::pcurves::Lift`. Below `topo`, the rotational quadrature
lane (`geom_brep::props::quad::rotational`: `loop_windings`, `loop_lifts`,
`edge_branch`) and `geom_brep::chart_singularity::walk_loop` place a loop's edges
on chart branches by rules of their own. Separately, the side of its loops that a
face lies on, against its sense, is read by tier 3's check 6
(`boundary_material_sign_holding`, then `quad_lane::material_sign`) and by the
embedding walk's window (`bounded_side_loops` in `crates/topo/src/cover.rs`,
through `cover::stretches::area_sense`). The rows say what keeps the readings
apart today; they date from 2026-11-12 and 2026-12-20 and the code has moved
since (check 6 took on spline faces, torus faces and seam regions in December),
so check them against the tree.

**What needs deciding**: how a loop's position in its chart, and the side of it
that the face lies on, should be represented and read, so that two readers
cannot answer differently for one face.

Where to look: `docs/DESIGN.md` (`[one-way.places]`, `[one-way.readings]`,
`[edges]`, `[tolerance.margins]`, `[verdicts]`); `crates/topo/README.md`;
the files above; `crates/topo/src/pcurves/lift.rs`; `crates/topo/src/props.rs`
and `props/quad_lane.rs`; `crates/topo/src/validate.rs` (check 6);
`crates/step-import` (the import-time reader, which runs before any row is minted).
