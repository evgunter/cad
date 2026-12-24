# Review: which side of a spline face its loops bound, read at one point clear of them

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. The frozen head and the PR are in your prompt. Row: `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, unit 4, the spline face. Implementer's brief: `briefs/a-spline-faces-side-is-read-at-a-point.md`. Text: `docs/DESIGN.md` `[topology.operators]`, "Which way a loop turns", and `[failure]`.

**In one line.** Tier 3's check 6 and the proof that a spline face's loops bound one region read the face's side off its area over its boundary's length, tile by tile. Now they look for one point that the loops wind once and that every edge stands clear of in space, and take the sign of that winding. Check 6 still passes a face whose side is not read, as on main: its refusal is a later PR.

## Claims to falsify

1. **The proof** (module docs of the reader). Where every point of every edge stands farther than ε from the sheet's normal line at `S(q)`, or farther than 3ε from `S(q)`, no movement of the edges' points by less than ε, in space, turns over the winding about `q`. Derive it before you read theirs. Is "within ε of the sheet" what the kernel holds an edge's points and its vertices to? What of a sheet that curves within some ε, one that comes near itself, and a normal that is short or turns fast?
2. **The certificate says what the proof asks.** A piece's bound from its two ends and its length; the sum of two bounds of two kinds along one edge; the runs that close a joint, which no carrier stands for; the end where the pieces run out. At `f64`, `Interval` and a dual.
3. **The winding is right**: rays through vertices, along edges and along iso lines; a channel that the chart is closed in, with the loops across its seam, twice round it, or winding it in opposite ways; collapsed sides; a chart closed both ways, which is said to encode no side.
4. **No side is read wrong.** This matters most: a side read the other way passes a body that is inside out, or refuses a good one. Search for one, with an oracle of your own: sheets curved in space, uneven speeds, sheared and folded charts, faces a few ε wide, rings, both senses.
5. **What main reads is still read**, and the same way. The author counts the existing readings. Take the shapes that a search by discs beside edges is bad at: one long curved edge with a wide spot between the places looked from, combs, spirals, many edges.
6. **`Crosses`.** Before a side is believed, the winding is asked on both sides of the edges. Does it ever say so of loops that do not cross? What crossing loops does it miss, and what is then answered? The docs call it evidence and no certificate.
7. **Verdicts.** Compare base and head, to the verdict of tier 3 and of the finish, on bodies with spline faces: lofts, sweeps, blends, cuts, imports, flipped senses. A body that passes and is wrong, a panic, or a good body newly refused is a MAJOR.
8. **The fold left check 6.** The embedding check is said to refuse a sheet that folds inside its face. Build one on a body and see which doors refuse it.
9. **What was deleted had no other subject.** Some three thousand lines of rows went with the tiles. List their subjects, and find for each where it is held now, or why it is gone.
10. **The cost**: its growth with the edges, the worst face, and the common one, beside main's.
11. **The rows can fail**: the promise row (points moved in space by just under ε), the thin shapes, and each mutant that the PR names.

**Two late edits were not measured again** by the author, after the count of faces and the mutants: a segment that closes a joint carries no charge for `f64` rounding any more, and `Patch::restricted` cuts a cell to a box of no width at its far end. The first changed one row: at ε 1.4e-12 `f64` read a triangle 1e7 m long the wrong way, where `Interval` refuses it. The author holds that no admitted run meets that extent (`stored_extent_bound`), so the row asks `f64` within the admitted extent alone. Is that so at every door by which such a face comes, and is `[simple.conditioned]` read rightly?

The rest is yours: the style lane, and whatever the diff shows you that this list does not.
