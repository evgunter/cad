# Review report, PR 12071

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate under the new rule and no MAJOR. The fixes are to docs and claims, plus one cost that the body calls unknown and that I can show for a pair.

## Findings

**1. MINOR. A valid pair that main certifies is split at every depth tried. Sure at pair level (run); unsure for a body.**
- The pair: `through_an_arm` made valid. The flat face leaves the first arm's end and stays clear of the second arm. Lines are enclosed ±1e-3 and ±2e-3, on the spline chart, all three layings.
- With the arms' gap at 0.1, 0.5 or 1.5 of the half-enclosure, main certifies every cell from the third halving on. The PR splits the cells centred on the arm's end and 0.3e-3 past it, through seven halvings.
- With the gap at 3 or 5 half-enclosures the two rules agree. On a cylinder nothing is lost, which I read as its own carrier signing the partner (not traced).
- So "it is not known whether such a cell would otherwise settle" (body, tracker row) has an answer here: under main it does. Main's reason is unsound, so the split is right, but the cost is real.
- **The slot experiment may not reach this shape (likely, by inspection).** A slot's floor joins its two walls directly. Once their enclosures overlap, `forward` cannot certify that edge's direction, so cells there may refuse under either rule. The shape at risk has facing walls that no single edge joins, on a face with no implicit. Neither slot set in the body is described as that.
- The tracker row should record this shape.

**2. MINOR. "It only narrows" is false** (PR body, `work/oneround/log.md:4555`). Sure, run.
- Where `beyond` returns `None` (for example, a curved edge unread in the gap), main refused the cell. Now `c.behind` is `None`, `CutsNothing` applies, and the cell is presented (`injective.rs`, the `match` in `present_chart`).
- My oracle hit this 2 to 10 times per run of about 35,000 cells. None lost any of the face, and `CutsNothing`'s argument covers them.
- "A cell presented before is presented the same, or is split" did hold. The headline did not, and no row pins the new behaviour.

**3. MINOR. `CutsNothing`'s "one of two ways" misses a reader** (`joint.rs:197`). Sure that it exists (run); its harmlessness is by inspection.
- `Along::stops` (`injective.rs:11292`) takes corners from every clip on the other axis, including one without the proof.
- `shared` asks `near_vertices` only, while `zero_of`'s `shared_vertex` also counts the ends of `near_edges`. They differ whenever an edge is shared and its end is not listed. `strip` does that by construction (`Near::along(.., &[])`).
- With a foot edge shared and no vertex listed, I got `Zero::Side` with a stop at an unproven line, for enclosures of ε and below. At 1e-3 it became `Zero::Past`.
- I believe it is harmless: with no run-on, the side is covered past the vertex only inside a `JointEnd`. That argument belongs in the doc, or `shared` should use `zero_of`'s notion.

**4. MINOR. Docs that are now wrong.** Sure, inspection.
- `Clip::behind` (`injective.rs:8067`): "Without it … nothing that the pair shares is on it". False for a whole patch, which skips the loop and keeps `None` with shared edges. Also false where a collapsed side merges into an existing clip (`Some(m)`), which keeps `m.behind`.
- `present_chart` (`injective.rs:10848`): where a facing line may stand there, "the cell is not presented". It now is, where the line cuts nothing and is unshared.
- `run_on` and `sides_are_the_faces` still say an edge runs on to the other line's far bound, without "only with the proof".

**5. NOTE. The tracker's whole-body argument has a hole.** Sure, inspection.
- It says each end of the crossing line is on an edge or at a shared vertex. A closed crossing has no ends. The left-out-strip fault needs no shared edge, so its second bullet does not cover that either. The loop would have to fit within a line's enclosure.
- The draft bullet names only the changed-against-curved loop. A planar third face against a planar Q is asked by the `walls_cross` loop above it (`draft.rs`, `faces_stand_apart`), so the conclusion stands.
- I found no body that passes by it.

**6. NOTE. The mutant table is stale.** Sure, run. Mutants 1 and 5 now redden four rows, not three. Mutant 3 reddens two, not one. The extra is `a_line_with_no_value_inside_a_cell_is_a_side_of_it_whatever_faces_it`.

## Claims tested

- **Grounds of `Behind`: hold.** Equality at the cell's side is sound: only the line itself is there. Making `inside` not strict only costs splits, and one row catches it. Lines on the period are handled by the sheet's clip and by `beyond`'s copies.
- **The facing list: no missing edge found.** Dropping `beyond` lost some of the face 948 times in the oracle, and dropping `reaching` 13,025 times, so both parts matter.
- **`end_of_chart`: one production caller**, for `singular_ends` only. By inspection each is a true chart end:
  - a cone face on both nappes returns `None`;
  - a sphere's pole and a spindle's apex bound the canonical domain;
  - a spline side is the knot bound, whether or not it truly collapses.
- **PR 12038's tied rim: safe, but not for the body's reason.** `tied_rim` calls `present_curved_as`, not `present_chart`, so the `shared` check never sees it.
- **Correction to the brief:** a plane face goes through `present_plane`, so `Behind` does not apply to it.

**Oracle.** Random stairs, slots and holes, plus three two-arm shapes, on a cylinder and a torus. Both axes, mirrored, with up to 12 realized values of every line per face. About 648,000 cells: 235,000 over ε 1e-9, 1e-6 and 1.37e-12, and 413,000 over three more seeds at 1e-9 and 1e-6.
- **New rule:** 0 cells with some of the face left out, 0 with it on the wrong side of a zero.
- **Main's rule on the same cells:** 8 to 136 left out and 286 to 635 wrong-side readings per run.
- **Limit:** it counts only misses wider than 20ε (80ε on the torus).

**Mutants**, over the 773 `presentation_rows` tests (many-faces fuzz row skipped):

| mutant | red rows |
|---|---|
| main's rule; shared not asked; shared edge not asked | 4 each |
| shared vertex not asked | at least 1 (run cut off) |
| vertex asked at one end only (either end) | 1 each |
| `CutsNothing` never used | 2 (run cut off) |
| run-on without the proof | 1 |
| ground 1 dropped; `inside` not strict | 1 each |
| ground 2 dropped | 44 |
| every facing line taken as past | 7 |
| `end_of_chart` for a plain side | 6 |
| collapsed side given no proof | 3 |
| `beyond` dropped | 2 |

The new rows pass at all three ε.

## Ratings

- **Idiom and structure: 4.** Passing `Behind` into `past_corner` makes the rule hard to skip. `end_of_chart` is an unchecked door beside it.
- **Test quality: 4.** Every mutant went red, and the crossing pair is a real certificate test. The widening and the stop have no row.
- **Honesty of docs and comments: 3.** Limits are disclosed well, but "only narrows", "two ways" and the `behind` field doc are wrong.

## Style

Exercised: Q1 to Q8.

- **Q1, sure, matters most:** `Behind` and `CutsNothing` have the same fields, and `clip` and `widen` have the same body. Only the names separate them.
- **Q1/Q5, sure:** "cuts nothing" now has two meanings. In the module header (`injective.rs:129`) and `on_cell_side` it means no value of the line is in the cell. In `CutsNothing` the values may be all through it. `cut_off` is a third spelling nearby.
- **Q2, sure:** `CutsNothing`'s doc is far longer than its code and lists by hand every reader of a zero. Nothing enforces the list, and finding 3 shows it already incomplete.
- **Q3/Q7, sure:** `an_edge_runs_on_past_a_corner_only_the_way_it_came` builds its proof for an ordinary line with `Behind::end_of_chart` (`injective.rs:35556`). That shows the door can forge a proof. `Behind::of` with no facing lines would do.
- **Q4, likely:** where a collapsed side merges into an existing clip, `collapsed` and `ends_here` are set but `behind` and `at` stay the line's. A run-on to the collapse then depends on the wrong line's proof. It can only refuse.
- **Q6, sure:** the possible loss over a box is disclosed, but only on a row this PR closes. No open row carries it.
- **Q8, sure:** `present_chart` gains another long inline block. `past_corner`'s doc has a line of about 125 characters.

## Not checked

- Any whole body: `sweep` was not built, and no boxed body with two-arm walls was tried.
- The body's cost table and slow rows. The fuzz row at the PR's seed.
- The oracle on cones, spheres and splines, on faces that wind the turn, and in poses.
- Mutant "`reaching` dropped" against the rows (oracle only).

The clone is back at the frozen head and clean. Scratch is in the scratch folder: `r12071-oracle.rs`, `r12071-scratch.patch`, `r12071-mutate.py`, `r12071-mut.sh` and the logs.
