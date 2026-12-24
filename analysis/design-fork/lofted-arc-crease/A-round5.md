# Designer A, final: exact wherever the kernel can read it

**Final position (likely): I move to B's rule. A wall is held exactly wherever the kernel's readers can read the exact net and meet their targets on it, and as a certified fit only past that. I withdraw "a fit wherever the angles differ".** That the points decide the wall is unchanged (sure). I differ from B only on where today's limit sits, which is a means.

## What moved me

**Under my rule, whether two angles are equal was a decision. Under B's it is only an economy.** That one difference settles all three points you asked about, and I had not seen it.

1. **Rounding.** Checked in the code: the weight is `cos` of half the sub-arc's sweep (`segment_curve`), and the sweep is `4·atan(x)` of the arc's bulge `x` (`Arc2::from_chord`, reached from `profile::lower_arc`). So:
   - where the bulge is the number the author wrote, scaled copies of an outline carry the same bits and the same weight. No hazard;
   - where the bulge is computed per section, it depends on the route. A small calculation outside the kernel (numpy, 2000 trials of 17 scaled sections): a bulge formed from the scaled chord and sagitta gave one shared weight in 0.5% of trials, and two or three distinct weights otherwise; a bulge formed from the turn between the scaled edge directions gave one weight every time. I did not trace which route the kernel's fillet takes (`path.rs`, `fillet_arc`).
   - *What my rule said of it:* the taper is a fit, 14.4 s against 4.4, for a reason that is rounding alone. That is `[intrinsic.contingent]` broken by my own rule ("how floating-point arithmetic happened to round"), and on the commonest loft with arcs.
   - *What B's rule says:* the net is degree 5 or 7 instead of 3, still exact, still the same kind, at perhaps 6 s. Nothing the author can see or name changes.
   - B proposes that angles differing only by rounding "must count as one, through a named decision". I would not add that. Writing two sections over one of their weights is itself an approximation, however small, and would need its own certificate. Under B's rule it is not needed: treating them as distinct is always correct, and costs two degrees.
2. **A box of parameters that straddles an equality.** Under my rule the kind of the wall is undecided over the box, and I had to say "then the fit". Under B's rule there is nothing to decide: the net written as if the angles differ is the exact wall for every member of the box, including the one where they agree. The equality never has to be read. That is the cleaner state by a wide margin.
3. **`[surfaces]`.** The text gives approximation one place: "`Approx` is the approximating kind", introduced because "the offset of a NURBS is not a NURBS", and beside it "`Nurbs` is the universal kind… a wall swept from a segment with no kind of its own is the exact rational surface", and of analytic kinds, "stored as what they are". Read together: the kernel approximates what it cannot hold, and holds what it can. A loft's wall through three differing arcs is a rational surface of degree 7 that the kernel builds, certifies and cuts. My rule put a fit in its place for economy. The design does not allow that, and B is right that "differing" is not a limit of the kernel.

## Was my own argument answered?

- *"One boundary with a meaning, against a number tuned to readers."* Answered in part. B's number is a limit of reach, not a crossing of two timings, so it does not move with the machine. It does still change a wall's kind when a section takes it past the limit. B calls that the price of any limit; I accept it, because under B's rule it happens only where there is no exact wall to prefer.
- *"The fit's volume is a hundred times tighter at five angles."* Not answered as to the rule, and B concedes it for the number: "the limit belongs lower, at the degree where the mass still meets its target". I agree, and it is where we still differ.
- *"The exact times lean on the unproved saving."* Answered: the rule does not rest on speed.
- *Not raised by B:* what other systems make of a rational surface of degree 11 in a STEP file. It bears on the number and not on the rule.

## What did not move

**The limit is not "the highest degree that finishes".** The principle is that the kernel holds the surface where it can *read* it, and reading includes measuring it to the tolerance asked. At degree 11 the mass is ±1.1e-3 on 19.05 at ε = 1e-9; the fit of the same wall gives ±1.3e-5. A wall the kernel measures a hundred times more loosely than its own approximation is not yet one it can read.

**Today's means, as I would write it:** exact up to the highest u-degree at which every reader in the finish and in a Boolean meets its own target; a fit above. On the table's evidence that is 7 (three differing angles) and not yet shown at 11. The number is the readers', it rises as they improve, and raising it moves a wall by at most the fit's bound. A degree and not a count, as B says, since a line or a joint adds to it.

## What the rule makes true, and the price

- Ordinary lofts carry no approximation, and rounding cannot make them carry one.
- Equality of angles is never read for correctness, at a point or over a box.
- No loft is refused for its number of sections, where the fit certifies.
- The price stays: past the limit the wall is a fit, and the lily leaf is 169 s against 56 today. Ev should see that figure, since no choice here avoids it.

## Confidence

- The rule (exact where readable, fit past): likely.
- That equality should be an economy and never a decision: sure.
- The limit at 7 for now and not 11: unsure. One measurement moves it: the width of the exact wall's volume at degrees 9 and 11, and whether the mass reader can tighten it.
- The rounding figures: from a model of two ways of computing a bulge, not from the kernel's fillet.
