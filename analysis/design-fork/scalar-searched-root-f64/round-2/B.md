## For Ev

**The one choice that is yours.** A crossing can be too shallow for the run's tolerance. Concretely, its *lever* (L ÷ the crossing's sine, where L is the size of the numbers its distance to the surface is computed from) passes the run's *rounding reach* R. R is the longest lever whose `f64` rounding still fits between ε and Kε: 5 km at ε 1e-12, 5,000 km at the default ε. Should such a crossing **refuse**, or be **stored with a bracket proved at `Interval`**, which readers then read through? I recommend storing (likely). One of the other two analyses recommends refusing. The third's first recommendation was storing, and I have moved to its bracket from my own (below).

**All three analyses agree on the rest, and it is ratified text applied:**
- Shallowness is a *pose*, decided first, using the "Float rounding" sentence you approved for the least turn on PR 6964 ("the pose's band also reaches as far as the quotient's lever passes the run's rounding reach").
- Steep crossings keep PR 9147's bracket of two adjacent floats, read as real numbers.
- 9147 does not land without that test.

**Why store and not refuse.**
- **It is your own rule for this case.** On PR 6329 you wrote "handling rounding everywhere is complicated and if we actually want it accounted for then we can just use interval". The pose names the one place where rounding must be accounted for, and `Interval` is read only there.
- **The bracket is proved.** Its ends are the nearest parameters where an `Interval` evaluation of the stored numbers shows the surface's distance has opposite signs. So it holds the model's root exactly as DL5.2 already says, and readers decide for every point in it or refuse, as they do now.
- **The kernel already does this.** The spline-face door evaluates its root's box in `Interval` arithmetic inside every `f64` run.
- **Refusing throws away answers main gives today.** Main stores these crossings and decides every trim edge that lies outside its reach. At ε 1e-12, refusing would turn away every crossing shallower than about 11° on a 1 km part, and shallower than 2e-4 on a 1 m part. Most of those would have missed by under one ε. Refusing earns its place only where nothing downstream can carry the error, as with the least turn. A stored crossing's readers can carry it.
- **Worked example.** A 1 km cylinder at ε 1e-12, a crossing at sine 1e-3; that is shallow.
  - The `Interval` bracket is about 1e-9 m. That is estimated from 9147's own measurement of 1.2 bands at ε 1e-9, which is a length in metres.
  - A trim edge one ε from the stored point refuses. Main refuses it too; 9147 as built wrongly reads it as on the edge, with the model's root 56ε away.
  - A trim edge 1 µm away is decided.
  - The same crossing at the default ε is steep and is read from its `f64` bracket.

**The case for refusing.** It is the sentence read literally, needs no `Interval` inside an `f64` run, and matches the least turn.

**Sentences you would approve.**
1. "Float rounding", re-posing paragraph, a clarification all three support. Beside the least turn, name: "a crossing's place, its residual over its sine, decided before a search closes on its sign change or a closed form divides".
2. The choice itself (store): "Where the result past the rounding reach is a root its readers carry a reach for, it is not refused: its bracket's ends, and the residual's slope over it, are proved at `Interval` from the stored numbers, and readers read through it."
3. DL5.2 gains one clause: "at `f64` a bracket read as real numbers is that enclosure only on the pose's steep side".

**Confidence.**
- Agreed part: sure on the text; likely as applied.
- Storing over refusing: likely.
- That `Interval` brackets stay near the 9147 figures on shallow fixtures: likely; this is the first measurement below.

## For the orchestrator

**1. What moved me.**
- **(a) My band-decided bracket is withdrawn.** It is sound only if the residual's rounding stays within the admission floor. The residual's chain is not a short one: rational de Boor in world coordinates, then a squared form over 2r. The design assumes that floor for every `f64` band decision, but here it is a premise, not a proof. The bracket is also 10³ to 10⁵ times looser than C's.
- **(b) C does not breach `[simple.conditioned]`.**
  - `Interval` is read only where the pose says rounding must be accounted for, and that is Ev's own reason in the clause (quoted above).
  - `spline_face.rs` already lifts its data with `Interval::from_certified` at every scalar, including `f64`, with no pose at all.
  - A objects that C means "every root accounts for rounding" and "a second mechanism beside closed forms". Neither holds: C acts only past R, and a closed form past R is enclosed at `Interval` the same way.
  - C should also prove the residual's slope sign over its bracket at `Interval`. That closes A's measurement 4: an `f64` monotone verdict past R.
- **(c) A refuses what main answers.** It refuses every shallow crossing, however far it is from a boundary.

**2. L.** In `walk.rs`, `closed`, and in `certify.rs`'s re-read, the residual is formed in world coordinates: `net.eval(t)` on the edge's world net, then `implicit_residual` against the world surface. Its rounding is about u × the largest magnitude entering it.
- **At 9147's head:** L is the span cover's far distance from the world origin, plus the surface datum's distance from that origin, both read from above. A is right that a small torus far out has a long lever.
- **Recommended re-posing:** form the residual in the surface's chart frame, where the walk's form rows already are. A difference rounds relative to its result, so L becomes the cover's far distance from the datum plus the surface's radii. That is PR 9001's L for conics (`|c − o| +` curve radius `+ R`). The re-read in the storing door moves with it, so both read one residual.
- **Closed-form root:** the same rule over its formula's inputs. For `plane_line` that is `|origin + dir·mid|` plus the plane origin's distance, in world coordinates.

**3. What 9147 lands with.** Today the threshold can be the session box rather than R. Every admitted run has R at least the box (`tolerance.rs`: admission is equivalent to R ≥ box), so a lever within the box is steep at any run. That needs no `Tol`.
- **Under C this costs no wrong answers.** A crossing between the box and R gets an `Interval` bracket where an `f64` one would do.
- **Under C it regresses nothing against main, with one exception.**
  - `decide_each` returns `Stretch` there, which is what main returns for every composite crossing.
  - `decide_every`'s bracket is tighter than main's ε ÷ sine everywhere, except km-scale parts at ε 1e-12. There it can be about 2× wider, and main's reach there was unproved.
- **Under A the box threshold would refuse widely.** At the default ε it would refuse every crossing on a km-scale part, so A must wait for R.
- **So the choice is not pure sequencing:** A and C are different final states. The box-now, R-later threshold is sequencing.
- **Land first:** C with the box threshold, with sentence 2 put on 9147 as its `[ev]` question.
- **If 9147 must merge before Ev answers:** use main's reach (bracket arc + ε × lever) on the box-shallow side. It is sound on every measured case, needs no new text, and regresses nothing; Ev's answer replaces it.

**4. Plumbing.**
- No production path in `curve_face` or `certify.rs` holds a `Tol`; only rows use `Tol::witness()`.
- Under C, R only moves work from `Interval` to `f64` and widens `decide_each`'s reach. So SCALAR should not build the cross-program threading; wait for ONEROUND. It is half-built on `oneround/conic-distance-walk-wip`, topo does not build there, and it is tied to the unanswered PR 9001.
- If Ev picks A, the threading becomes a prerequisite. Build it then, on ONEROUND's ruling (one `cross` signature taking the `Tol`).
- PR 9160 adds `Band::rounding_reach()`, which ONEROUND's ruling forbids. That conflict is the CONIC and ONEROUND orchestrators' to settle, not Ev's. If the band door stood, the box threshold would become unnecessary; my answer does not depend on it.

**5. Ev's part.** Sentence 2 (and the DL5.2 clause that follows from it) is Ev's. Sentence 1 is a clarification. PR 9001's step 3 asks Ev the same question (an `Interval` read inside an `f64` door), so cross-link the two so one answer serves both.

**Measurements (not run).**
1. The `Interval`-proved bracket's width, and whether it holds the root, on the brief's six fixtures and on `enclosure_rows`.
2. What the box threshold sends to `Interval` on the `ci` suite at ε 1e-9 and 1e-12, against R.
3. A's measurement 4, past R: can the `f64` monotone verdict be wrong?
4. Build the 56ε `OnEdge` body.

**Not read.** PRs 9022, 8315 and 9005's bodies. I did read PR 8299's comments.

