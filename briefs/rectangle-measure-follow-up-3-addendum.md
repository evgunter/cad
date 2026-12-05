# Follow-up 3, addendum: the one run that settles probe 3 (the thin torus)

From the TESSLANE orchestrator. Do this FIRST among follow-up 3's probes; report it by itself as soon as it is in.

A candidate cause for the fold cure on `review_m2_pr6_errors`'s `extreme_torus` (major radius 10, tube radius 0.05): the chart lane's fold read (`trimmed.rs`, the emit pass) feeds `validate::centroid(tri)` to `self.outward(..)`, which is `chart_table::AnalyticRow::outward` → `geom_brep::implicit_outward_normal`, the carrier's normal at the point of the WHOLE carrier nearest that flat centroid. Where the chord's sag exceeds the tube radius, the flat centroid is past the tube's centreline and its nearest surface point is on the far side of the tube, where the normal points the other way: a sound triangle reads folded.

1. On `extreme_torus` at δ 0.7, 0.35 and 0.18, chart lane, first fold round: for each triangle print the distance from its flat centroid to the tube's core circle side it started on (or simply: the signed distance of the centroid to the surface, and whether the foot's chart `v` is within the triangle's own `v` span), and whether it read folded. Is "read folded" exactly "the foot left the triangle's patch"?
2. Run the curved lane's triangles of the same face through `validate::wound_against` with the normal read (a) as the chart lane reads it and (b) at the surface image of the triangle's chart centroid. Does any read inward under (b)?
3. With the chart lane's fold read switched (an env switch, measurement only) to the normal at the surface image of the triangle's chart centroid: the triangle counts at δ 0.7, 0.35, 0.18 against the curved lane's, and whether δ 3 still refuses `FoldedTriangle`.
4. One line: does the join's use of the same read (`join.rs`, `held`) see the same misread on this body?

Numbers to the branch as a table (`measure/rectangle-lanes/thin-torus.md`), and a short message when it is pushed.
