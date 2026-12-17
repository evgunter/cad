# Brief: route a pair of faces that share a vertex alone to the certificate beside it (P1)

The user ruled 2026-12-17 that EMBEDCHART lands this fix in clearance.rs, although the file is EMBEDWALK's.

Row: work/embedchart/two-walls-tangent-at-a-vertex-alone-read-crosses-by-distance-beside-the-vertex.md. Read it in full, and PR 9546. Also read docs/DESIGN.md around :1030 ([topology.census], injectivity) and :1239.

Branch: embedchart/vertex-alone, from origin/main. Open a PR titled "embedchart: <what it makes true>". Close or re-scope the row in it, with a log line in work/embedchart/log.md.

## Goal
`sweep::all sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op` reads `B − A` as Crosses(Coincidence) at all 9 tilts, on a valid body. The cause is the touching rule at clearance.rs:2803-2848. It sends a pair to the local certificate only if its cells hold the shared cell (`Near::of`, :2823) or the faces share an edge (`sh.shares_edge()`, :2827). Two faces that share a vertex alone are read by distance in the cells beside V, so tangent faces come out as coinciding (:7951).

A false Crosses is a soundness hole, so the floor is this: no Crosses there. The ratified reading (DESIGN :1030) is that beside what two faces share, the question asks whether an unshared edge meeting it leaves the other face's band, not for distance.

## Steps
1. Trace on current main. Confirm the route at :2803-2848 for the 9 tilts, and find what the certificate does for a shared-edge pair, so you can see what a vertex-alone pair needs: the edges at V of each face, and their exit from the other's band.
2. Candidate fixes, from the row: (i) treat a vertex-alone pair like a shared-edge pair within V's neighbourhood; (ii) never report a Coincidence that lies within ε of a shared cell, refusing instead. Prefer (i) if the certificate already reads edges-at-a-vertex soundly; (ii) is the floor. If neither fits the ratified text, or the fix needs a new design choice, STOP and report the fork with options.
3. Unit witness in clearance.rs's tests, red before and green after. Run the slanted-rims test through the census door: every tilt must certify or refuse, with no Crosses.
4. Mutants, each must go red: drop the new route; widen it to pairs that share nothing; and for (ii), report the Coincidence anyway.
5. Check that true Crosses stay Crosses: run every door witness that expects a Crosses, and any where two faces genuinely coincide near a shared vertex.

## Constraints
- Another lane (embedchart/seam-extent) is changing `extent_of` in clearance.rs at the same time. Keep to the touching rule's region, and merge origin/main before you push.
- Run: topo lib nextest --profile ci, sweep's slanted rims, clippy -D warnings (topo, geom-core, sweep), fmt, work.py lint, certified_endpoint_census. Re-pin with a reason if reads move.
- Build one test binary at a time if memory is tight.
- Report to @parent: the trace, the choice, the topo lib door ask-by-ask diff, the slanted rims' verdicts before and after, mutants, and gate ok on your head. Don't merge; the orchestrator reviews first.
