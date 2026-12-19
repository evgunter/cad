# PR 9598 (U2a, split-plane claims): fix pass 1

From the ONEROUND orchestrator, 2026-12-19 at about 05:00Z. The review is `oneround/review-split-plane-claims-e3e6c3b7` @ `0318fd795c`, `review/PR-9598/report.md`, read on `d8cdc14a23`. Verdict: APPROVE-WITH-FIXES. Read it in full, appendix included: its probe and its liftable row are there. Every item below is ruled taken.

## MAJOR

**1. No row pins that a plane face's `AllZero` holds its arcs between the points known on them.**
- The mutant "`face_region`'s cover is the hull of its known points" survives all 111 committed topo rows at the three ε.
- The committed lid row tilts about the vertices' diameter, so its crests are the span middles that get sampled.
- Lift the review's row: the tilt axis π/4 off, with crests between the known points. Show it red under the mutant and green on head, at the three ε. Name it in the mutant table.

## MINOR

2. **The first compile-fail doctest.** Stable does not check error codes. `compile_fail,E0451` passes on any error, and it now fails with a code-less "private fields" error. Make the doctest fail only for the reason it names. Keep its body to the one thing it pins, and say in its doc which error stable reports. Check the E0308 one the same way.
3. **"No natural body answered on base and refuses on head" is false as written** (review MINOR-2). Ten plain-body poses go from an answer to `SliverSector`:
   - a box corner turned exactly 5ε per unit, at ε 1e-9;
   - a cylinder cap turned exactly 0.5ε per unit, at ε 1e-6.

   The far point stands at exactly Kε or ε, and at 4.9ε, 5.1ε, 0.45ε and 0.55ε the two trees agree. This is a measure-zero set that round inputs land on, so it is ruled acceptable: not natural geometry.
   - State it in the body as its own class, with its counts.
   - File a row for its cause: two readings of one point's stand-off disagree across the boundary. One is the vertex classifier's; the other is `Cover::stand_off_range`'s `range_along(n) − origin·n`, which cancels. Use `work.py new … --kind issue --program oneround` with the poses and the margins.
4. **"Answers newly" is 36 to 52 plain-body poses per ε, not one strip** (review MINOR-3): boxes and filleted blocks cut 0.2ε to 0.5ε per unit off a face, every answer right. Restate class 2 with those counts, by ε and by body.
5. **An in-band face is not always refused under `split_sector_coplanar`** (review MINOR-4). A plane face can refuse under `split_sector_coplanar_floor`, and a wall under `split_sector_clear` or the straddle row.
   - Make the module doc, `face_alignment`'s `# Errors` and the body say which predicate names each refusal.
   - Add the review's lid case (crests at 10.5ε and 13ε, refusing at the floor row) to the class list: a face clear at its crest that refuses because no known point is.
   - If any caller or row matches on `split_sector_coplanar` alone, fix it or show it cannot meet the others.
6. **The two rendering tables** (topo rules, editor-core roster) have no row for `ClearOnItsNeighboursSide` or `SmoothEdgeDisagrees { clear: None }`. Add both.

## Style

Take S1 (`material_side` copies `ParallelNormal::sense`: one of them), S3 (a fourth copy of the bent slab, and the stale "three files"), S5–S7 (stale doc sentences) and S10 (a widened assertion). Take the other style findings where you agree. Where you don't, give one line each in the body.

## NOTE

- The fence (review NOTE-3): a second placement in `face_region` passes the `expect` and reds only the scope count. That is the gate as designed. Say so in one line; no change.

## Then

- One push to `oneround/split-plane-claims`.
- Update the body: one line per item; the class list corrected (items 3, 4, 5).
- Run locally: the edited rows at the three ε, the gates, clippy with CI's flags, and the doctests.
- Send me at most 30 lines: the sha, item 1's red/green, and the checks. The reviewer then makes a delta read.
