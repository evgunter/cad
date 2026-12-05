RECTANGLE-MEASURE correction to my final report's §3 (found while preparing part 3 of the follow-up).

My analysis tagged a face "curved meshed, chart refused" without checking the curved lane's own outcome for that face. Re-read with that check, most of the listed refusals are faces the curved lane refuses too.

Curved lane also refuses (the switch changes the refusal's kind, not whether the face meshes):
- All 8 OuterOpen faces. On the curved lane these refuse MeridianFreeCurvedFace (meridian_free_face ×3 rows), SingleColumnCurvedFace (loops_with_no_rim), and Triangulation (the strutted cap).
- LiftGap on the d9-corpus cylinder and the iso_rectangle_door slit: the curved lane refuses UnsupportedCurvedDomain.
- LiftGap on loops_with_no_rim's cylinder: the curved lane refuses SingleColumnCurvedFace.
- The slit ball's SelfTouchingTrimLoop: the curved lane refuses SingleColumnCurvedFace.
- The forced CertificateExceeded row: refuses on both.

Faces where the curved lane meshes and the chart lane does not (mesh suite, base δ):
- patch_memo's re-charted cylinder (LiftGap).
- The extreme torus at δ ≥ r (FoldedTriangle).
- The short cone band in split_rulings (DevelopedMerge). It still refuses with the cone rows off: the development is read before the lattice.

In sweep, the only such faces are the thin lemon's spindle faces (the census panic).

The pins table is unchanged: it counts test failures, not faces. Part 3 of the follow-up will use this corrected list.
