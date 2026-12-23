REPORT B: a-loops-direction — ADDENDUM 1 (the facts file)

## What changes in my report

**The recommendation stands (likely), and one thing in it was wrong: I named the wrong judge of thinness.** I wrote that a sliver is "judged by its cell pairs", meaning the census at the gate. The census does not search inside a body, and that is ratified, not a gap: `[topology.census]` says it "searches only between the operands of a ⊔". The ratified judge is **the embedding question** (`[topology.tiers]`, "A finished body"): "the one search for an unstated meeting, on every surface kind, within one solid and between two", holding that "pieces that do not meet are more than K·ε apart" and that "neither face lies wholly within the band of the other". Its *Not yet* is `work/embedgate/the-at-rest-gate-certifies-embedding.md`. Read "the embedding question" wherever my report says "the pair reading" or "the census at the door".

So the rule, restated: **a loop's direction is the sign of its area, read alone and trusted; whether the loop bounds a region is structure's; whether the region is too thin to be legal is the embedding question's, and the coincidence door's while two operands meet. No site that reads an area refuses for thinness.**

The facts make this stronger as a final state and worse as an interim:
- Stronger: DESIGN names one search for an unstated meeting. A guard at each area site would be a second, third and tenth search, each with its own number. The measurements show what that gives: the mean width refuses real triangles 12 and 18ε high and real arc pairs 10 to 15ε apart, and no site's guard holds anyway.
- Worse: today the mean width is the *only* thing that refuses a sliver anywhere, by accident. With the sign alone and no embedding question, nothing does. That is no longer a note about the boolean door; it is the main thing Ev decides (below).

A wrong direction is still not the cost. In every measured sliver the sign is the true sign of the stored geometry (the frame is 0.3ε = 3e-10 wide; `f64` loses the sign near 1e-13). A face and its remainder are swapped only where the true area is exactly zero, which structure answers.

## The three added sites

| Site | What it asks | Needed? | This answer | Undetermined loop |
|---|---|---|---|---|
| `chart_region`'s orientation (`ScaledFace::build`, `chart_region_orientation`) | which way each stored loop of a face runs, to normalise both to counterclockwise before the crossing rows | The question is needed; the *measurement* is not where the face is a finished body's: the loop's role and the face's sense state it, and check 6 already held them to the geometry ("a body is finished once"). | Read role and sense where the caller holds a finished body; otherwise the one reader, sign alone. `DegenerateLoop` and the in-band escalation go. I did not trace whether every caller holds a finished body (likely, since the census reads operands). | None from a stored loop with a role. From the reader: `EnclosesNothing` keeps `DegenerateLoop`, now meaning a loop that is a tree, not a thin one. |
| The signs `props` reads for its flux (`cylinder_material_sign`, `props_chart_area_side`, the cone and sphere twins) | which side of a face's boundary is material | Inside check 6 it *is* the check, so yes. For a measurement of a finished body it is the stored sense, a kept fact. | The same reader, sign alone, for check 6; the kept fact for a measurement. A thin face has a side and an area like any other, and `[tolerance.measure]` wants the number. | Interval straddle: refine, then the measurement's one budget refusal. |
| `face_extent` (`geom-brep` `props/quad/run.rs`), with `certify_section_area` | whether a face has any area | No, as a question against ε. A face of a body that passed tier 3 bounds one region; a sliver's positive lower bound is true. Nothing downstream needs "wider than ε on average". | The band goes. What stays is what the measurement itself owes: an enclosure wholly below zero is the `Defect`, and one that holds zero refines (`Run::ask`). `DegenerateFace` goes. `certify_section_area`: as in my report, deleted; `section_kind` tells a slit from an area by topology. | A lower bound not above zero after refinement: the quadrature refusal, carrying the enclosure. |

Off the list but the same class, for the orchestrator to place: `chart_region_area` (`shared_width`) holds "the mean of the two mean widths less the greatest vertex distance" against ε to certify that two faces share an area. That is a coincidence's extent, an (a)-type question, and wants its own look.

## The frame pose

A cylinder face with a hole that leaves a frame 0.3ε wide, every edge long.
- Today: mean width in the zero band, refused at the `props` sign.
- This answer: outer loop `Ccw`, hole `Cw`, a definite side, a small positive area. All true.
- What should refuse it: the hole's wall and the faces beyond the frame's outer edges come within 0.3ε without meeting, and the frame lies wholly within the band of its neighbours. That is the embedding question's finding at the finish, and before that the coincidence door's when the cutter met the operand (a wall 0.3ε from an edge is a Zero to glue or a band to refuse). Neither is asked today, so today it would ship.

## What Ev decides, revised

1. **The rule** (the new `[topology.tiers]` sentence, with its last clause now reading "so how thin a region is gets judged by the embedding question alone"). Follows from `[intrinsic.epsilon]`, `[verdicts.closeness]`, `[simple.conditioned]` and the volume precedent; Ev confirms it.
2. **The interim, which is the real question.** Coherent states:
   - (a) Convert every site now. Real thin regions stop being refused; slivers ship until the embedding question is asked, under the *Not yet* that `[topology.tiers]` already carries ("a body is not yet searched for a meeting its records do not state"). I lean here: the mean width catches slivers only where a site happens to read an area, misses the ones no site reads, and refuses legal bodies, so it is not the guard it looks like.
   - (b) Convert the structure cases now (cases 2 and 3: record first, surface boundary) and hold the thinness-refusing arms until `embedgate` lands. Keeps a known-wrong refusal as a stand-in; `[tolerance.margins]`'s *Not yet* stays.
   - (c) Build a distance guard per site meanwhile. I recommend against: it is the second search the design rules out, and the profile lane's experience (one shape slipped a pass drawn for it) is what each would repeat.
   This is sequencing with a visible consequence, so I put it to Ev rather than rank it as design.

## Unchanged

Everything else in the report: the two-stage reader, record-before-reader in the ring lane, the eight sites' rows, the alternatives, the conditioning numbers, the defects off the question. Confidence on the corrected judge: sure (it is the ratified text; I checked the words, not their provenance, the checkout being shallow).
