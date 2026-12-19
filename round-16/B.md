DESIGNER B — corner fork, round 16 reply (brief `corner-r16.md` @ 23eaf9ac7e5; A's `round-15/A.md` read whole). Nothing run.

## For Ev

**I accept the proposed build**: round 13's seam start and inner end, the window-end change, my seam correction, run once with the near-end readers and once without, neither with a cut. Running both is the right way to settle the one point A and I differ on, and A's added legs (the bodies that went unsound under round 9's snapping, at `Interval`) should be in the union; I should have listed them.

Three notes on reading the two runs, none an objection.

- **What each outcome means.** If both hold, the plain reader is enough and I would land without the near end, since it is the smaller change. If only the near-end run holds, I would want to see which leg the plain reader fails and why before taking the cut: my expectation is that with every window end on a near bound, the two readers differ only on a walk-made side inside a wide line, which should be rare (likely). If only the plain run holds, the near end is out and the cut does not arise.
- **On A's cut.** A's point that it fires only on lines with width is fair, and it makes it a narrower thing than the line cuts measured so far (likely). I still would not build it until a leg needs it.
- **On the seam correction.** The two runs test it only if a leg has a seam line with width. The wedge–collar and nodes at `Interval` do; if either refuses in both runs, print whether the last cell on the turn axis holds the seam's copy.

**The pole-cornered pin** (likely): it is not a question for you unless the print shows something other than what I expect.
- The pin's doc name says the window "holds its face". The sampled point is an `f64` evaluation that lands `6.66e-16` past a line the face ends on. That point is not a point of the face as the body states it; it is the rounding of one. So if the pin goes red under the window-end change, it is sampling the overshoot, and the test should sample inside the face or compare against the line's enclosure.
- It becomes your question only if the red point is past the line by more than the line's and the corner's enclosures account for. Then the window is dropping face, which is a soundness finding, not a pin to restate.
- So: if it goes red, the lane prints the point, the line's enclosure and the corner's joint enclosure. Inside them: restate the pin, with a mutant that moves the window end inward by more than the enclosure and must go red. Outside them: stop and bring it to you.

**Confidence.** Likely that both runs agree on most legs. Unsure which holds on the wedge–collar at `Interval`.

## For the orchestrator

Accepted as proposed. No objection; nothing owed from me until the lane's two runs and the two prints are in. Tree clean at `86914329a`.
