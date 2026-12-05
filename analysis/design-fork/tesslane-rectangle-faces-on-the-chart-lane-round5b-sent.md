# Round 5, an addendum: two torus families where the chart lane takes MORE triangles. Same text to each.

From the orchestrator. I found these re-reading `data/mesh-suite-4way.jsonl.gz` for the unit file (face rows, `surface` Torus, `rectangle` true, `on_mesh.tris` over `off_mesh.tris`). The first pass's torus line carried them only as "max 6.17", and neither of your sections names them; a section that says torus counts "fall on the bands and hold everywhere else" is not what the data shows.

Torus rectangles in `mesh` at δ: 536 equal, 20 fewer on the chart lane (the quarter-bands and their repeats), **2 more**. In `sweep` all 201 are equal. The faces with more, at every δ they were run at:

| test | δ | curved lane: columns, rows, triangles | chart lane: columns, rows, triangles | chart lane's notes |
|---|---|---|---|---|
| `review_m2_pr6_errors::survives_certificate_exceeded_unreachable_over_body_sweep` (a full turn, half the tube: `v` span π) | 0.7 | 13, 4, 104 | 13, 3, **642** | fold cure: 3 rounds, 269 points added; no correction round |
| the same | 0.35 | 18, 4, 144 | 18, 3, **1,092** | fold cure: 3 rounds, 474 points |
| the same | 0.18 | 25, 4, 200 | 25, 3, **492** | fold cure: 2 rounds, 146 points |
| `join::tests::every_lane_reads_the_pieces_of_its_split` (a full turn, `v` span 0.62) | 0.02 | 49, 3, 298 | 49, 2, **302** | no fold or correction point; 96 lattice nodes laid |
| the same | 0.04, 0.01, 0.15 | 144, 564, 76 triangles | **148, 568, 80** | the same, 4 more each time |

Worst deviation over δ is equal on both lanes on every one of these rows (0.24 to 0.35 on the first family, 0.10 to 0.32 on the second). Not traced: why the fold cure fires on the first family where the curved lane's mesh of the same face has no fold, or where the 4 triangles of the second come from. The first family is likely kin to the torus at δ at or above its tube radius that refuses `FoldedTriangle` on the chart lane.

If this changes your `## For Ev`, send it once more whole; if you have not yet sent your round-5 section, fold this in. If it changes nothing but one sentence, say which and give the sentence.
