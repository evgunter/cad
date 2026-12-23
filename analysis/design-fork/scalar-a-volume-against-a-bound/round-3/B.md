ROUND 3 B: a volume against a bound

## The probe (main b5a964706, `f64`, ε 1e-9, K 10, `Resolution(1e-9)`, a temporary pncad example, removed; tree clean)

**Fitted edge: two crossing cylinders** (r 0.5 and 0.3, length 4, axes at right angles), union, A = 19.9456 m², ε·A = 2.0e-8 m³.

| built | certified V | pad |
|---|---|---|
| base, a∪b | 4.00319568135435055 | 3.1e-10 |
| base, b∪a | 4.00319568135437809 | 4.3e-10 |
| turned (0.3 rad about x after 0.7 about z), a∪b | 4.00319568135434967 | 3.8e-10 |
| turned, b∪a | 4.00319568135437720 | 5.8e-10 |

Order moves V by 2.8e-14 and turning by 9e-16: a millionth of ε·A. The closed form (one integral, Gauss-Legendre at 200 points) is 4.00319568135405568, so the certified value is 2.9e-13 from the truth, inside its pad. **Nothing near ε·A is seen here.** The pads (0.02 ε·A) are what the enclosure-alone rival would refuse on.

**Planes only: two unit boxes, one skewed 0.4 rad and overlapping.** Order: 0. Turned, and turned and moved: 2.2e-16 (one ulp). Nothing.

**Planes only, a face within ε: box [0,1]³ united with box [1,2]×[d,1]×[0,1]**, so one side face of B is d off A's. The described union's volume is 2 − d. Pads are 0 (closed form).

| d | a∪b | b∪a | differ by | true 2 − d |
|---|---|---|---|---|
| 0.5e-9 (reads Zero, glued) | 1.99999999966667 | 1.99999999933333 | 3.3e-10 | 1.9999999995 |
| 0.9e-9 (Zero, glued) | 1.99999999940000 | 1.99999999880000 | 6.0e-10 | 1.9999999991 |
| 5e-9 (sliver) | refused | refused | | |
| 2e-8 (definite) | 1.99999998000000 | 1.99999997999999990 | 2.2e-16 | 1.99999998 |

**This is the case.** Where the kernel glues on Zero it keeps the first member's description (`[verdicts.closeness]`: one description that holds every moved cell within ε), so the certified volume, with a pad of zero, is 1.7e-10 to 3e-10 from the described body's and differs by member order by up to 0.6 × ε × (the 1 m² of face that moved). Asked "at most 1.9999999995", the true volume at d = 0.5e-9, the enclosure alone answers *fails* for a∪b and *holds* for b∪a. Against ε·A (1e-8) both are 0.03 inside and both hold.

**Said plainly:** on bodies with no in-ε coincidence, fitted edge or not, the certified volume moves only by rounding, and there the argument rests on what the model promises and not on what is seen. Where a coincidence is glued within ε the movement is seen: up to ε times the area that the glue moved, never more than ε·A. So the question to Ev should cite the glued step, not the fitted edge, and should say that ε·A is the promise's ceiling and that what is observed is far under it on most parts. I do not move: the rival's bracket is disjoint between two orders of one document.

## The text

Nothing in the diff is false against the final state. Four places bind more, or less, than they should:

1. **`[verdicts.bound]`'s subject is too wide.** "A claim that bounds a value" reads onto the kernel's own non-strict bounds, where being ε *past* must not pass: `[tolerance.residuals]` "every residual is at most ε" (a residual of 1.9ε would "hold"), a fillet's radius against the support's curvature, trim containment, a resolution no finer than ε. Those are certificates or validity margins, not an author's claim. Say whose: "**A claim that an author states on a measured value** (`≤`, `≥`, `=`: an assertion, a clearance, a measurement's claim)". The "Zero answers differently" sentence then has less to carry and is right as it stands (self-intersection, a coincidence, `R > r`). I found no document relation it loosens wrongly: E10 has only `≥`, `≤`, `=`.
2. **"no more than ε past the bound"** is a length only for a length. Add "by the distance that `[tolerance.margins]` gives the value", or the volume's "ε past" is cubic metres.
3. **`[intrinsic.epsilon]`'s new last sentence says "in doubt only where moving every point by at most ε could change it".** Read beside `[verdicts]` that is false by a factor K: the sliver from ε to K·ε is in doubt too. And `[intrinsic.no-guess]`'s "a margin within K·ε of zero refuses typed" is now false twice (Zero does not refuse, the allowed side does not). I would write the first as "ε reaches a derived quantity through the points alone: it is held against ε by the distance some point would have to move to change the answer, and by nothing else", which says what is measured and leaves where the doubt lies to `[verdicts]`; and the second as "Today that is the sliver band: a margin between ε and K·ε refuses typed where its two readings answer differently ([verdicts], [verdicts.bound])". The second is a rewording of a ratified sentence, so it belongs in the same PR's diff.
4. **"no narrower enclosure could decide it"** is right, and better than "wholly in the band". One gap: a point enclosure at `f64` in the far-side sliver is the same stop; the phrase covers it.

Smaller: E7's "on the far side of the bound alone" would read more surely as "on the violating side alone". `[tolerance.measure]` still lists "a relation against a bound, or a containment" as two things; if the door becomes one bounded claim that is the implementing unit's edit, not this PR's. The new row's item 2 says a leaf "that refused on the allowed side is certified": true only if nothing else refuses it; "no longer refuses for it" is safer.

## For the question to Ev

The example that shows the difference best is now the glued step and not the plate: *one document, its two members united in either order, certifies volumes 3.3e-10 m³ apart with no pad, and a limit set at the true volume passes one order and fails the other unless the claim is read with ε of room.* The plate (half a nanometre of skin, answered *holds*) is the cost side of the same rule and should stay beside it.

Confidence: the probe's numbers, sure (run). That glue-on-Zero is the only seen source of ε-scale movement: likely (three parts, one pose family; an import at ε_in and a fit run to its ε target were not tried). Text notes 1 and 3: likely.
