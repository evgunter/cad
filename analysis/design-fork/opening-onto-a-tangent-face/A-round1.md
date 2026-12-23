# Opening a shell at a face that meets its neighbours smoothly

Terms:
- **F**: an opened face. **G**: a kept face. **e**: an edge between them.
- **G′**: G's surface moved inward by the wall thickness t.
- **Crease angle a** at e: the angle through which the outward normal turns from F to G. It is 0 where they are tangent and 90° on a box.
- **Lip**: a strip of F left as the rim, between e and the line where G′ meets F.
- **Square end**: the surface swept by G's inward normals of length t along e. It cuts G's wall off at right angles to G, and it is a plane, cylinder or cone in all the cases below.

## Recommendation

**The wall belongs to the kept faces. An opened face has none.** The wall of a kept face G is the material between G and G′. Where G runs into an opened face, its wall ends in one of two ways:
1. **At a crease, in F's own surface.** G′ carries on until it meets F, and a lip is left. This is today's rule.
2. **Otherwise square, at e.** This applies where e is smooth or nearly so, or where G′ meets F at too small an angle or not at all.

"Crease" means at least a fixed angle a\*, all along the edge, measured both at e and at the lip's inner edge. Today's means: `sin a* = 1/3` (about 19.5°), so beside a flat neighbour a lip is never wider than 3t.

**Why:**
- It is the only rule I found that keeps the flat rim and straight inner walls people expect on boxes, drafted cups and chamfers, and also has an answer at tangency.
- The tangent answer is the limit of the near-tangent ones, so nothing is decided at tangency, where fillets put people on purpose.
- The wall is exactly t thick, measured from every kept face, right up to the opening.

**Confidence:**
- `sure`: a square end at tangency.
- `sure`: the rule must not switch at a = 0 or a = 90°.
- `likely`: one fixed crease angle as the switch.
- `unsure`: the exact constant. It is easy to change and need not be Ev's question.

**What a person sees**
- **60×40×30 block, all edges at 4, t = 2, top open.** The whole 52×32 flat is gone. The opening is a straight-sided 52×32 hole whose four vertical faces are 2 mm high (z = 28 to 30). The rounds are 2 mm thick up to the tangent line. No flat rim remains, because no kept wall reaches z = 30 beyond that line.
- **Side face of a block with rounded verticals.** The top and bottom walls (creases) each leave a 2 mm strip of F. At the two tangent lines the walls end square. F becomes two separate strips, not a ring.

## Premise corrections

1. **The gap is wider than tangency.** Beside a round of radius R meeting F at crease angle a, G′ reaches F only if `R cos a ≤ R − t`.
   - Measured on a bar of radius 1 with a flat cut on it: at t = 0.2, a = 20° refuses and 45° builds. At t = 0.05, 10° refuses and 20° builds.
   - So a rule for "tangent" edges alone leaves a band of ordinary creases refusing. At R = 4, t = 2 that band is every a below 60°.
2. **The rule already misbehaves before it refuses.** Beside a flat neighbour at t = 0.2, a 19° crease leaves a lip 0.61 wide, 10° leaves 1.15 and 5° leaves 2.29. At 2° it refuses `DescriptionUncertified`.
3. **`opening-a-wall-tangent-to-a-fillet-cylinder-…` fails before anything is opened.**
   - I built a like profile (a block with one filleted corner). Its **closed** shell refuses with the same `TogetherAxialCorner` azimuth message, at t = 0.2 and 0.05. It does so for every crease angle I tried at the round's other end (0 to 80°).
   - With two rounded verticals the closed shell builds, and opening refuses at the lift with `Tangent`.
   - `likely`: a body with one cylinder is sent to the body-of-revolution offset door, which cannot solve a plane tangent to the cylinder.
   - That is a separate defect. It needs its own fix, or this rule will not close that row. I did not run the row's exact fixture.
4. **The solid itself is no problem.** On a 6×4×3 block, R = 0.4, t = 0.2, I subtracted the bore from the closed shell by hand.
   - Result: one shell, tier 3 valid, volume 14.9506781068, equal to the closed form (closed shell minus 5.2·3.2·0.2). No face is left on z = 3.
   - The side-open case also builds by hand: tier 3 valid, two strips on F.
   - A tool ending exactly on z = 2.8 or z = 3 refused `CurvedPairUnsupported`, so the shell should not be built through the boolean.

## Ratified text to change (O4)

**Provenance.** PR 907 (2026-08-22). Ev called O4's concept, shell as a boolean by definition, "very clean", and asked about performance and cavity birth. In what I read of that thread (I cut the output short), Ev did not discuss how an opening ends. The present "*Opened*" wording was written by an agent on 2026-12-23 (`a94b23380`) and condenses an older agent-written passage. The clone is shallow, so I could not find that passage's own PR. I would treat the opening rule as never really decided. The definition of the closed shell stands.

**Proposed replacement for "*Opened*":**

> *Opened* (`shell_open`). The wall belongs to the kept faces, and an opened face has none. A kept face's wall is `t` thick, measured along its normal, up to the edge where it meets the opening. At a crease it ends in the opened face's own surface, which leaves a strip of that face as the rim. Where the two faces meet smoothly, or its inner surface would meet the opened face too flatly or not at all, it ends square: along the kept face's normals at the edge. Today a crease is an angle whose sine is at least 1/3, at the edge and at the rim's inner edge, all along both. The result is as closed as any body.

It follows from `[intrinsic.meaning]`: what is asked is where a kept wall ends, not whether two surfaces happen to intersect. It also follows from `[simple.uniform]`: one rule per boundary edge, in place of a rule per chart.

## The cases

| case | answer |
|---|---|
| All edges of F tangent | Square ends all round, and nothing of F is left. A corner ball touching F at a point adds nothing: its wall there is the one normal shared by both neighbouring ends. |
| Some tangent, some creased | Decided per edge. F may fall into several strips. |
| Tangent chain past the first neighbour | Irrelevant. Only edges between an opened and a kept face matter, and nothing spreads along a chain. |
| a → 0 | The square end tends to the tangent one. The one jump is at a\*. |
| The ambiguity band | At a = 0 there is none, since "smooth?" is never asked. At a\*, a margin inside the band refuses typed ("this edge is at the limit between a crease and a smooth join"). Pose the margin as a length, `3t·sin a − t`. Its lever is the edge's angle. |
| Two square ends meeting at a corner of F | Each is carried on until they meet, on a line through the corner. |
| G curves away from the material (a cove rising from F) | Smooth, so square at e. At a re-entrant 90° the square end lies in F's plane extended, so both readings agree. Strongly re-entrant edges: `unsure`. |
| F leans over G (interior angle under 90°) | Always today's lip. The body there is thinner than t. |
| F curved | Same rule. Opening a hemisphere on a cylinder leaves a cup with a flat annular rim of width t at the equator. Today it refuses on a tie, and its row proposes the root 0.218 above the equator, which would leave a sharp curved lip. |
| Several opened faces | An edge between two opened faces bounds no wall, so it vanishes, and the rim runs round the union. This answers `shell-open-at-two-adjacent-mouths-…` and, `likely`, the mouth-with-belly row. |
| t ≥ radius of a kept neighbour | Refuses, as the closed shell does (O1). |
| t ≥ radius of F (opening a small round) | F needs no offset, so this alone is no reason to refuse. If the walls either side then meet, refuse: "no opening is left at this thickness". *Not yet* is fine. |
| Edge whose crease crosses a\* along its length | Square throughout ("all along"). |
| G is a spline, or e a general curve | The square end is a general ruled surface. Refuse typed, *not yet*. |

**Consequences**
- **Rim record.** `RimNaming` assumes one annular face and one ring. It must become a list of strips on F plus one end face per square-ended edge, named by F and that edge. F may not survive at all, so "each named face becomes a rim" in `docs/GUIDE.md` changes.
- **Rim surgery.** Build it over the boundary of the opened *region*, edge by edge. Whole-ring gluing is the case where every edge has a lip.
- **`OpenFaceChartPartial`** ("name every face of a surface or none") loses its reason. Two faces on one surface are the a = 0 case, and the wall ends square at the seam. Retire it, or mark it *not yet*.

## Alternatives, as final states

- **A. Lip wherever G′ meets F, square only where it does not.** No constant. Lost: lips grow without bound as a → 0, then vanish at 0. It also gives the hemisphere its sharp lip, although the join is perfectly smooth.
- **B. Square only at exact tangency, lip otherwise.** The smallest change. Lost: it puts a discontinuity and a band refusal exactly where fillets live, and leaves premise 1's creases refusing.
- **C. Always square.** No constant, continuous. Lost: a cup with 5° of draft gets a rim tilted by 5°, and nothing of its flat top survives. Today it builds flat.
- **D. Bore straight out from the cavity's copy of F.** One rule, continuous, same answer at 0 and 90°. Lost: on any drafted or chamfered wall the inside kinks over the last t. Beside a 45° chamfer the lip is 0.41t wide, against 1.41t today.
- **E. The cavity is every point of the body farther than t from every kept face.** The cleanest definition, continuous everywhere, and the strongest rival. The rounded block keeps a 2 mm flat rim carried by a quarter-round overhang, leaving a 48×28 hole. Lost:
  - It leaves wall under the face the person opened.
  - Every draft short of 90° gets a sliver arc of radius t, and its topology flips at 90°.
  - It disagrees with the closed shell, whose moved walls run on to a sharp corner at re-entrant edges.
- **F. Open the whole tangent chain.** On the rounded block that is every face. As a selection aid in the GUI it is fine.
- **G. Refuse, and advise shelling before rounding.** Coherent, but it refuses the first hollow box a person tries.

A rule that is continuous *and* keeps drafted walls straight needs a lip cut off at a maximum width. That adds an extra step face and leaves a flat strip at tangency. I judged one jump at an angle nobody aims for to be better. Of the constants, `1/√2` and `1/2` fall on 45° and 30°, angles people do type, while 1/3 is not a common one.

**Reversibility.** The constant is trivial to change. The rim record's shape is not, so settle it as a list now.

## Other CAD systems

- **Checked** (vendor help pages):
  - PTC Creo 9, "About the Shell Feature": "At the tangent edge, where the separation of the shell offset occurs, a normal capping surface is constructed to close the gap." That is the square end.
  - T-FLEX 16 has an option, "Pierce Smooth Surface", for a removed face tangent to non-planar faces such as a rounding.
- **From search summaries only**: Fusion's shell has a "Tangent Chain" selection option. Creo Elements/Direct says shelling may fail if a face adjacent to the open one is tangential.
- **Remembered, not checked**: flat lips in the opened face at ordinary creases are the common behaviour.

## For the orchestrator

- **Suggested question for Ev** (one): "Where a kept wall runs smoothly into an opened face, does it end square at the edge, leaving nothing of the opened face there?" The constant is yours to log.
- **To file:**
  - Premise 3's closed-shell refusal.
  - The 2° lip refusing as `DescriptionUncertified`, which does not say that the opening has closed up.
- `sure`: the measurements above. `likely`: that one per-edge rim builder also closes the adjacent-mouth, belly and dome rows. I designed that and did not prototype it.
- **Not tested:** re-entrant openings, openings on a void's face, and any scalar but `f64`.
- **Probe:** `/root/.local/share/cad-work/shell-designer-A/shell_design_probe.rs`. To run it, copy it into `crates/sweep/examples/`. The worktree is clean.
