## For Ev

**The decision.** Under this fork sits a question no round has put to you: *inside the session box, at an admitted tolerance, is a loop stopped by float spacing a state the kernel is meant to reach?* Every refusal the reports have argued over has one cause: a small piece computed in world coordinates far from the origin. All reports agree one cure removes every one of them, reading the piece about a point of its own (*re-posing*), and all set it aside as "a row of its own" and then twice exchanged positions on what the march should say when it is not applied. I recommend you rule that question first, and rule it "no": re-posing is the fix, the loops' own stop is a backstop that says only what is true, and no typed "move it nearer the origin" refusal is built in the march. The backstop is the same whichever way you rule; it is stated in full below.

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate; 1.1e-13 m between 512 and 1024 m.
- *Session box*: no model coordinate exceeds 1000 m. *Admission floor* ("the floor"): the smallest ε a run is admitted at, 2e-13 m at K = 10. The rule: (K − 1)·ε covers 16 roundoffs of the box, 1.8e-12 m.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", between is undecided. A refusal's *arm* says which of these its reading was.
- *March*: traces an intersection curve in `f64`; each step ends with Newton *settling* a *state* onto both surfaces. *Residual*: the state's distance off the partner surface. A state is *kept* when the march goes on from it. The march proves nothing: the *certificate* run after it re-derives every claim at `Interval`.
- *Limb 1*: the certificate projects sample points onto a spline face (the *foot*). *Limb 2*: it subdivides a hull until its bound clears the band.
- *Stall*: two rounds in a row that do not improve, the rule the crate's `descent` module already holds.
- *Share*: a fraction of ε; today `SSI_SETTLE_MAX` = 0.5.

**Why that question is the one beneath.**
- At the origin the loops never reach float spacing: at the floor every state of the test wall settles to 1% of ε and it certifies.
- Far from the origin the same computation stalls. Measured this round on 22 spline-and-partner pairs (cubic to degree 11, rational, 4 to 24 columns, two-way bumps; against planes, spheres, cylinders), 600 states each, at 900 m: the median state stalls at 0.2 to 0.5 spacings, the worst at 1.3 to 7.8 spacings, which is 0.75 to 4.4 floors. At 300 m the worst is 0.45 to 1.2 floors. One stalled state ends a march.
- So for ε from the floor to about 4 floors, a far-placed spline piece may have a state no march can settle within ε. The admission rule does not say otherwise: its headroom makes verdicts safe against 16 roundoffs; it does not promise an `f64` residual under ε. The range is admitted and, in world coordinates, not decidable.
- Subtracting a float near the piece from its stored coordinates is exact when the piece is small against its distance, so a re-posed reading reads the same stored geometry. A result written back rounds by at most half a spacing, 0.28 floors at the box edge. (Argued; not built.)
- If you rule "yes, refusing there is part of the contract", the state below stands unchanged and the range is said once, in the admission rule's text, not by each loop.

**The state, complete.**
1. *March settle.* Newton keeps its lowest-residual state and stops on a stall or at its cap of 8. The state is kept when that residual is within ε. `Readout`, the two noise counts (`SSI_QUADRIC_NOISE_ULPS`, `SSI_SPLINE_NOISE_ULPS`), `SSI_SETTLE_MAX`, the refusal before the march and `SettlingUnresolvable` go. Boundary roots and corner crossings settle by the same rule.
2. *March refusal.* A state not kept refuses as today (`StepRefinementFailed` and its siblings), carrying its residual and the spacing of floats at the state, on the arm the band reads: undecided up to K·ε, sign-certain past it.
3. *Limb 2.* It stops on the stall and work stops it has. `round_floored`, `ROUND_FLOOR_FACTOR`, the kernel-limit story's two factors and its "split the edge into shorter edges" ending go. The story names the stop that fired.
4. *Limb 1's foot.* The projector stops on its own progress, not on an absolute 1e-13 m (`PROJECT_EPS_POINT`), which is under one spacing past 512 m.
5. *The certificate's refinement loop* (`ssi::refine::refine_by_certificate`) and its one-arc tube ladder stop on the stall rule. Today they run to their caps (20 000 steps; 20 rungs, 8 to 10 s).
6. *Sentences for "Float rounding".* "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, and claims a cause only where an enclosure or an exact comparison shows one. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."
7. *Re-posing* is the fix for the cause, not an aside: the march, the certificate's readings and limb 2's net read a placed piece about a point of its own, and a far knot domain is moved to zero.

**What is argued, apart from any one body.**
- *Kept within ε, not a share.* In the model, a state within ε of both surfaces is a point of their intersection. Past ε the certificate cannot accept it, so keeping it is futile. Below ε the certificate may accept it, and the certificate will run. ε is the one threshold that neither keeps the futile nor refuses on a guess. A share guesses how much room the certificate will need. The constant's own doc says so: "the headroom below it is the fixture's, not a bound". It binds only where rounding stalls Newton, since elsewhere Newton reaches 1% of ε. At a share the refusal also says "would not settle back onto the surface pair" of a state the model holds to be on it. Measured instance: at 6e-13 the test wall at 700 and 900 m certifies with two or three states between 0.5·ε and ε, and refuses at a share of half.
- *The arm.* By the admission rule's own premise, rounding of an in-box evaluation is within (K − 1)·ε, so a state stalled by rounding is never past K·ε. The undecided arm is therefore the true one. Today's sign-certain arm ends, past a build, in "kernel or file defect", which is false of it. Measured: no pair of the 22 stalls past 4.4·ε at the floor.
- *What the caller is told and can do.* The step, the residual reached, ε, that the reading is undecided, the spacing at the state, and "loosen the tolerance, as a last resort; this refusal may indicate a kernel bug worth reporting". Loosening is true and works (three floors on the test wall). Moving the piece also works and is not named, because nothing the kernel holds shows it.
- *No `Interval` reading to name it.* At the refused states the enclosure is 16 to 27 ε wide at 520 m at the floor, and excludes zero only for a state 16·ε off the curve; the band already calls 10·ε apart. It would say "the coordinates cannot resolve this" of every such state alike. An evaluation at `Interval` rounds outward at every step, so it is always wider than the `f64` stall it would explain.

**Cost inside the box until re-posing lands** (plane against a cubic spline wall moved along y and z; release; item 1 at `4e91ffa08a`).

| ε (m) | today | items 1 and 4 |
|---|---|---|
| 2e-13 (the floor) | certifies at 0 m; refuses from 100 m | certifies to 100 m; 300 m: certificate refuses after 9.7 s; 520 to 900 m: march refuses in 12 ms |
| 4e-13 | certifies to 100 m; refuses from 300 m | certifies to 300 m; 520 to 900 m: certificate refuses after 8.4 to 8.9 s |
| 6e-13 | as at 4e-13 | certifies everywhere |
| 1e-12 | certifies to 300 m; refuses from 520 m | certifies everywhere |
| 2e-12 to 1e-10 | certifies, but the foot refuses at 520 m (4e-12, 1e-10) and 900 m (1e-11) | certifies everywhere |

Today's refusals in the first four rows are immediate and say "move the geometry nearer the origin"; that sentence is lost in seven in-box rows. Limb 2: rims of radius 335 to 900 m refuse in tens of milliseconds either way; the early stop fired twice in the suite and removing it changes no outcome. Suite at 1e-9: five tests change, four pinning `SettlingUnresolvable` and the foot's guard row.

**Rulings.**
1. The question at the top. "No": item 7 is sequenced as the fix, and the table is a cost until it lands. "Yes": the range is accepted and stated at admission.
2. Items 1 to 5.
3. The sentences of item 6. I had dropped the cause clause; I take it back in this wording. `SweepFloor` claims its cause by an exact comparison, and the clause forbids by name what limb 2's story did with its factors.
4. The foot's tracker row (`work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`) proposes an acceptance "relative to the coordinates' resolution", a count of spacings; under the sentences it closes by item 4.

**Confidence.** Items 1, 3 and the table: sure. The by-body figures: sure of the numbers, on a one-direction Newton that stands in for the march's. The arm: likely; not built. Items 4 and 5: likely; item 4 measured in a crude form, item 5 not run. Re-posing removing the range: likely; argued, the origin rows are its only measurement.

## For the orchestrator

**1. What moves me in the two reports, and what does not.**
- *Share.* Not moved. Their reason is "the certificate's budget", and "nothing measured certified with a state above 0.5·ε". The second is no longer so (6e-13 at 700, 900 and 1000 m). The first is the constant's own doc, which also calls it fitted. They are right that it is not a rounding figure; I do not claim the principle forbids it.
- *`Interval` reading.* Not moved; both say the containing-zero check was reasoned, not run. Run, it holds at every state and for that reason tells nothing apart. Their concern behind it is right and is what item 2 answers: a stalled state must not be told "the march's own limit" as certain.
- *Arm.* Theirs is a sized scale refusal on a sign-certain arm, typed by the enclosure. Mine is the band's reading. One report's detail moves me: carry the spacing at the state as an exact fact. I added it to item 2.
- *The refinement loop's stall stop.* Supported, and extended to the tube ladder, which is what the 8 to 10 s rows end in.
- *The sentence.* Moved: "an enclosure or an exact comparison" is right, for `SweepFloor`. The other report's claim that leaving out the clause obliges limb 2 to claim a cause does not follow.
- *A point I had not weighed:* the slab bisection reads every failed settle as "outside". With item 2 the settle hands its residual back and such a caller can read the band; I have not designed that.

**2. Argued or measured.** In `## For Ev`, "What is argued". The range beyond one body is this round's measurement. Its upper end is argued from the admission premise (16 roundoffs, 9 floors) and measured at most 7.8 spacings. The certificate's range beyond the march's is known on one body only (to three floors).

**3. The question beneath.** As at the top of `## For Ev`. Its corollary is the one the crossings turned on without naming it: is the march's keep test a decision or a generator's target? Its own doc says target ("deliberately untrusted ... makes no trilean decision"), which is why ε and the least wording follow.

**What I ran this round.** One standalone test on a scratch worktree of `origin/main` at `bcd5634043`, release, own target directory, through the build slot. Walls: extruded, degree 3, 5, 7, 11, 4 to 24 columns, two rational; bumps bicubic 5×5 and 12×12, biquintic 8×8. Partners: two planes, spheres of radius 0.35, 0.6 and 400 m, cylinders of radius 0.25 and 400 m. Placements: 0 m, 300 m and 900 m along y and z, 900 m along all three. At each of 600 stations: bracket, 20 bisections, then Newton on the `f64` residual keeping its lowest state, stopped by a stall or at nine evaluations. At 0 m every pair is under 0.01 spacings, except the 400 m partners, which stall at 0.36 floors with the wall at the origin: that is scale, which re-posing does not cure. Two bump-and-sphere pairs had no stations. Nothing else was rerun; the table is round 4's.

**Limits.** No march run on the new bodies. Re-posing is not built; the write-back rounding and the exactness of the subtraction are argued. I did not read the re-posing census branch, as instructed, so item 7 may restate what it holds.

**To file** (I am read-only): as in round 4 (the foot row's in-box frontier; the tube ladder's 20 rungs; the comment and ending at `crates/geom-brep/src/ssi.rs` near line 1681; `recourse_roster::every_decided_name_is_read` red on main), plus: `SSI_SETTLE_MAX`'s doc measures all states raised to one level, which a few stalled states do not reproduce.

**Clean-up.** Worktree and target directory removed; nothing running; `/home/user/cad` untouched. One slip: a first worktree was created without its random suffix (`xxd` is not installed) and removed within the same minute, before anything was built in it.
