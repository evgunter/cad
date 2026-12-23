# Designer report: a sign between two directions out of a corner

## Recommendation (likely)

**Stop deciding a corner from its tangents. Decide the order of two edges round a point from the edges' own points, held against the other edge.** One reading, used at every site, with three outcomes:

- **Side** (the definite sign). Over an *initial part* of the shorter edge (from the corner out to a point known on it), no point stands past the band on the other side of the other edge, and that known point stands past the band on this side. Proved by a bound from below over the part's cover, decided not past the band the other way, plus `SomeNonzero` at the point.
- **Together** (the Zero). Every point of the shorter edge is Zero against the other edge, over the whole part where both run. This is `AllZero`.
- **Refused**, in band or unread, where neither is proved.

The reason: every reader acts on the sign as "which side of edge A edge B runs on, as far as both run". That is a claim about every point of a part, and it has to be resolvable. Tilt times a length is that claim only on straight edges, where stand-off grows linearly along the ray. On a curved edge it is the first term of a series, read at a length where the later terms dominate.

Terms: *stand-off* is a point's signed distance from the other carrier. The *germ* is the edges' tangent and bend at the vertex. The *part where both run* is each edge out to the lesser of the two far distances.

## Premise check

1. **The question is one level down from where the brief puts it.** The issue is evidence that nothing represents the relation of two edges; the code represents two directions and repairs the difference with levers. Every measured failure is one truncation of the stand-off's series read at one length:
   - the first-order sign (lens, pinch, horn);
   - the second-order `parting` (ellipse against a circle);
   - the two orders decided apart (`a_jet_is_decided_in_two_readings`);
   - the jet that is not monotone in its lever.
   A better lever or one more order repeats the defect one term later.
2. **"Which of two predicates is owed" dissolves.** `star::corner::corner_holds` and `validate::wedge_holds_named` ask the same question and differ only in truncation and lever. Neither is right:
   - `wedge_holds_named` levers each sign at the tested side's own length, so it holds a point against the other edge's line past that edge's end, where no edge is.
   - `corner_holds` returns `Tied` from a Zero of one term of the jet, and its consumers act on it as "never part".
3. **The three claims lack the one corners act on.** `AllNonzero` is false over any extent that includes the corner, where stand-off is 0. `SomeNonzero` alone does not exclude a crossing in between. Side is a fourth claim, about every point, and needs a type.
4. **Brief corrections.**
   - PR 7948's "What a tilt proves" already says what the straight case proves (a point straight out of a corner, moving squarely across).
   - The claims text is not on main: `SomeNonzero` does not appear in `/home/user/cad`'s README. The "Two directions" bullet is on main.
   - I read "a cone's corner in the split" as `splitting::section_cones::fusion_at`, the corners of a vertex's cones, not a conical surface.

## The design as a final state

**What proves Side, by edge kind.**
- *Line against line:* the shorter edge's far vertex, a known point, read against the other's line. Straightness gives the every-point half for free. This is today's number, with nothing read from below and above, because the far distance is exact.
- *Either edge curved:* the range of stand-off over the initial part's cover (any bound that holds there), plus one known point. A point of the edge's carrier inside its span is already known under the README.
- *Held against:* a surface that holds the other edge and cuts the face there. Candidates are the other edge's own plane on a curved face, its extrusion along the normal in a plane face, or the mate face's carrier. Which one is the current means, not the principle.

**The sign is unique whichever part proves it** (sure for one direction of reading; likely for the symmetric pair). Initial parts are nested. A smaller part's witness lies in every larger part, so two proved Sides cannot disagree. The reading is canonical: the shorter edge against the other.

**Together is read only over the whole common part.** Every pair of curves out of one point is Zero on a small enough part, so a Zero on less proves nothing.

**A direction with no edge behind it** (a divider, a chord's aim) is never an extent. It is the thing held against: a line through the corner. It needs no lever, which removes the "divider's lever from below" worry in the issue.

**Ownership.** The corner reading owns the order at the corner. Crossings away from a vertex stay with the crossing check (`BoundaryCrossesItself`). Where the edges separate resolvably and cross later, Side is the true order on its part and the crossing is the other check's finding. The claim holds its part.

**What this deletes at corners:**
- `CornerArm` and the both-bounds door for corner signs;
- `decide_parting` and the bend in `Leaving`;
- `Holds::Along` and the jet-Zero meaning of `Tied`;
- `RayPair::Ordered`'s separate second-order path;
- the gap machinery (`placed_at`, `PlacedReach`, `AimReach::Shifted`, `Origin::gap_to`, `SideLength::unplaced`). A reading of points against a carrier already contains the offset between two band-coincident vertices.

**What it leaves possible that should not be:** a stand-off against a surface oblique to the face under-reads the in-face distance. That is sound for Side and unsound for Together, so Together needs a squareness bound or an in-face distance.

**Feasibility, stated apart from the ranking.** How many curved corners newly refuse depends on how tight `Cover::stand_off_range` is on an arc's cover. It is exact against a plane and loose from inside against a cylinder. Shrinking the part helps. Spline edges get ranges from control hulls. Curved-edge corners are written naturally, so a large refusing class would go to Ev. I did not measure this.

**Reversal.** The claim type is additive. Weakening to alternative B below is deleting one proof.

## Decision 2: pinch, cone corner, census

All three are owed the same reading, per pair of sides: Side on an initial part, Together over the whole part where that pair runs.

- **Pinch (tier 3, check 9).** Each of the other pass's sides against each bound. Together means the boundary runs along itself for a length, which is a finding of its own and neither "crossed" nor a pass.
- **Cone corner in the split.** The same, per pair.
- **Census, two solids' corners at a common point.** The same, with no gap term. One solid's edge points are read against the other's edge carrier wherever the two vertices sit.

A near-straight corner's own turn (convex or reflex at a tangent join) is not an edge-against-edge reading, because the two edges run opposite ways and share no part. The cyclic order of three sides needs only "apart by direction" for pairs clearly apart and Side for pairs beside each other. I did not check that every reader can drop the turn sign (unsure).

## Decision 3: the dihedral along a curved edge

**Related, not the same** (likely). It has the same defect: the dome's lever of 2.0 where no point stands more than 0.7071 off. But a dihedral asks two questions:

- **Convexity of a crease** is this fork's claim one dimension up: a face's points beside the edge held against the other face's carrier, one-sided with a known point. That answers the Open item's first half in favour of the carrier, not a tangent plane at a station.
- **Crease or Smooth** is a claim about the tangent planes along the edge. A tangent join such as a fillet is written naturally and is neither Together nor a Side. It keeps its own row, with the site and region at a pole. Corners have no reader of that class today, and I would not build one.

Do not block this fork on the dihedral.

## What it decides on each body in the evidence

| Body | Today | Under this answer |
|---|---|---|
| Lens, two arcs r=1000, within 0.4e-9 | definitely convex | Together; the face is a sliver and its reader refuses |
| Pinch, r=2 and r=1, tilt 1e-6 | `PinchCornerCrossed` | Side, outside (range −1e-12 to 0.35); not crossed |
| Ellipse 10×1 against a circle 1e-8 off its curvature | 1.25e-7 "inside" | Side, outside (5.1e-13 one way, 8.9e-3 the other) |
| `a_jet_is_decided_in_two_readings` | In | Together (within 0.9e-9 throughout) |
| Line corner reaching 1e-3 against a line reaching 1 at 5e-9 | crossed at one site, `Tied` at the other | Together over 1e-3 at both; past the bound's end is the next vertex's question |
| Horn, arc past a half turn, θ=±kε | false reflex from k≈5, four bounds | Side, arc above the line, for both signs of θ and every k (range −θ²/2 to 2) |
| Two circles, centres 5.5e-9 apart | unit: definitely convex; base: refused | refused in band on every part |
| The link's proposed probe (tilt 1e-5, κ≈1/m, reach 1 m), not run | germ sign positive | Side, negative (+5e-11 at most, then −0.5) |
| Dome's equator | Crease at margin 1.0 | Crease, margin at most 0.7071, if the convexity half is taken |

Worked example of the subtle case: tilt 1e-3, relative curvature 1. The second edge stands 5e-7 above for 2e-3, then 0.35 below. The whole part straddles. The part to 1e-3 proves Side above. A pinch reads crossed, which is true: the boundary does cross itself, 2e-3 from the point.

## Alternatives and why they lose

- **B: `SomeNonzero` at one known point, no every-point proof.** Simplest, and the existing types suffice. But readers act on an every-point claim nothing holds, and in the worked example the sign depends on which point is picked. It is sound only on bodies already proved free of crossings, which tier 3 and the cut's intermediates are not.
- **C: keep the germ and fix the lever** (cap it at tilt over relative curvature, decide the jet as one reading). It answers the order at the vertex even where edges cross later, and is cheap. But the lever depends on the tilt it levers, a spline has no bend bound, third order fails as second does now, and a Zero still means nothing over the extent. It survives inside the recommendation only as one way to bound a monotone stretch.
- **D: the README as written, with no new source.** Every curved corner whose sign is not a known point's stand-off refuses. That refuses every arc corner of an ordinary profile.

## Ratified text I would change

- **The "Two directions" bullet** (on main). `git log -S` dates it to 2026-11-23, the `[ev] sector bound` commit, re-said on 2026-12-01 "as Ev asked on PR 7948". It is agent-written under an `[ev]` PR. I could not read the PR threads because GitHub was unreachable, so whether Ev wrote or approved the lesser-of-two rule is unchecked. Proposed text: the principle first (the order of two edges round a point is a claim about the shorter edge's points against the other edge), with "lesser of the two far distances" kept as the definition of the common part and as the current means on straight edges.
- **The claims list** (PR 7948, unmerged): add the one-sided claim, named by its quantifier.
- **The "direction drawn between" bullet**: a drawn direction is held against, never levered.

## Effect on the waiting rows

- `a-curved-edges-definite-sign…` becomes the unit that builds the reading and turns the rows above.
- `the-bound-side-reading-takes-the-departure-record`: its "Wanted" (readers take the record and the arm through the door) should not be built for corners. The jet, the parting witness and the gap items fall away there. `bound_side` against a face's plane is the same claim in 3D, which the claim module already serves.
- `sector-bounds-pack…`: a bound carries its edge and a direction, and no lever.
- `two-both-bounds-doors…`: shrinks to the dihedral's wedge reach and the singular-set turn. At corners there is one Zero rule.

## Confidence and what I could not check

- Recommendation: likely.
- Readers act on an every-point claim: sure.
- Line-only bodies move only at the `wedge_holds_named` sites, toward Together or a refusal, for tilts no one writes: likely.
- Not checked:
  - how tight the cover ranges are on arcs;
  - that every face kind offers a surface holding the other edge;
  - what `boolean::fate` and `overlap` do with `Tied` beyond their docs;
  - that a crossing check covers the cut's intermediate geometry;
  - the pinch body's validity apart from this corner.
- No memory notes were used. I filed nothing, and found no new defects off the question beyond what the four rows already record.
