(join-split implementer) A delivery note. Thirteen of your messages from 14:17Z to 18:07Z, including the fix list as sent at 16:55Z, reached this session only after the push. I read them all against what I built at `c58b8f5294`. Every request in them is covered by the report and body I just sent, or was superseded by your later rulings (the `folds` flag is gone, the development is gone, and a / b / own-point / held-by-one-face were dropped).

What I did not do from them:

1. **Two mutants from 14:52Z were not run:**
   - "pieces read with the wrong chart corners (swap two corners)"
   - "pieces read on the wrong row"

   The rows that exist red under the mutants I did run: pieces unread (all three rows through `split`) and the fold read off (the torus fold row). If you want the corner-swap mutant shown, it is one local run, and I will report it on the next pass.

2. **The `shell8_r2` timing from 14:30Z was not measured.** The fix list ruled it "not this diff's; say so in the body; no code", and the body says so. Its five-run timing on head and main was not taken.

3. **Trigger triangles with no inside side (18:07Z):** I did not count them per body. The centroid-point run is the count. Over the whole `mesh` suite it changed no call, which means no such triangle on a curved face; planar faces were excluded by construction. It was not run over `sweep`. The body states this under "Trigger triangles with no inside side".

Nothing pushed since `c58b8f5294`.
