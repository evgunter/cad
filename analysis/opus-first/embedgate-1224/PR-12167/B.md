
# Review report, PR 12167

**Verdict: APPROVE-WITH-FIXES.** I found no crossing that certifies and no wrong body. The fixes are to rows, one false doc sentence, and two untracked losses.

I built head 7efa0bffe8 with mutants switched at run time. "Base" below means that head with the cylinder refused in `cut_whole_at`. I did not build the merge base itself.

## Findings

**MINOR 1. No row holds the id that the cut hands out.** `link.rs:3515`, `link.rs:1203`. Sure, demonstrated.
- I made the cut always write `face: 0`, then in a second mutant always `touch: 0`. Each left all 95 rows of my filter green at 1e-9 (`touch_rows`, `edge_touch_rows`, `line_end_on_a_wall_rows`).
- The rows on the id (`touch_rows.rs:690` and `a_sheet_joined_again…`, `:828`) write their own `Seam` values. They test `rejoined`, not that `cut_behind` gives two cuts two ids.
- The body's "halves of two cuts joined" mutant changes the join, so it does not cover this.

**MINOR 2. A row's doc claims a surface that it does not try.** `touch_rows.rs:802`. Sure, by inspection.
- It says that "a sphere, a torus or a cone" refuses the cut, but the loop at `:813` holds a sphere and a torus only.
- Adding `Cone` to the `matches!` at `link.rs:3647` would go unnoticed by this row. A cone is the likeliest next surface, since `developable` already lists it.

**MINOR 3. The two losses have no tracker row that I could find.** Likely, by search of `work/`.
- They are the valid end refused at 1e-12 in intervals 50 m out, and the 1,000 ε rod that spends the pair budget in 61 s.
- The first is recorded only in the doc of `walled_apexes` (`touch_rows.rs:734`), which moves the row to 5 m. The cylinder row this PR closes mentions neither.

**NOTE 4. The body's reds cannot be checked from the body.** Sure. It says "all known on the gate" without naming a test or a row.

**NOTE 5. Corrections to the brief.** Sure.
- The body certifies a lean of ε/2, not 0.9 ε.
- "A plane that isn't exact" does not exist: `plane_exact` is `matches!(surface, Plane)` (`link.rs:3706` in my mutated tree), and the census always names the carrier. The new condition admits no new plane outside test rows.

## The claims

1. **The id: holds** (inspection). Each cut mints one id, and a bounded half is never cut whole again, so a second touch line only divides a half. One face on both sides of a touch refuses. A pair cannot consume a seam, since nothing else may hold that ray. I found no seam that `seamed` misses: `at_apex` returns before it is asked, but a link with a lobe refuses the cut.
2. **The ray behind: holds.** It is the ruling, so the sheet does not leave it. Dropping the clearance check reddens 4 rows, as the body says.
3. **The bend: the sign is right** (− on a rod, + in a bore), and no verdict reads it. I followed it through `kept_bound`, `one_circle`, `parts`, `corner_fan` and `along_a_line`. Zeroing it, or flipping its sign, reddens only the row on the bend.
4. **`stitched`: nothing lost that I can see** (inspection). Seam rays were always tried after the open ones, and `rejoined` now runs after `stitched`.
5. **Surfaces:** see NOTE 5.
6. **Records: one ε in all.** I ran 1,056 sunk-and-lean poses at each ε. The deepest end certified was 0.99 ε, sunk and lean added.
7. **My oracle: no crossing certified.** It used the PR's own `kept_from_rest`, not the production door. Bodies were a rod beside a rod and in a bore, with a block, a second rod (recorded and not) or a cone at 0, 1.5, 3 and 30 ε and 1 mm from the end. It also had yawed rods, and lines run past the wall's end. Each was asked straight and turned.

| ε | crossing rows asked | certified |
|---|---|---|
| 1e-9 | 310 | 0 |
| 1e-6 | 328 | 0 |
| 1e-12 | 203 | 0 |

 - Clear third bodies 30 ε or more away certified in most rows that finished. Those within 3 ε were refused.
 - With no third body, ends at azimuths 0.7 and −1.2 and 1 mm from the wall's side certify where the rod clears the bore's flat side. An end 30 ε from the wall's side or from its own end refuses.
 - **Gaps:** the block and second-rod sweeps hit my time limits. At 1e-9 the bore's 1 mm cases were not reached for either. At 1e-12 most bore cases were not reached for either. At 1e-6 the block sweep stopped at the same place as at 1e-9.
8. **Bodies: correct.**
 - All 20 unions (bore and side by side, both orders) build at all three ε, within 3e-10 of volumes I computed separately, with 16 and 14 faces.
 - Base refuses the first of them at each ε with `BoundaryCrossesItselfUndecided`; my run stopped there.
 - 24 differences and intersections per ε answer the same as base. A block less two touching rods refuses on both (`CuspEdgesMissing`).
 - A bore with the rod sunk 30 ε refuses on the pair budget at 1e-9. I did not get base's answer for that body.
9. **Mutants:** all eight in the body are caught, and the counts I could match agree (7 and 4). "Not rejoined" gives 15 against the body's 13, but my filter also takes in `edge_touch_rows`. Of your three, the ray at 90° reddens 17, and the id's face and touch redden none (MINOR 1).
10. **The body's checks:** the 95 rows pass at all three ε. Two of the three new sweep tests pass at 1e-6 and 1e-12. My filter missed `two_rods_of_unequal_length…`, whose bodies my volume test builds.

## Ratings

- **Idiom and structure: 4.** An id replaces a comparison of planes, and `joined` folds two copies into one.
- **Test quality: 4.** Rows name the step that refuses and nearly every mutant is caught, but the id's minting is not held.
- **Honesty of docs and comments: 4.** The limits and what was not run are stated. One row's doc is false, and the reds are unnamed.

## Style

The first two matter most.

- **`Seam::face` can never decide anything** (`link.rs:1204`). Sure. It matters only if both faces of one touch are cut whole, and then each holds the other's ray behind, so the cut refuses. The README says so itself. The type suggests a case that cannot occur. (Q7)
- **`put_in` is a verbatim copy**, doc line included: `line_end_on_a_wall_rows.rs:55` and `touch_line_rows.rs:23`. Sure. The same graft-and-move loop is written out in `edge_touch_rows.rs`, `self_touch.rs` and `self_touch_curved.rs`. It is a class: look wherever `solid_provenance.remove(gone)` appears. (Q1)
- **The bend is computed for no reader** (`link.rs:3668`). Sure. It adds a refusal path and a README bullet for a value that only its own row checks. In production the ray is always the ruling, where it is zero. (Q2, Q7)
- **`.filter(|_| matches!(self.face.surface, …))`** (`link.rs:3647`) filters a tangent on something other than the tangent. Likely. (Q7)
- **Stale words.** Sure. `Bound`'s header (`link.rs:1213`) still says "the edge, or the touch line", with no seam. `joined` says "the whole of its plane" (`:6414`), though it now also closes a cylinder's sheet. `read_parted` says "a whole plane" (`touch_rows.rs:253`). (Q4)
- **`rod_wall` and `bore_wall`** (`touch_rows.rs:223`, `:233`) differ by a sign and a sense. Unsure. (Q1)
- **README sentence:** "The sheet is then what the wall below the rod's rim is where nothing was cut" took me several readings. Likely.
- **Not from this PR:** `link/README.md` repeats a sentence or phrase at lines 83, 105 and 256. The base branch has all three and `origin/main` does not, so watch the merge. Sure.

Exercised: Q1, Q2, Q3, Q4, Q6, Q7 and Q8. Q5 only over the link README and the new modules.

## Not checked

- The fast and slow suites, and so the 3/2/4, 10 and 0/5/2 reds against the gate.
- The 61 s and 50 m figures, clippy and `cargo doc`. `work.py lint` passes.
- A link where two whole faces are each cut, which is where the touch half of the id would matter.
- My oracle at `Interval`; only the PR's own link rows ran there.

