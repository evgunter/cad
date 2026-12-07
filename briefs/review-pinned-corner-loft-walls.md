# Review: PR 8720, embedchart/pinned-corner-loft-walls (P1, a collapsed side's vertex self-identified)

PR https://github.com/evgunter/cad/pull/8720. Row: `work/embedchart/a-pinned-corner-lofts-walls-read-as-crossing-at-distance-zero.md`.
Measure: `origin/embedchart/pinned-corner-loft-walls-measure`, which is main + embedgate/gate-measure + a PCL_TRACE probe.
Discipline: `briefs/review-common.md` here, and `docs/prompts/reviewer-style-lane.md` on main.
There are two reviewers, A and B. Each covers the whole PR, weighted as shown below. Read the PR body first.

The orchestrator has ruled on the PR body's "Design question": the certificate belongs to EMBED, and the row is filed on EMBED's slate. It is not open, and not a question for Ev.

## The change (the lane's account)

`Boundary::collapsed` now also holds tier 3's placed singular vertices (`Facts::singular`, check 6 `AtVertex`). Before, it held only null-edge ends. `self_vertices` names `collapsed()`.

The effect: a spline wall's self-pair at its collapsed side is a touching pair. `certify_self` refuses `CollapsedChart` at once, instead of going to the distance test, where the exhibit verifier read the vertex's two chart points as a crossing at distance 0, a false `Crosses`.

The PR claims:
- the change is additive-only: it adds touching readings, so it certifies no more;
- the census door has no move to Embedded;
- the endpoint census adds 0 reads.

## Reviewer A — soundness (weighted)

1. **Can the widened self-identification hide a real self-crossing?** A crossing *at* V is no crossing, because it is one point of M. But a pair now typed "touching" refuses `CollapsedChart` at once.
   - Does any path now *certify* a self-pair because V is named shared? Read every reader of `self_vertices`, `Shared::of(same)` and `Boundary::collapsed`, and the touching-pair arms in `certify_self` and elsewhere. Can any of them reach `Certified` with a cell pair that holds V plus a real crossing near V?
   - Mutant M2 ("`certify_self` returns Certified at a collapsed vertex") did not conclude. Reason about it, or build a fixture of a wall that really self-crosses near its collapsed vertex. Check it still reads `Crosses` or refuses, and never `Embedded`.
2. **The placement premise.** Is `Facts::singular`'s vertex really the point the whole collapsed side maps to?
   - Check tier 3's check 6 (`AtVertex`) and what it guarantees: is the side collapsed exactly, or within a tolerance?
   - If within a tolerance, two chart points a tolerance apart would be identified. Is that safe in the refusing direction only?
3. **The sphere-octant unit row.** Is a sphere pole reached through `Shared::of(same)` at all? The PR's own sweep says kind-discharged self-pairs (`by_kind`) never reach it. So does the row exercise the production path or a constructed one? Check that it goes red under M1 and M3 for the right reason.
4. **The new EMBED row** `work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md`. Is the blow-up candidate (p−V = u·D, a plane through V signing D·n) sound as a sketch? Name any flaw that EMBED would hit. Do not build it.

## Reviewer B — contract, rows, no-regression (weighted)

1. **"Only reader" claims.** Check that `Boundary::collapsed` is read only by `certify_self`, and `self_vertices` only by `Shared::of(same)`. If either has another reader, check that reader against the widened set.
2. **No regression on main.** On main (no gate), do any rows change verdict? Run the topo injective suite, the sweep suites that build lofts with collapsed sides, and the tour walk if the lane's run hasn't reported.
3. **Rows.**
   - The new sweep file's five poses: are the pins right, and is the lune at Interval pinned at the right exit (`CarrierWeightNotAPoint`)?
   - The slow-filter entries in `.config/nextest.toml`: check them.
   - The PR says the gate's merge will have to re-pin these rows at the loft door. Is that coupling stated where EMBEDGATE will see it, on their row or log?
4. **The sweep and the filed row.** Look at `a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle`: is it a real defect, and is its band right? Does the blind spot (identification by carrier kind) hide anything?
5. **Endpoint census.** The PR measured before main's re-pin (PR 8716, now merged; injective.rs pinned at (335, 117)). Confirm the PR adds 0 reads against the new pin after merging main.
6. **Style.** Read the 64-line injective.rs diff and the clearance.rs doc change.

## Both

Push probes to `embedchart/pinned-corner-loft-walls-review-a` or `-review-b`. Do not merge. Report via send_message to "@parent" with findings graded MUST / SHOULD / NOTE, each marked DEMONSTRATED or BY-INSPECTION.
