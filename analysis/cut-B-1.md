**Designer B: a spline wall cut in two**

## Answer

1. **Splines get no rule of their own (sure).** Two spline faces are one surface when a sound upper bound on the distance between their surfaces, over both faces, decides Zero. Every other curved kind is already glued on that question. The answer comes from the one face-pair door (`carrier_pair_decided`).
   - *Current means:* put both nets on one basis by exact reparametrisation (reversal, transposition, affine domain, knot insertion, degree elevation), then take the largest control-point difference. On one basis with positive weights, S−S′ = ΣRᵢⱼ(Pᵢⱼ−Qᵢⱼ), so that maximum bounds the distance.
   - The converse is false, so a large net difference proves nothing. "Apart" needs a witness point certified past the band.
   - A pair that neither settles is **unread**, a typed outcome. It is never "apart" and never "no merge".
2. **Once a pair is glued, readers take incidence from the glue and do not measure it again (sure).** An edge bounding a face glued to F lies on F. The crossing stage already has this rule (`on_declared_shared_carrier`), but the spline route returns before reaching it. Sectors, germs and the interior-loop guard need it too.
3. **A wall that has an analytic kind is stored as that kind, lofts included (likely).** This settles case (b): the slabs become planes and the ordinary merge takes them.

**Case (a):** 1 and 2. **Case (c):** 1 where the nets agree up to exact reparametrisation, otherwise unread.

## I reject part of the framing

- **(b) is not a spline-coincidence case.** A spline record is a bounded patch. Neither slab's patch holds the other slab, and `[coincidence.door]` says "That record is kept and none is fitted". So no equality rule on splines can merge them. The fault is that a flat wall is stored as `Nurbs`.
- **"Two splines are never decided equal from their values" is already false for curves.** `one_spline_over` (`geom-brep/src/curve_pair/walk.rs`) decides it with this same net bound.
- **`topo::split` refuses all four lofts I tried** (`CurvedBooleanUnsupported{Nurbs}`). "Cut with a plane" works today only as a boolean with a block.

## Text to change

**`crates/topo/README.md`, "What else tier 3 asks":** "Two splines are never decided equal from their values."

*Provenance:* agent text. PR 7891's body listed it as a loft caveat and a sub-question for Ev. Ev replied "1 and 2 sound good. i'm not sure what the implications of 3 would be…". On PR 5913 Ev asked how this differs from coplanar faces that do merge, and the answer given was "a gap in the carrier ladder… not a different rule". I found no ruling by Ev for the sentence. The checkout is shallow, so I could not trace DESIGN clauses past the grafts.

*Proposed:* "Two splines are one surface on the verdict any pair is: a bound on how far apart they stand, over both faces, that decides Zero. *Current means*: their control nets, put on one basis. A pair no means settles is unread, and is reported as unread."

**`[surfaces]` needs no new rule.** It already says "**Analytic kinds are stored as what they are.** Plane, cylinder, cone, sphere, spheroid, ring torus and spindle sheet are kinds beside `Nurbs`, never converted to it." I'd add: "A constructor that can produce such a wall stores the kind, whichever verb built it." Revolve and STEP import already classify; the loft always stores `Nurbs`.

## Why it is right

- `[verdicts]`: "Zero glues, definite keeps the cells apart, and in band refuses." An exception for one kind makes a face's meaning depend on how it is stored.
- The glue is the only place the question is decided. A later stage that measures again can contradict it, or refuse what is already known. The first and fourth refusals below are exactly that.
- **Merge and tier 3:** "mergeable" means one record holds both faces. For disjoint patches that is a decided no, so lofts with smooth neighbouring walls are not refused in bulk.
- **Reversibility:** 1 and 2 widen what is accepted and are easy to withdraw. 3 changes stored kinds and the pins in `degree1_loft_slabs.rs`, so it is the harder one to undo.

## Alternatives rejected

- **Same record, bits or lineage.** It has no margin, it fails for a half that was moved or rebuilt, and it cannot answer (c).
- **Keep the exception.** The P0 stays, and curves and surfaces disagree.
- **The loft emits merged slabs.** This gives merging two standards, which Ev questioned on PR 5913. It also misses walls that become coplanar later.
- **The ladder reads a flat net as a plane but leaves it stored as `Nurbs`.** One wall then has two representations, and every reader must know to ask.
- **Trim each half's net at the cut.** The halves lose the one record that can hold both.
- **Only item 3.** It would cover the prism and the lofted cylinder, but not the barrel or the twisted loft, whose walls are genuinely splines.

## What I ran

Four lofts (prism, lofted cylinder, barrel, twisted) × 3 cuts × 2 union orders = 24 unions, at ε = 1e-9, **not** the statement's 1e-6.

- **Unmodified kernel:** all 24 refuse with `SplineCrossingUnsettled{Floor}`. A brick control builds in all 6 runs.
- **Throwaway prototype, interior-loop guard switched off:** **6 of 24 build**: prism across, prism along and twisted across, both orders. Each has 6 faces and the original volume (9.0; 7.7894959840, agreeing to about 2e-15).

**With the guard on, none build.** The refusals I met, in order:

| # | Refusal | What cleared it in the prototype |
|---|---|---|
| 1 | Crossing stage, `Floor` | net bound + glue rule |
| 2 | Reversed copy of a spline edge | same bound on the reversed curve |
| 3 | Cut edge lying in the cap plane | its control points all read Zero off the plane |
| 4 | Corner sectors, `ConicBend` | glue rule |
| 5 | `one_segment`: lines and circles only | crosswise glue; *shortcut:* should ask the curve-pair door |
| 6 | Germ locus of a spline edge | *shortcut:* called straight, true only for these bodies |
| 7 | One-record re-description | the defect below; *shortcut:* a scaffold for the cut edge |
| 8 | Vertex join reads a spline by implicit form | *shortcut:* trusted the edges' transversality certificates |
| 9 | Interior-loop guard, neighbouring spline walls | **not solved**, switched off |

I also skipped the per-cell reads against the kept record; a real build must do them.

**On 9 (unsure):** the guard is handed only rows picked from the A face's own edges, so it probably sees half of the shared corner row. The glue could supply the rest. I read this and did not test it.

**The other 18 still refuse:**
- 12 at `SectorPairRead::CutOnRay`, margins 7e-9 to 1.9e-7: prism tilted, cylinder across, twisted tilted and along, barrel tilted and along. I suspect fitted cut edges read against exact rays, but did not trace it.
- Barrel across: `SectionLoopUndecided`.
- Cylinder along: `WedgeRead::Arm`.
- Cylinder tilted: `CurvedSectorSideUnsupported`.

So the prototype supports the rule, but **does not show that the P0 closes with these changes alone**.

**Only read, not run:** cases (b) and (c), item 3, and every reparametrisation except curve reversal. I ran no existing test suite on the modified kernel.

## Defect found off-question

`rekeyed` in `crates/topo/src/attach.rs` clones an `Intersection`'s selector while renaming its surface keys. A `SharedRow` holds its two images in key order, so when renaming flips that order each image lands on the wrong surface. In my runs this refused as `OneRecordUncertified … MapResidual`; using the existing `CurveSelector::remapped_total` fixed it. I have not shown that the unmodified kernel can reach it. It deserves its own row.

## What I need

Nothing to proceed. Ev's decision is needed on the README sentence, and on item 3 if you read it as more than applying `[surfaces]`. Nothing was pushed, my tree is restored, and the prototype is kept as a local patch. I'm available for reconciliation.
