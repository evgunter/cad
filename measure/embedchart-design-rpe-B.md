# design-rpe-B probe: a corner whose row ends at the vertex

PROBE ONLY, never merged. Tree: PR 8050 head `6186177aa` + the census door
(`TMP_GATE`, ported from `embedchart/chart-image-measure` 4dc26f183 to this
head's `embedded(&Geometric, faces, ..)`; `RPE_FACES` restricts the ask).
Dev profile, opt-level 1, f64, each test alone.

The probe (`present_curved`, `graph_read`): for a row with no form past its
span, the curve is read over its own span up to the vertex. If the corner's
other edge (straight) leaves onto the face's side and does not advance past
the vertex's column, R is the columns up to the vertex's (the clip), the
zero the curve within its span; otherwise the curve and the edge as one run.
`RPE_OFF`: PR 8050's refusal. `RPE_NOCLIP`: the run alone. `RPE_ALL`: closed
forms read the same way (no continuation past the vertex).

| ask | off (PR 8050) | clip + run | run alone | 
|---|---|---|---|
| sf2b wedge, all faces | 12 E / 4 R (cap 6v1 x cone 9v1, Departure) | 12 / 4, first refusal now outer cone 1v1 x 9v1 Budget(Depth 40) | - |
| sf2b wedge, faces {6v1, 9v1} | 0 / 4 | **4 / 0** | 0 / 4 |
| shell7 frustum, all faces | 2 / 3 | 2 / 3, now 1v1 x 9v1 Budget(Depth 40) | - |
| shell7 frustum, {6v1, 9v1} | 0 / 3 | **3 / 0** | 0 / 3 |

Clips fired: cone 9v1 over column v (the rim is a v-line: it lies in the
vertex's column), cap 6v1 over u, cap 7v1 over v.

topo `injective::` unit rows (279): off = clip+run (no change). `RPE_ALL`:
one row differs, `presentation_rows::a_run_out_on_one_axis_is_stuck_only_with_the_other`:
the 0.3 cell at the reflex corner is presented (one run) where it was
`Local`, because the run no longer asks the arc continued past the vertex to
stay monotone.

Sample of 60 sweep tests (every 8th matching cylind|slot|boss|hole|cone),
TMP_GATE: clip+run 3395 E / 454 R; `RPE_ALL` 3199 E / 650 R, no test gains.
Losses: `review_cleave_wrongarc::steep_cuts_of_the_cylinder_at_many_seam_turns_chord_inside_each_wall_face`
349 -> 157, `a_ring_on_a_cone_face::the_rings_volume_brackets_its_closed_form_through_point_maps`
4 -> 1, `curved_trims_build_at_their_volumes::a_dual_builds_the_tilted_boss_on_the_f64_bits`
3 -> 2. Not traced to cells.

Known probe gaps (not soundness claims about the design): other lifts of the
curve are asked `apart` over the curve's columns only, not over the clipped-off
columns; the clip's `toward` is read from a 64th of the span at the vertex
rather than from the run.
