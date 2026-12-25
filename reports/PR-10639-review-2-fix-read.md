# Reading of the fix of findings 1 to 3, PR 10639 at e2821ec52ab

**Verdict on the fix: APPROVE-WITH-FIXES.** MAJOR 1, MAJOR 2 and MINOR 3 are fixed, and I could not break the new readings. What is left is one MINOR, in what the body says about `KnifeEdgeUnread`; the row for it is written.

I read `knife_edge.rs`, `face_reach.rs` and `cover_across_and_along` as they stand. Base = 35ae273702b. "Lands" below means both sides built and run by me.

## Findings

### MINOR A. `KnifeEdgeUnread` is reached, by ordinary shallow pits with rulings well past 25ε
PR body, "One of these lives" and "Deviations and gaps"; `crates/topo/src/splitting/knife_edge.rs`, `inside_on_ruling` returning none at an apex. DEMONSTRATED.

The body says no cut reaches it, and that of the pits tried none under 25ε long could be built. Take a conical pit five wide to one deep, cut off level a few ε above its apex, then cut through the apex by a plane that holds none of its edges:
- slope 5, 11ε deep (rulings 56ε long): 18 of 600 planes refuse `KnifeEdgeUnread`. Also at 14ε, 17ε, 19ε and 21ε deep (107ε long), level or slanted.
- slope 2, 17ε deep (38ε) and slope 10, 17ε deep (171ε): 12 and 24.
- At 1e-9 and 1e-6 alike.

So "a ruling longer than 20ε has its middle clear of both ends" is not enough on a shallow cone: something else keeps the point from being decided in the face. I did not trace what.

No harm comes of it. The base refused every one of those cuts too (`Coplanar`, `Enters`, `ArmWedge`). The refusal's text is true there. The fix is to the body's two statements, and to take the row.

Row: `a_shallow_pits_ruling_too_short_to_place_a_point_is_unread`, on `lever/split-face-review-2` at 4c1f210688 (your head plus this one commit). Green at 1e-9 and 1e-6, stands down out loud at 1e-12, red under the mutant that lives.

### NOTES
- B. `KnifeEdgeSideUnread`'s text says no known point "stands off the plane", and its margin is measured from the wedge's plane, the split plane with its lean taken out (`knife_edge.rs`, `corner_from_below`). The two agree to within the band where the ruling's length is known. Where it is not, they can differ by any amount, and the sentence would then be about a plane the caller never gave. No instance found. BY-INSPECTION.
- C. `inside_on_ruling` skips a rim out of the vertex only where it is a line, circle or ellipse. On a hyperbola or parabola the ruling's length would come out unknown, and a plane leant only along it would refuse in band. I tried a countersink breaking out of a plate's side: the boolean refuses to build it (`GermSectionOpenConic`), so nothing reaches this today. It will matter when open conics land. DEMONSTRATED as unreachable by that route only.
- D. The clause `[topo.split-face]` now decides which edge is read and when there is none. The body calls that a correction with the decision as approved. Under CLAUDE.md a change to what a ratified clause decides waits for Ev, so which of the two it is should be settled deliberately. That is yours to judge.

## The four claims

**1. The wedge is read with the lean along the ruling taken out: HELD.** `Wedge::about` is the one place it is made, and `parts` and `corner_from_below` both read it.
- My first review's washers, cones and slanted tubes at three ε: no face through a wedge, condemned or undecided.
- A new grid: 14 shapes, most of them 0.1, 0.01 and 1e-3 long on a bore of radius 1. Rings, part rings, three cone tapers, bored plates, a pocket across a ruling, a pocket with its side on one, a pocket beside one with a block on the mouth (two bodies), notched mouths, slanted ends straight and conical, a valley; also a block on a countersink's mouth. Leans along from 0.3ε to 1e4ε over the radius and over the length, and plain leans of 0.05 to 2; leans across from 0 to 1e5ε; the two combined; both normals.

| ε | cuts | base lands | fix lands | lost | won | halves through a wedge at tier 3′ |
|---|---|---|---|---|---|---|
| 1e-9 | 154,308 | 16,540 | 16,626 | 0 | 86 | 0 |
| 1e-6 | 154,308 | 25,566 | 25,652 | 0 | 86 | 0 |
| 1e-12 (one in 11) | 14,028 | 1,527 | 1,536 | 0 | 9 | 0 |

- Tier 3′ was asked of every landed half. It leaves some undecided (2,548 cuts at 1e-9, 1,224 at 1e-6), the same ones with the same findings as on the base. Of the 86 won, 8 have a half it does not decide (`CensusEscalated`).
- Used once more: each half united with a block 50 away, on a sample: about 760 landed cuts at 1e-9, 5,464 at 1e-6, 1,536 at 1e-12. None refused. I did not re-cut the halves this time.
- At 1e-6, 212 cuts miss their volume by a few 1e-6 of it. They are the same 212 on the base.

**2. The length is that of the ruling through the vertex: HELD.** A ruling that leaves the wall and comes back, inner rings on and beside the ruling, a ruling edge in three collinear pieces, and rulings into two sectors (the valley) are all in the grid above. By reading, a pocket within the band beside the ruling counts as meeting it, which shortens the length and can only refuse.

**3. Each unread refusal says what is true: HELD, with MINOR A and note B.** In the cove of my old finding 3, `KnifeEdgeSideUnread` is right: the only wall on the thin side ends 0.5ε off the plane. **The surviving mutant:** I planted it and ran it on the pits above. Of the `KnifeEdgeUnread` cuts it was asked, 16 went to `Enters`, 12 to `KnifeEdge` and 6 to `ArmWedge` at the finish. None landed. So I found no wrong body through it, in 34 cuts; the refusal is a safeguard and not dead code.

**4. No natural class newly refused beside the narrow coves: HELD.** Nothing is lost in the table above.
- My first review's grid at 1e-9, 25,274 cuts: 15 lost, all on the cove 0.01 rad wide; 140 won; no volume moved; no half through a wedge.
- `Interval`, 2,460 cuts: 1,952 land, none lost, none won.
- The 26 at the band's edge: none turned up in my grids, whose leans do not step onto 10ε. That agrees with a coincidence of the steps. I did not re-run those 26.

## Not done
I did not re-run the fast suites, your grids, or the mutants in the body's tables. My new row was built and run in a small crate against this head's sources; the pushed branch itself was not built.
