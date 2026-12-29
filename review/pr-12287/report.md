# PR 12287, full review at `68853902c86`

**APPROVE.** Read on a local merge with main `601e3edb2f` (clean; it holds
PR 11250). One build, with a switch (`switch.patch`) that leaves
`BooleanNaming::restood` empty, stands for "before". 1,174 answers that refused
now name. 364 build both ways, each with the same table. None is lost.

No MAJOR.

## MINOR

1. **One rim arc crossed twice: the two points tie, and the author's row cannot
   see it** (demonstrated, sure). Pocket of radius 1.5 at (3.4, 3) with its seams
   turned so that the tip along x = 3 crosses one arc twice: both points are
   `EdgeCrossing[tip Inside, rim Inside]`. The PR's text says that the two are
   told apart, which holds of the vertices and not of the names.
   `held_at(..) == [1]` counts, name by name, the entities at one point, so a name
   shared with another point passes ("one arc crossed twice"). Not a new kind of
   tie: a rod whose top the tip touches ties the same way with the switch off.
   Repair: the row asserts whether the two points' names differ, or pins the tie.
2. **One cut by the pocket and the groove names by the order of its tools**
   (demonstrated, sure), in the same scene: `[pocket, groove]` ties the two points
   (`Inside`), `[groove, pocket]` tells them apart (`Enters`, `Leaves`). 6 of the
   random scenes did this too, one of them with a square pocket and a round
   groove. With the tip at 0.7 or 1.4 both orders agree. All refused before.
3. **A third member through the tip gives two tables among the six orders**
   (demonstrated, sure): block `[0,8]×[0,6]×[0,3]`, pocket `[1,7]×[1,5]` from z = 1,
   tip along x = 3, a third block that ends at y = 3.3. Orders `[1,2,0]` and
   `[2,1,0]` tie two vertices at (3, 3.3, 1) and the other four do not. A round
   pocket and a block that ends at x = 3.7 differ as well, in `[0,2,1]` and
   `[2,0,1]`. **This is main's**: a block or a rod whose *top* the tip touches
   differs in the same orders with the switch off. The PR lets more scenes reach
   it. The body's "with a third block beside it in all six orders" holds of a
   block that leaves the tip whole, so it wants that word. The fault is filed
   for a top (`a-third-member-that-cuts-a-notchs-tip-names-it-by-the-order`);
   that row gains the pocket's floor, and the block that ends beside the tip.

## NOTE

4. The stated limit was not reached (demonstrated as far as it goes). 153
   answers in which a second outline touches the floor's rim or the tip (a square
   hole's corner on it): 118 name that refused, no note was dropped, and every
   vertex was at its point. I did not check that main's joining step divided a
   noted edge in any of them.
5. The CI failure `a_fused_tools_losses::left_out_of_the_record_refuse` is not
   this PR's: it fails alike with the switch off, and main has it filed
   (`main-red-closure-yml-is-red-after-pr-12275-merged`), cured there since.
6. The body's counts (720, 180) are of an earlier head, as it says.

7. Main has since changed the join after the parting: it can now join edges at
   vertices that a record ties on one point, some of them the parting's. That
   merges textually clean and is not in the runs below. The same scenes are being
   run on that merge, and the result follows here.

## What held

- **The matching.** 25,286 readings of a claimed vertex against its contact's
  point: none elsewhere, none unsaid, none claimed twice. Lines, arcs, closed
  rims, two tips on one rim, single and double crossings.
- **Order along the edge** is by the points on the divided edge (by reading):
  nothing is handed or picked. A closed rim's start cannot matter where the
  divided edge is one of its arcs.
- **Two members in both orders**: one table each, all scenes. Cut one after
  another, "two, then the third" and cut by both: name.
- **Near the rim**, the groove's tip 1 to 30 ε above or below the floor, at ε
  1e-9, 1e-6 and 2e-12 (271 answers each): 30 ε names, 1 to 5 ε mostly refuses,
  and at 1e-9 the 45 that built before are unchanged. In one scene of three
  members, two orders of the six differ at each ε (as in 3).
- `names::` unit rows at ε 1e-9, 1e-6 and 1.37e-12: the same failures with the
  switch on and off (the row in 5, and at 1.37e-12 also
  `wavy_loft::a_union_across_a_nurbs_edge_names_its_crossings_and_ties_two_of_one_sense`).

## Not run

The author's six rows and the `topo` rows by me (CI on the head ran the fast
suite: 3,965 of 3,966 pass, the one in 5 failing). The whole slow suite. A tip a few ε past a
rim *sideways*. A vertex both restood and a cone's copy, end to end (read in the
unit row only). Three crossings of one pair (no such scene with a line and a
circle).

## Style

- Q1, Q2, Q4, Q6: nothing found.
- Q3 (sure): the row in 1 passes with the tie.
- Q5 (sure): "told apart" and "beside it in all six orders", as in 1 and 3.
- Q7 (likely): in `in_order`, a lone contact is taken unread. Every one I read was
  at its point, and a check of that would cost one distance and make a wrong claim loud.
- Q8 (unsure): `ConeCopies::copied` now searches its rows at each call, where
  `Fused` had a map. It matters only for a body with very many cone splits.

Probe: `review_12287.rs` (`rk_sib`, `rk_three`, `rk_touch`, `rk_fuzz`), registered
as a test of `editor-core` with `switch.patch` applied; `RV_OFF=1` is "before".

**After the first report**, on a merge with main at `a299242cae`, whose `merge_after_parting` can join at the vertices a parting makes: the author's six rows, the nine on two rods and the five on the notch pass at 1e-9, 1e-6 and 1.37e-12, and 285 scenes answer as they did.
