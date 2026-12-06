# Trace: the departure arm refuses valid bodies at the merged gate — the planar edge bucket first (P0, cost H)

Row: `work/embedchart/the-departure-arm-refuses-valid-bodies-at-the-merged-gate.md` (filed from EMBEDGATE's lane C census, 2026-12-06). Read it whole, and the census section `## Measured (lane C, 2026-12-06)` in `work/embedgate/the-at-rest-gate-certifies-embedding*.md` it cites. Harness: `origin/embedgate/gate-measure` (5bb5f445b3); gate branch `origin/embedgate/gate` (a3dd4ad0b8).
Discipline: `briefs/trace-then-fix-common.md` on this branch and `docs/prompts/implementer-discipline.md` on main.
Branch: `embedchart/departure-planar-edge`, a measure branch `embedchart/departure-planar-edge-measure`.

## Scope

The row is about 320 refusals over 30 buckets, none traced to a cell. This lane takes the cheapest buckets and finds out how many root causes there are. It does not fix them all.

1. **Re-measure on current main plus the gate.** Main has moved since the census: PRs 8469, 8539, 8554, 8558 and 8575 all landed today and touch the departure arm's readers. Merge current main into a measure copy of `embedgate/gate`, then rerun the census's per-bucket cheapest tests (the table's last column). Report which still refuse.
2. **Trace the Plane/Plane edge bucket** (18 tests; cheapest `topo::all contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex`) to the refusing cell. Name the pair, the shared cell, the cell rect, and what each separator reads there. Name the cause in the code (file:line).
3. Then trace the Plane/Plane **vertex** bucket (9; `vertex_on_edge_records::a_split_at_the_crossing_records_its_vertex_on_the_other_edge`) and the Cylinder/Plane edge bucket (18) the same way. Do they share a cause with step 2?
4. Classify the remaining buckets cheaply: for each, one test, first refusing cell, the shape (edge or vertex, kinds, convex or reflex, tangent or not). Use this to estimate how many of the ~320 each named cause covers.

## Report (send_message to "@parent") after step 4, before any fix

- A causes table: cause, file:line, buckets and tests covered, proposed fix, and whether the fix needs a concession or a design ruling.
- File a row per distinct cause (`python3 scripts/work.py new ... --program embedchart`), each with its witness. Put them in a docs-only PR, and do not merge it.
- If a cause is another program's ground (EMBED's levers, EMBEDWALK's clearance, the gate itself), say so and name it.
