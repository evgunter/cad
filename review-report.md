# Review of PR 11587 (`quad/ring-resumes`, head 54adf9133e, base c889b729b4)

**Verdict: APPROVE-WITH-FIXES.** The change is sound and is the right shape, and it makes ordinary Booleans build that refused before. But a true hole in a sphere face can still be refused, as "wound with its face", where one more round measures it. So the title, "Still refused" and the closed row are not true yet. Fix M1 here (the cause is one decision's order, checked below), or correct those three texts and file it.

Probes and report: branch `quad/review-11587-k7f3`. That branch also carries two env switches in `src`, for the plants and the trial fix (`REVIEW_PLANT`, `REVIEW_FIX`). They are mine and not for merging.

## Correctness

**M1. MAJOR. A true hole is called wound with its face, and refining stops there.** Demonstrated, sure. `crates/geom-brep/src/props/quad/rotational.rs:2644-2720` (`sphere_outside`, `require_sphere_sides`), with `curved.rs:2506-2532`.
- *Bodies.* The PR's own core, less a ball of radius 0.05 at 12 places in its cap: 7 of 12 refuse `VolumeUncomputable … RingWoundWithFace`. The same 7 refuse with round 0 alone, so the defect is older than the PR. At 3 of the 7 places both unions build and the cut refuses. On a drilled ball (one place, radius 0.05), `A ∪ B` refuses and `B ∪ A` builds, the asymmetry that the PR body reports as gone. Radius 0.12, the PR's row, passes at 12 of 12, so the row does not see this. Also seen at ε 1e-6 (7 of 12) and at 1.37e-12.
- *Lane.* A cap with one small hole, closed form known: 14 of 240 refuse. Asked round by round, the 6 distinct faces printed all hold the closed form from round 1, 2 or 3 on.
- *Cause.* `sphere_outside` picks its whole number of spheres at the midpoint of a wide enclosure. Where it picks one too many, the face's area reads definitely negative. The whole is decided first, and the first hole read, `-outside`, agrees with it, so the answer is `RingWoundWithFace`. The straddling `outside - whole`, which would have escalated and refined, is never read. The wrong answer is a decision, so `Run::ringed` does not go on.
- *The PR can also refine into it.* One printed face straddles at round 0 and reads `RingWoundWithFace` at round 1.
- *Trial.* Deciding every hole before the whole: 0 of 240 refuse, 12 of 12 bodies build, and all 60 ops below are sound. 106 of the 107 `rotational::` rows passed in one process. The other counts work process-wide, and passes when run alone.

**m1. MINOR. A budget in readings now depends on how the surface is cut.** Demonstrated, sure. `crates/topo/src/props/settle.rs:102-113`, against DESIGN `[tolerance.measure]` ("never on how its surface is cut into faces").
- The unit cylinder's ringed rectangle, read whole and cut in two through its ring (ε 1e-9): ring 1e-4, 288 against 576 units; 1e-6, 2016 against 576; 1e-7, 8928 against 576. The cut faces have no ring to decide. Before, the whole face cost half of the cut one; now it can cost 15 times as much.
- On a body: the core's reading is 497,344 units, and 1,989,266 with one bead of 0.02. So `within(2.0)` buys about four times the work.
- `settle.rs` states the new rounds and "depends on the geometry and not on how the surface is cut" in one paragraph. Counting round 0 as the unit, with the ring's rounds spent but not multiplied, would keep the clause.

**m2. MINOR. Tiny rings now end as `DegenerateFace`, which is untrue of them.** Demonstrated at the lane, sure; no Boolean was seen to reach it. `rotational.rs:1460`, read at `curved.rs:2536`.
- A disc of `θ = 5e-6` on a ball of radius 1.33 has a loop 4.2e-5 m long, and its length bound is 2.98 m. Its mean width `2A/P` then reads under ε, though its radius is about 6,700 ε. A sliver decided from an upper bound on `P` is not proved.
- At ε 1e-6, discs up to 200 ε in radius end so. Older than the PR (the row mentions the symptom), but round 0 used to end these as an escalation. Neither "Still refused" list names it, and I found no open row for it.

**m3. MINOR. Two test doors still read a ringed face at `RoundWindow::at(0)`.** Demonstrated for the first, read for the second; sure. `crates/topo/src/props.rs`: `quadrature_rounds` (`:6160`) and `face_reading_with` (`:6088`). `quadrature_rounds` refuses `RingWinding` on every beaded core that I measured, each of which `mass_properties` measures. Neither is a production door.

**m4. MINOR. The public docs of a reading are stale.** Read, sure. `crates/pncad-py/src/py/value.rs:710` and `crates/pncad-py/pncad.pyi:6248` say "A reading is every face's first round". `run.rs:38`, on the constant that this PR reuses, says "every face's round 0". So does `props.rs:2166`.

**N1. NOTE. "Few rounds" holds; "cheap" less so.** Demonstrated. The most seen for one face was 8 rounds, 5.97 M units and 2.4 s (sphere ring 1.5e-6, ε 1.37e-12, opt-level 1). That is 9% of the constant.

**N2. NOTE.** The hosted run 51948486578 is a success on this head. The PR's own gate skipped every test job, so that probe run is the evidence. The new slow row was not in it; it passes here.

## The claims

1. **Enclosures hold flux and area: held.** Sphere: 60 random balls, discs and their outsides, holes and wrong rings, both senses, at ε 1e-6, 1e-9 and 1.37e-12. That is 775 readings, all holding both closed forms; a longer run at 1e-6 added 1048. Cylinder: 256 radii at 5 levels. Torus: 250 donuts, 1500 readings at each ε. No wrong ring was ever read.
   *Correction to the brief:* the cone's lane decides no ring (`spiric.rs:657` passes `|| Ok(())`), so this change never reaches it. The torus was decided at round 0 in all 1500 cases, so it never exercised the new rounds either.
2. **Never decided wrongly: false** (M1, m2). No enclosure is wrong, and no ring in the band was accepted. On the cylinder, from 0.5 ε to 3Kε on both sides of each edge, every answer was right or an escalation. 1e-12 is below the least ε that a run admits (it falls back to 1e-9), so I ran 1.37e-12.
3. **No other door: no production door found**, two test doors (m3). `rederive`'s fallback is right (read, not run): `taken` is the narrowest round, which can come before the deciding one. That re-read then refuses, and the walk's own enclosure stands, about the same point and with the carry already in it.
4. **Decided at round 0, unchanged: held.** Same bounds, work and rounds wherever `at(0)` answers, on all three charts; next cost and end too on the cylinder and the sphere.
5. **Readings and cuts: false** (m1).
6. **A constant for each face: acceptable.** A core with 10 beads reads in 0.52 s, against 0.16 s with none, and each cut takes 1.1 to 1.4 s. The rings of one face share its rounds. No ring took the constant: one at the band's edge stops at the lane's floor (at most 147,168 units, 73 ms, on the cylinder). I did not build a body with many separate undecided faces, so the sum over faces is argued and not measured.
7. **The reading and not the walk: yes, the better final state.** Resuming would add a face with no enclosure to every consumer, and no question could use it. One named window at the two first-read sites is smaller. What it leaves unsettled is the unit of a budget (m1).

**Plants.** Reverting either call site alone to `at(0)` (`FaceRead::Zero`, `FaceRead::Entered`) turns the PR's sweep row red. Both are guarded.

## Using it

Small balls of radius 0.12 to 0.002 on a capped and on a drilled ball, every op, both orders: 52 of 60 sound at the closed-form volume, and 8 refuse as `VolumeUncomputable`. With the trial fix for M1 all 60 are sound. Taking a 1e-3 bead from the core built at 9 of 12 places, against 0 of 12 with round 0 alone: a clear gain. Below that, beads of 1e-4 and 1e-5 refuse elsewhere (the join's ring side, mostly), and one 1e-3 bead escalates on `BellyGraze`. Those are not this lane's.

A user who meets M1 is told that a ring winds with its face, about a body that the kernel built itself, and has nothing to act on.

## Style

Exercised: Q1 to Q8. The first three matter most.

- **S1 (Q3), sure.** `a_small_ring_in_a_spline_bounded_cap_is_measured.rs:65` tries one radius at one place, and its header claims "however many rounds the ring takes". The claim is about a family, and seven places at another radius refuse. Rows named for a class and run on one member are probably common here.
- **S2 (Q2, Q5), sure.** `require_sphere_sides`' doc says that an outside "whose enclosure straddles a chart's multiple escalates". The code reads the whole first and can return before it gets there. The comment states the rule that the code misses (M1).
- **S3 (Q4), sure.** "Round 0" was the name of the first reading, and only some places moved. Left: `at_round_zero`, `at_round_zero_over`, `FaceRead::Zero`, the certificate's refusal rule (`props.rs:2042`), `ClaimAsked` (`:1531`), and m4's four. A sweep for "round 0" misses the Python docs, which say "first round".
- **S4 (Q1), likely.** `first_enclosure` is `at(0).within(KERNEL_QUESTION_WORK)`, and `SIDE_ROUNDS` (`rotational.rs:1000`) is a schedule under the same constant for nearly the same job: refine until a side is decided. Two spellings of "until its sides are known".
- **S5 (Q7), likely.** `at(0).within(big)` means "round 0, and past it only for a ring" through `Run::ringed`'s exception to `last`. Nothing in the window's type says so; its docs do. A lane that forgot `ringed` would quietly read one round.
- **S6 (Q3), sure.** In `a_one_loop_face_is_first_read_where_its_side_is_decided`, `before.is_err()` accepts any refusal, `RingWoundWithFace` and `DegenerateFace` included. The assertion on `at0` just above names its cause.
- **S7 (Q6), likely.** A ring stopped by the kernel's constant reports a plain `RingWinding` escalation. DESIGN `[failure]` wants a reached cap named. The text knows of the case ("whose rounds pass the kernel's constant") and links no row.
- **S8 (Q8), unsure.** The closed row is now a long stack of re-checks, a merged row and a closing essay, whose "What still refuses" is a claim about code that nothing holds. That list would live better beside `Run::ringed`.
- **S9 (Q2), unsure.** The reason for `first_enclosure` is told five times: its doc, `ringed`'s, `Budget`'s, the row and the test header. They will drift, as "round 0" did.
