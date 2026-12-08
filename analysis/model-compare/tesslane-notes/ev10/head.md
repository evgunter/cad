**Two things to decide, both in the diff: the `MAX_ANGULAR_TURNS` clause of `crates/mesh/README.md`. Two designers weighed it over five rounds (two of them on measurements taken after this PR opened) and agree on both. N does not move in this PR.**

On PR 8683 you asked what the reason for 8 was, and said to look at decreasing it. 8 has no derived reason. The designers' answer is that N should not be picked at all, by an agent or by eye: it is computed from what the lanes need. By reading that gave **5**. The traces found a refusal at 5, which both designers read as a defect that 8 reaches too, and the measurement they named confirms it (below). So 5 stands as the expected value, after two fold defects are cured.

**1. Is how round a thing looks, where δ asks nothing of it, any concern of the certified mesher?** Recommended: no.

N is read only where δ's own step is wider than the cap: at 8, on a round of radius under about 10·δ. The mesh there is within δ at any N; N decides whether such a cylinder is an octagonal prism or a pentagonal one. `[tolerance.chordal]` says the certified tessellator's criterion is distance only, with no angular one, and `[mesh.sizing]` asks for the coarsest mesh the promises allow, so the text already answers no. I am asking because I found no words of yours behind that paragraph of `[tolerance.chordal]` (the earliest commit I can see carrying it is a doc sweep of 2026-08-03), and this is the first place it costs something you can see.

What you would see is little: at 6, 82 of the tour's 83 STLs keep their triangle count and one loses four triangles, because the tour's δ is fine enough that the cap seldom binds. A small hole or fillet under a coarse export δ is where it shows.

*The alternative:* yes, a round thing owes a minimum look. Then N stays a chosen number (8, or one you pick from frames), the clause says it is a look, and `[tolerance.chordal]` gains its first angular criterion. Both designers lean against: it is a display promise inside the certified mesher, and if you want it, it is the viewer's to make.

**2. Does a width hold N up only where a wider piece gives a wrong mesh or a refusal its lane cannot cure, and not where some body reaches that refusal at every N?** Recommended: yes.

Each lane that needs a piece of a turn narrower than some width states it, as a named constant beside the lane with its reason, and N is the least count, three or more, whose piece is under all of them. The question is what counts as needing.

- Most faces are triangulated by an arm that, when a triangle comes out folded (wound into the face), adds a point and tries again. Under the recommendation that is a first guess being corrected, which is how `[mesh.sizing]` already treats a step ("The step is a first guess, and the certificate decides"). It states no width.
- A walked face (two rims joined by one row of triangles) refuses at the first fold and has no cure, so it does state one: on a cylinder a walked triangle folds once it spans a quarter turn. The cap is 86.4° at 5 pieces and 112.5° at 4, so by reading: 5.

**Traced since this PR opened.**
- The walked cylinder behaves as read: forced to a triangle reaching past a quarter turn it folds at 4, and the walk cannot lay one at 5.
- At 5 a torus face (a torus less a box, at δ 1 and coarser, no test switch) runs the fold cure to the end of its budget and refuses; at 6 and 8 the same face takes no round.
- A shallow frustum (a small step on a turned part) refuses on the walk at today's 8, at one δ of a sweep. Filed, P1.
- Shown the traces separately, both designers read the last two as one defect: a triangle on a rim's chord whose third corner lies past the chord in space. The walk cannot cure it, and the curing arm's added point lands nearer the rim and folds again. Its width shrinks with the body's proportions, so a thin enough body reaches it at any N, and it is no reason for a particular N. They named the measurement that would decide: if a thin torus refuses at 8 the value stays 5; if none does, the torus arm needs a width and it is 6. Measured (02:15Z): a torus of tube radius 0.1 less a box meshes at 8 with the box where the tests put it, and refuses at 8 the same way at three other positions of the box's face. It is a defect at today's 8, filed, and 5 stands.
- So the rule gains a clause, which is part of question 2: a fold that some body reaches at every N is a defect, filed and cured in its lane, and does not hold N up. Both defects are cured before N moves, since a smaller N meets them more often.

*The alternative:* a width counts wherever a wider piece can fold a triangle, cured or not. Then the curing arm's boundary triangles count too (they reach a little over one piece), and N is 6 today, and 7 if the boundary clearance goes to half a step as planned. (With the traces both rules give 6 today; they differ in why, and in whether the clearance moves it.) For it: no face leans on the fold cure by design. Against it: N then follows another lane's constant, and the mesh is finer than any promise asks. Each designer began on one side of this, they crossed in round 1, and met on the recommendation in round 2.

**What this PR does not do.** It does not change N, and nothing in it merges until you answer.
- The clause in the diff is the wording both designers signed after the traces (which are in `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`). It names the one width stated today, the walk's quarter turn, and leaves which width binds to the code that computes N.
- The cure of the rim-chord fold is its own design question, over two lanes, and may touch the README's bullet on the lattice keeping clear of the boundary. It will be weighed by designers and come to you separately if it is yours.
- After your answer, the unit that states the widths, computes N and makes the count pins follow it stacks on this branch, and the two merge together, as the cap's did.

**Measured so far** (hosted, every row of `mesh` and `sweep`, with only N changed): at 6, one refusal beyond main's, a sphere face with a circle 1e-7 from its pole, which looks like a filed defect's class (untraced); at 5 in `mesh`, one refusal, the torus face above (`sweep` at 5 is running); at 4 and 3, faces refuse and one lays no lattice. Two rows that bound a thin body's meshed volume move at every N below 8; they pin a measurement, not a promise, and belong to the thin-body row (`work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md`). The tables are in the row named above.

**Not yours:** the traces, the count pins, the stale doc lines, and the value of N once the rule stands.

The measurement, the row and the log entry are merged (PR 8754), so the other tracks see them now; this PR's diff is the clause and the design-fork log's row.
