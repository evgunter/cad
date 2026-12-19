Designer A, round 11 addition (12bcd25222), taken into my round-11 answer.

- **We now converge.** B's fix for the cone top is my round-10 §2 turn form: a whole-turn window starts at the face's seam line and runs exactly one turn from there. Both of us chose it because snapping both ends independently is unsound and can collapse the window. So this is result (a) in my round-11 §3, a turn comparison at the seam. The cause sits in the window's start, not in a reader, so it is the start, not a reader, that comes into this unit. The reader stays as it is (likely). I withdraw the reader fix I proposed in (a).
- **The cause is sure as arithmetic, given the bisect:** the seam is stored at −1.96e-17, below a window that starts at exactly 0, and its copy a turn up sits one ulp inside the far end. The reading is correct; the window's start ignores where the face's seam is.
- **The state I would land, with B:**
  - readers only, as B measured;
  - main's two slacks kept, each named in PR 9588's body with the row that removes it;
  - no line cut;
  - on a face with a seam line on a periodic axis, the whole-turn window starts at that line's stored value (its lower bound) and is exactly one turn wide;
  - every other window as main has it.
- **One refinement I ask for (likely).** Hold the window's end as the seam's copy one turn up, as a count plus the stored value, rather than as a float pushed outward. The copy then reads "holds" against the end through the three-way rule, with no allowance needed. If the lane can only build an outward float, that is acceptable as the current means, provided the copy still reads as inside.
- **The fallback**, if it does not hold: name a third slack where a seam line is read against a whole-turn window's side, or do not land. I agree with B that the unit does not land with the cone top refusing (20 legs, `f64`, default ε, natural).
- **What the measurement must cover beyond B's list:**
  - the cone top's 20 legs;
  - the three ball guards, for soundness;
  - the three whole-turn residues that leaving the window alone removed (the rod ∪ mirrored, `a_nodes_corners_hold`, the pole-cornered window), to show the new start does not bring them back;
  - then the hosted slow set and the eight bodies at four ε, read past the pins.
