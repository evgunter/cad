ROUND 3 A: a volume against a bound

## The worked example (ε = 1e-9, K = 10)

`f64` and `Interval` gave the same answer in every cell.

| d | Volume's gap, as skin (0.417·d) | Thickness today | Thickness, text | Volume today | Volume, text |
|---|---|---|---|---|---|
| −1 µm | −417 ε | Holds | Holds | Holds | Holds |
| −3 nm | −1.25 ε | **Unevaluated** | Holds | **Band** | Holds |
| 0 | 0 | Holds | Holds | **Band** | Holds |
| +0.9 nm | +0.375 ε | Holds | Holds | **Band** | Holds |
| +5 nm | +2.08 ε | Unevaluated | undecided | Band | undecided |
| +1 µm | +417 ε | Violated | fails | Fails | fails |

- **Under the text the two claims agree in every row.** Today they disagree at 0 and at +0.9 nm.
- **They will not agree for every d.** Both faces carry the volume's gap, so it is 0.417 of the thickness's. By arithmetic, at d = +2 nm the volume holds (0.83 ε) and the thickness is undecided. Do not tell Ev that they always match.
- **How it was run.** The "text" columns are worked out by hand. Volume went through `measure_unvalidated`, the raw form of the door. For thickness I called `decide_assertion` through a temporary shim, on the drawn number 0.01 + d and not on a measured distance. Commit 78168d3ad1; the shim is reverted and the tree is clean.

## The text: three changes I would make

**1. `[intrinsic.epsilon]`'s last sentence is false as it stands, and the wording was mine.** At +5 nm, moving every point by ε cannot bring the volume under its bound. So the sentence says that the answer is not in doubt, while `[verdicts.bound]` and `[intrinsic.no-guess]` leave it undecided up to K·ε. State what ε fixes, and leave doubt to `[verdicts]`:

> ε reaches a derived quantity through the points alone: the model fixes one only as finely as moving every point by at most ε leaves it.

**2. `[verdicts.bound]` could be read as doubling a tolerance.** `[tolerance.residuals]` says "every residual is at most ε". Read as a claim with bound ε, it would hold up to 2ε. Add: "A bound that is itself the tolerance is the band, and gets no second one."

**3. "A question that Zero answers differently" should speak of what is done with the answer.** I found one kernel gate that a reader could loosen by mistake: a fillet's fit on its leg (`fillet_leg_fit`, `crates/profile/src/sugar.rs`). "The setback is at most the leg" passes on Zero and on Positive, but Zero builds no straight run and Positive builds one. It must keep the whole band. Suggested:

> Where anything that reads the answer tells Zero from definite, as whether there is a gap at all or whether a straight run is left, the whole band stands.

The other gates of that kind that I opened (the creased-or-smooth wedge, the curvature separation, the seam's two, the edge-on-edge angle) choose a form in the same way, so the same sentence covers them. I read declarations and comments, not every site.

**Smaller points**
- **"The value is no more than ε past the bound"** fits a length. An angle or a count is not held that way: `decide_assertion` still holds radians against ε (flag F16), and `solids(x) = 1` is a count. Say "a length", and let `[tolerance.measure]` bring in the volume.
- **A link is broken.** The text points to `work/scalar/a-volume-relation-is-held-against-epsilon-as-a-mean-thickness.md`, which is on neither the branch nor main.

**The place you asked about that I would keep:** "no narrower enclosure could decide it" is true. It also covers a sign whose enclosure is exactly zero. "Lies wholly in the band" would now be wrong, since most of the band decides.

**E7 and E10** read correctly to me. E7's strict question is not a clearance, so it keeps both sides.

With these changes the diff matches my final state. The argument from "built another way" waits on B's probe. Mine does not rest on it: it rests on what the run promises, and on the kernel already passing the same plate's thickness at +0.9 nm.
