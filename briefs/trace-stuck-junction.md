# Trace: two curved faces stuck together at a junction of their section (P1)

Read `briefs/_common-1222.md` on `embed/w3-briefs` first. Branch: `embed/stuck-junction-trace`, cut from `origin/main`. Row: `work/embed/two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens.md`; read it in full, and its parent `a-sphere-against-a-torus-read-by-two-curves-splits-to-the-depth-floor-with-no-separator-margin-undecided.md`.

This is a measurement. Its question is the one the row leaves open.

1. Reproduce the three refusals on main, asked through the gate's question over the one solid (depth 40, 65,536 pairs, f64, ε 1e-9). Record any that read differently now, since several merges have landed.
2. At each junction vertex (`16v1` on the spline union; `6v1` and `8v1` on the other two), on EACH face, measure the two section curves' unit tangents, the angle between them with its error, and their curvatures in the chart. Say whether each corner is a straight angle to the band. Read it from the curves' own derivatives and check it against an independent value (the sphere/torus section's closed form or its implicit gradient).
3. Say why each face is `Unpresented::Structural` there: the exact return, and what it assumes. Say whether the locus claim ("no cell holding the vertex is presented") is true at every cell size, or only at the root.
4. If you let the walk split instead of refusing at once (a scratch switch, never committed to the source), what do the three bodies read, after how many splits, and what do the last cells stop on?
5. State the repair as a choice for the orchestrator. If the corners are straight angles, which existing plane-side reading of a straight angle (`[topology.tiers]` "A side") would carry over to a curved chart, and what does the curved presentation lack for it? If they are not, what should `stuck_together` conclude without a lens? Say whether either answer changes a ratified sentence.

Put the findings in the row on your branch and keep probes out of the source tree; name the branch or patch that holds them. Build no repair.

**Marker**: `STUCK JUNCTION <head>`.
