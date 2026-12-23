**Designer B, round two**

**Recommendation.** Build C's stage with my rule beside the rim. C's slope rule (b) clears a real loop that reaches 13 ε into the face; I built the fixture, and my rule refuses it. A's design is sound as far as I can find, but it refuses more valid poses and needs C3 changed.

Terms. *Wall*: the spline face. *Partner*: the implicit face. *Set-aside cell*: a cell of the wall that counts as off the partner's face. *At-end cell*: one whose lowest height past the face's end is decided Zero, so it may hold face points, but only within ε of the end. *Live cell*: a regular cell (φ's gradient off zero) that is neither set aside nor at-end.

**1. What I hold now, and what moved me**

- **The principle is unchanged.** The guard asks its loop question first, over the two faces, and changes no section value.
- **From C: the stage must also come before the hull's "coincident".** A wall that carries the neck's own cylinder on past the rim refuses today as `CoincidentSurfaces`, though the faces share only the rim. The stage clears it in one cell (measured). C's guard is needed with it: if the hull says coincident, clear only when no live cell is left.
- **From C: the DESIGN.md example should be widened.** I had called that optional.
- **I found a hole in my own round-one rule.** I accepted a patch of at-end cells with no live cell without asking that it join to the rectangle's edge. A loop could go round such a patch. The rule below closes it. Klein is unchanged with the fix: 64 of 64 cylinder and torus pairs clear at 1e-9, and the guard then holds only the 16 cone pairs. The two k=1 loops inside the face are still refused and the two off it still clear. I did not rerun the fold, dip and moved-end fixtures.
- **Correction: C is right about the slope.** `boundary.rs::graze` writes 0.0 as a constant. My account of `roots` was wrong.
- **The cone pairs:** C reports that they also read loop-free. My prototype has no cone arm, so I can't confirm it.

**2. Attacks**

*C's (b): unsound as written.* A (b) cell may hold points up to ε inside the face, because its row may stand up to ε below the end. C lets such cells carry the join to the rectangle's edge. A loop can then pass through a (b) cell inside that ε strip and run deep in a neighbouring cell, where the wall turns down into the face.

- **Fixture.** Unit cylinder, face z ≤ 0, ε = 1e-6, V = 0.04.
  - ρ = 1 + Vv·q, with q = a(Vv − 2.2e-4)² + b(u − 0.4)² − 1, a = 1/(1.5e-4)², b = 1/0.35²
  - z = −0.9ε + (0.002 − u¹⁰)·Vv
- **It is a real loop inside both faces.** The wall crosses the cylinder transversally at the rim. The loop's top is 0.17 ε below the end and its bottom is 13.4 ε below, with 36% of it deeper than ε. φ inside it reaches about −240 ε. (Computed from the formula.)
- **C's rule: `LoopFree`, cleared** (2441 cells, 95 s). **Mine: declined, `Enclosed`** (131 s).
- *Caveat:* this is my implementation of (b), from the report: row decided Zero or Positive, slope certified positive, rise over the cell decided. Please have C run the same net.
- C's condition that the bound be an edge at a decided slope does not help: a cylinder's end meets it.

*C on a sphere, cone or torus (argued, not run).* C decides "above h" as a height. Near a pole the face's end is met at a shallow slope, so a height within ε can be many ε along the face. The distance to compare with ε is the one along the partner's coordinate line to its edge, which on a sphere is height / cos(latitude). A torus also has directions n along which two places at one height have different slopes, so the condition must hold at every face point near the bound, not only at the edge.

*A's window: I found no unsound case.* The strip needs one-signed departure along the whole rim, so on my fixture A gets no strip and falls back to today's reading (argued, not run). Its costs are what it refuses:

- a wall tangent to the end plane (A says so);
- a wall that leaves the rim outward on part of it and turns in on the rest, if any part of that rim is tangent;
- any graze off the faces that still falls inside the window, since a rectangle must hold every kept cell.

A's record also buys less than its addendum suggests. A's "measured" variant flips on ulps because it asks for *certified above*. Asking for *decided Zero or above* does not flip: my rule clears with the row at −0.9 ε and at +0.9 ε.

**3. The rule to build beside the rim**

> A cell past an end of the partner's face is set aside. A cell at the end to within the band's zero is set aside only if no live cell meets it, directly or through other at-end cells. Every set-aside or excluded cell that is not regular must join to the rectangle's edge through such cells.

If an at-end patch does meet a live cell, its non-regular cells decline and its regular cells are treated as live. Cells are halved before the rule gives up; my prototype only tries two cell widths.

**Why it is sound.** Take a loop inside both faces.

- If it enters a patch that no live cell meets, it cannot leave it. The whole loop is then within ε of the face's edge, which D4 puts on the edge.
- Otherwise it touches no set-aside cell. A critical point inside it would have to join to the rectangle's edge without crossing it, which is impossible.

| pose (1e-9 except the trap) | truth | C's (b) | mine | A |
|---|---|---|---|---|
| trap above (1e-6) | loop in both | **clears** | refuses | refuses (argued) |
| flange, z = +v² | no loop on the face | refuses | clears, 1 cell | refuses (A's own words) |
| cylinder carried on past the rim | rim only | clears | clears | clears (argued) |
| rim tangent at one point, wall turns in farther along | no loop | clears | **refuses** | refuses (argued) |
| rising wall, row at ±0.9 ε | no loop on the face | clears | clears | clears at ±0.3 ε (A's klein run) |
| rising wall, row at ±5 ε | in band or inside | refuses | refuses | refuses at ±3 ε (A's klein run) |

- **Soundness:** mine and A's hold; C's does not.
- **Valid parts refused:** mine loses the fourth row, and I think it has to. That pose differs from the trap only by what happens inside the ε strip.
- **Cost:** the same sweep as C's, with no slope reading. Klein's 4v1/3v3 took 0.10 s in round one. Declines are slow in both: 1 to 2 s is common, and the trap took 131 s. A tangent rim turned into the face as z = −v² had no answer after 100 s. A cell budget for this stage is worth setting.

C's (b) becomes sound if its cells obey the same rule about live neighbours. The slope reading then adds only the flange refusal, so I would drop it.

**4. Final text**

`crates/geom-brep/README.md` C5, replacing "The interior-loop guard's loop-free stage is that sweep's verdict outside the touches it decides:" (agent-written, PR 6121):

> The interior-loop guard asks about the two faces, not the two surfaces: whether a closed loop of the section can lie inside both. It asks this first, and a proved no clears the pair, whatever the surfaces do off the faces. Its means is currently that sweep, which here also sets aside the wall where it is off the partner's face. Where the wall is at the face's end only to within the band, it is set aside only if no part of the wall that may lie farther inside the face adjoins it, since a loop could run on from there. Where the section ends does not bear on the question, so the boundary pass is not asked. Surfaces that coincide clear only where all of the wall is set aside. The verdict is read outside the touches the sweep decides:

Same clause, replacing "The guard clears it where each of those sides bounds the face, and otherwise reads it whole." (agent-written, PR 6150, reworded in 6304):

> The guard clears the pair where its own stage proves no loop and each side of the wall not set aside bounds the wall's face. Otherwise it reads this classification, with its refusals: it clears where each of those sides bounds the face, and otherwise reads the section whole.

`docs/DESIGN.md` [one-way.readings], C's edit: "C3's whole reading of a plane × spline section" becomes "the whole reading of a spline face's section with an implicit surface". Ev settled this passage in PR 5990, so it waits for Ev.

C3's "No face's trim sizes a domain" and C5's "No face's or site's extent enters it" stay as they are.

**5. Confidence**

- *Sure, measured:* C's (b) as I implemented it clears the trap and my rule does not; the other table entries for C and me; klein's pairs with the fixed rule.
- *Likely:* my soundness argument. I have already corrected it once, so have someone attack it.
- *Not built:* the test that each side bounds the wall's face, the coincidence guard, and ends other than a cylinder's height. The repository's tests have not been run on the prototype.

**Fixtures to land:** the trap, C's rising-then-folding wall, and the flange.

Nothing pushed or posted. I'm available for another round.
