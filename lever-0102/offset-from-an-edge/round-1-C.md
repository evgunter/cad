# An offset is measured from something with a side or an axis; edges and vertices are measured by distance

## 1. Recommendation

**`from` takes a face, a plane or an axis, and never an edge or a vertex. Two edges, a vertex and an edge, or two vertices are measured by `distance`. Their contact is `min distance = 0`: it says that the two cells meet, which is what the finding says.**

The reasons:
- **An offset's sign is the side of a surface.** An edge bounds two faces and does not say which one is meant. A vertex bounds three or more. Any sign is then a choice the author did not make (`[intrinsic.no-guess]`).
- **Everything useful in "offset from an edge" can already be said:**
  - *from its endless line:* `offset(x, from axis of e)`. `PoseDef::Axis` already reads "a straight edge's line, a circular edge's axis".
  - *from a vertex:* this is the same set of numbers as `distance(x, v)`, so it would be a second spelling (`[one-way]`).
  - *a signed height:* the author names the face.
- **Today's signed reading does not say what a contact says.** It reads 0 where the edges are 30 mm apart. It also reads 0 where the materials overlap.

Edges and vertices stay as `b`: `min offset(edge, from face)` is unchanged and signed.

Confidence: **sure** that today's reading should not become the meaning of `from an edge`. **Likely** on refusing `from` an edge rather than reading its line (option B). B is close, and can be added later without changing what anything else means.

## 2. Corrections to the premise

1. **"The build needs a sign there" is not so.** E3's argument is that `min distance = 0` also holds over an overlap, so it can't answer a contact. That is about two faces or two parts. For edges the overlap is a different finding, and no distance reaches it:
   - `topo::census_contact_row` returns no contact row for an `EdgeEdgeCross` whose side reads `SameSide` or `Undecided`. Edges that cross with overlapping materials are never an "unproven contact".
   - `gap_assertions` (`checks/at_rest.rs`) quiets an overlap only by a negative bound on a `Gap` over two faces.

   So if an edit turns a resting crossing into an overlap, the contact row goes and a loud interference appears, though `min distance = 0` still holds.
2. **The sign would not help anyway.** With the materials overlapping at the crossing, today's `Gap` of the two edges is 0 in both orders (pose 2 below).
3. **`⟨a⟩` has no edge entry because today's code measures from something else.** `topo::Link` is the cone of material that the faces make at the cell. It is not "`a` carried on".
4. **Two axis-aligned box edges that cross at a right angle and rest are usually a face contact.** The boxes' flat faces share a quadrant, and the census reports the highest-dimensional cells. Real edge–edge rows come from crossed ridges, or from boxes that touch along one line.

## 3. Numbers (my own scripts, not the kernel)

`link` is the formula of today's `Gap`; "A reads b" means A is the outer. Lengths in mm unless marked.

**Pose 1. Box edges crossing at 90°.** A is x<0, z<0. B is y>0, z>h. **Pose 2** is the same with B at z<h, so the materials overlap at every h.

| h (m) | 1: link, both orders | 1: min distance | 1: offset of b from A's top | 2: link A reads b / B reads a | 2: min distance |
|---|---|---|---|---|---|
| +0.01 | +10 | 10 | +10 | **+10 / −10** | 10 |
| +0.001 | +1 | 1 | +1 | not run | not run |
| 0 | 0 | 0 | 0 | **0 / 0** | 0 |
| −0.001 | −1 | 1 | −1 | not run | not run |
| −0.01 | −10 | 10 | −10 | **−10 / +10** | 10 |

In pose 1 the face gives the same signed number as the link. In pose 2 the sign only says which edge was named first.

**Pose 3. A box corner beside another box's edge.**

| Corner | link | min distance | offset from the top |
|---|---|---|---|
| 30 out, 5 up (off both faces) | 30.41 | 30.41 | 5 |
| 30 in, 5 up (over the top) | **5** | 30.41 | 5 |
| 30 in, 0 up | **0** | 30 | 0 |
| 30 in, 5 down | **−5** | 30.41 | −5 |
| level with the edge, 20 past its end, 5 up | **5** | 20.62 | 5 |

The link's number changes meaning as the corner passes over the edge. Min distance is what a ruler reads, and the offset is the height.

**Other poses:**
- **Zero without meeting.** Edge b lies in A's top plane and stops 30 short of A's edge: link 0, distance 30. Past the end of A's edge: link 0, distance 40.
- **Order matters for two corners:** 5 one way, 36.4 the other. Distance is 36.4 both ways.
- **A found contact that the link denies** (ε = 10⁻⁹ m). A 1 m edge leans 5·10⁻⁹ rad and crosses the edge of a 10 mm wide block. They meet, and over the block the dip is 0.05ε. The link reads −5ε at the far end, so `= 0` is violated. Min distance is 0.
- **Min distance is steady.** Over 20,000 random pairs, near-parallel ones included, it moved by at most the sum of the two edges' end displacements. So it needs no lever for the lean. If the census's witness points are within ε, `min distance = 0` holds.

**My least comfortable pose: two roof ridges that cross.** A is z<−|x|, B is z>h+|y|.

| h | link | min distance | min offset of b from one of A's sloping faces |
|---|---|---|---|
| +10 | +10 | 10 | −28.3 |
| 0 | 0 | 0 | −35.4 |
| −10 | −7.07 | 10 | −42.4 |

- **No face says the height here.** Who wants a signed height measures from a plane pose, or from a flat face of the roof.
- **`min distance ≥ 5` holds with the ridge sunk by 10.** The interference finding is loud, but the assertion itself is satisfied. Clearance belongs between *parts*, where shared material is at distance 0. The assertion tool should offer that for `≥`.
- The link is no better as a value: its slope jumps from 1 to 0.71 at contact.

## 4. The answers

**Q1. What a measure from an edge or a vertex means.** There is no offset from one. `offset(b, from e)` is refused where it is written, by kind, before any geometry is read. So straight, curved, convex, concave, tangent-faced and many-faced operands need no separate rule. `distance(a, b)` is unsigned and uses the cells as they end:
- **A value** where the closest points have a formula: two points, a point and a straight edge, two straight edges, a point and a circular edge.
- **A requirement at a bound** for other curved edges, decided by E7's sweep as between parts. *To build:* a clearance's seats admit only a body or a face (`SlotKind::Cleared`).
- It has two slopes at 0, which E4 already has reported on each side.

**Q2. What states each contact.** One rule: **where either cell is a face, an offset from that face; where neither is, `min distance`.**

| The two cells | Written |
|---|---|
| a face and an edge or a vertex | `min offset(cell, from face) = 0` (as ratified) |
| two edges; a vertex and an edge | `min distance = 0` |
| two vertices | `distance = 0` |
| edges that cross, materials apart beside it | `min distance = 0` quiets the contact |
| edges that cross, materials overlapping beside it | an interference, and no distance quiets it |

It also goes stale correctly. Two boxes touch along one line, and one slides 10 mm so that their faces rest. The link still reads 0 for the edges. The distance reads 10, so the old claim is violated.

**Q3. What an author gets.**
- **Edge and edge, or edge and vertex:** the viewer offers `min distance`, the ruler's number. For a straight edge it also offers "from the edge's line", which is the spacing of two parallel edges that don't lie side by side.
- **Edge or vertex, and a face:** it writes the offset *from the face*, whichever was picked first, and lists `min distance` beside it.
- **Python:** the same words. `offset(x, from edge)` raises: "An edge has no side to measure from. Use `min distance`, or `axis of` the edge for its endless line, or name the face whose side you mean."
- *Today* the viewer's assertion tool takes only faces and bodies (`AssertionMeasure::reads`), so the edge and vertex forms are reached only through a finding.

**Q4. Ratified text.**

| Text | Verdict |
|---|---|
| E3, "unsigned where `a` has no side" | Keep. A point as `a` goes, since it is `distance` |
| E3, last bullet, "an offset of 0 says that they touch and do not enter" | True between faces that oppose each other. False for two edges, and for two overlapping faces that look the same way |
| DESIGN `[assertions.quiet]`, contact row: `min offset = 0` for "an edge or a vertex" | Contradicts E3 where neither cell is a face: unsigned by E3, yet relied on for a sign |
| DESIGN, "A distance between parts has no sign, so it quiets no contact" | Narrow it. The same table already quiets meeting axes by `min distance = 0` |
| topo README C5, "A vertex or an edge has a gap too"; the matching row in `CHECKS.md` | Re-word to the rule |

*Provenance.* All of the E3 and DESIGN wording is agent text from PR 11282. Ev approved that PR as a whole. Its body never puts the edge and vertex clause to Ev: it says that contacts "between edges, corners and round faces" are still to be checked, and will be brought back if one is not stated. This is that case, so it is an `[ev]` question.

**Text I would write.**

*E3, after the definition of `⟨a⟩`:*
> **What follows `from` has a side or is an axis**: a face, a plane or an axis. An edge bounds two faces and does not say which is meant, and a point carried on is still that point, so neither is measured from. How far something is from them is a `distance`, and a straight edge's endless line is its axis.

*E3, replacing the last bullet:*
> **Between two faces that oppose each other, an offset of 0 says that they touch and do not enter.** A `min distance` of 0 does not, since it holds over an overlap too. Two edges, an edge and a vertex, or two vertices have no side to enter by: their `min distance` of 0 says that they meet, and whether the materials beside them overlap is the census's own finding.

*E3, values:* "…and so is a distance whose closest points have a formula: between points, axes, and straight edges. Any other is a requirement."

*DESIGN, contact row:* end the `min offset` clause at "where one is round, or one is an edge or a vertex against a face", and add: "`min distance = 0` where neither cell is a face".

*DESIGN, bullet:* "A distance has no sign, so it quiets no contact of a face, and no overlap."

## 5. Alternatives

- **A. Keep the material cone (today's `Gap`).** It is signed, and equals the face's offset in pose 1. It lost because its zero does not mean contact, its value depends on the order, and its meaning changes as `b` passes over a face. It also refuses a cell whose own faces or edges are curved.
- **B. Carry the edge on to its line or circle, unsigned.** It follows E3's words most literally, and parallel edges get a short line. It lost because it repeats `axis of e`, `min offset = 0` would hold past the edge's end, and a dropped sign is silent. **If Ev prefers brevity, this is the one to take**, still with contact said by `distance`.
- **C. A signed height along the two edges' common normal.** It gives h in the ridge pose, smooth through 0. It lost because it is not an offset of points, so it needs a second definition. It exists only where the edges cross and both materials lie on opposite sides of that normal, and in pose 2 it has no value. It could be added as its own measure if a stackup over two ridges is wanted.
- **D. No statement for these contacts.** Leaves findings that nobody can answer, against `[intent.checked]`.

## 6. For the orchestrator

- **What goes:** `link_reads` and its refusals. By grep, `Link::lowest_on` then has no caller outside `topo`'s own code and tests. That overtakes the cure in `work/pointlink/a-links-least-is-asked-of-an-edge-alone.md`. Confirm that `Link::offset` has no census caller before deleting it.
- **`saying()` in `at_rest.rs`** then picks the measure by the two cells' kinds. `VertexFusion` and `CensusAtRest` rows split by that rule.
- **Same lean fault, off this question:** a long edge on a small *face* has pose 3's far-end dip too, so `min offset = 0` can deny a contact that was found. The LEVER row's "Not covered" names only two large faces. Add the edge-on-a-face case there.
- **Not checked:** the kernel's own numbers (no build), what `MintedEdgesMeet` and `RimJunction` rows read under the new words, and that the census's witness for every edge row is within ε as a distance between the two edges.
- **Confidence:** sure on both census claims (read in code) and on the numbers; likely that nothing needs a signed edge–edge value; unsure how often authors will want the parallel-edge spacing in B's short form.

