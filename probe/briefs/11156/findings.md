# Review of PR 11156 at 825136752d (merge base 838908d89d): NOT-MERGEABLE-AS-IS

The matching theorem and the three surgery changes held up. What fails is claim 1: joining in list order instead of nearest first gives some documents another body, and some a refusal that main does not give. Separately, the head cannot run hosted CI.

**The cause is the order alone, DEMONSTRATED.** I put a switch in the head that keeps its new surgery and restores main's nearest-first order. Every new refusal and every differing body that I replayed then equals main, and the refusals that the surgery itself cures (`pegs/301`, `wedge/1594`) stay cured.

## MAJOR

**1. The slow-set entry breaks hosted CI. DEMONSTRATED, sure.** `.config/nextest.toml` uses `test(/^a_join_builds_one_body_in_every_order::/)`, and `scripts/slow_set.py` takes only `test(=name)`. At this head "change filter" and "gate ok" fail and the test, lint and interval jobs are skipped. The body's 13,671 passes are on 4eeba145b9. The three names written out as `test(=...)` parse. Landed, it probably breaks the filter for later PRs too (BY-INSPECTION, likely).

**2. One Boolean on primitive operands builds another body than main. DEMONSTRATED, sure.** Unit ball at the origin, poles on z; square tube along x from 0 to 3, 0.4 m wide, 0.2 m bore, centred on the ball's seam plane. `tube ∩ ball` and `tube ∖ ball` keep a different piece of the seam edge.
- 39 of 384 such operations differ from main (four heights, 16 choices of the sketches' first corners).
- At the head, 12 drawn orders per operation at z = 0 give both bodies, and 50 of 576 draws refuse `RingHomingAmbiguous`. So "none gives another body" is false, and that refusal is not as rare as three unions.
- Main also gives two bodies here by the first corner, so the order-dependence is old. The PR changes which body a document gets.

**3. Documents that main builds refuse at the head. DEMONSTRATED, sure.**
- `wedge/95` and `wedge/1252`: five wedges united in turn, then minus a slab. `ClassificationInvariant { "a ring of a face a fate cut divides is placed at none of its vertices" }`. That is 2 of about 1,600 wedge documents.
- `wedge/95`'s refusing subtract refuses in all 60 orders drawn of its own segments. The order of an EARLIER union changed the keys that the later operation reads. Redrawing one operation at a time cannot see this.
- `pegs/151` and `pegs/566`: a tube 40 ε across through a ball, all six operations. `SelfCheck(RingWinding)`, `RingPathRead::InSpan`, every aim in band. At this size as many documents or more go the other way.
- Correction to my second message: `wedge/1252` does not build with the last pair first. It builds with main's order.

## MINOR

**4. Coplanar faces lose a shared surface record. DEMONSTRATED, sure.** `grid/169` step 5: two faces in the plane x = 1.5 stand on one record on main and on two at the head. Cells are equal. 57 of 9,900 chain operations and 1 of 10,800 grid operations differ so. The PR's own `Shape` counts this as another body.

**5. The rows' text is wrong about main. DEMONSTRATED, sure.** The three-wedge document of `a-ring-on-a-run-has-no-side-…` refuses on main in its own list order, in all 50 variants of member order and first corner that I ran, and its union builds at the head. "In its list's own order each builds" and "No document was found that main refuses for its order" need correcting. This is a gain the PR does not claim.

**6. The order rows pass with the hook dead. DEMONSTRATED, sure (claim 7).** With `in_armed_order` made the identity, all three pass. `one_body` checks the number of sites and never that an order was applied.

**7. A spline wall can stop the aims early. BY-INSPECTION, likely.** In `path_island_winding_closed_by`, `aimed_at` turns `RingIslandUnread` into "ask the next", but the `island.winding(..)?` after it returns the same error at once. Later edges are then never asked, and the refusal is not the closing chord's, as the doc says.

## Claims

1. **False**: findings 2 to 4. About 61,800 operations compared. No difference in combs, nested frames, bored plates or the general curved family.
2. **Holds** (reading, and an audit of the folds in the PR's wedge row). A tie that contains `h1` or `h2` lies along the chord's own ray, so `Extent::Chord` asks nothing wrong. No fold ordered as `Chord` ran past its chord.
3. **Not falsified.** Removing `keeps_together` changed none of 200 wedge documents or 16 seam tubes, and none of the three rows; no new refusal I met was its own.
4. **Holds where tested.** Every aim asked in 3,289 windings: 1,586 sphere, 1,394 cylinder, 309 cone, no disagreement. Torus documents timed out and no spline island was drawn, so those two are read only.
5. **Holds** by reading. After an all-mutual round the rest stay mutual, and germs without a partner are not in `own`.
6. **Holds** by reading. A differing extent is a differing sign under `RunExtent`. The quadric case in the brief cannot arise: see S1.
7. **Mutants on the three rows.** Red: `noheld` (two rows), `chordonly` and `aimlast` (the plug). Green: `anytie`, `nokeep`, dead hook. The unit rows look written to catch the first two (read, not run).

## Style
Exercised Q1 to Q5, Q7, Q8. The ones that matter most are S1 and S2.

- **S1 (Q7, sure). Two arms can never run.** `flat_run_turn` maps a `NonzeroSign` through `Sign` and handles `Zero`. In `ring_run_turn`, the `Sign::Zero` arm after a path winding calls `on_one_segment` and records `RunExtent`, but `IslandReading::read` returns only Positive or Negative. The PR extends the second arm, and the brief and the audit table both describe it as live.
- **S2 (Q4, sure). `choose_roles`' doc is stale**: "A derived order whose run captures a loose half without its partner is a loud desync". `RingHeld` is now accepted.
- **S3 (Q4, sure). Other prose still on the old premise.** `join.rs` module docs, "it repeatedly takes the nearest valid match"; the comment in `find_match`, "then the nearest of those"; `IslandReading`'s doc, "the chord's midpoint `q`"; `spline_wall.rs`, "the closing chord's left normal".
- **S4 (Q1, likely). Four types say how a run folds**: `RunTurn`, `FlatRun`, `Extent`, `FoldRecord`. `FlatRun` is `RunTurn` again with an `Answer` impl.
- **S5 (Q7, likely). `tied: [bool; 2]`** is `ccw_by_tie` asked early and reduced to flags, then asked again in `fold_record`. The answer could travel with the extent.
- **S6 (Q7, unsure). `aimed_at` finds its arc by counting certified edges**, in step with what `run_loop_arcs` skips. Only a comment holds the two together.
- **S7 (Q2, unsure). `on_one_segment`'s doc** is longer than its code.
- **S8 (Q3, sure).** Finding 6 is also this question's answer.

## Ran, and only read
- **Ran**: the hunt on both trees; the PR's three rows, plain and under seven switches; `slow_set.py`; `work.py lint` (clean).
- **Not run**: topo's unit rows, the driven sketches over a box, any suite, any other ε.
- **Timeouts**: 61 of 400 general curved seeds and 150 of 700 peg seeds hit a 1 to 2 s limit and were left out, most on both trees.
- **Probes**: branch `review/join-order`, 4ce2a6f188. `probe/review-11156/README.md` has the commands. Sources there carry the runtime switches; never merge it.
