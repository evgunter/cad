## A, round 3: yes, there is a flaw underneath, and I moved

**Position:** an allowance should hold only what the data or the argument owes: error in what was read, or the stretch where a meeting can lie. It must never hold the band's undecided zone, because the decision already holds that. `sweep_pad` breaks this. Most other families don't. The floor on the PR hides the symptom.

### 1. The allowances (main families, not every use)

| family | pays for | then decided |
|---|---|---|
| **`sweep_pad`** = Kε + 2ε per item (`boxes.rs:311`) | ε point-to-face; ε of certified vertex error; Kε for points left undecided (`boxes.rs:275-289`) | **boxes:** a bare compare (`aabb.rs:187`), so 24ε parts a pair. **Directions, depth:** less 24ε, then Kε again, so 34ε. **Split gate, hull:** one pad, so 22ε |
| **`screen_pad`** (`pose.rs:2192`) | how far past the overlap a meeting can lie: under ε. The docs say one Kε "would do" and the second is spare for rounding | the offset, less rate × that, past Kε |
| **`Polish` reach** (`pose.rs:1938`) | how far the window reaches | floored, past Kε |
| **fit pads** (`allowance.rs:71`, `pair_section.rs:3009, 4838`, `section_cert.rs:2096`, `spline_implicit.rs:654`, `decision.rs:2592`) | how far the stored thing may be from the true one | the bare distance, against `band.padded(error)` |
| **`past_twice_the_band`** (`region.rs:926`) | the edge's stand off its surface, at most Kε | the same |

So two schemes coexist. The fit pads already have the right shape: a bare distance, the band moved out by a derived error.

### 2. The facts

- **The band is counted three times in a face pair**: once in each item's pad, once in the decision. "Undecided" is a fact about the pair, so once is enough.
- **It has a consequence beyond the log.** `Separation` certifies on boxes first (`separation.rs:372`), then on directions (`:401`). Two copies about 30ε apart along a world axis are certified. Turn both so their boxes overlap, and the direction test refuses the same gap. Between 24ε and 34ε the grant depends on the pose, which that module says it does not past the boxes. This is from reading, not a run.
- `prove`'s doc keeps "is this gap in band" for `decide`. So `Band::least` suits a bound's own inequality, not these screens. It would also exempt every near miss at a granting door from rules 2 and 3.

### 3. The scheme, if right

- **Question:** "are these shown apart?"
- **Answers:** shown, or not shown. Never "overlapping".
- **ε:** the run's band, once, plus a named error for the pair. For stored faces that is 2ε, so shown means a gap of at least (K+2)ε = 12ε.
- **Where stated:** one door, which takes a lower bound on the distance, the pair's error, and the band. It returns shown or not shown.
- **Recorded:** the bare distance, read no lower than zero, against the moved band. Contact records 0. A 10 µm gap still flags.
- **A person writing a new one** derives the error term and says what it pays for. They never write Kε.

**Boxes only prune**, so they need a pad that loses no pair. The same derivation gives (K+2)ε per pair, half on each box. Boxes and directions then agree.

**A stretch**, as in `Parallel`, stays in the distance's own formula, because it is geometry. It needs ε plus the rounding charge, not 2Kε.

### 4. Do answers change?

**Yes, one way:** more pairs are shown apart, with gaps between 12ε and 34ε (22ε at the split's gate and the hull). Some refusals become answers.

**Sound?** Likely. A gap of (K+2)ε leaves more than Kε after both faces' certified errors, which is what DESIGN asks of pieces that do not meet. The 2ε must stay: K may be any value above 2, and the plain band alone would not cover both errors there. Each door needs its own derivation checked, the embedding certificate first.

**The PR's clause:** don't merge it as written. Replace it with: *an allowance states an error or a reach, never the band's undecided zone; a one-sided question answers shown or not shown, and its bound is read no lower than zero.* The floor survives inside the door.

**The offered tolerance:** padding distorts K (`predicate.rs:743`), which was my reason for preferring the floor. The door knows the error, so it can compute the offer correctly. Today's `padded` callers need that fix too.

### 5. Strongest case against

The gain is about 22 nm at ε = 1 nm. The pad's looseness is documented as deliberate and only ever refuses. The floor clears the log without changing one answer, while this loosens several granting doors at once, where a wrong derivation gives a wrong body rather than a refusal.

My reply is the pose dependence and the double counting. If Ev judges those too small, the floor is a coherent stopping point, but as a local fix, not a clause in DESIGN.

**Order:** settle the rule; then the direction, depth and box pads together; then the gate and hull; `Parallel` last.

**Confidence:** double counting, **sure**. Pose dependence in 24ε–34ε, **likely**; one test settles it. The scheme, **likely**. 2ε as the right error at every door, **unsure**.

**Moved on:** the box path clearing at 24ε while directions need 34ε, and the fit pads already being written the other way.