# Re-read reviewer A of PR 11099, head 1561c9be2a

**Verdict: APPROVE-WITH-FIXES.** The one fix is a merge of main (finding 1). I found no way to a false statement or a panic. Both MAJORs are gone, by the type and not only by a guard.

Probes: `review/11099-x` @ ee1c001d51. It has review-only faults behind `SR_FAULT`. The `ZeroWord` mask stayed in my checkout.

## Findings
1. **MINOR, run, sure. Merge main.** The head conflicts with origin/main in one file, `work/green/main-red-a-held-value-differs-...md`, and the hosted `merge ref` job failed on this head. On main that row is **closed by PR 11163**, so the two bolt rows should go green with the merge. I did not run them on main's fix. They matter: they are the only rows that catch a cylinder's tilt and an unsettled Zero (C.4), so until they pass, nothing guards those two.
2. **NOTE, by reading, sure.** `look` in `stated_rows.rs` skips a statement whose poses it cannot place, and asserts only `seen &gt; 0`. In my runs every statement was read, twice each, so `seen == 2 * statements` would hold today and would stop the test going quiet.

## A. Can a false statement still be made?
**I could not make one.** The argument at `union` holds as I check it:
- **Which bundles hold two mates.** By codimension only a point (3) with a direction (2) meets transversally; every other pair repeats an equation. So the claim is right.
- **No loop carries an odd sense.** A copy joins the rest through its own mate alone, and every pair that one mate states at one role has one sense. The rest are "alike" joins, which are one reading.
- **A pose read as its own role.** `alike` reads `Origin::Pose(_, None)`. A role read down to a cell is no such thing, and one read down to a revolve's `axis` output is no `PoseDef`, so `spelled` gives `None`.
- **Revolves**, which the fuzz never draws: both cones of one revolve have axes running the same way, so keying them to one `axis` output gives no false sense there. No reader uses an axis's sense anyway, only whether there is one.

**The fuzz on my own seeds:** 620 documents, 10,754 statements, each read today and moved: 0 wrong, 0 panics, 0 copies refused. That is 60 documents at 1e-9 and 280 at each of 1e-6 and 1.37e-12.

**Is its check independent?** Mostly. It places poses by the evaluator and the solver and compares geometry, so it shares neither the union nor the senses. It does borrow `pose_at(..).body` from the code under test, to decide whether a pose already stands in its copy.

| Fault planted in `stated.rs` | 4 committed seeds | 50 of mine |
|---|---|---|
| alike flags joined across copies | red | red |
| a flip inside a cut lost | red | red |
| a mate's sense lost | red | red |
| a point given a sense | red | red |
| any copy of the `to` body holds the pose | red | red |
| a face-and-vertex pivot's axis keyed as its face's | red | red |
| roles never stated | green | green |

- **It would have caught both MAJORs**: the PR body reports it does on the old code. I did not re-run that.
- **It misses**: a statement that is *absent* (the last fault, which is loud and not wrong); all of `mated.rs`; `Completed` and `stood`; revolves; families, picks and parts of other documents; mirrored or drafted bodies; the point-and-direction bundle; frames.

## B. The deleted guard
**I found no document where it withheld a false proof.**
- **Pieces, by reading:** a piece's cell carries its member's own name, and every name in the gathered table is a `From` minted by the `⊔`. The lookup finds nothing, so nothing is read. A copy *of* a pick is read in the pick itself, where the name is right.
- **Pieces, run** (`x_no_piece_is_proven_by_a_number`): two copies of a pair gathered level by a typed nothing, mated by the flags of either part. 96 pairs, whole and piece: 10 proven, every one still one at three other settings of all numbers.
- **Members, run** (`x_no_member_is_proven_by_a_number`): copies of two members of a row level by a typed nothing, mated by their own or the other's flag. 27 pairs, 17 proven, all still one elsewhere. By reading, the old guard would have withheld such pairs, so deleting it gains true proofs.
- **Whole families, by reading:** a cell of a family's member has its member map first, so `holder` turns it away.
- **A part checked alone:** by reading only.

## C. My findings
1. Plane mated alone: **done.** My row passes.
2. Panic: **done.** My row passes.
3. Stale argument: **done**, and re-derived rather than patched.
4. Faults without a row: **done for the four I re-planted.** Each turns a PR row red: height off the pivot's point, alike across copies, cylinder tilt, `settle` ignored. The last two are seen only with the mask, see finding 1.
5. Arc in the outline: **done.** Title widened, cause right.
6, 7. Row doc and file header: **done.**
8. First pair masks a later one: **done.**

All nine of my rows pass. All 17 PR rows pass at the default ε, with the mask.
My door sweep with mates by role, new seeds: 10 documents, 30 pairs, 15 proven, 0 false. That is a small sample.

## D. The two faults that change no answer
**Agreed on both.**
- **`across` of the second plane**: its normal is of unit length and its two leans equal the first's, which already use up that length, so its third component is zero.
- **Which way a plane across a pivot faces**: `n·d` is ±1 at every value, and the row's sense and the mate's are read off the same placement, so they always agree.

## Not checked
The PR rows and my probes at the other two ε (only the fuzz ran there); the corpus against the base on this head; #11087's merge; hosted CI, which has not run the tests; 