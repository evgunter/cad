# Review: PR 8681, embedchart/sharp-notch-two-piece (P2, the torus notch in two pieces)

PR https://github.com/evgunter/cad/pull/8681, head 48c1a55071. Row `work/embedchart/a-sharp-notch-at-a-runs-vertex-needs-a-two-piece-presentation.md`. Measure: `origin/embedchart/sharp-notch-two-piece-measure` (`measure/embedchart-sharp-notch-two-piece.md`).
Discipline: `briefs/review-common.md` here and `docs/prompts/reviewer-style-lane.md` on main.
There are two reviewers, A and B. Each covers the whole PR, weighted as shown below. Read the PR body first: it is the lane's account, and your job is to verify it, not trust it.

## The change (the lane's account)

A new arm, `notch_apart`, is read only where `departure` would otherwise `Split`. It presents a torus face at a reflex wall-image corner (`Reading::Wedge`, `OnShared::Read`, `leaves_curve` = `Reflex`) as a `Presentation::Pair`:
- piece 1 is `G` above the graph `g` = `E` ∪ `Econt`;
- piece 2 is `present_quadrant`'s quadrant `Q` at `V`, read over `G`.

Each piece is parted from the partner:
- piece 1 by the existing separators;
- piece 2 by a plane through `V`, against the partner presented at `{V}` alone.

`graph_of`/`graph_pieces` widen a `continued` zero's piece past its vertex. The PR claims this is a no-op on every existing reading, because those zeros are conics and already whole.

Results: B5 `T ∖ P` goes 6 → Embedded; the fat-bar census goes 191/74 → 197/68; one posed pin moves from refusing to `Embedded`; the tour is identical. No new concession is claimed.

## Reviewer A — soundness (weighted)

1. **The cover argument (step 3).**
   - Is "face ∩ cell ⊆ piece 1 ∪ piece 2 ∪ g" true?
   - Attack the segment `pV` argument on a curved chart: is the segment in chart coordinates the right object, given the face is bounded by curved images?
   - Find a face point below `g` and outside `Q` that the argument misses. Candidates: a second boundary component in `G`, `E` re-entering `G`, `O` curving back.
   - Check that `reach_holds_only` and `leaves_line` actually establish what step 3 needs over `R ⊇ G`.
2. **`E ∪ Econt` meets each point once.** Check `through_of`'s span bound and the row `a_curve_read_through_a_corner_spans_under_a_turn`. Is "one-to-one chart ⇒ distinct parameters give distinct points" true on the torus chart's periodic coordinates?
3. **Piece 2's parting.** Is presenting the partner against `{V}` alone, and parting by a plane through `V`, sound for the second piece specifically? Mutant (c), piece 2's plane check dropped, stays green, and a row is filed for that. Try to build the missing crossing witness: a notch whose second piece really is crossed. If you can, it is a MUST to add it as a row.
4. **The `continued` widening in `graph_of`.** Can a widened graph piece claim face it does not hold, where a non-notch caller reads a zero with `past` and no run? Grep every producer of such zeros.
5. **The re-pinned pose** ("ring less the bar, a hundred units out", now `Embedded`). Is that pose truly embedded? Check it independently, by geometry or a probe, not from the PR's account.

## Reviewer B — contract and no-regression (weighted)

1. **"Every existing path reads exactly as before".**
   - Verify the arm is reached only on `Split` or on a presentation `Err`.
   - Check the census-door identity outside the 12 asks.
   - Re-run at least two of the stated mutants, and one of your own.
2. **EMBEDCORNER's quadrant at a new site.** `present_quadrant`/`quadrant` now receive a `Piece` whose `u × v` is `G`. Do their docs and preconditions still hold for that caller? Would EMBEDCORNER's lane be surprised? Name anything their README or docs should now say.
3. **The alone path per piece.** That path is read here on one piece of a `Pair`, not on a whole presentation. Is the premise that `planes_through` with `Near { vertices: [v] }` relies on stated anywhere, and does it hold for a piece?
4. **The `Pair` reuse.** `Presentation::Pair` now carries the plane's two-line sector and the torus notch. Does any consumer branch on `Pair` in a way that assumes the sector shape?
5. **The sweep and the filed rows.**
   - Is the hit list complete?
   - Are the two new rows' bands right?
   - Is the evidence added to the vertex-alone row correct?
6. **The `conic_centre_census.py --check` failure** reported in the PR body. Is it really pre-existing on main? Does it block the gate, and whose is it? Report this only; do not fix it here.
7. **Style:** the 513-line injective.rs addition. Ask whether it reuses existing readers, and whether the docs carry the argument once and say it plainly.

## Both

Push probes to `embedchart/sharp-notch-two-piece-review-a` or `-review-b`. Do not merge. Report via send_message to "@parent" with findings graded MUST / SHOULD / NOTE, each marked DEMONSTRATED or BY-INSPECTION.
