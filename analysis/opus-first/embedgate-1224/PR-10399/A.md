# Review report, PR 10399

**Verdict: APPROVE-WITH-FIXES.** Head `785ccac4e0`. I found no unsound certificate for faces whose edges end at the vertex. The fixes are one concession to state, and stale docs, table and rows.

**What I ran.** All in topo's unoptimised unit binary at ε = 1e-9 unless said. The oracle is my own: parity of a segment against the line and arc, in closed form, sharing nothing with `Face::holds`.

| probe | result |
|---|---|
| Crossing, 2,300 drawn pairs, some at 1e-6 and 1e-12. Folds from 1e-6 rad off closed to 1e-6 off flat, either bend, partners straight, reflex or turned back | 549 pairs meet past `V`; none certified by `cut_apart` or `departure` |
| The same, with cells off the vertex and shared lines down to 2e-5 of the face | 859 parted by the cut, none meeting |
| Cover, one face, 4,800 draws. Radii 3 mm to 100 m, arcs up to 6.1 rad, cells off the vertex, ends to 0.8ε, a third edge in 30% | 75,000 face points; the one in neither piece was 0.87ε from `V`, at 1e-6. No cut was made with the third edge in the cell |
| Head against "no cut on an edge", drawn pairs over ladders of cells | nothing certified before is lost |
| topo's `injective::` fast rows | 925 of 925 |
| The 23 cut-corner rows and the body row, at three ε | pass; the body row asks nothing at 1e-12, as stated |

I stopped topo's whole fast set at about 1,125 of 5,314. Its one red, `every_withdrawn_tolerance_stays_withdrawn`, is already filed in `work/green` as main's.

## Findings

**1. MINOR (MAJOR if the contract is one ε for the pair, as dispatched). The two faces' slips are conceded separately.** `injective.rs:18267`; sure, demonstrated.
- Each face's arc is held within ε of the line's end on its own. Nothing sums the two.
- Two coplanar faces (hinge π, corners of 174°), each arc started 0.95ε outside its face at the line's end, are parted by the cut. They overlap by a strip **1.88ε** wide and share a run to **8.7ε** past `V`. Over 943 parted draws the farthest was 12.2ε.
- One arc slipped 1.2ε alone is refused by the cut.
- The tree does not state the dispatcher's contract. The module docs (`:276`–`:314`) grant ε off the separator for each corner, and ε over the departure sine along it. These results fit that. Main's own readings certify the same fixtures, and none of my newly certified pairs shared a point. So this is inherited, not introduced.
- DESIGN's "how far the lower orders could carry them across each other is conceded only within ε" reads as the pair's sum. Someone should rule on it.
- Either way the PR understates it. The body says "Nothing along the shared edge", and `:18250` says "a corner's error at `V`". Neither says that a certified pair may share a run many ε long past the end. No new row holds a slipped pair to the grant, as `held_to_the_grant` does for the vertex-alone cut.

**2. MINOR. The new rows' `departure` assertions pass without the change.** `cut_corner_rows.rs:1007`–`1019`, `:1053`; sure, demonstrated.
- With the edge cut disabled, no unslipped pair in about 5,000 draws lost its certificate. Only slipped pairs changed, 7 in all, on nearly flat or nearly closed hinges.
- So `assert_eq!(certified(..), [true; 2])` guards nothing here. Only the direct `cut(..)` assertions do.
- The helper's doc half says so ("which most of these are"), and does not say that none needs the cut.
- Turned charts and the body's own angles and scale did not reproduce the body's refusal. So the unit rows do not contain the case the PR fixes. The body row alone shows it end to end.

**3. MINOR. Which way an uncut edge corner refuses is unguarded.** `cut_in_a_smaller`, `:18431`; sure, demonstrated.
- With a shared edge, I made it always answer "no smaller cell", then always "a smaller cell".
- All 23 cut-corner rows and the body row stay green both ways. PR 10100 had a row for this at a vertex alone.
- By inspection the logic is right: `StartsOffTheLine` does not depend on the cell, and `Reach` retries at the band's width.

**4. MINOR. The body's mutant table is wrong.** Sure, demonstrated.
- "Only corners past a straight angle cut" is listed as reddening the body row alone. It also reddens six unit rows: parted, drawn, both starting-off rows, turned-back and strip.
- "No cut on an edge" and "never read as its corner at `V`" each also redden the turned-back row.
- The remaining lines I reran match for the unit rows: the piece left out, the corner not moved, the distance not decided.

**5. MINOR. Docs made stale by this change.** Sure, by inspection.
- `:24132`, the call site: "A corner of a straight angle or more, at a vertex shared alone, in pieces". It is now also asked at a shared edge's end, at any angle.
- The heading of `cut_apart` (`:24453`) says "each corner of a straight angle or more". `present_cut_on_an_edge` always cuts.
- `Uncut` (`:18132`): "Why `present_cut_corner` cuts no corner". It now serves two functions, and one variant belongs only to the other.
- The callers in `present_quadrant`'s docs (`:18702`), the module docs' corner concession (`:310`) and the list of `Zero::Point` minters on `wedges_apart` (above `:26228`) all omit the new reading.
- The header of `cut_corner_rows.rs` still says "at a vertex the pair shares alone".

**6. NOTE. The body row's stand-down is a bare `eprintln!`** (`reach_split_gate_azimuth.rs:751`). The same file uses `test_utils::vacuity::stood_down` three times. The condition itself is tight: this refusal alone, below 1e-11. Sure.

**7. NOTE. One pair now splits where it was refused at once.** A crossing pair in a 5 cm cell goes from Refuse to Split, then refuses in the next cell tried. This is the intended `Smaller` route and costs little. Demonstrated.

**8. NOTE. Folds.** At 0, 0.5ε and 3ε rad the turned-back pair is refused; at 0.1 rad it is certified (the PR's row, rerun). My draws down to 1e-6 rad certified nothing that crosses.

## The claims

- **1 (cover):** holds. The segment argument needs only that each edge stays in its own quadrant over its own reach, and the code checks that.
- **2 (zeros):** holds. Moving the line's corner instead of the curve's reddens a row.
- **3:** finding 1.
- **4:** holds on everything drawn.
- **5:** holds, but unguarded (finding 3).
- **6:** holds.
- **7:** findings 2 and 4.
- **8:** the slow list's 4,908 s matches its tracker row; docs and body, findings 1, 4 and 5.

## Ratings

- **Idiom and structure: 4.** `CutArm` and `present_cut` share one core between both cuts, with no second copy of the geometry.
- **Test quality: 3.** The crossing rows and closed-form check are strong, but half the positive assertions cannot fail for this change, and `Smaller` is unpinned.
- **Honesty of docs and comments: 3.** The 1e-12 gap and what did not run are disclosed plainly. The concession is understated and the mutant table is wrong.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **Matters most (Q4), sure.** Finding 5 is a class: prose that names `present_cut_corner` where it now means either cut. I would search every mention of that name and of "shared alone".
- **Q1, likely.** `Presented::at_its_corner` (`:5454`) copies seven fields by hand to change `zero`, and drops `origin` without saying why. It is a second way to make a `Zero::Point` presentation, beside `quadrant`.
- **Q1, unsure.** `cut_apart` builds `alone` (`:24499`) and retries at the vertex. `parted_at_its_vertex` (`:24646`) builds the same `Near` for much the same purpose. They look like two spellings of "part these pieces at `v` alone".
- **Q2, likely.** `present_cut_on_an_edge`'s doc is longer than its body and leans on "As `present_cut_corner`, whose argument it is".
- **Q7, unsure.** `own.zero` is overwritten after `half` built it as a point, so `half` returns something briefly wrong for the line. Passing the zero in would avoid that.
- **Q7, unsure.** The `share` and `run_params` work at `:18279` feeds only the graph separator. Dropping the parameters, or forcing `share <= 1.0`, reddens none of the 23 rows.
- **Q5, sure, small.** `cut_apart`'s doc has an unwrapped overlong line (`:24454`), and the parted row's doc breaks mid-sentence (`cut_corner_rows.rs:1049`).
- **Q3, sure, small.** In the body row the list of failures is called `not`, so `assert!(not.is_empty())` reads as its opposite.

## Not checked

- Slow sets, clippy, and topo's integration tests.
- Sweep beyond the body row.
- The at-rest gate runs the body reports, including `join2`.
- Curved partners against a cut plane.
- Why main refuses the body's pair and certifies my copies of it.
