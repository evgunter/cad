## For Ev

**Agreed by all three (likely).** For a crossing too shallow for the run's tolerance, I now take the other two's order: a bracket decided at the band now, and `Interval` later only if you allow it. Nothing is left in this fork except the optional `Interval` step below, which is yours.

**The state.**
- **Pose first.** Every crossing that places a root first decides whether it is steep enough. Its lever is L ÷ (a lower bound on its sine), where L is the size of the numbers its distance to the surface is computed from. That lever is compared with the run's rounding reach R, about 5 km at ε 1e-12 and 5,000 km at the default ε.
- **Steep (lever within R):** PR 9147's bracket of two adjacent floats, read as real numbers.
- **Shallow (lever past R):** the root is still stored. Its bracket's two ends are points where the distance to the surface reads definitely past the band (beyond Kε) on opposite sides. That bracket is its reach. Readers decide for every point of it or refuse, as they already do.
- **Until the run's tolerance reaches the walk,** the test reads the session box (1 km) in place of R. Every admitted run has R at least the box, so this is sound; it only calls more crossings shallow.
- **Why not refuse shallow crossings:** main stores them and answers away from boundaries. Readers already carry a reach, so a refusal would only throw answers away.

**Worked example.** A 1 km cylinder, a crossing at sine 1e-3, and a trim edge one ε from the stored point.
- At ε 1e-12 the crossing is shallow, and its bracket is about 2e-8 m long. The trim edge refuses, as on main. A trim edge 1 µm away is decided. PR 9147 alone would read it as on the edge, with the model's root 56ε away.
- At the default ε the crossing is steep: it reads as on the edge, with the model's root 0.06ε off.

**Sentences for you to approve.**
1. "Float rounding", after the least-turn sentence: *"A root's place along a curve is such a quotient, its residual over its crossing's sine. Its transversality is that pose, decided first, on the lever of the numbers its residual is formed from over a lower bound on its sine. Within the rounding reach the root is read as a real number; past it, it is held in a bracket whose ends are residual signs decided past the band, and that bracket is its reach."*
2. DL5.2, after "the enclosure of the model's root its search proved": *"(at `f64`, a sign change read as real numbers is that enclosure only where its crossing is transversal at the rounding reach)"*.
3. **Your one choice, best ruled together with PR 9001**, which asks the same: may an `f64` run read `Interval` to prove a shallow root's bracket?
   - **Yes:** sentence 1 gains *"…or whose ends are proved at `Interval`"*. Shallow brackets shrink to roughly rounding ÷ sine, so fewer crossings refuse near a boundary. Readers, the door and stored data are unchanged.
   - **No:** the band bracket stays, sound but wider.

**Not ratified:** the PR's P3 wording row; it is replaced.

**What newly refuses against main** (your PR 7140 condition; to be measured before landing): a shallow crossing with a trim edge, span end or other root lying between main's old reach (about ε ÷ sine) and this bracket (about 2Kε ÷ sine). Until R arrives, the box puts every crossing on a part far from the world origin on the shallow side.

**Confidence:**
- The pose is owed: sure.
- The steep side, and the shallow side as written: likely. Both rest on the open question of what the admission floor covers, which every `f64` verdict shares.
- Placing over refusing: likely.

## For the orchestrator

**1. The band bracket on a long chain.**
- **C is right.** The bracket's ends, the door's ON check and the steep side's "miss within the headroom" all rest on one premise: the residual's rounding stays under the admission floor. My objection therefore falls on the steep side too, and it does not separate the two brackets. It belongs to ONEROUND's `what-the-admission-floor-covers`, and this unit inherits that fork's answer unchanged.
- **A's chain-count factor** ((units ÷ 16) × L against R) estimates float rounding at a site. That is what `[simple.conditioned]` ("nothing … estimates float rounding"; "the one statement about rounding is the run's admission check") and PR 8299 exclude. The floor fork is heading the other way (restate the floor, every site reads bare), so I would not build the factor here.
- **A's third tier** (L past R refuses) is that fork's too ("a stored length past the rounding reach is refused at a door"). Under the box interim it would refuse parts far from the origin, so don't build it in 9147.

**2. Sequencing or final state.** It is sequencing of a tightening: the swap changes no reader, door or stored data, only reach lengths. Whether `Interval` may be read inside an `f64` run is new, and it is PR 9001's question. I concede C's correction: the spline-face door uses `Interval` as its method at every scalar, not as a switch inside an `f64` run. Ev's PR 6329 remark ("we can just use interval") is a comment, not ratified text. So the band bracket lands first.

**3. Interim: box pose plus band bracket.** This applies ratified text alone:
- DL5.2 already requires a stored root to lie in an enclosure its search proved, and readers to decide for every candidate.
- The PR 6964 sentence says a sign change is no such proof past R.
- A sign decided past the band is the ordinary `f64` verdict.
- The walk's own straddle path in `sign_change` already builds exactly this bracket.

I withdraw my fallback, main's lever reach. PR 8145 retired it ("the reach is the enclosure"), and it covered the miss by coincidence, not by a decided sign. 9147's README sentence ("admitted only inside the bracket its search closed on") stays true, so the code can land while sentences 1 and 2 wait for Ev.

**4. L.** I take C's definition: the span's control-hull far distance from the world origin, plus the norm of the surface's stated origin, plus the radii (r; R + r for a torus), read from above. A closed form uses the same rule over its formula's inputs, with its divisor as the sine. Forming the residual in the chart frame later would shorten L; that is a separate re-posing, not this unit.

**5. Plumbing.** As agreed: SCALAR does not thread R. The box-to-R swap waits for ONEROUND's threading cut from its WIP branch. PR 9160's band-derived R stays the CONIC and ONEROUND orchestrators' conflict.

**Before 9147 lands (not run):**
- the PR 7140 count of what box plus band newly refuses against main, at ε 1e-9 and 1e-12;
- the band bracket against the exact oracle on the brief's six fixtures;
- A's monotone-verdict check: whether `spline_composite_slope` can be misread past R. If it can, the slope owes its own pose.

**Build notes:** `Bracket` records which reading closed it, so `changes_sign` re-reads the ends the same way. A shallow bracket makes `decide_each` return `Stretch`, so `joined_on_face` refuses there, which is sound.

