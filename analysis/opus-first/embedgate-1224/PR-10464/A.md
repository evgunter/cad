

**Verdict: NOT-MERGEABLE-AS-IS**, for one MAJOR. It needs either a small guard or a plain decision to accept 2ε. The rest of the reading held up.

"Off" below means the head with `flat_walls_part` returning `None` at run time. It stands in for main; I did not build main.

## Findings

**MAJOR (sure, run). ε is spent twice, not once.** `crates/topo/src/injective.rs:24736-24743`, `:24751-24761`; PR body, point 3.
- `vertices_on_plane` holds the *stored* vertex within ε of each plane. What `psi` signs is that vertex placed on the wall's own plane. With slips on both planes it lies up to ε(1+|cos θ|) across the partner, so nearly 2ε at a shallow fold.
- The carrier arm decides that value `Zero` within ε (`sign_on`'s `Zero::Point` and `side_on`). The new reading never does.
- **Body:** a wedge on a 1 m hinge, 1 m wide, top rising 15ε, both planes slipped 0.95ε into it. Tier 3 passes it. The two faces cross 1.9ε deep, over a strip 0.127 m wide along the whole hinge.
- **Answers on it:** head says `Embedded`, for the pair and for the whole body, at both scalars and at 1e-6, 1e-9 and 1e-12. Off (1e-9) refuses it, `Budget(Pairs)`.
- **My oracle:** 50,000 random pairs at 1e-9 and 40,000 each at 1e-6 and 1e-12. Worst certified depth and worst (reach × sine) are both 1.94ε. The slips were capped at 0.97ε, so the bound is 2ε.
- **What it breaks:** `docs/DESIGN.md`, "How far the lower orders could carry them across each other is conceded only within ε", and the module's grant of ε over the lesser sine ("A corner at a listed vertex").
- **Fairness:** on the other six slopes I tried (30ε to 0.5) Off also certifies the 1.9ε slip, so other arms already concede this. The new arm widens an existing looseness, and its text says the opposite.
- **On a fix:** I tried deciding `psi` at the two placed ends `Zero`. It refuses the wedge and keeps all 12 new unit rows green. It also reds `a_notched_plate_over_a_family_ends_at_its_verdict` (seen at 1e-6), probably because a family's enclosure is too wide. Tier 3's recorded residuals may serve better.
- **No row covers it:** the fold row has no slip, and the met-past row dips only square faces.

**MINOR (sure, run). A pair that never passes is asked at every cell.** `injective.rs:24691-24694`.
- With one edge near, the answer depends only on the pair and that edge, never on the cell. It is recomputed each time.
- `tongue_rows::at_f64` made 158,030 calls before my time limit, all on one face pair and all `None`. `revolved_notch_bodies::at_f64` made 3,422, all `None`.
- `the_control_tongues_needle…` took 193 and 176 s with the reading, 164 and 158 s without (unoptimised, shared machine). So the PR body's "costs nothing that shows" is not true of this row.

**MINOR (sure, inspection). "A pair that shares more is asked where its cells have left the rest" can never certify where the rest includes another vertex.** `injective.rs:24693-24694`, `:24701`.
- Such a vertex is within ε of both planes, so its value is at most 2ε. That is inside the band, and the loop always refuses it.
- The `near.vertices` guard is therefore only a shortcut on a real body. Its red row uses a "shared" vertex 1 m off the plane, which tier 3 cannot produce.

**MINOR (sure, inspection). `departure`'s doc calls itself "the one place they are listed" for the separators and their order** (above `injective.rs:23438`; the module docs point there). The new reading runs before all of them and is not in the list.

**MINOR (likely, inspection). The hull claim skips the end pins.** `injective.rs:24731-24733`.
- An edge's carrier may end up to ε from its vertex, so the face is in the hull only to within ε.
- Far vertices absorb this in the band. At a shared end it adds up to ε·sin θ to the depth above.
- The module docs count this as `r` ("The sliver past a corner's unspelled rim"). The new text does not mention it.

**MINOR (sure, inspection). One tracker page contradicts itself.** `work/embed/the-crossing-proofs-search-runs-away-in-memory-over-a-family.md:103-106`.
- It still says the renamed row is "the slow row", watches the search's memory and fails at 1 GB under main's search. The new note at its end says the row no longer reaches the search.
- The sweep file's name and header (`a_notched_plate_over_a_family_ends_at_its_pairs.rs:1-8`) also still describe the old outcome.

**NOTE (sure, inspection).** In `a_budget_refusal_names_its_two_faces…` the rod abandons 0 pairs. So its `Uncertified` leg can no longer show that the ask ended. The plate's `Budget(Depth)` leg does.

**NOTE (sure, run).** Starting `least` from the two planes' sine (`:24799`) is held by no row. Removing it leaves the 12 rows green and the oracle clean.

## Claims that held

- **Hull (1):** holes, dents, slits and bridges are fine by inspection, since every row of every loop is read. A lone vertex lies inside the outer hull. An edge with no carrier refuses.
- **Every other vertex (2):** a vertex under another key at a shared end reads in band and refuses.
- **Other cells (4):** the certificate is about the whole pair, so ignoring the cell is safe.
- **Least sine (3):** no certified meeting lay farther than 3ε/sine + 3ε from the shared edge. Reach stayed under 0.18 of the extent. Without the rule, reach grew to 4e8 times the extent.
- **No crossing certified beyond the 2ε above (5):** lengths 3e-9 to 1e3 m at 1e-9, convex and dented, turned and moved.
- **Turn (6):** it matches the carrier arm. An absent class holds nothing, as there.
- **No pair newly refused (7), by inspection:** the only new refusal is `TurnContradicted`, which a sound body should not reach.
- **The narrower guard:** the body states it rightly. By its text, the topo row still covers values a tenth wide.

**Mutants at 1e-9.** I ran nine of the body's table against the new unit rows and `convex_wall_rows`: no reading, ends not asked, third vertex, both sides, least sine, band, turn, arc, and the planes' sine alone (that last one is mine). The first eight went red where the table says.

**Rows of the other crates.** The PR's two sweep and two editor-core rows pass. With the reading off, three go red and the pipe row stays green, as it should.

## Ratings

- **Idiom and structure: 4.** Small, well placed, and reuses `parts`, `departing` and `held_to_turns`.
- **Test quality: 4.** Nearly every guard has a row that goes red. The missing case is slip at a shallow angle, which is where the fault is.
- **Honesty of docs and comments: 3.** Limits and moved rows are disclosed with care. "ε is spent once" is false, and the separator list is stale.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Most important first.

- **Q2, Q5 (sure).** `injective.rs:24718-24768`: about 50 lines of argument over about 55 of code, and the one load-bearing premise is the wrong one. The "Why beside `sign_on`" paragraph is history of a measured case.
- **Q1 (sure).** `injective.rs:24781`: the closure `straight` is `line_edge` (`:15731`) spelled again, and that function's doc calls itself "the one test".
- **Q7 (likely).** `flat_walls_part` answers a question about a face pair from inside a per-cell function. Asking it once per pair would remove the repeat cost and the "asked once" text.
- **Q7 (unsure).** `wall_at_its_vertices` returns `Departs` but only ever `At`, so its caller has a dead `else`.
- **Q3 (sure).** `convex_wall_rows`' two hook rows say in their own docs that they stay green without the guard. They are body-level checks, not guards of this reading.
- **Q4 (likely).** `work/embedcorner/a-strip-middle-is-read-by-no-presentation-…-spend-the-pair-budget.md:275-279` describes what the two restated rows "pin", which is no longer what they ask. Other rows naming them may be stale too.

## Not checked

- Main itself, topo's whole fast and slow sets, clippy, and `the_sector_slivers…` and the slot row in `contact9`.
- The trial merge on `embedgate/gate`.
- The table's "vertex in the band taken as off the plane" mutant, and the search with its family stop removed.
- A body with a bridged hole or a slit, run rather than read.
- Mutants at 1e-6 and 1e-12.

