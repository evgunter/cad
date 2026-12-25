# Review: an op does not join two pieces seated along a curved face

Common brief: `briefs/reviewer-common.md`. Tier: single, FULL. The PR number, the frozen head and the base are in your prompt. The base is PR 11129's head (`4701258a466`, which another reviewer has): review only the difference between the two. Row: `work/scalar/a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record.md` (P0). The rule is DESIGN `[topology.records]` and `[topology.conventions]`.

## What it does

PR 11129 made the result gate read the *flat* opposed pairs of two pieces of one operand that an op joins into one solid (`Held::joined`, `census::joined_rest`), and passed over the curved ones. A pin of its bore's own radius, joined to its block by a clamp round the outside, came back `Ok` with the seat inside as a crack. Now every pair is asked, of any kind (`census::opposed_rest`):

- two carriers decided two: they share a point or a line at most, and pass;
- one carrier, facing each other: the region door. On a surface that closes it can take the rest of the surface for the patch, so there only the faces' own reading (`face_interiors_meet`) parts them;
- not decided (in band, two splines on no one record, a kind that Door 1 does not read): the region door on its in-band premise, or the proof the at-rest census clears a pair by (`faces_apart`).

Only a pair certified to share no area passes. The measure that was asked for: **an operand that `validate_pseudomanifold` passes never refuses here.**

**Known and not a finding**, from PR 11129's review, and mended on its own branch: two round-sided faces that stand apart sideways with their planes opposed and in band refuse as unread; the row of a sliver of a fixed 5e-9 is red at 1e-6 and 1.37e-12. Also known: a loose peg with a spline wall in a round bore refuses, and is itself a finding at rest (`work/atrest/a-loose-spline-peg-in-a-round-bore-is-not-certified-apart.md`). Two pieces that touch along a line or at a point of a curved face build, and carry the operand's own at-rest finding with them. The region door's reading of the rest of a torus is PR 11121's.

## Claims to falsify

1. **No crack along a curved seat comes back as `Ok`.** Look for one: cylinder, cone, sphere, torus, spline on spline (the same net, a refined net, a shifted knot), a seat of part of a face, seats split at other seams, a partial turn, a seat whose two radii differ inside the band, a seat of a convex face in a concave one with their axes turned the other way; `∪`, `∩`, `∖` in both orders, the n-ary doors, an operand that is itself a result, one that was transformed or imported.
2. **`Neither` and `aligned: true` are the two ways out with no proof.** Can Door 1 say `Apart` or `TwoKinds` for two faces that do share an area: two radii apart by a little more than the band over a long seat, a cylinder against a spline that is one, a cone against a cylinder of a small angle, a plane against a spline that is flat? And can it call two faces `aligned` that are opposed (a face's own sense against its surface's, a mirrored copy)?
3. **`face_interiors_meet(..) == Ok(false)` is a proof** where it parts two faces of one closed carrier. Where one of them is the rest of the surface; where one lies wholly inside the other; where they share only a rim; a whole sphere or torus with no edges.
4. **The measure.** An operand that validates and an op that now refuses it. The lane's count met no cone, torus, sphere or spline pair outside its own scenes: that is where to look. Two pieces near each other and not touching, at 1e-6 and nearer; pieces interlocked and apart (a ring round a rod, two links of a chain, a ball in a cage).
5. **`DoorOne::Unparted`** is new to two other readers, `one_side` and `planar_face_pairs`, where such a pair was `Neither` and so `Clear`. Does either now report or read otherwise? Compare the decision log and the findings over a few spline bodies between the two trees.
6. **At a dual** the answer is the base's, for a curved seat as for a flat one. `RestAsked` now indexes keys and not a snapshot's faces: does the copy at the base scalar hold the same keys on every route?
7. **Time.** Every face is in the search now and not the planar ones alone. An operand of many solids of many curved faces (forty threaded pins in one plate, or the nearest you can build) joined to one bar: what does the gate cost beside the op?
8. **The refusal's sentence and its recourse.** The PR changes the offer of both refusals to "do the operation with one of those pieces at a time, or keep what joins them off one of them". The lane tried it on 13 pairs. Does each half work in every scene of yours that raises either refusal, with a body that validates at the end? Where the first piece's result meets the second piece, does the op build the seat, or refuse with an offer that leads back here?

## Style

`docs/prompts/reviewer-style-lane.md`, by path. In particular: `opposed_rest`'s one match that decides and explains at once, `RestUnread::Unparted` beside `DoorOne::Unparted` (one word for two things?), and the scenes' table in the test file.

## Runs

The lane ran the fast sets of `sweep` and `editor-core` with a count of every pair asked. Do not repeat them. Run what bears on the claims: scenes of your own, both trees where a verdict could differ (a target directory for each worktree), and mutants (each `return None` in `opposed_rest` turned to a refusal and each refusal to `None`). Three ε (1e-9, 1e-6, 1.37e-12) for whatever you add.
