# Review report, PR 12077

**Verdict: APPROVE-WITH-FIXES.** No crossing or fold was certified in anything I ran, no circle pair answers differently, and no body that the change-off build embeds refuses or costs more. The fixes are to rows and doc sentences; no code path needs changing.

Everything below ran at head 2404fc19 in a clone of its own. "Off" means `one_spline` forced to `None` by an env switch I compiled in.

## Findings

**MINOR 1. Three of the new guards have no row that goes red, and `on_edges` is one of them.** `crates/topo/src/injective.rs:31409-31416`. Sure, demonstrated.
- Dropped `a.on_edges` in `seam_of`: all 14 seam rows pass (the PR's 6 spline rows and the 8 circle rows), and my 800 turn and near-fold configurations answer the same.
- Dropped `one_side_edge(..).is_none()`: the same.
- Dropped the test that a side's edges are among the two: the same.
- By inspection, `Along::under_graph` (6652) and `On::holds` (26689) refuse the same sides later, so these look redundant rather than unsound.
- The PR body's soundness bullet rests on `on_edges`; nothing pins it at `seam_of`.

**MINOR 2. "Each edge runs on from it" is unpinned.** `injective.rs:31446-31447`; row `spline_seam_rows.rs:323`. Sure, demonstrated.
- With both `certified_hi(a0) < certified_lo(a1)` tests dropped, the PR's rows all pass.
- `one_spline` then takes two spans that run down (answering `(1.0, 0.0)`) and a piece of no length.
- The row's "Red if" does not list this condition.

**MINOR 3. `one_spline` takes two edges whose meeting parameter is one wide bracket.** `injective.rs:31445`; doc 31427-31430. Sure, demonstrated.
- Spans `[0, B]` and `[B, 1]` with `B = 0.4 ± 1e-3` on both answer `Some((0.0, 1.0))`.
- The doc says "both spans hold one parameter... so the spans overlap nowhere"; these may overlap by 2e-3.
- The net is compared by `one_value`, whose doc says "two brackets alike are not one value"; the parameter is compared by equal ends.
- I see no unsoundness (by inspection): the graph is over the hull, and an overlap or gap only adds zeros that the rate check must then refuse.

**NOTE 4. A closed spline cut in two is taken.** `injective.rs:31441`. Sure for the answer (run), likely for the consequence (inspection).
- Pieces with ends `[2,1]` and `[1,2]` answer `Some((0,1))`, with `closed` false.
- Near the second meeting, the piece would be the whole loop, which builds no graph: a withheld certificate, as before.
- The doc lists what is not taken and is silent on this.

**NOTE 5. The doc's argument for V is not what the code relies on.** `injective.rs:31327-31335`; code 31590-31592, 31615. Sure, inspection, with rows run.
- `m` is read once, from both headings at the carrier's point at the piece's middle, as `bisector`'s own doc says ("Only a separator: `sign_on` decides").
- Soundness is `sign_on`'s rate over each whole rectangle. The sentence "so one wall leaves the graph one way… all through the turn" reads as the reason.
- Held against rows: walls going 0° to 180° inside one cell, and near folds from 1e-15 to 1.9 r, are never certified where they meet. They are certified where the fold line lies just outside the cell, which is right.

**NOTE 6. Two existing sweep rows move to the nightly set, unsaid.** `.config/nextest.toml:5303-5304, 5962`. Sure, inspection.
- `a_slanted_strut_of_a_list_turns` (0.5 s) and `a_strut_to_a_walls_point_turns_flat_and_refuses_a_fold_and_a_pinch` (0.25 s).
- The body names only the dart.

**NOTE 7. The P1 row's refusals reproduce at head; its cause I did not trace.** `work/embedgate/two-walls-of-a-loft-beside-a-walls-point-refuse-departure.md`. Sure, run.
- y = 1.5 and 1.2, no turn: `Uncertified`, `Departure`, 3v1/4v1 at edge 5v1. y = 0: the same pair, one seam turned.
- The row does not say that at ε 1e-6 all three spend the pair budget instead (about 119 s each); at 1.37e-12 they refuse as at 1e-9.
- My receipts read 8,112 and 12,450 splits against the row's 5,592 and 10,240; the row is of another main.
- `work.py lint` passes.

## What held

| Claim | What I ran | Result |
|---|---|---|
| 3. Crossing beside the turn | About 19,000 configurations: six shapes, cells 0.1, 1e-3, 1e-6, from 1 ε to 0.5 r past, posed and mirrored, edges in either order, either face first | None certified, at 1e-9 only |
| 4. Near fold | 264 near-fold and 0-to-180° cases, at three ε | None certified where the walls meet |
| 2, 5. Sides and spans | One cell below V and one across; one off the vertex; pieces of 1e-9 and 1e-7 joined to long ones | All parted; pieces tight (0.39899999 to 0.40100001 for r = 1e-3) |
| 6. Circles | The eight `seam_rows` at three ε | Pass; for a conic `span` is `None` and the code is the old path |
| 8. Bodies | 22 lofts with turned seams, at three ε, on and off | Every one that builds is embedded on and refused off, but a dart to 0.001 at 1e-6, which spends the budget both ways; the two lofts with no turn agree on and off, splits too |
| 9. Mutants | Change off; span cut to one edge; vertex, parameter, net compares dropped; one edge listed | Each turns the row red that its "Red if" names |

- **Monotone (inspection).** `graphs_part` is an `any` (28789), and where the new seam is `Some` the old code returned no graph, so the change can only add a certificate.
- **No refusing body made.** My lofts meant to cross were refused by the loft itself or turned out valid, so "must refuse" rests on the unit rows alone.

## Ratings

- **Idiom and structure: 4.** One function for both carriers, with a small `Seam`; but `listed` (31577) applies the circle's `lists_both` to a spline seam, where it is always false.
- **Test quality: 3.** The positive rows and the cross row's control are good; three guards and one condition go unpinned, and one assertion loosens.
- **Honesty of docs and comments: 4.** The body is candid about what is not reached; findings 3 and 5 are sentences stronger than the code.

## Style

- **Q3, matters most.** `the_graph_over_two_pieces_holds_both_cells_parameters` (`spline_seam_rows.rs:251`) asserts only that the piece holds both cells. The whole span passes it, so it gets easier as the piece gets looser. Sure.
- **Q3.** The fold row has no control showing that its cells are ones a graph is offered to; with the change off it passes. My near-fold rows show that they are. Likely.
- **Q1.** The ends-equal compare is written inline at 31445 and as `same` in `seam_params` (6724). Sure.
- **Q1.** `seam_of`'s spline arm (31409) restates `On::holds` (26689). Likely one of a class: look at other callers that pre-filter what `sign_on` re-checks.
- **Q2.** The 15-line doc paragraph on the turn defends a one-line change, and its reason is the choice of `m` (finding 5). Likely.
- **Q5.** `seam_of`'s doc says "the pair shares one or more than two"; the code reads the edges near the cell. Older wording, kept. Likely.
- **Q7.** `Seam.span` is `Some` exactly for splines, so it doubles as the carrier's kind in `seam_of`'s match. Unsure.
- Q4, Q6, Q8 exercised: nothing found.

## Not checked

- Reversed faces: my fixture only flipped `sense`, and nothing was presented, so those rows are vacuous.
- A body at `Interval`, and a posed body.
- The two mutants in `sign_on` (a wall signed at its cell's middle; ways off the strut read along it alone).
- The crossing sweep's negative controls: their output was captured and not kept.
- The P1 row's cause, the PR's 432-test comparison, clippy, fmt, the gates.
- The `pinned_corners` body the PR says it does not reach.
- The crossing sweep at 1e-6 and 1.37e-12.

## Housekeeping

- Tracked files are restored and `target` is deleted; `r12077-*` scratch files remain, two of them under `crates/`.
- Once I stopped my own test run with `pkill -f` on the binary's name plus its filter, rather than by pid. Another worktree runs a binary of the same name; the filter makes a hit on it unlikely, but I cannot rule it out.
- Nothing here came from memory.