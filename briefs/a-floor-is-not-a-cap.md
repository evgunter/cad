# Unit: a search that can cut no finer says so, and one whose work ran out says that

Row (P1): `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, **unit 4** of its list. Read the whole row on the branch `scalar/no-cap-picks-an-answer` (PR 10551, in its fix pass): its section "Units 2 and 3" has what each bound does when it is spent, and unit 1's section says what `geom_core::work` and `geom_core::descent` give you. Text: `docs/DESIGN.md` `[failure]`. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-floor-is-not-a-cap` from `origin/main` (`e8d662c96e4` or later).

**In one line.** Two things end a search short of an answer. At a **floor**, finer pieces say nothing new (the `f64` grid, a width past which nothing is read, no span left to cut): more work does not help, and the ending is the question's own. At a **cap**, the allowed work ran out: more work might. Four places file one under the other's name.

## The four

1. **`geom-brep` `pair_section/ruling.rs`, `spent_on`**: `cell.width() <= FLOOR || self.spent > BUDGET`, asked at six sites. Both end in `escalate`, which says that a margin is in the band. That is true at the floor and false at the budget.
   In the same file, the list says that a spent `BUDGET` goes on through `split_piece` and `winds_about` with `winds_partner` false, and the section is still answered. `[failure]` does not allow that: a spent cap refuses, or the bound is part of the construction and its docs say so. Find which it can be.
2. **`topo` `clearance.rs`, `CellBudget`**: `Resolution`, `RunFloor` and `WitnessFloor` are floors by their own docs ("widening a budget does not move it"), beside `Depth`, `Pairs` and `WitnessCells`, which are caps.
3. **`editor-core` `drive.rs`, `BudgetKind::Resolution`**: the same, beside `Depth` and `Leaves`.
4. **`geom-brep` `carrier_image.rs`, `capped`**, of the second build: no span can take a knot (a floor), or the rounds or the knots are spent (caps). **Leave this one until PR 10551 is on main**, which rewrites that function's bounds. I will tell you.

## What to build

- Each of these stops becomes two, by type: no arm, name or message calls a floor a budget, and no spent budget is told as a margin in the band. The floor is asked first, so a search that ends at both says the floor.
- **No factor is handed anywhere in this unit.** None of the four takes the work factor today, so a cap here is not `Refusal::Capped`, whose recourse asks for a larger factor and would be untrue. It stands as the kernel's limit, with the token of `Counter` (`Allowed::fixed`) as its payload, as unit 1 left the hull subdivision and the cover. A budget that the caller states (`Budgets`, `DriveConfig`) stays the caller's, and its ending names that lever.
- Measure, and write on the row under unit 6, how far the allowance would have to travel for the first and the fourth to take the factor: from which public calls, through about how many signatures.

## What must not move

No answer. A question that answers today answers with the same bits, and one that refuses still refuses: what changes is what the refusal says and where it ranks. **If you find a caller that goes on after one kind of stop and not after the other, list it**, since splitting them asks it a question that it was never asked. Decide it, and say so in the body.

**Before you change what a site does, look on the tracker for why it is as it is** (`git grep -n '<constant or function>' origin/main -- work/`), and compare what is built from it through to its verdict. PR 10551 built and reviewed a change that a tracker row already said why not to make, and none of us had read the row.

## Coupled lanes

- PR 10551: `carrier_image.rs`, the docs of `ruling.rs`'s `SETTLE`, and the row. It should land within hours.
- PR 10435 (which way a planar loop turns): `topo`'s `loop_winding/turn.rs` and its callers. No contact expected.
- `clearance.rs` belongs to CLEAR and `drive.rs` to BOXFINISH: change what this unit needs and no more, and name the contact in the body.

## Done when

- the four stops are eight by type, each with a row that reaches it, or with the reason why none can;
- `[failure.taxonomy]` and the crates' README pages say what is now so, where they describe one of these;
- Python's tags and the viewer say the new arms, where they spell the old;
- a sweep by shape for a fifth: an `||` between a width and a count, a budget enum with a grid arm, a `None` that means both. Mend what is small, and put the rest on the row.

Letter M, tier SINGLE.
