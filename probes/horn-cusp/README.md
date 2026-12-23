# The reading at a horn's cusp

`reading.patch` is a measurement only, against
`embedgate/cusp-diagnosis` (the merge of main into the gate, with PR
9876's rim). It adds, behind environment variables:

- `PROBE_ENDS`: a vertex held at both of a sheet's apexes is read at the
  end, or ends, the face's stored `v` extent reaches.
- `PROBE_CORNER`, `PROBE_SIDE`: a sheet beside its collapsed side,
  against a plane through the sheet's axis, is signed by the plane's
  normal on the sheet's parallel and radial directions. The band on
  `PROBE_SIDE`'s rate is not the one a build would need.
- `PROBE_TRACE`, `PROBE_VAC`: each first-order pair, and each cell's
  clips.
- `the_football_revolves::probe_cusp_pairs`: four part-way bodies, each
  face pair asked alone at 4,096 cell pairs. `PROBE_THETA` is the turn.

The readings are in
`work/embed/a-horns-cusp-is-a-zero-angle-apex-no-certificate-parts.md`.
