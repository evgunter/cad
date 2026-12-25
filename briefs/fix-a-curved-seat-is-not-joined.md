# Fixes: a curved seat is not joined (PR 11161)

The review is `briefs/reports/review-pr-11161.md`: NOT-MERGEABLE-AS-IS at `b2561a70fa5`, for one MAJOR. Its probes are `crates/sweep/tests/review_a_curved_seat_probes.rs` on `scalar/review-a-curved-seat` @ `c1b175db3b4`; they print and assert nothing. Work goes on `scalar/a-curved-seat-is-not-joined-fixes`. The frozen head is released.

## Before the merge

1. **F1 (MAJOR), two carriers that rest inside the band.** Your `carriers_part` is the fix, read and accepted. What is owed is that it holds on every scene the review found, on **both** arms. A row for each of the four causes, at the three ε where the scene can be built:
   - a coin turned 10, 20 and 40 ε in its bore, and one in a cone;
   - a washer in a slow taper, both from `r = 1 + s z` (s = 3e-4 at 1e-9; 3e-3 at 1.37e-12);
   - two kinds: a washer of a cone of slope 1e-5 in a cylinder's bore, and a coin in such a cone's hole, at most 0.5 ε off;
   - flat (goes in PR 11129): a bar 7.8 × 0.08 on a bar 8 × 0.1, turned 20 ε about their length, by a union with a clamp and by a cut.

   Beside each, its sound neighbour, which still builds: the same two pieces with a gap of 20 ε between them.
2. **F2, arms that no row holds.** Three rows:
   - `Carriers`: the coin turned 2 to 5 ε.
   - **"No area" on the in-band premise passes**: two pieces whose walls are opposed and in band and that lie apart along the wall. PR 11129's F1 is this in the flat; here two coins, or a coin and a bore, on one cylinder and apart in height.
   - **The sound loose peg.** With `Unparted` let through, one probe answer moved, and it is a sound body that the gate refuses. Say which scene it is, and whether `carriers_part` now lets it build. If it still refuses, it goes in the count of what newly refuses, with its cause.

   `closes` needs no row: PR 11121 is on main, so the region door refuses the rest of a closed surface by name. When main is in, the guard and its *Not yet* line go, and with them the second call of `face_interiors_meet` for one pair.
3. **F3, the recourse in band.** For the coin turned 3 ε, one piece at a time refuses too, in all four orders, so the sentence sends its reader to a door that is shut. It also carries two recourses, against `[tolerance.recourse]` (one message, one recourse per decision). So:
   - Where the cause is a margin (`Carriers`), the margin's own recourse stands alone. `JOINED_REST_RECOURSE` is not said there.
   - For `Unparted`, run one piece at a time on F1's scenes, in both orders. If it builds, the sentence stays. If it refuses, say what is true there: the two faces lie within the tolerance of each other and are not one surface, and the way past is to make them one surface or to move them apart.
   - `Pair` and `Area` keep the sentence.
4. **Style.**
   - Q5: `opposed_rest`'s doc, the README's bullet and the PR's body claim no more than `carriers_part` shows. In particular "only a pair certified to share no area passes" goes.
   - Q4: "two (opposed) planar faces" in the docs of `OpposedArea`, `opposed_area` and `rests_over_area` (`census.rs`), which curved pairs now go through. Look through the other docs under `opposed_area` for the same.
   - Q1: `RestUnread::Unparted` and `DoorOne::Unparted` are one word for two things. Rename one.
5. **The PR's own row** says that a cone against a cylinder is let through. That is no longer so. Its closing section says what stands after this fix.

## Not taken

- F4's `Revert`, which says "no way through yet" where one piece at a time builds, is not this PR's code. The orchestrator files it.
- F4's `EdgeInFace` (the long bar turned 5 or 10 ε, "this is a kernel defect") is the row that you already look for.
- Q1 on the list of kinds that do not close: it goes with `closes`.

## Runs

The review's probe file once more against the fixed head at the three ε, before it comes out again: **no line that says `rests` answers `Ok`, and no line that says apart refuses that built before.** The count of what newly refuses over the fast sets, on both arms, as already asked. The rest once, after main with PR 11106 is in.
