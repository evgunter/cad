The slanted cells and cell 5 under case 2 (probe 1a85137eed, State 3 corrected + C2 + the check pass). Measured.
- Slanted cut, tube 0.01: case 2 finds NO trigger in any cell (declined 0 in pass 2, 0 in the check pass), so the outcomes are unchanged.
  - δu 0.3°: meshes, 128 triangles (main refuses).
  - δu 1°: REFUSES FoldedTriangle on 8v1. The last fold is A52 (215.458°, 90°, a cure point), B5 (205.916°, 90°, the rim's end), B79 (225°, 90°, a rim division point): on the rim itself.
  - δu 2°: REFUSES on 8v1. The last fold is B132 (209.345°, 270°) and two cure points on the rim at 270°.
  - Main refuses all three.
  - Read (inferred): these are not case-2 cells. The slanted section's chord points cross the division lines between the rim and the first row (case 1 territory), or the fold sits on the rim between the end and the division point. Case 1's cure (a chord point at the crossing) is not built.
- Cell 5 (tube 0.001, the section crossing the 45° column at v 45°, the end about 17°, 0.38 of a step, away along the rim): NOT BUILT. On main and under case 2 alike, the boolean refuses `GermSectionUnbuilt { a: 3v1 Torus, b: 6v1 Plane, why: Carry(March(CellBudget { budget: 200000 })) }`. Reaching 17° of separation needs the plane tilted to tan β ≈ 1000 against the tube. On tube 0.001 a plane cut of that tilt is not buildable today (the milder 0.3–2° tilts already refused with SelfCrossingLocus). Unchecked: a thicker tube for cell 5.

That completes the list you gave. To sum up case 2 as built:
- It cures the whole thin-tube family: every gap and tube cell meshes with no round, the order is irrelevant, and one reading suffices.
- It is silent on the ci set and the pole map.
- It changes nothing on the slanted cells.
- On the thick-tube controls it declines points where nothing folded, leaving pieces up to 1.39 steps.
Waiting for your next direction.
