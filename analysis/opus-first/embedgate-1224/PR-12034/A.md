**Verdict: APPROVE-WITH-FIXES.** I found no crossing pair that this change certifies. One factual claim in the PR body and the tracker row is false (I built the body it says is unknown), one soundness property has no test, and three documents now contradict the code.

## Findings

**1. MINOR, sure, demonstrated. A boolean does make a body with the arc's half.**
`work/embedgate/a-cut-corners-curved-half-….md:16` ("No body is known to need it"); the PR body says the same.
- **The body:** the PR's own prism minus a tool over `z ∈ (0.25, 0.75)`. The tool's top runs along `y = 1` for `x > 0.8`, then curves down on a quarter arc of radius 0.4 for `x < 0.8`.
- **The result:** `A ∖ B` refuses `Uncertified { 6v1, 11v3, Vertex(23v1), Departure }`, taking 1 to 2 minutes. The other five ops build sound. It refuses at rest and in two generic poses, for the blind pocket and for `z ∈ (0, 0.5)`.
- **The trace:** `cut_apart` cuts the plane 11v3 at (0.8, 1, 0.75), where both edges are arcs. Tier 3 did keep the fact for arc 27v3 off the wall 6v1. The wall lies over that arc's half, which is exactly the unread case.
- **Validity:** the ceiling falls away from the wall, so they touch only along the ruling, as in the certified box pocket.
- A full round tool of radius 0.3 also refuses `A ∖ B` with `EmbeddingUncertified`. I did not trace its pair.
- This is fail-closed and, by inspection, no regression. But the row's title and fix describe a line and an arc, while this body has two arcs. The row should name this body, and its priority should be reconsidered.

**2. MINOR, sure, demonstrated. No row tests that a half set aside does not answer for the other half.**
`injective.rs:53950`.
- My mutant lets one of `x`'s halves, once set aside, certify the whole pair. It passes the new row and all 742 `presentation_rows`.
- A fixture kills it: the face outside the unit circle with a line below, against a wall of radius 3 or 1.2 on both sides of the vertex, with both true facts. The line's half stands aside and the wall crosses the arc's half. The head refuses in both orders; the mutant certifies the crossing.
- In the PR's "into the arc's half" case the line's fact disagrees, so no half stands aside there.

**3. MINOR, sure, by inspection. The README and two comments now contradict `one_depth`.**
- `crates/topo/README.md:888` (also `:731`) says the shared vertex's error is held within ε *separately* from the depth. `held_to_facts` (`injective.rs:26957`) says "not summed with it", and the row at `:58196` asserts that for another reading.
- `one_depth` (`:26845`) sums them for a cut piece, and the new row requires 0.6 ε + 0.6 ε to refuse. So a cut corner is held more strictly than an uncut one. That is safe, but only `cut_apart`'s and `one_depth`'s own docs say so.

**4. MINOR, sure, by inspection. The separator list is stale.**
- `injective.rs:27905` calls itself "the one place they are listed". It says `tangent_side` "is asked twice" (`:27910`), but `cut_apart` is now a further caller.
- It also says `cut_apart` brings no separator of its own and asks only separators 2 to 5 (`:27942`). It now asks separator 1.

**5. MINOR, likely, by inspection. An overlapping tracker row is not updated.**
`work/embedcorner/a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-….md`, "form 3", is this shape on this same inflection box, listing pairs such as `4v3/6v1`. It is still `parked`, and neither the PR nor the new row mentions it.

**6. NOTE, sure, demonstrated. What a certificate concedes can exceed ε in total.**
- Over 9,000 random line-and-arc corners, none of the pairs newly certified had the wall more than 1.21 ε inside the face.
- The excess appears only when the wall, or an edge's end, is itself about ε off the vertex. In the first seed the same worst case also certifies with the change off. This is the known per-face concession, not two half-errors passing together.

**7. NOTE, sure. The PR body undersells its evidence.**
`a_box_along_an_inflection_ruling` asserts all 108 results sound, and it passes on this head. "Counted on a prototype" is needed only for the other ε.

## The claims

1. **Halves cover the face:** holds. Removing the corner move reddens two existing rows, though not the new one.
2. **Parted from the whole other face:** holds by reading. The carrier contains all of that face, and a half not set aside is asked of every piece.
3. **The fact is the half's own:** holds. The PR's lending cases refuse, and 30% of the random corners carried random-sign facts. Three-face edges, and a face passed twice at the vertex, by reading only.
4. **One ε:** holds on a cylinder. The distance is taken at the moved corner, over the gradient's norm, by absolute value. Other carriers by reading; splines have no implicit, so are never read this way.
5. **Shared function:** `first_order`'s stage reads as before: same guard, order and memo. Removing the `x.face != y.face` guard changes no row; I believe it is redundant, since a face has no sine off its own carrier.
6. **The arc's half:** see finding 1.
7. **Bodies:** no wrong verdict.
   - The box over 3 spans, 6 ops and 4 poses (3 off the axes) gives 72 of 72 sound at each of ε 1e-6, 1e-7, 1e-9 and 1e-12.
   - Three other radius pairs give 48 of 48. Both are checked against closed-form volumes.
   - With the box's top 0.6 ε off the ruling it builds sound; at 1.2 ε and 3 ε it escalates.
8. **Mutants:** the PR's four go red. So do reading the corner's offset signed, asking every edge's fact, and swapping which face is cut. Surviving the new row: finding 2, the face guard, the missing corner move, and dropping the sine check on a cut half.

## Ratings

- **Idiom and structure: 4.** One shared function replaces a second copy, and `Part` is clearer than the `Option` it replaces.
- **Test quality: 4.** Both orders, six turns and good refusals, but finding 2.
- **Honesty of docs and comments: 3.** Limits are disclosed prominently, but findings 1, 3 and 4.

## Style

- **Q1, sure.** `one_depth` repeats a rule already inline in `rim_cylinder_read` (`:27230`): `zero_at(TangentDepth, off.abs() + t.depth, band)`. Two homes for "one ε for place and depth". **Matters most.**
- **Q1, sure.** The new sweep file copies the inflected prism, `R`, `posed` and the nine spans from `a_box_along_a_fillets_line_arc_junction.rs`, and `embedded_of` from `a_tied_vertex_is_kept_as_a_fact.rs`. "The junction suite's `z` spans" is kept in step by hand.
- **Q2, likely.** `cut_apart`'s doc is much longer than its body and re-argues what `held_to_facts` and `cut_corner` already argue.
- **Q4, sure.** Findings 3 and 4.
- **Q5, likely.** `cut_apart`'s doc states "The other half's edge has no fact" (`:29842`) as general. With a wall on both sides, both edges have one.
- **Q7, unsure.** `Part::Cut` changes the ε rule and `Part::Half` changes whose fact is asked: two separate choices in one enum.
- **Q3, Q6 and Q8** exercised; nothing beyond the above.

## Not checked

- Cone, torus and sphere walls by running.
- The merge base itself: "change off" was a run-time switch on this head, so I did not recount the PR's red tables.
- The PR's body row with the change off: my run hit its 100 s limit. The unit row does go red.
- Whole suites, clippy and the gate scripts. `work.py lint` passes.
- A smaller arc-tool radius (0.3, 0.15), and the arc and round tools at other ε.
