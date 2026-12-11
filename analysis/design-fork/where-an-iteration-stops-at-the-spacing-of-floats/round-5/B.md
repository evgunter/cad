## For Ev

**Decision (likely; measured on one spline body and one quadric pair).**
- **March:** a state is kept when its `f64` residual is within ε. There is no share of ε and no `Interval` reading in the march. A state not kept refuses on the arm the band gives its residual.
- **Limb 2:** stops on the stall and work stops it already has, and its story names which stop fired.
- **Foot projector:** stops on its own progress, as the third loop of the same kind.
- **Re-posing:** stating far geometry well is a separate row, and it is the cure for what still refuses.

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate's size, 1.1e-13 m between 512 m and 1024 m.
- *Session box*: no coordinate exceeds 1000 m.
- *Admission floor (ε_min)*: the least ε a run is admitted at, 2e-13 m at K = 10. The rule is that (K − 1)·ε covers 16 unit roundoffs of the box, 1.8e-12 m. It is the kernel's one statement about rounding.
- *Band*: within ε means "the same", past K·ε means "definitely apart", and between is undecided. A refusal's *arm* is which of those its reading fell in.
- *March*: the untrusted `f64` tracer of an intersection curve. Newton *settles* each *state* onto both surfaces, and the state's *residual* is how far off it remains, in metres.
- *Certificate*: the `Interval` proof run afterwards.
- Its *limb 1* projects sample points onto a face (the *foot*).
- Its *limb 2* halves spans of a hull until its bound clears the band.

**What goes, and why.**
- **The march** predicts its rounding as 2 or 8 spacings (`SSI_*_NOISE_ULPS`). Before marching, it refuses `SettlingUnresolvable` when that prediction passes half of ε (`SSI_SETTLE_MAX`).
- **Limb 2** stops when its bound is within 16 times a width (`round_floored`, `ROUND_FLOOR_FACTOR`), and then picks a story with factors of 16 and 64 (`KERNEL_LIMIT_*`), sometimes "split the edge into shorter edges".
- **The foot projector** accepts only within an absolute 1e-13 m (`PROJECT_EPS_POINT`), which is less than one spacing past 512 m. Its stagnation test uses the same constant, so past 512 m it can neither accept nor stall, and it runs to its cap.

Each of these is a rounding figure held and compared at `f64`, which your principle forbids.

**The final state.**
1. **March settle.** Newton keeps its lowest-residual state. It stops at 1% of ε, after two corrections in a row that do not lower the residual, or at its cap of 8. Boundary roots and crossings settle by the same rule.
 - The state is kept when its residual is within ε, the contract's own measure: every stored point within ε of the true shape.
 - The step test allows ε plus the start state's own residual.
 - Deleted: `Readout`, both noise counts, `SSI_SETTLE_MAX`, the refusal before marching, and `SettlingUnresolvable`.
2. **March refusal arm.** A state not kept refuses as today (`StepRefinementFailed` and its siblings), carrying its residual, on the band's arm: undecided up to K·ε, definite past it.
 - This is right by construction because of the admission rule. A state that rounding stalls is off the curve by at most the evaluation's rounding, and admission fits a short chain's rounding inside (K − 1)·ε.
 - The worst measured is 2.3·ε at ε_min, about 4 unit roundoffs of the box, against the 16 the rule allows.
 - So a stall caused by rounding never reads "definitely apart".
 - Today this arm is always definite, justified by a comment saying that `SettlingUnresolvable` refuses first.
3. **Limb 2.** Rounds end on the loop's existing stall (two rounds that do not lower the lowest bound) and its work stops. `subdivide_until` returns which stop fired, and the story says that: the last resort for a stall, "the budget ran out" for the work stop.
 - It carries the bound, the extent and the uncleared spans, and claims no cause.
 - Deleted: `round_floored`, `ROUND_FLOOR_FACTOR`, `CarrierNet::rounding`, `NetSize.rounding`, both `KERNEL_LIMIT_*` factors, and "split the edge into shorter edges". That lever does not work: a 9 m arc of a rim keeps most of the whole rim's bound.
4. **Limb 1's foot** stops on its own progress (lowest distance reached, two corrections without improvement, or the cap) and hands the certificate its best foot, whose distance the certificate checks.
 - The curve projector in `crates/geom/src/curves/projection.rs` uses the same acceptance and goes the same way.
5. **Certificate refinement** (`ssi::refine::refine_by_certificate`) stops on the same stall rule. Today it runs its whole step budget while its own trend reads "Stalled".
6. **Re-posing** is a row of its own: an operand stated far from the origin read about a frame local to it, limb 2's net built at its own span, and a far knot domain moved to zero.
7. **Two sentences for "Float rounding"** (`crates/geom-core/README.md`). Binding text, so your call:
 > "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, on the arm the band gives what it stopped at. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

 - The arm clause states item 2's rule.
 - A clause saying a cause is claimed "only where an enclosure shows one" is not needed. With no reading left in any iteration, it would bind nothing.

**Why not half of ε, and why no `Interval` reading** (measured on release `origin/main`).
- **Half of ε loses bodies.** At ε = 6e-13, the wall at 700 m and 900 m certifies when states are kept within ε, and refuses when they are kept within half. Half of ε only buys speed on rows that refuse either way (12 ms instead of about 9 s).
- The old evidence for half (0.93ε escalated the certificate) came from states that were all settled high under the old predicted target.
- **The reading carries no information.** At the refused states the residual's `Interval` enclosure is 16 to 48·ε wide, and zero lay inside it at every one of 2000 stations, at the state and over its adjacent floats. The band already calls 10·ε definitely apart.

**What it costs inside the box at an admitted ε.** The body is a plane against a cubic spline wall about 1 m across, moved along y and z.

| ε | today | final state |
|---|---|---|
| 2e-13 (floor) | certifies at 0 m, refuses from 100 m (instant, "move nearer the origin") | certifies to 100 m; 300 m: the certificate refuses after 9.7 s; 520–900 m: the march refuses, undecided, in 12 ms |
| 4e-13 | refuses from 300 m | certifies to 300 m; 520–900 m: the certificate refuses after 8.4–8.9 s |
| 6e-13 and 1e-12 | refuses from 300 m or 520 m | certifies everywhere |
| 2e-12 to 1e-10 | the foot refuses at 520 m or 900 m at some ε | certifies everywhere |

- **Other bodies:**
- Cylinder × sphere: certifies at 500 m and 1000 m at the floor, where today it refuses.
- In-box rims of radius 335–900 m: refuse at limb 2's kernel limit in 16–64 ms, told "stalled" and the last resort.
- A wall far along a direction its residual does not read: the certificate refuses from 600 m at 2e-13 and from 800 m at 4e-13.
- Spline walls with a knot domain far from zero: refuse at the certificate after seconds, no longer told about the domain.
- **The loss.** For far geometry with ε under about three times the floor, today's instant refusal with a true lever ("move it nearer the origin") becomes an undecided refusal, some of it after about 9 s.

**Rulings for you.**
1. **The band just above the floor.** I recommend accepting it as stated, with the honest undecided story, until the re-posing row removes the cause.
 - Not raising the admission floor: a factor of three fitted to one body.
 - Not a typed "nearer the origin": it would need either a reading that cannot tell these states apart, or a count of spacings, which the sentences forbid.
2. **Item 2's arm**, read from the band.
3. **The foot as the third loop.** Its open row's proposed fix, acceptance "relative to the coordinates' resolution", is a count of spacings, so under the sentences it closes by the stop instead.
4. **The sentences.**

**Confidence.**
- That half of ε loses certifications and the reading carries no information: likely. These are measured figures I have checked only by arithmetic.
- Item 2: likely; not built.
- Item 4: likely; only a crude form was measured.
- Items 3 and 5: likely.

## For the orchestrator

**1. Figures I rely on, and how far I checked them.** I ran nothing in any round.
- **Half-share loss (6e-13 at 700–900 m), and 12 ms against 9 s.** Taken from the report that ran (`4e91ffa08a`, release, commit and patch stated). Why I trust it: it is consistent with the mechanism. Only isolated states sit between 0.5ε and ε, while `SSI_SETTLE_MAX`'s doc figures came from every state settled high under the old target.
- **Enclosure 16–48·ε, zero inside at all 2000 stations.** Taken. Arithmetic check: 16·2e-13 = 3.2e-12 m ≈ 28 spacings at 520 m, consistent with `compensated.rs`'s own doc that interval spline sums are as wide as their p² terms.
- **Worst `f64` residual 2.07–2.34·ε at the floor.** Taken. Checked against admission: 2.34·2e-13 = 4.7e-13 ≈ 4.2·u·box, against 16·u·box = 1.8e-12 = (K − 1)·ε. Item 2's by-construction claim rests on this.
- **`PROJECT_EPS_POINT` = 1e-13.** Checked in `crates/geom/src/projection_policy.rs`. It is used for both acceptance and stagnation in `curves/projection.rs`, and is less than the 1.14e-13 spacing past 512 m.
- **Cylinder × sphere, limb-2 floor counts (2 firings; hull work 264,788 against 264,780), "shorter edges" false.** Taken; from earlier rounds, measured by two reports.
- **A measurement that would move me:** a second spline body (a degree-5 or rational wall), plus the ℝ⁴ pair lane (`ssi/pair.rs`, not patched in that run), showing either:
- a state stalled by rounding whose residual passes K·ε (that breaks item 2); or
- a row that certifies only under half of ε.

**2. What moved me.**
- My round-4 state (keep half of ε, read a state not kept at `Interval` over its cell) is answered by measurement on both pieces: the share loses certifications, and the enclosure is wider than the band, so it types nothing.
- What survives from my earlier argument is the observation that a Newton failure has two meanings. The band's arm now separates them, not a reading.
- "Kept" is measured against ε because that is the contract's measure, and the share's only evidence was an artefact of the old target.
- The other report that ran nothing this round holds my withdrawn round-4 state, and its key figure ("certificate after 9.6 s versus 12 ms") is that same speed-only trade.

**3. The three new points.**
- **The band above the floor:** accept, and file the slow `TubeNotOneArc` (all 20 rungs). Its real home is the re-posing row: a 1 m wall at 520 m is a far-stated operand, not a limit of the floats.
- **The foot:** the same class, plainly (an absolute metre constant used for both acceptance and stagnation). Attach it to `work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`, and include the curve projector.
- **The sentence:** I add the arm clause, drop the enclosure clause, and do not take "or an exact comparison". That clause exists only for `SweepFloor`, whose refusal is a fact comparison the second sentence already admits.

**4. The question beneath.** Every round asked which number this site should hold, and each answer was justified by a measured instance at the admission edge, so the positions crossed as the instances changed. The question not asked was: what does the admission rule already promise an iteration?
- Its answer is item 2: a rounding stall stays inside the band, so the existing band verdict types the refusal, and no site needs a statement of its own.
- What admission does not promise is that an admitted run certifies anywhere in the box, which is the band above the floor. That gap belongs to re-posing, the other half of `[simple.conditioned]`. It should not be closed by a site constant or by raising the floor.
- A ruling on whether "admitted" should mean "certifiable anywhere in the box once re-posed" would stop the crossing.

**To file:**
- the `ssi.rs` comment near line 1681 and its definite ending (item 2);
- the refinement loop running on through "Stalled";
- `TubeNotOneArc` after 20 rungs at far poses;
- the curve projector's `PROJECT_EPS_POINT`;
- `recourse_roster::every_decided_name_is_read`, red on main;
- `PARTNER_SCALE` offering a looser ε alongside other levers.
