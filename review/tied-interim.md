# Review: PR 8153, tied-interim (single FULL), frozen head `1ebad3427d`

**Verdict: APPROVE-WITH-FIXES.** The code does what the ruling asks. It fires only on a `Split` at a
near vertex with a kept tie, and every guard has a mutant that reds its row. But the record
understates the interim's cost at this head: **8** certified walks move, at 3 tied vertices, not
4 at 2. And the exit breaks three of PR 8142's own rows once the two PRs are merged.
Evidence is in `review/tied-interim-census/` on this branch: the census door at the head against
main's walk (one binary, `TMP_NO_TIE`), the mutant scripts, and the 8142 merge.

## Claims
1. **Only the boss's 4 certified walks move: FALSIFIED (demonstrated).** 8 walks of
   `a_boss_over_a_hole_by_pose` move from `Embedded` to `Uncertified{Vertex,SecondOrder}`:
   8v1 (pairs 4v1/11v1 ×2 and 4v1/12v1 ×2), 11v1 (7v1/8v1 ×2) and **12v1** (8v3/10v1 ×2)
   (`cmp.txt`). No other certified walk moves. The PR's 4 come from `measure/tied-interim/`, and
   that measurement was taken at `63ad5d231`, before the ruling's placement (`166a8abc9`) and on
   an older main. In the boss, the refusing pairs are the tie's own two walls (`TMPTIE` sides), so
   no reading of "whose tie" would spare them.
2. **Fires exactly where first order fails at a decided tie: HOLDS.** The exit converts only
   `Outcome::Split` (`injective.rs:11335`), on `near.vertices` (`:11346`). Mutants, each run:
   - `before` reds the row at "a tie at a pair the ruling's plane parts";
   - `nonear` reds it at "a tie at the wall's far end";
   - `drop` reds it at "a tie … kept on the wall", and reds the body row (the plate ∪ cutter
     reads `Budget{Depth 40}`).
3. **Names the right vertex: HOLDS.** The `first` mutant reds the row at "the vertex named is the
   tied one".
4. **Coincident lines are not a tie: HOLDS.** `settle` maps `StraightPair` to no kept fact
   (`tied_vertex.rs:311`, `:381`). The `straight` mutant (tier 3 keeps a `StraightPair` as a tie)
   reds the slit row at "no tie kept at the tip". With that assert removed, the row's embedding
   half reds on its own too (`Vertex(6v3)`, `SecondOrder`).
5. **What moved is what the PR lists: HOLDS in kind, FALSIFIED in counts.** Every move ends in
   `Uncertified{Vertex,SecondOrder}`. At the head the moves are:
   - from `Vertex,Departure` 786 (the body says 792);
   - from `Edge,Departure` 780 (753);
   - from `Budget` 281 (288);
   - from `Crosses` 231 (221);
   - from an `End` edge 128 (128);
   - from `Embedded` 8 (4).

   The head has 2214 vertex refusals, all at depth 0 (the body says 2240), and 2357 refusals in
   all, one of them at depth 10, `CUSP_DEPTH` (the body says 2382). No refusal is made at the
   depth floor. The walk takes 855.9 s with main's walk and 22.7 s at the head.

   The stated cause of the pre-empted `Crosses` is right: `clearance.rs:1909` ranks a crossing
   first, `:2236` breaks at the first finding, and the walk is a sequential frontier loop
   (`:2026`). The new issue row describes the class truly, but it says 221 where the head has 231.
6. **The `End` arm and the tie arm compose: HOLDS.** The `End` arm returns `Refuse` before the
   exit can read anything, and the walk is sequential, so the order is deterministic. The 128
   moved walks end on a different pair, the horn, reached earlier in walk order. No `End` refusal
   is renamed.
7. **Composition with 8142: the shape HOLDS, the behaviour does not (demonstrated).**
   - The merge conflicts only on docs, on `Facts` (`tied` beside 8142's `ties`) and on the kiss
     row. 8142's `tied_apart` lands inside `first_order`'s separators, ahead of the exit.
   - But 8142's `End` arm now returns `Split{SecondOrder}`, and `tied_apart` can fail at depth 0
     and certify deeper. Both of those splits fall into this exit and refuse at once.
   - On the merge, 3 of 8142's rows go red that pass on 8142 alone (`8142-alone.txt`):
     - `a_declared_wedge_0_kiss_holds_by_the_second_order_arm` (one refusal);
     - `a_box_over_the_cusp_line_answers_every_op` (`Vertex(6v1)`, `SecondOrder`);
     - `a_plane_tangent_to_a_hole_answers_every_op` (`Vertex(11v1)`, `SecondOrder`).
   - Only the tie exit and the lens exit emit `Vertex/SecondOrder`, and the lens exit is in 8142
     alone too, so this is the tie exit's doing. No run with the exit switched off on the merge.
   - Not blocking, per the brief, but whichever PR lands second has to reconcile it.
8. **CI on the frozen head: HOLDS.** Run 47218561734, `test (kernel)`, is red only on:
   - the cone-legs row, at all three eps rows;
   - the two slow-set rows. Both are red on main `af6397232` without this PR, with the same
     messages ("refuses uncertified: Embedded", "refuses off the nodes: Holds"; opt-level 1, as CI
     runs them).

   The census harness reds 4 tests (the `grazing_plane` row ×2, `seam_split_census`,
   `bisector_nodes::a_rim_near_a_node`). The same 4 are red with `TMP_NO_TIE`, so they are not
   this PR's.

## Findings
- **MAJOR-1 (DEMONSTRATED): the stated cost is half the real one.** These say "4 walks at 8v1
  and 11v1", where the head has 8 walks at 8v1, 11v1 and 12v1:
  - the PR body's "Cost of the decided interim";
  - the parent row's new "A witness the arm must recover" section
    (`a-tangent-contact-…-at-no-depth.md:67`).

  Ev's retroactive read relies on these. The fix is text only: re-measure at the merge head.
- **MAJOR-2 (DEMONSTRATED; for whichever of 8153 and 8142 lands second): the merge reds 8142's
  kiss, cusp-line box and plane-tangent rows** (claim 7). "When PR 8142's second-order arm lands,
  it is one more separator tried before this exit" is true of the code's shape. But a
  certificate 8142 reaches only after a split, like main's boss, is refused at depth 0.
- **MINOR: the measurement behind the body is stale.** `measure/tied-interim/` (`63ad5d231`)
  measured the pre-ruling placement. The body's table (792/753/288/128/221/4) has no committed
  run behind it, and every count differs at the head (claim 5).
- **MINOR: the unit row is not closed.** `a-cell-holding-a-tied-vertex-refuses-second-order-at-once.md`
  is still `status: dispatched`, and the brief says the row closes on the branch.
- **MINOR: the new issue row's count.** It says 221 `Crosses` moved; the head has 231.
- **NOTE:** at `bisector_nodes::the_tee_and_the_capped_cross…`, a pair at tied vertex 5v1 still
  refuses `Departure` at depth 0, through `first_order`'s own `Refuse` (4 walks, unchanged from
  main). The exit renames splits only, as the ruling says. The unit's "a cell holding a tied
  vertex refuses `SecondOrder`" is not literally true everywhere.
- **NOTE:** the tour walk was not run, so nothing guards the claim that no tour body has a tie
  (it rests on PR 8097's trace). An untied body cannot move: `tied` is empty and `departure`
  then equals `first_order`, which holds by inspection.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q8 was partial: `injective.rs` is 37k lines, so I read
the `Facts`, `Near`, `Piece` and `departure`/`first_order` regions end to end.
Q5: not exercised.
- `injective.rs:11320-11325` (sure): `departure`'s doc gives as its reason "every smaller pair
  holding it fails alike". The boss falsifies that: main certifies it at depth 6–8. `git blame`
  dates the sentence to 22:02Z, after the lane's own trace, so the comment asserts what the PR
  body refutes (Q2/Q4).
- `injective.rs:507`, against 8142's `Facts::ties` (likely): two spellings of one kept fact.
  - `tied` is a `BTreeSet` of vertices with a non-empty `ties(v)`.
  - 8142 keeps a `BTreeMap<VertexKey, Vec<Tie>>` with an entry for every vertex, and drops a tie
    whose arm lever does not cross.
  - A merge that derives one from the other (`contains_key`, or "the vec is non-empty") changes
    where the exit fires.
  - The same class to sweep: `singular` and `collapsed()` as per-face copies of vertex facts.
- `injective.rs:11338-11345` (unsure): `tied` checks both pieces' facts, although a vertex in
  `near.vertices` belongs to both faces and its tie is body-level. The "kept on the wall / on the
  corner" rows test a divergence `Facts::of` cannot produce. That looks like a fixture artefact.
- `injective.rs:11347`, `:11432`, and the lens exit (likely): a third and fourth hand-built
  `Uncertified{…, SecondOrder}` in one function's reach. The same at `clearance.rs:2473`. There is
  no one constructor for "the second-order arm is not built here".
- `a_tied_vertex_is_kept_as_a_fact.rs` (`refuses_at_its_ties`) (likely, Q3): the row pins the type
  and the vertex but not the depth. A mutant that renamed main's depth-40 refusal to
  `SecondOrder` (option (c)) would pass it. "At once" is pinned only by the topo presentation row.
- `self_intersection_proves_injectivity.rs:786-809` (likely, Q3): the kiss row now accepts either
  the strut or either horn, "whichever pair the walk reads first". The row cannot red if the walk
  order changes which one is named. It pins a set, not the arm the kiss needs.
- PR body, "Not done" (sure, Q6): the brief asks for the tour walk to show nothing moves, and it
  was skipped with a reason but no schedule.
- PR body, sweep §5 (unsure): the stated blind spot (`certify_self` with 0 or 2+ near edges, and
  the monotone path) was checked only on the census corpus, and the counts it gives are stale.
