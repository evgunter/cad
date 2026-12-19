# EMBEDCORNER: fix pass for sectors-at-a-vertex (PR 9515), 2026-12-19

Review: `review/sectors-at-a-vertex.md` on `origin/embedcorner/review-sectors-at-a-vertex`
(`801917d4e9`), of head `a9ec510863`. APPROVE-WITH-FIXES, 0 MAJOR, 3 MINOR, 7 NOTE, style S1–S18.
Common terms: `briefs/fix-common-1219.md`.

## TAKEN
1. **M1: the body row on the gate.** `rest_nested_strut.rs:265` builds `Budgets` in full and fails
   to compile on the gate (E0063). Use the struct-update idiom (common terms). With the field added
   the reviewer found the gate refuses the union itself at `Interval` (as built and a hundred out),
   at `Vertex(18v1)` with `Departure`. Measure that on a gate merge of your own (MEASUREMENT ONLY
   branch). If it is the same remainder as item 2's, the row for item 2 names it and the body row's
   doc says what the gate does today; do not weaken the row on main.
2. **M2: the filed P2 follow-up.** Rewrite it from the reviewer's trace (run 50490840533): the
   horn is read 136 times in its whole root cell and never halved in the as-built pose, not "the far
   end rounds into reach". Remove the citation of an argument "in PR 9515's thread" (the PR has no
   thread); put the argument in the row itself.
3. **M3: pin the `!vertex_first` arm** (a line arriving at the vertex) with a `topo` row. The
   reviewer's mutant keeping the wrong half there passes 689 of 690 `injective::` rows; only the
   13 s slow sweep body row catches it (run 50493960238).
4. **Guard (3)** is `second.is_none()`, which also holds with the far end in reach on a two-edge
   face. Make the comment and PR body say what the guard is and why that is still sound.
5. **N1:** correct the PR body's "no new ε concession": the start's concession now acts along the
   line, same size.

## YOUR CALL
Other NOTEs and S1–S18: take every *sure* style finding; take or argue down the rest in a line of
the PR body. Coupling: PRs 9516 and 9520 land after this one; do not change their code.
