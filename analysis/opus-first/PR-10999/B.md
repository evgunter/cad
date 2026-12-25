Review of PR 10999 at f27812262: NOT-MERGEABLE-AS-IS. Three demonstrated MAJORs: a split refuses when the touch is on its below side, a real rest is lost in silence, and on-plane cells are wrongly classed as carried.
  
  Merge base used: da49fa741. My probes are in `crates/editor-core/tests/<probe file>.rs`. 14 rows; 4 are red on the unmodified head (M1, M2 and M3).
  
  # MAJOR
  
  **M1. A touch made on a split's BELOW side refuses the whole split.** `eval/wire.rs` `OpOut::reading_made`, with `coincide.rs` `name_made`. DEMONSTRATED, sure.
  - `reading_made` looks cells up in `outputs[port].table()` under `body = port`. Each half's table appears to be keyed at body 0, so nothing is found at port 1. The split answers `Naming(Emission { "a coincidence row names a cell its input's table does not name" })`.
  - Smallest case: the PR's own crossed bars and its own plane x + y = 1, with the normal reversed (`the_corner_line_touch_is_recorded_on_the_side_below_too`).
  - Shared-corner wedges: all 28 of the 56 variants that face the tool that way refuse. The merge base builds all 56.
  - One side's touch takes both sides down. The rows with a touch in the PR only make it at port 0.
  - With 0 passed instead of `port` as a trial, all of these build.
  
  **M2. A real rest is lost in silence.** `product.rs` `gather_into` (the `told_apart` retain) and `framed.rs` `groups_past`. DEMONSTRATED on the unmodified head, sure.
  - Document: q rests on p's wall over y [0.5, 1.5] and runs into p over y [3, 3.5]. `p ⊔ q` is split at y = 2 (`a_carried_rest_whose_pair_overlapped_elsewhere_is_said_somewhere`).
  - The `⊔` reports only the overlap. It records nothing between two interpenetrating pieces, and it does not mention the rest.
  - The side holding only the rest has two solids touching over an area. At head it has 0 records, 0 touches and 0 unread. The merge base's product reports it (`InsideArrival`, `ConformalPatch`, class `Rest`).
  - So "a pair of carried cells was decided by the operand's doors" does not hold for a pair the `⊔` found overlapping. The touch is then neither recorded nor said, against [topology.records].
  - The ruling's "carried, not read again" may need a word on this case. That is a design point for you or Ev, not only a code fix.
  
  **M3. An operand edge or vertex lying ON the split plane is classed as carried, though the cut changed the material round it.** `made.rs` `MadeCells::of`, the `Fate::Held` arm with `holds_as`. DEMONSTRATED, sure.
  - `holds_as` compares carrier and bounds only. A cell on the plane keeps both and loses half its wedge, so an old overlap there can become a bare touch. The doc's "what two carried cells do to each other, the operand's cells already did" is false for these cells.
  - Document: two prisms with 129° corners on one shared edge, overlapping below y = 0, split by y = 0. Above, they meet only along the edge.
  - With equal heights, the result is 1 record where a `⊔` of the same upper halves gives 3. The two vertex–vertex touches are missing. The one edge touch is listed three times, and is also reported as could-not-look (`UnrecordedContact EdgeEdgeOverlap`) although a record of it exists.
  - Cause checked: treating held cells on the cut as made (via `lineage.on_the_cut()`) gives 3 records, 3 touches and 0 unread in all 56 variants.
  - I did not find a document where both edges are carried and all three touches vanish.
  
  # MINOR
  
  **m1. A made cell's touch does not settle where the carried pair that explains it is unread.** `census_of_made` under `record_at_rest`. DEMONSTRATED with M1 patched, sure of the symptom, likely on the cause.
  - q rests on p over y [0.5, 3] and overlaps beyond, split at y = 2. The two sides together list 18 touch rows and 4 could-not-look findings. The rest side has 5 records, two of them citing three rows each.
  - The one true statement, the face–face rest, is absent. The merge base said that alone, once.
  - It looks as if the pass re-mints the same record on each of its three passes. M3's triple row is the same symptom.
  - On the unmodified head this document refuses by M1.
  
  **m2. Five planted faults leave the PR's suite file green.** DEMONSTRATED: all 19 rows passed under each, run one at a time.
  - `lineage.grown()` cells not removed from carried
  - any held image counted as carried, without `holds_as`
  - `rows_before` ignored when citing
  - the bar left unchanged
  - parts of one operand solid read against each other
  
  Turning off carried pieces of divided cells was caught. I started a wider editor-core filter for the five, but it timed out after about 70 rows, so it is inconclusive. I did not run topo's own tests against them.
  
  **m3. Stale premise.** `census.rs:1066-1069` says a body's finish "searches for no other meeting ... so this is the one search". A split's and a shell's finish now search. BY-INSPECTION, sure. `topo/src/coincidence.rs` `CensusAtRest` ("two copies, two imported instances") is out of date the same way.
  
  # NOTE
  
  - **n1.** Two wedges stacked at z = 1 and split through the shared corner refuse `ContactCarry { Unread }`. The merge base does the same, so it is not this PR's. DEMONSTRATED.
  - **n2.** `atrest_carried_coincidence::a_part_instanced_twice_is_replayed_once` failed on its premise in my container, at head and at the merge base. I did not find out why. Compare it with the gate.
  - **n3.** The PR's Verification section was empty when I read it, and I looked up no gate run. This verdict vouches for none.
  
  # Claims
  
  1. **Falsified** (M3). A shell's moved cells and merged faces: no wrong class seen, but they are unpinned (m2).
  2. **Held where tested**: hollow box ⊔ rod, split two ways, shelled into 3 solids, and that shell split. I read the findings, not the descent maps. A piece bounded mostly by new walls was not tested.
  3. **Falsified** (M1, M3, m1). It holds for a touch at port 0 on edges the cut minted, and for a shell that leaves a buried block standing on its neighbour's cavity floor (1 record, at f64 and at Interval). Those records survived the later splits, shells, cuts, placements, mirror and assembly that I tried.
  4. **Not falsified.** No counterexample found. The argument for `S − offset_inward` reads sound, but I built no document aimed at breaking it.
  5. **Falsified** (M2). Elsewhere the removed findings were noise or are now records: hollow ⊔ rod shelled went from 64 unread to 0, and its split from 32 to 0. A part whose split made a touch, used once and twice, gives 3 carried touches and 1 carried interference either way.
  6. **Falsified in part.** A made touch can become a refusal (M1), and could-not-look findings appear for touches that were read (M3, m1). I did not separately test the curved case, which the PR's row covers.
  7. **Held for cost on assemblies.** Single debug runs of the whole document, head against base: 60 blocks split 4.0 s against 4.1 s, shelled 3.3 s against 3.1 s. One-solid results skip the read by inspection; I did not time them.
  8. **Partly.** The split's private descent reader is gone. See S1 to S3 for what is now parallel.
  
  # Using it: scope and ergonomics
  
  - For ordinary assemblies the change is a clear gain. Two blocks at rest, in 4 arrangements and 4 cuts, answer exactly as at the merge base. The noise after shelling or splitting an overlapping `⊔` is gone.
  - Which way the tool faces should not matter to a user. Today it decides whether the split builds, and the message names an internal table, so there is nothing for them to act on.
  - The findings of both sides are reported against the split node, so a reader of one side sees the other side's touches with no hint of which side they are on.
  
  ## Style
  
  Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 and Q8 only lightly. S1, S2 and S4 matter most.
  
  - **S1 (Q1).** `census.rs` `census_of_made` is a second hand-written pass list beside `census_with`: the same dozen calls in the same order, less some arms. A new pass has to be added to both, and nothing says so. Likely one of a class: look at the other census entry points. Sure.
  - **S2 (Q1).** Pair scoping now has two mechanisms in `PairCandidates`: `PairScope` by arrival, and `Candidates::made` by cell and solid. The second also needs `reads_faces` called by hand in four face-pair arms, so a fifth arm that forgets it reads everything. Sure.
  - **S3 (Q1).** "Whose meetings are decided" is spelled twice, as `Carry::censused` and `Framed::groups`, with two `retain`s in `gather_into` and a translation between them in `grouped_past`. Sure.
  - **S4 (Q2, Q4).** The carried/made rule rests on a prose argument in `MadeCells`' doc that nothing checks, and it is wrong for on-plane cells. The same argument is repeated in the README and in `groups_past`. Fix every copy. Sure.
  - **S5 (Q2).** "This door adds no material" is a precondition of `finish_made`, stated in prose at `census_of_made`, `finish_made` and the README. No type or argument carries it, and the blend is the next caller. Sure.
  - **S6 (Q7).** `name_made` takes `body` beside a table that is already one output's. That redundant argument is what made M1 possible. Likely.
  - **S7 (Q7).** `door_rows` infers "this door gathers" from whether the carry holds a census at the node, to decide who reports a row. The row could say it. Likely.
  - **S8 (Q7).** `grouped_past` maps a solid missing from its groups to 0, which is also a real group. A miss would silently merge groups. Unsure that it is reachable.
  - **S9 (Q1).** `made.rs` `cells()` repeats the vertex, edge and face chain in `SourceGeometry::of`. `name_made` repeats the row-to-`NamedCoincidence` mapping of `arrival_rows`. Sure.
  - **S10 (Q3).** `groups_past` has a unit row for a case that the PR says no document reaches. The case that does occur, a pair the operand reported as overlapping, has no row. Sure.
  - **S11.** Unwrapped long lines in the doc comments of `census_of_made` and `finish_made`. Sure.
  
  # Ratings
  
  - Idiom and structure: 3/5. `made.rs` is small and clear, but the census pass list and the pair scoping are now doubled.
  - Test quality: 2/5. The rows read every finding, which is good, but no made touch is tested on the below side, and five of six planted faults survived the suite file.
  - Honesty of docs and comments: 3/5. *Not yet* and coupling are stated plainly. The central "carried" sentence is false for on-plane cells, and "refuses nothing" is false by M1.
  
  # Branch, and what I did not get to
  
  Branch `<reviewer branch>`, commit <commit>. It holds the test file and its line in `all.rs`; the mutants and trial fixes are not on it. I saw nothing of any other reviewer's work.
  
  Not reached: STEP imports, dual scalars, binder families, shells with open faces, cone, torus and spline pieces, on-plane cells on curved pieces, and the Python and viewer surfaces.
