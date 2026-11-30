## For Ev

Read `gv-C-round5.md` as my position, with this addendum and the round-6 one.

**Q1: written order alone (likely). I would hold this if both others held the preference.**
- **Test t1: does any reader use the fact that two faces of one member wear one record?** Within the bore case, where the segments are not joined by an edge, I found none.
  - The merge's one-key rung reads only faces joined by an edge.
  - A rest locus is read off an edge's two sides.
  - A later glue reads the faces' records anyway: a second peg, or a sleeve over both segments. Under the split, it reads the same carrier pair over the same faces as before, and it builds under either rule.
- **Test t3:** the preference repairs nothing any reader needs, and removing it breaks nothing. It is also the easier side to change later. Adding it afterwards only reorders candidates, so no body that builds would start refusing.
- **Test t2 does not decide it.**
  - I could not find "which one is arbitrary; the kernel keeps the first-written operand's" among Ev's comments on PR 5838, nor its origin in DESIGN's history.
  - Ev's PR 4323 remark was about sorting members by mint order. It is not about a key rule that fires only where it is not arbitrary.
- **If you judge it a matter of taste:** I lean to written order. One rule you can see; the cost is a split record that nothing reads.

**T4b: amended.** The merged candidate keeps "reads each pair over its two faces first". That first reading is the ball of both faces, and as a gate it would still split the two-slab body at L = 100 before any star reading is taken.
- Today, a pair read Apart or TwoKinds goes to `glue::distinct` (a tangency, a junction, or no glue), not to refusal. That route must stay, or every tangent cylinder would refuse.
- Under the star, "decided apart" means: each of the pair's two records is ruled out by a definite reading of the other's face.

The first three sentences become:
> Its glue door reads each pair against each of its two records, the other face over itself: a pair one of whose records holds the other's face is one carrier; a pair both of whose records are ruled out by a reading decided apart goes to the distinct-carrier lane; any other is refused by the stage that meets it, with the coincidence decision's own lever. The one-carrier pairs chain into sets of faces, and each set's kept record is picked by `[topo.one-record.kept]`: each face that would move, with the faces that move with it, is read against the candidate record, over that face. Where no record holds a set, its pairs are not glued, and the stage that meets them refuses them with the coincidence decision's own lever.

- **The last sentence goes whole.** Sets take in their faces' edge closure, so no two sets share a face, and no token meets a face an earlier token moved.
- The output stage's sentences stand.

**T3:** I sign both amendments: "and a member's own records in its face order", and "between two that hold, the act's order chooses". The first fixes the order where one member brings two records into a set.

## For the orchestrator

- **PR 5838:** Ev's comments there are about curve ownership and the input tolerance (eps_in). They hold no ruling on the kept description. The citation in PR 6511's comment is unverified.
- **Not run:** whether the first-pair gate in today's `decided_glue` is all that the L = 100 case turns on.
