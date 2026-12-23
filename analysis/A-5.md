**Designer A: follow-up on the four points**

**My first definition was wrong for lines and circles. The corrected one is simpler and holds.** Your point 2 exposed it. The question should be:

> **How far must the partner be *moved*, by a shift or by a turn levered at the core radius R, to make the pair tangent?**

I had allowed shifts only. In formula: skew = |q·p′| / √(pull² + D²), where I had |q·p′| / |pull|. The cone form already had the turn. **Please replace the definition in my last report before this goes to Ev or B.**

Pushed to `analysis/design-fork/selection-form-A` (commit b74507d13), with a README in `analysis/selection-form-A/`.

## 2. The double root: a real hole, now closed
I aimed a pose family at it: the core running almost along the partner, far off it along the core's axis, with two critical points merging.
- **It broke the form I reported.** One pose in 7,183 read tangent at s = 3.3 ε.
- **The cause was the question, not the arithmetic.** With shifts only, s moved by up to 600 units per unit of input rounding there, nearly all from the *directions*. A shift cannot cheaply undo a tilt. That breaks the admission rule (16), so my earlier conditioning table was too kind: it had no such poses.
- **With turns allowed**, the worst in a 299-pose sample of that family is 2.5.

**Why it now holds at every angle, not only at roots:** the rounding of `q·p′` is at most a small multiple of u·(size·pull + D·R). Dividing by √(pull² + D²) leaves at most about u·(size + R), whatever D and pull are. So no cell can see a skew that isn't there, and there is nothing for a double root to hide under. This is an argument in outline, not a written proof. The core-near-the-partner's-axis case rests on measurement.

**The sign check I called essential is gone.** It was treating a symptom.

## Results for the corrected form
All 0 wrong, against 180-digit references:

| poses | count | wrong |
|---|---|---|
| broad search, 8 families, 3 ε | 42,743 | 0 |
| the double-root family, ε = 1e-12 | 7,183 | 0 |
| around the pose that broke an earlier version | 1,200 | 0 |

Today's sweep without its charges gets 159 wrong in the broad search.

**Conditioning**, 2,400 fresh poses, worst movement per unit of input rounding: line 3.7, circle 4.5, cone 4.8. Today's critical gap: up to 1e14. An earlier sample had one cone pose at 14.9, close to the limit of 16. I haven't explained it, and it's the first thing I'd attack.

**Broad search, today / new:**

| | line | circle | cone |
|---|---|---|---|
| undecided, s > 10ε | 75 / 27 | 559 / 217 | 480 / 188 |
| undecided, s > 20ε | 15 / 0 | 271 / 14 | 284 / 12 |
| tangent (gap < ε) but refused | 464 / 0 | 683 / 0 | 395 / 0 |

- The furthest undecided case is 22.2 ε. All those past 20 ε have the core almost on the partner's axis.
- 487 poses read tangent with a critical gap over ε. Today refuses all of them.

**Cost:**
- `square_search` (6,720 sweeps): median 51 → 33 µs, mean 324 → 98 µs, worst 26 → 15 ms.
- Broad search: mean is lower for all three kinds, median 2–5 times lower.

**Verdicts on `square_search`:** no definite answer changed. 33 of the 144 undecided are now decided.

The three known poses still come out right.

## 1. The tube circle
**The arm's answer is not false, but it says less than it could.**
- **Geometry (checked at 50 digits):** the contact is exactly the small torus's outer equator, and everything else is strictly inside. So it is one loop, and it is essential on *both* tori; the true winds are `[true, true]`.
- **What `[false, false]` means:** `SectionComponent::winds` says `false` "claims nothing", so it is silence, not a wrong claim.
- **Who reads it:** `section_cert` returns `Section::Tangent` for an unminted tangent loop before it looks at winds, and `offset_derive` returns its `Tangent` verdict. By reading, I found no consumer that draws "not essential" from it.
- **By running:** 622 topo tests selected by name (torus, section, offset), one form against the other: same results.

**Recommendation:** answer Tangent, keep `[false, false]`, and change the test to expect it. Claiming `[true, true]` would need a decision that the contact is a whole circle, and nothing needs that today.

**Already loose today, not caused by this:** the general tangent arm lists a *loop* even for a single touch point, and one component even where the pair might also cross elsewhere. Worth an issue. I read this and did not build a case.

## 3. The other scalars
**Verdicts against `f64`** (162 poses, three kinds, three ε):

| scalar | same as f64 | f64 definite, here undecided | today's form, undecided |
|---|---|---|---|
| Dual&lt;f64&gt; | 162 | 0 | not run |
| Interval, exact points | 162 | 0 | 14 |
| Dual&lt;Interval&gt; | 161 | 1 | not run |
| Sym&lt;Interval&gt;, box ±0.01 ε | 161 | 1 | 15 |
| Sym&lt;Interval&gt;, box ±1 ε | 139 | 23 | 25 |
| Sym&lt;Interval&gt;, box ±100 ε | 112 | 50 | 53 |

- No scalar ever gave the opposite definite answer.
- `Probe` matches `f64` on 1,187 of 1,187.
- Mean time: Interval 39 ms against today's 60; Sym 0.22–0.53 s against 0.34–0.59 s.
- The boxes widen one coordinate only, and Sym values were entered as opaque, not as named parameters.

**Existing rows:** `torus_gap`, `cone_torus_pose` and `tori_coincide` pass at the default ε except the tube-circle test above. I did not rerun them at 1e-6 and 1e-12 after the correction, and they run at `f64`.

## 4. The sentence for C5
In place of "and otherwise the pair's **critical gap**, a certified sweep of a one-parameter distance between the two surfaces' spines, never a root formula":

> and otherwise **how far the pair stands from tangent**: the least the partner must be moved, by a shift or by a turn levered at the torus's core radius, for the two surfaces to be tangent, read by a sweep of the torus's core angle, never by a root formula

- I dropped "certified", because at `f64` this is a well-conditioned value that is trusted, not a proof.
- The longer passage later in that README (the torus-pair poses) also needs its cell test re-worded. The offset duality there stays true.
- This changes what a clause decides, so it is Ev's to approve.

## Still weak
- The definition changed once after I reported it as sound. I'd want B to attack this one before Ev rules, especially cones near a fold and cores near the partner's axis.
- Confidence: line, circle and cone all *likely*.

## Off the question
`cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section` fails with `CAD_FUZZ_SEED=0x12 CAD_FUZZ_EFFORT=1` (6 mismatches, cylinder near a tangency with a cone). It fails the same under both forms and never calls this sweep. I did not check whether it is already filed.
