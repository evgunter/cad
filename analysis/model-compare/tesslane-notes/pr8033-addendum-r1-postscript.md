PR 8033 addendum, POSTSCRIPT. Your two notes reached me only after my final report; this answers them.

1. `06c254b763` (read, one line). `.config/nextest.toml:1217` names all seven `spline_section_trims` rows exactly, in the `(binary_id(mesh::all) & (test(=…) | …))` shape. Hosted run 47525812360 on it:
   - viewer green, so the red I raised is cured there.
   - `test (kernel)` red on one row only: `sweep` `self_intersection_proves_injectivity::a_flush_union_at_the_session_boxs_wall_holds` at ε 1e-12, outside this unit; the default-ε and 1e-6 passes are 14129/14129.
   - `test (app)` green; its slow-set step ran 35/35 in 926 s, the seven section-trim rows at 104–258 s each.
   - lint, demos, mesh budget, sym, corrupt input and python all green. `gate ok` is red, following kernel.
   - My finding stands as raised against 70bacbec5e and is cured at 06c254b763.
2. Claim 7 on the nightly alone. Verified: no per-PR job runs a slow row at 1e-12 (the app job's slow step is at the default ε).
   - The four stood-down rows cost 849 + 1,482 + 607 + 1,543 s = about 75 min of row time at 1e-12; two at a time, about 37 min of wall time, at up to 6.5 GB each. That is on shards already at 53, 95 and 120+ min (one cancelled at its cap). On cost alone, three is defensible.
   - But my phased run at 1e-12 put about 74% of a row in its own checks (the enclosed volume above all) and about 2% in `tessellate`. And the two dropped near-pole rows (rod by and round the pole) are the bound's hard case, which the kept three do not cover (the turned ball's loop stands 0.21 off the axis).
   - Recommendation: run all seven at 1e-12 with the volume check stood down at 1e-12 alone (keep winding and sampled distance). By my split that brings a row to about a quarter to a third of its time, so all seven fit in roughly what the kept three cost now. Failing that, keep the two near-pole rows over the ball centred outside the wall and the cone against a ball, not the other way round.
   - Not measured: the volume check alone at 1e-12 on the near-pole rows. The split is from the one rod-round-pole run.
