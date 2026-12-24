
**Review report, PR 10464** (frozen head `374247ebc2`)

**Verdict: APPROVE-WITH-FIXES.** No pair was certified that meets anywhere but beside the shared edge. But the concession there is about 2ε, not the one ε the PR claims. The new body rows also stay green without the reading on this base. I made my mutants run-time switches in one build; "reading off" means `flat_walls_part` returns `None`.

## Findings

**MAJOR 1. ε is conceded twice, not "spent once".** `injective.rs:24738-24743`, `24786-24792`; PR body point 3 and "No new bound". Sure, demonstrated.
- `vertices_on_plane` holds the *stored* vertex within ε of each plane. The wall's own corner is that vertex's foot on the wall's plane, up to ε further off.
- At a shallow wedge the partner's plane can therefore read that corner almost 2ε off. The arm computes this value (`value(from)`) but never decides it.
- **Unit oracle:** certified pairs that meet had a corner up to 1.96ε across the partner's plane. Past the shared edge's end they met up to 1.94 ε/sine; the module grants "no farther than ε over the lesser departure sine".
- **Bodies tier 3 passes:** a wedge (slopes 0.01, 0.1, 0.5) and a leaning groove end wall (leans 8 and 2), each plane slipped 0.95ε so the faces cross about 1.9ε deep. All read `Embedded`; the groove bodies did so with no split, at 1e-6, 1e-9 and 1e-12.
- **Not a verdict regression.** With the reading off, all these bodies are `Embedded` too, I believe through the plane through the edge, which concedes ε per face. The old carrier arm did decide this value within ε (`side_on`, `is_zero`), so the new arm is the looser carrier arm. If the contract is one ε for the pair, main breaks it too, and that needs its own row.
- **A fix I tried:** decide `is_zero(value(end))` for both ends. All 12 new unit and groove rows stay green, and a 1.9ε pair falls through to the old arms.

**MAJOR 2. The new body rows do not test the reading, and the PR's motivation is stale on this base.** Sure, demonstrated.
- With the reading off, `convex_wall_rows` (all six) and `the_wall_over_a_slots_blunt_end…` pass at 1e-6, 1e-9 and 1e-12. The body's table says the groove rows go red at 1e-9 and 1e-12, and the slot's at 1e-12.
- The cause is already in the merge base: `FINE_SPLITS` (`clearance.rs:816`), splitting past the depth floor. With the reading off *and* that set to 0, I get exactly the table's reds. The table looks measured without it.
- These are therefore false here:
  - "Two kinds of wall used to be refused `Uncertified`" (PR body), as far as these two witnesses show;
  - the "Red, `Uncertified`" sentences at `convex_wall_rows.rs:127` and `contact9_side_codes.rs:313`;
  - "far under the smallest cell the question reads" (`convex_wall_rows.rs:4`).
- The gate table, and "refused there without it" in `work/embedcorner/a-plane-face-whose-every-vertex…md:127`, should be measured again on a gate merged with this base. I did not run the gate.
- What the reading still buys here is fewer splits (0 against 62–294 on my groove bodies), and an answer where the budget ran out: the sweep plate over a tenth is `Budget(Pairs)` without it.

**MINOR 3. A pair that can never pass is asked in cell after cell.** `injective.rs:24690-24694`. Sure, demonstrated.
- The doc says a pair that shares more "is asked where its cells have left the rest". Any third shared vertex is on both planes, so its value is never decided past the band and the answer is always `None`.
- A slab's top and side sharing two collinear edges: 58 of 58 asks unread, and 214 of 214 with a 1 mm groove.
- Each ask is cheap, but nothing remembers the answer, though it depends on no cell.
- So the near-vertex guard (`:24701`) only saves time. Its fixture (vertex 13 near, yet off the plane) is one no finished body can produce.

**MINOR 4. The separator lists were not updated.** Sure, by inspection.
- `departure`'s doc (`:23372`) is "the one place they are listed" and omits this arm, which is tried first.
- The module docs (`:63`) say each arm's sign is read off a `Presented` face, and `strip`'s soundness argument (`:2580`) says every separator signs the presented rectangle. Both are now false.

**MINOR 5. "Every pair of a polyhedron's faces across one edge is now certified in its first cell" is false.** PR body "What moved", and the tracker note at `…every-vertex…md:135`. Pairs sharing two collinear edges split (finding 3), and so does the PR's own `9v1/13v3`. Two dented faces that each cross the other's plane are not read either (inspection). Sure.

**MINOR 6. The sine at one shared end is untested.** `:24810` region. Skipping edges that leave the shared edge's first end keeps all 12 rows green. My oracle then finds 191 pairs certified that meet beyond the bound, up to 637 times the faces' run. The met-past row tilts only vertex 2. Sure, demonstrated.

**NOTE 7.** The planes' own sine in `least` (`:24799`) looks redundant. No edge of the wall leaves the partner's plane more steeply than the wall itself does, bar the ε at the ends. Dropping it turned no row red and changed no oracle answer. Likely.

**NOTE 8.** Taking an in-band vertex by its sign also reddens the parted row, not the touching row alone as the table says. The row's own doc is right; mutant shapes may differ.

## Claims

1. **Hull:** holds by inspection for holes, slits, bridges and a lone-vertex loop. Edge ends off their vertices stay within ε, against vertices decided past Kε.
2. **Every other vertex:** holds. Every edge's two ends are read, by key, so a twin at a shared end's point is refused.
3. **Concession:** fails, finding 1.
4. **Certified for more than asked:** sound; the answer is for the whole faces, and other pairs are still read.
5. **Oracle:** direct geometry on polygons convex and not, sizes 1e-9 to 1e3, turned, moved up to 1e3, slips to 0.99ε. At 1e-9, two seeds gave about 102,000 pairs and 52,000 certified; 1e-6 and 1e-12 had 21,465 pairs each. None met beyond 2ε/sine.
6. **Turn:** holds; dropping it reddens the turn row. An absent class holds nothing, as before.
7. **Cost and restated rows:**
   - I found no newly refused pair.
   - The sweep, comb, sector-sliver and family-plate rows go red with the reading off. The pipe row stays green, as it should.
   - The narrowed guard is stated rightly: both topo rows go red with the family stop removed (default ε).
8. **Rows:** the unit rows' table entries reproduce at the default ε, bar note 8. The body rows' do not, finding 2.

## Ratings

- **Idiom and structure: 4.** Small, reuses `parts`, `extent_of` and `held_to_turns`; loses a point for the repeated asks and the redundant term.
- **Test quality: 3.** The unit rows are sharp, but the body rows guard nothing here and one end is untested.
- **Honesty of docs and comments: 3.** Candid about the narrowed guard and the hook rows; "spent once", the table's body rows and "every pair" are wrong.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7.

- **Most important (Q4, sure):** the unlisted arm, finding 4. Other prose that assumes "presented first" is worth a sweep.
- **Q3 (sure):** the two hook rows say themselves that they stay green without the guard. With finding 2, the whole `convex_wall_rows` file pins only existing behaviour.
- **Q2 (likely):** `wall_at_its_vertices` has about 45 lines of argument for 45 of code. "Why beside `sign_on`" is a measurement story (5e-10 m, 4e-10 m) that no row holds.
- **Q1 (likely):** this is a second carrier arm beside separator 1, with the same turn check and `parts` call but a different rule for the zero. Finding 1 lives in that difference.
- **Q7 (unsure):** each vertex is evaluated at least twice, once per edge. Reading the vertices once and then the edges at the ends would show the two rules apart.
- **Q5 (unsure):** `a_notched_plate_over_a_family_ends_at_its_pairs.rs` no longer has a row that ends at its pairs.

## Not checked

- The gate table, timings, full suites, clippy, the slow rows and the slow list beyond reading its diff.
- `editor-core` and `sweep` rows at any ε but the default.
- Holes and slits by running (inspection only).
- Slips on real bodies other than the wedge and the groove.
