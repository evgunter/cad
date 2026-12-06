# Review: corner-extreme stop (PR 8377)

PR https://github.com/evgunter/cad/pull/8377. Review the frozen head `2b88c158b`; tier: dual.
Discipline: `docs/prompts/review-common.md` binds.
Row: `work/embedchart/a-cell-past-a-vertex-only-by-the-faces-own-box-reads-the-curve-continued.md`. Its "## Design (2026-12-05, two designers, converged)" section is the spec.
Measure branch: `embedchart/corner-extreme-stop-measure` @ 9b22cafea. The record is in `measure/embedchart-corner-extreme-stop.md`.

## What it claims

The stop is recorded at V on t's column end when (d) holds and either the end is V's exact reading or (a)-(c) hold:
- **(a)** V's other edge lies exactly on the column line (off a plane, an iso; on a plane, the exact interval zero of direction · column ref), or it is a plane line certified away from the strip.
- **(b)** The curve's chart rate at V points away from the strip.
- **(c)** The corner is convex.
- **(d)** Every other edge in reach of R, as widened to V's reading, reads off the strip.

Also:
- (d) now also gates PR 8348's exact rule. It withholds 26 tie-bar stops and moves no verdict.
- In present_wall, (a), (c) and (d) hold by construction.
- No tolerance.

Measured: verdicts unchanged on the fat bar (185/80), the tie bar (7/3, past-v 2→0) and the tour walk (82/85). With the follow-up square-to-both t (TMP_G3, measure only), the fat bar is 191/74 and the tie bar 10/0.

## Probe hard

1. **Soundness.** Can (a)-(d) hold while the strip past c holds a face point? Try:
   - a reflex corner that reads as convex at 1 ulp;
   - an other edge that is a plane line nearly, but not exactly, on the column line;
   - a periodic chart where an edge's copy a whole turn off reaches the strip;
   - a seam edge, since seams are skipped in (d): is skipping them sound?
   - a face with a ring;
   - a curved other edge (the implementer rejects these under (a); confirm it does so loudly or fail-closed).
2. **(d)'s reach.** Is R "as widened to V's reading" the right region, and is it computed the same way in graph_read (`clear` now returns its Local) and in present_wall (its own Local)?
3. **(d) on the exact rule.** It is a new gate on PR 8348's behaviour. Is withholding sound, and is it fail-closed?
4. **The plane edge reader** (`range_along`, registered in cover-kind-match.readers as "refuses"). Is the registration right?
5. **present_wall's "by construction" claim.** Check it against the code. Do not take the claim on trust.
6. **Mutants.** The report says dropping (b) leaves the graph_read rows green because monotone_run implies (b). Check that, and that every condition has a row that goes red.
7. **Docs.** Do the docs of Along::ending/stops, Graph::ends_at and both recorders state the strengthened promise, with nothing stale?
8. **Style and territory.** injective.rs is claimed by embed, embedcone, embedcorner and embedsmooth. Look for collisions.

Not in scope: square-to-both t (a later unit); present_line_corner and present_plane_corner (rows exist).

Probe on `embedchart/corner-extreme-stop-review-<A|B>`. Do not push to the PR branch, merge, or comment on GitHub. Report via send_message to "@parent" with findings ranked BLOCKER / MAJOR / MINOR / NOTE.
