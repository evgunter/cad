# Brief: lens exits, cause A (12 Departures beside a lens node) — trace, then fix or stop

Row: work/embedchart/exits-behind-the-lens-once-its-pencil-reads-it.md on main. Read it in full, especially the traced table and "Left open, by cause: A". PR 9552 (merged) is the context; read its body and comments.

Branch: embedchart/lens-cause-a, from origin/main. Measurement goes on embedchart/lens-cause-a-measure (never merges; use the census door from a9195069a8 or the one on embedchart/lens-exits-measure 4330589850). Open a PR titled "embedchart: <what it makes true>".

## Goal
The 12 Departure(vertex) refusals (seam 8, oblique 4) are pairs of cylinder walls of a lens, beside the node but not holding it, split to the floor at d79–80. Find out why no first-order separator parts them, when their second-order gap is about 19× the band.

## Steps
1. Take one refusing pair: the seam test, 6v3 × 7v3 at d80, wall cell u ∈ [2π − 3e-6, 2π], v ≈ 2.00024. Ask it the separators of `first_order` (injective.rs:~19427), each with its sign on each face, up to the last Split (:~19810). Record which separator should part it and why it doesn't.
2. Decide:
   - **A reading question (ours).** A separator misreads, for example because the cell holds the far rod's seam at u = 2π. Fix it in that separator, soundly: a unit witness that is red before and green after, mutants that go red, and the door ask-by-ask diff over the topo lib and the row's tests (rod, oblique, seam, arc, slanted, seams_off, germarms2). No Crosses or pinned refusal may move to Embedded.
   - **A routing question.** The pair should be read by the pencil about a node the cells don't hold. That is a new reading, so STOP and report the fork with options; don't decide it.
3. Update the row's cause-A section with the trace and the outcome, and add a log line.

## Constraints
- injective.rs is shared ground. clearance.rs is EMBEDWALK's: EMBEDCHART may land fixes there by the user's ruling, but keep any change minimal and name it in the PR body. Another lane (PR 9557, vertex-alone) is changing clearance.rs's touching rule; merge origin/main before you push.
- Build one test binary at a time if memory is tight.
- Run: topo lib nextest --profile ci, clippy -D warnings (topo, geom-core, sweep), fmt, work.py lint, certified_endpoint_census, and the tour walk through the door before and after, if the code changes.
- Report to @parent: the trace, the choice, measurements, mutants, and gate ok on your head. Don't merge.
