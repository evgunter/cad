# ux/crossing-read-back: a cut must not warn of the crossing it made

Read `briefs/lane-common.md` first (its viewer rules apply only where you touch the viewer, which you should not need to). Branch: `ux/crossing-read-back`, from up-to-date main. One row: `work/heldrecords/a-flat-cut-across-a-curved-edge-warns-of-a-coincidence-it-made.md` (on `origin/ux/sphere-and-warnings` until that lands). It holds the finding, the cause, the measurements and what done looks like. This is kernel ground (`crates/topo/src/boolean/reduce.rs`), which belongs to HELDRECORDS, SPLICE and others; read `crates/topo/README.md` on records and `[coincidence.structural]` in `docs/DESIGN.md` before you change anything.

## What I want

- A vertex that a split minted on a face is not decided against that face again by its value. The crossing stays a pierce with no margin.
- Fix it at the cause. `pend` filling an empty margin is right for a vertex that landed on a cell by structure and is then *decided* there, so don't turn that off to hide this. If you find that nothing needs the fill, say so and show it.
- Nothing real goes quiet. Test at least: an arc whose own end lies on the plane; the cut's plane passing through a vertex of the outline; two faces of the tool meeting at the point where they cross the arc; an arc tangent to the plane.
- The second crossing of a circle with the plane is still found (that is why the pieces go back to the same face).
- The class sweep that the row names, each hit with what you did.
- The tests that pin rows of `Meet @ VertexFusion` in `topo` and `editor-core` (`coincidence_door.rs` and its corpus) will move. For each count that changes, say which crossing it was, and that nothing coincides there. A count that drops because a real coincidence went quiet is a bug in the fix.
- A test through the document: a rounded outline extruded, less a box whose side stands across it, has no caution at rest. Red on main (4 cautions), green after.
- The result's records are otherwise the same: the same contacts, names and bodies.

Send me the branch when it is pushed, then the report.
