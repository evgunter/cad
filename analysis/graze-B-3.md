**Designer B, round three**

**Answer: yes, they are one rule. Build it.** C's border condition is better than my "no live cell meets it", and I adopt it. C's slope and my height are two ways to bound the same height. I built the merged rule with an early exit, and it is pushed to `analysis/design-fork/graze-form-B`, 98cc45963.

C's branch did not exist at my last check, so "C repaired" below is my build from C's report: slope decides which cells are excused, borders confine them.

**The merged rule**

1. A cell is *at the end* if its height there is decided Zero or above. Two bounds are tried: the net's hull over the cell, or the height of the row it touches when the wall is certified to rise from that row. If the row is at the end and the wall rises, the cell's height is at the end too, so C's test never excuses a cell the height rule would call unsound.
2. At-end cells and live cells join across a border unless the border is decided past the end, or off the partner's surface.
3. A patch holding a live cell declines if any of its at-end cells is not regular. A patch with none counts as set aside. The rest is as in my round two, including ends only where the face has an edge.

**(1) Attack on C's repaired rule: I found nothing it clears wrongly.**

- My trap at −0.9 ε (ε = 1e-6), which broke its first form: it declines, `Enclosed`, 253 s. The merged rule also declines, 233 s. Four runs shared the machine. The −0.5 ε and +0.9 ε variants did not finish.
- Its hooks and walls into the face: every real loop declined.
- By the argument in step 1, its excused cells are a subset of the merged rule's, so the two are sound or unsound together.

**(2) Hook and slowness** (ε = 1e-9)

| pose | C repaired | merged, early exit |
|---|---|---|
| hook, z = 0.2v − v², loop past the end (two sizes) | clears, 0.6 to 0.7 s | clears, 0.3 to 0.4 s |
| hook, loop inside, or straddling the end | declines, 9 to 10 s | declines, 8 to 9 s |
| wall into the face, two loops | declines, 0.7 s | declines, 0.3 s |
| flange, z = +v² | declines | clears, 1 cell |
| rising wall, row at −0.9 ε | clears | clears |

- **The hook clears.** I changed the borders and tried at-end widths of 1/8 and 1/64 together, so I can't say which of the two did it.
- **The early exit works and is safe.** At a rim cell that is not regular, take the rim point at its middle. If the section is tangent there, and φ stays within Kε along the wall from that point to a depth decided inside the face, stop and decline. Declining can never clear a loop, so soundness is not touched.
- **The 19 fixture loops: all refused, in 0.9 to 2.2 s** (1.8 to 5.3 s before). The three controls are also refused, in 6 to 7 s. This was the build just before the last widening of the exit's φ test, from ε to Kε, which can only make it stop more often.
- **What the exit can cost:** a valid pose where the wall falls into the face very slowly. My one attempt at such a pose declined under both rules anyway.
- **Not cured:** the exit does not fire on the trap. A wall going in as z = −v² still gave no answer after 80 s. That chart is singular along the rim (see below). The stage needs a cell budget as well.
- **Klein with the merged rule:** all 64 cylinder and torus pairs clear in the first operation at 1e-6, 1e-9 and 1e-12, with only the 16 cone pairs still held. The cylinder pairs take 0.01 to 0.16 s each.

**(3) Which pose decides between them?** None that matters.

- The only pose I have where the answers differ is the flange, z = +v². C is right that it costs nothing real: a wall tangent there to both the end plane and the cylinder has no slope off the rim, so its chart is singular. I withdraw it as an argument for my rule.
- So the reason to merge is simplicity. There is one question, "is this height at the end?", and slope is a sharper bound on it. That also fits Ev's preference in PR 9892. If only one bound is to be built, build C's: it is sound on the same argument and loses nothing real that I know of.

**Text.** Take C's round-two C5 paragraph, with its third sentence replaced by:

> Currently that is where the wall is decided past a bound of the partner face's cover, and, at a bound the face reaches along an edge, where the wall is decided not to stand inside it and a loop entering there could not leave.

This drops "decided to rise off that side", so either bound may serve. My sentence on coincident surfaces should still go in: "Surfaces that coincide clear only where all of the wall is set aside." I agree with C's other two edits.

**Confidence**

- *Sure, measured:* the table, klein, and the fixture loops as qualified above.
- *Likely:* the soundness argument. The patch and border step is still the part to give to an independent reviewer.
- *Not built:* the test that each side bounds the wall's face, the coincidence guard, a cell budget, and ends other than a cylinder's. The slope bound and the early exit cover only the side v = 0 and the upper end. The repository's tests have not been run.
