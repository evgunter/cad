## For Ev

**Recommendation (likely).** Every iteration whose progress the spacing of floats ends stops on its own progress. None holds a number standing for rounding, and none claims a cause that an enclosure or an exact comparison does not show.

1. **The march** keeps a state whose `f64` residual is within ε.
 - There is no share of ε, no `Interval` reading in the march, and no `SettlingUnresolvable`.
 - A state not kept refuses on the arm the band gives its residual: undecided up to K·ε, sign-certain beyond.
2. **Limb 2** stops on its existing stall and work stops, and its story names the stop that fired.
3. **Three more loops of the same kind** stop the same way:
 - the certificate's refinement loop;
 - its one-arc tube rungs;
 - limb 1's foot projector, and the curve projector that shares its acceptance.
4. **Underneath all of this is a question I ask you to rule on** (last section): does an admitted run promise that where a body sits in the box never changes the outcome? I recommend yes. A refusal caused only by placement is then the kernel's to fix by re-posing, not a lever to hand the user.

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate; 1.1e-13 m between 512 and 1024 m.
- *Session box*: no coordinate exceeds 1000 m.
- *Admission floor*: the least ε a run is admitted at, about 2e-13 m at K = 10. It is set so that 16 unit roundoffs of the box (1.8e-12 m) fit in (K − 1)·ε.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided. A refusal's *arm* is which of these its reading fell in.
- *March*: traces an intersection curve. Newton *settles* each *state* onto both surfaces. The *residual* is the state's distance off them at `f64`.
- *Certificate*: the `Interval` proof that follows the march.
- *Limb 1* projects sample points onto a spline face (the *foot*).
- *Limb 2* halves a hull until its bound clears the band.
- *Observed stop*: keep the best iterate, and stop at the target, after two steps in a row that do not improve it, or at a fixed cap.

**Today, and why it goes.**
- The march predicts its rounding as a count of spacings (`SSI_QUADRIC_NOISE_ULPS = 2`, `SSI_SPLINE_NOISE_ULPS = 8`). It refuses before marching when that prediction passes ε/2 (`SSI_SETTLE_MAX`).
- Limb 2 stops on a bound within 16 times a "rounding" width (`round_floored`), then picks a story with factors 16 and 64, one ending being "split the edge into shorter edges".
- The foot accepts only within an absolute 1e-13 m (`PROJECT_EPS_POINT`). That is less than one spacing past 512 m.
- Each is a rounding figure held and compared at `f64`, which your principle (`crates/geom-core/README.md`, "Float rounding") forbids.

**The final state.**
1. **March settle.**
 - Newton aims at 1% of ε with the observed stop, under its cap of 8. It keeps a state whose residual is within ε, the tolerance itself.
 - The boundary roots and the crossings settle by the same rule.
 - The step test reads ε plus the start state's own residual.
 - Deleted: `Readout`, both noise counts, `SSI_SETTLE_MAX`, the refusal before marching, and `SettlingUnresolvable`.
2. **March refusal.** A state not kept refuses on its band arm and carries its residual.
 - Past K·ε it is sign-certain: Newton found no point there, as today.
 - Up to K·ε it is undecided. It claims no cause and ends with the kernel-limit story.
 - The slab bisection reads only a sign-certain miss as "outside". Today it reads every Newton failure that way.
 - Why this arm is right by construction: a state stalled by rounding in an admitted run measured at most about 4 unit roundoffs of the box (2.3·ε at the floor). The admission rule keeps short-chain rounding under (K − 1)·ε, so such a state lands in the band.
3. **Limb 2.**
 - `round_floored`, `ROUND_FLOOR_FACTOR`, `CarrierNet::rounding`, `NetSize.rounding`, both `KERNEL_LIMIT_*` factors and "split the edge" go.
 - `subdivide_until` returns the stop that fired, a stall or the work wall. The story says which, carries the bound and the uncleared spans, and claims no cause.
4. **The other loops.**
 - `ssi::refine::refine_by_certificate` stops on the stall rule it already reports ("Stalled"); today it runs its 20 000-step budget anyway.
 - The one-arc tube's rung ladder stops the same way; today it runs all 20 rungs.
 - The foot projector and `geom`'s curve projector replace their absolute 1e-13 m with the observed stop. Their distance is certified downstream either way.
5. **Sentences for "Float rounding"** (binding text, your call):
 > "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it and claims no cause that an enclosure or an exact comparison does not show. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

 The cause clause is what would have caught today's false endings: "split the edge", and "move nearer the origin" told from a prediction. The words "exact comparison" keep `exhaust`'s `SweepFloor` refusal, the one scale story that is right by construction.
6. **Re-posing far-stated operands** is a separate tracker row, and it is what removes the in-box costs below: residuals read about the operands, a knot domain moved to zero exactly, limb 2's net built at its own span.

**What it costs inside the box at an admitted ε.**
- The body is a plane against a cubic spline wall about 1 m across, moved along y and z. Measured on a release build of `origin/main`, with the foot change included.
- At ε = 2e-13 (the floor):
- certifies out to 100 m;
- at 300 m the certificate refuses after 9.7 s;
- at 520–900 m the march refuses in about 12 ms, undecided, with no cause claimed.
- At 4e-13: certifies to 300 m; at 520–900 m the certificate refuses after 8–9 s.
- At 6e-13 and above: certifies at every placement. Today it refuses from 300 m at 4e-13 and 6e-13, and from 520 m at 1e-12.
- A cylinder against a sphere certifies at 500 and 1000 m at the floor; today it refuses.
- Limb 2's rims of radius 335–900 m refuse with the kernel-limit story in 16–64 ms. "Split the edge" was false there: a 9 m arc keeps most of the bound.
- **What is lost:** for spline operands about 300 m or more out, with ε under about three times the floor, today's instant refusal said "move the geometry nearer the origin". That lever is true there, but it was told from a prediction. Under this state those rows refuse with no cause claimed, some of them after 8–10 s. Items 4 and 6 shorten and then remove that.

**Rejected after measurement.**
- *Keep a state only within half of ε.* The 6e-13 rows at 700 and 900 m then refuse, and kept within ε they certify. The share only buys speed on rows that refuse either way.
- *Read a refused state at `Interval` over its float cell to type the refusal.* At the refused states the enclosure measured 16–27·ε wide, always reaching zero, and wider than the band itself. It says "cannot resolve" wherever the band already says undecided, so it adds a mechanism and no information.

**The ruling underneath.** Does an admitted run promise that where a body sits in the box never changes its outcome?
- **Yes (recommended).** Placement refusals inside the box are kernel defects owed re-posing (item 6). Until then they end on the band's undecided arm with the kernel-limit story, and no rounding cause is ever told to the user.
- It fits `[simple.conditioned]`: posed well-conditioned where decided, and a body is what it is wherever it sits.
- **No.** Placement is a user lever, and the kernel owes an enclosure-backed "move it nearer the origin". That means an `Interval` twin of each march residual. Its reading, measured, cannot separate those states from any other undecided state, so the lever could be named only on the undecided arm as a whole.
- **Not recommended:** raising the admission floor about threefold. That number would be fitted to one body.

**Confidence.**
- The march state: likely.
- That the share costs certifications, and the enclosure widths: likely. They are measured, but not by me.
- Limb 2 and "shorter edges": sure. I ran both.
- The extra loops: likely; only the foot was measured, in a crude form.
- The ruling and the sentences: yours.

## For the orchestrator

**1. Figures relied on.**
- *Checked by my own run* (round 2, release, `origin/main` at the 2026-12-11 fetch):
- The 12 km split: the far half keeps the 9.09e-12 bound, and [0, 3000] still refuses.
- `round_floored` off: identical outcomes across the whole suite at 1e-12.
- *Checked by arithmetic:*
- Worst stalled residual 2.34·2e-13 = 4.7e-13 m, which is 4.2·u·box with u·box = 1.1e-13. The admission floor 16·u·box = 1.78e-12 is 8.9·ε_min, so under K·ε.
- A 16·ε enclosure at 520 m is about 28 spacings, a plausible outward width for an `Interval` tensor-spline sum at that reach. I have not verified the width itself.
- *Taken from the report that ran this round* (`4e91ffa08a`, release, 2000 stations):
- share 0.5 against share 1.0 at 6e-13, 700 and 900 m;
- the placement table;
- the enclosure widths;
- the foot rows.

I trust them because they are direct A/B runs on one patched build, they reverse that author's own earlier claim, and they agree with the mechanism: under the observed stop most states sit near 0.01·ε, so a few states at 0.5–1·ε leave the fitted carrier room.
- *Decisive if doubted:* at 6e-13, 700 m, with share 1.0, the residual of every state between 0.5·ε and ε, and limb 2's bound on the certified carrier. Also, for every refused state at the floor, whether any `Interval` enclosure excludes zero while the `f64` residual is at most K·ε.

**2. What moved me, and what did not.**
- *Moved:* "kept" is measured against ε, not a share. The share was the certificate's room as measured at a raised target. Under the observed stop it costs certifications and buys only speed on refusals.
- *Moved:* no `Interval` reading, because the reported widths make it the band in disguise.
- *Moved:* the refusal's arm comes from the band. My round-4 state typed it by an enclosure, which carries the same information here.
- *Answered:* my round-4 argument (the share binds; the cell reading types a float-stuck state). The first half rested on a 300 m row whose 12 ms against 9.7 s is a speed gain on a refusal either way. The second half is answered by the widths.
- *Not moved:* dropping the cause clause from the sentence. It binds stories, and false stories are where this question started.

**3. New items.**
- The band above the floor: accept it and file the slow refusal (the tube's rungs).
- The foot projector belongs to this class. Its open row (`work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`) should close by the observed stop, not by a "resolution-relative" acceptance, which would be a count of spacings.
- The sentence: covered above.

**4. Why the positions crossed twice.**
- Each round measured a different body or axis, and positions hinged on an empirical fact: does rounding stall a march inside an admitted run?
- The missing question is what the admission rule promises: verdict headroom, or placement-independence.
- Asked directly (my ruling above), the march and story details follow from it.

**Pre-existing failures and filings:** as in earlier rounds, plus re-wording the comment and ending near `crates/geom-brep/src/ssi.rs` line 1681, where `StepRefinementFailed` is sign-certain on the strength of `SettlingUnresolvable`.

**Ran nothing this round.** No worktree of mine exists and nothing is running.
