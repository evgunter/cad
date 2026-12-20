# The graph at the join (`embed/section-edge-graph-at-join`)

- **Tier:** dual, letter H (a concurrent pair), logged in `work/embed/log.md` before the draw (commit 1e46657a986, PR 9678).
- **Frozen head:** 4de44b4752b. Merge base with main: c06d756d19a.
- **Protocol:** `docs/SECOND-REVIEWER-PROTOCOL.md` at 9269d104dfe.
- **Draw byte:** 96 (even, so FO: R1 Fable, R2 Opus).
- **Blind byte:** 177 (odd, so A = R2).
- Drawn 2026-12-20T18:12Z from /dev/urandom.
- **Dispatched 2026-12-20T18:14Z**, brief `briefs/review-graph-at-join.md` @ c1dee919f1b (`embed/w3-briefs`). Both get the same brief, concurrently, on the same frozen head:
  - R1 Fable 5.2 (`claude-fable-5-2`), `session_018u3gVFra7PCHVv1riyJw4g`, 18:14:08Z;
  - R2 Opus 5.5 (configured `opus`, arm FO), `session_018u3gVFkUk355SbjrMs3AH6`, 18:14:11Z.
- Implementer: Opus 5.5 (configured `opus`), `session_018u3gVJH6YSkFMzVuMk4Bgj` (the ring lane); GRAPH-AT-JOIN READY 18:11Z at 4de44b4752b. PR 9679 opened 18:13Z.
- **R1 delivered 2026-12-20T19:01Z** (`PR-graph-at-join/R1-report.md`, verbatim): APPROVE-WITH-FIXES. 1 MAJOR (M1, code, DEMONSTRATED: `CarrierLaps::parts` counts laps by a rounded f64 floor, so a range within an ulp of a lap boundary loses its lap; p6 offers a graph through a cusp, p7 misses a point by the join's gap), 4 MINOR (m1 the join's gap read as zero by the graph, unlisted as a concession; m2 `graph_pieces` reads the bare carrier past its span for the direction of choice, p4; m3 `Params::lap` construction unpinned; m4 the ±2-lap refusal and `closed` unpinned), 3 NOTE (n3 pre-existing: every curve zero built `periodic: true`). Rubric 3/3/3. Executed (9 mutants, 7 probes, the ring's section sampled independently: transversal, consistent with Embedded). Probe branch `embed/graph-at-join-review-dbb15d` @ 3a2091b4d4. About 55 min.
