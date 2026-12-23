# Report B

**Verdict: APPROVE-WITH-FIXES.** The fix is sound to its stated angular bound, and helps real bodies a lot. No wrong certificate was found on a body. Two fixes are owed: a false sentence about large spheres (F1) and one unguarded condition (F2).

Head `2ac286466b`, main `96df2b587a`.

## Findings

**F1. MINOR, sure, demonstrated on hand-stated frontiers, not on a body. "Concedes no more" is false on large spheres.**
Where: `work/embed/the-sphere-readers-concede-…md:15`, and the PR body's "A limit that main already has".
- The *bound* is unchanged, but the PR certifies pairs that main refuses.
- Witness: two faces share vertices at `u = 0.3` and `1.9`. Each is bounded near the pole by its own unshared latitude row, m floats short of the pole. Both hold the disc past that row, so they overlap there.

| m (floats short) | main | PR | overlap reaches, from what is shared | passes ε = 1e-12 from R ≈ |
|---|---|---|---|---|
| 1 | read | read | 4.1e-16·R | 2445 |
| 4 | refused | **read** | 1.6e-15·R | 611 |
| 5 | refused | **read** | 2.0e-15·R | 489 |
| 22 | refused | **read** | 9.0e-15·R | 111 |
| 50 | refused | **read** | 2.0e-14·R | 49 |
| 51 | refused | refused | – | – |

- So the PR does not lower the radius the bound gives (about 45), but it does reach that limit with frontiers main refuses.
- I built no body like this. If spheres over R ≈ 45 at 1e-12 are in scope for this merge, treat it as MAJOR.
- The P1 row is otherwise right: its radii and its R = 1000 column check out.

**F2. MINOR, sure, demonstrated. The refusal in the strip itself is guarded by no row.**
Where: `injective.rs:74134`; the claim is in `pole_band`'s doc.
- Mutant: step 2 asks "do both cells reach?" at the pole's latitude instead of at `south`/`north`. Two cells inside the strip that stop short of the pole then need no shared vertex.
- **All 42 rows in the four sphere modules stay green.**
- The "strip" cells in `the_strip_short_of_a_pole_is_conceded_only_at_a_shared_vertex` run a float *past* the pole, so main's own condition already refuses them. The row does not show what its doc says.

**F3. NOTE, sure on the arithmetic, inspection.** The P1 row (lines 47 and 59) says the band ends "about `1e-15 · R`, far inside the bound", and that a remedy reading the real angle would still read those bodies. At R = 1000 that is 1e-12, which is ε itself, and `2R` doubles it. The remedy might decline the R = 1000 ball.

**F4. NOTE, sure, demonstrated.** The slack's width is loosely pinned: 0.5× and 1.9× both survive. Rows go to 8 floats of about 50, then jump to 2×.

**F5. NOTE, sure, inspection.** `injective.rs:5626` (step 1) says the band ends at "the joints' own latitudes". The code ends it at any boundary box, rows included, as `pole_band`'s doc says. F1's witness is a row.

## The claims

1. **No wrong certificate: holds to the stated bound.**
   - About 1.04M random pairs of `u`–`v` rectangle faces: joints −49 to +200 floats, pole vertex shared, different or absent, one or both poles, overlaps, whole-turn lifts.
   - The truth was computed apart from the code. Of about 388,000 certified, the worst meeting off what is shared was 1.11e-14 rad (main 1.09e-14). None passed the `2 × slack` bound.
   - This tests the angle, so ε enters only by radius (F1).
2. **Narrower band: holds.** I read each step. No step needs the band to reach the pole. A row wholly inside the slack does move the band; that is F1.
3. **Strip accounting: holds in the code; F2 is a test gap.** 12,907 random cells on the lune and its complement, joints −60 to +49 floats: no face point fell outside the named slivers, and the tallest was 1.11e-14.
4. **Concession: the bound holds; "no more" does not (F1).**
5. **Not using the key: holds**, by inspection.
6. **No regression: holds on 189 bodies, at each of 1e-6, 1e-9 and 1e-12**, against a real build of main.
   - Bodies: lunes in nine pole directions, R from 1e-3 to 900, moved and mirrored, plus balls, domes, hemispheres, wedges, a zone, a cavity and three of the `seam_siblings` pairs.
   - No verdict got worse and no split count rose. Many lunes go from 28–75 splits to 0.
   - At a 3,000-pair cap, two of the three pairs go from `Budget(Pairs)` on 4v3/5v3 to `Embedded`.
   - At 1e-12, eight R = 900 bodies are not certified, the same on both builds.
   - At *function* level the PR does refuse cells that main reads (about 14,000 in the fuzz). The ones I looked at end inside the strip with no usable shared pole vertex. No body showed it.
7. **Rows go red: yes, except F2 and F4.** I ran 17 mutants. Survivors: F2's; slack 0.5× and 1.9×; and `POLE_REACH_SLACKS = 0`, an older constant that only declines more. Every new row goes red under at least one.
8. **True, except F1, F3 and F5.** `topo`'s fast set: 5,769 pass at each of the three ε, as stated. `work.py lint` is clean.

## Ratings

- **Idiom and structure: 4.** One function serves all three readers, and `on_sheet` returning its slack avoids recomputing it.
- **Test quality: 4.** Sharp rows on real fixtures at both poles; F2 is the exception.
- **Honesty of docs and comments: 4.** Limits and unrun suites are disclosed; F1's sentence overclaims.

## Style

- **Q1, sure.** "Move n floats" is written three times: `floats` (`injective.rs:74046`), the fold in `poles_rounded` (`clearance.rs:16058`), and folds inside the new rows. Probably a class: other rounding rows are worth a look.
- **Q2, likely. Matters most.** `pole_band`'s doc is far longer than its body, and carries a contract that each reader "accounts for" the strip. Nothing enforces it, and F2 shows one part untested.
- **Q3, sure.** F2.
- **Q4, sure.** F5: step 1 kept the narrower wording.
- **Q7, unsure.** `pole_band(boundary, cells)` takes `[]` at two of three production calls, and swapping the arguments would compile.
- **Q7, unsure.** The concession is an angle in a function that never sees R, which is why F1 can't be seen there.

Exercised: Q1, Q2, Q3, Q4, Q6 (the deviation is filed), Q7. Lightly: Q5, Q8.

## Not checked

- A real body for F1; tilted frontiers and curved rows in the fuzz; radii 1e-6 and 1000 on bodies; `Interval` bodies.
- `SphereChain` was not fuzzed: read and mutated only.
- `sweep`'s own suites, `topo`'s slow set, clippy, the doc gate, and the three `seam_siblings` tests on the gate branch.
- One slow test, `every_withdrawn_tolerance_stays_withdrawn`, is red here. It is also red with main's `pole_band`, and main has rows for it.

**Method.** I used two target directories, not one: in a shared one cargo gave both builds the same file name, so that comparison was discarded. For the fuzz and mutants, "main" was main's `pole_band` behind a test switch. All edits were local and are reverted; nothing was pushed. I saw no other reviewer's work.
