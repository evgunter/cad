# Finish PR 11369 (P1): a face is read at a point from every cell that holds it

Branch `scalar/a-face-read-from-every-cell`, head `be4f065672f`. Row
`work/scalar/a-face-is-read-at-a-point-from-one-of-the-cells-that-hold-it.md`.

1. Merge main. The one textual conflict, in `census.rs`, is a doc note that this PR removes.
   **The larger matter is what does not conflict**: some twenty commits changed `census.rs` since
   (BOXFINISH's questions over a box, the glue's record for a cell, a bulged wall on a plane).
   Look for each new reader that takes a face's cell or cone at a point from one cell,
   and for a caller that relied on it.
2. Push the merged head and tell the orchestrator: the review starts there.
3. Then all that the body lists as not run: clippy, the gates, the doc gate, the fast sets of
   `topo` and `sweep`, the whole files with slow rows, 1e-6 and 1.37e-12, `editor-core`'s parity rows,
   and the 575 rows of `census`, `ray_order` and `lone_vertex`. The PR lets the census say more, so
   count over random assemblies which orders build, refuse or record otherwise than main's.
4. **Trace and file** the scene in the body's "Seen on main": two full-circle discs that touch,
   united with a plate, give a body that `validate_pseudomanifold` refuses and `topo::finish`
   passes. First see whether main still does it. Say which of the two is right, and file it on the
   program whose ground it is, with a band by `work/README.md`.
